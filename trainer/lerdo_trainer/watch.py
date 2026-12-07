"""O comando `watch`: o teste do modelo do projeto num vídeo gravado ou numa câmera (RTSP).

`python -I -m lerdo_trainer watch --job job.json` abre a fonte pelo OpenCV (um arquivo de vídeo,
`rtsp://...`, `http://...` ou o número de uma webcam), roda o ONNX (e a cadeia, se houver, como
no `predict`) a cada `every` segundos de vídeo, segue cada objeto entre os quadros (o
rastreamento: o mesmo número para o mesmo objeto) e avisa quando um objeto da regra fica tempo
bastante na cena.

O job:
- `onnx`, `threshold` e `chain` (opcional): como no `predict`;
- `source`: o arquivo ou o endereço; `every`: os segundos entre os quadros analisados;
- `alert`: a regra. `classes` (vazio: qualquer uma), `chain_labels` (vazio: qualquer resposta
  da cadeia; senão, só quando a cadeia responde um destes), `min_seconds` (o tempo seguido em
  cena antes do alerta), `cooldown` (os segundos sem outro alerta da mesma classe);
- `events_dir`: onde gravar a foto de cada alerta (com a caixa).

Os eventos: `opened` (o tamanho, os quadros por segundo e a duração, se for arquivo),
`progress` (o andamento, os objetos seguidos e os alertas), `alert` (um por alerta: `id`, `time`
em segundos de vídeo, `clock` (a hora, ao vivo), `track`, `label`, `score`, `chain`, `box` de 0 a
1 e `snapshot`) e `done` (os segundos analisados, os alertas, os alertas por hora, os objetos e o
tempo médio). Ao vivo, roda até o app parar o processo; a câmera que cai é reaberta.

É um teste: mede o que o modelo acharia num vídeo de verdade (os alertas por hora, os alarmes
falsos), para treinar de novo. O Lerdo não avisa nenhum outro sistema. Todo alerta é para uma
pessoa revisar (a tela tem Confirmar e Descartar): o modelo erra.
"""

from __future__ import annotations

import datetime
import json
import time
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from .events import emit
from .predict import Chain, Predictor, _session, _Timed, _warm_up

#: Os segundos sem ver um objeto antes de esquecer o número dele.
MAX_AGE = 2.0
#: A sobreposição mínima para dizer que a caixa é o mesmo objeto do quadro anterior.
MATCH_IOU = 0.3


def _iou(a, b) -> float:
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    x0, y0 = max(ax, bx), max(ay, by)
    x1, y1 = min(ax + aw, bx + bw), min(ay + ah, by + bh)
    inter = max(0.0, x1 - x0) * max(0.0, y1 - y0)
    union = aw * ah + bw * bh - inter
    return inter / union if union > 0 else 0.0


class Track:
    def __init__(self, number: int, box: dict, now: float):
        self.number = number
        self.box = box
        self.label = box.get("label", "")
        self.first_seen = now
        self.last_seen = now
        self.matched_since: float | None = None
        self.alerted = False


class Tracker:
    """O rastreamento simples (do tipo SORT, sem o filtro de Kalman): cada caixa nova fica com o
    objeto do quadro anterior que mais se sobrepõe a ela, da mesma classe; as que sobram viram
    objetos novos, e o que some por `MAX_AGE` segundos é esquecido."""

    def __init__(self):
        self.tracks: list[Track] = []
        self.next = 1
        self.total = 0

    def update(self, boxes: list[dict], now: float) -> list[Track]:
        # Primeiro esquece os que sumiram: uma caixa nova não herda o número de um antigo.
        self.tracks = [t for t in self.tracks if now - t.last_seen <= MAX_AGE]
        pairs = []
        for ti, track in enumerate(self.tracks):
            for bi, box in enumerate(boxes):
                if box.get("label") == track.label:
                    iou = _iou(track.box["box"], box["box"])
                    if iou >= MATCH_IOU:
                        pairs.append((iou, ti, bi))
        pairs.sort(reverse=True)
        used_t, used_b = set(), set()
        seen = []
        for _, ti, bi in pairs:
            if ti in used_t or bi in used_b:
                continue
            used_t.add(ti)
            used_b.add(bi)
            track = self.tracks[ti]
            track.box, track.last_seen = boxes[bi], now
            seen.append(track)
        for bi, box in enumerate(boxes):
            if bi not in used_b:
                track = Track(self.next, box, now)
                self.next += 1
                self.total += 1
                self.tracks.append(track)
                seen.append(track)
        self.tracks = [t for t in self.tracks if now - t.last_seen <= MAX_AGE]
        return seen


class Rule:
    """Quando um objeto vira alerta."""

    def __init__(self, cfg: dict):
        self.classes = {c.strip().lower() for c in cfg.get("classes") or [] if c.strip()}
        self.chain_labels = {c.strip().lower() for c in cfg.get("chain_labels") or [] if c.strip()}
        self.min_seconds = max(0.0, float(cfg.get("min_seconds", 1.0)))
        self.cooldown = max(0.0, float(cfg.get("cooldown", 30.0)))
        self.last_alert: dict[str, float] = {}

    def matches(self, box: dict) -> bool:
        if self.classes and box.get("label", "").lower() not in self.classes:
            return False
        if self.chain_labels:
            chain = box.get("chain") or {}
            answers = {t.get("label", "").lower() for t in chain.get("top") or []}
            answers |= {t.get("label", "").lower() for t in chain.get("labels") or []}
            if chain.get("anomalous") is not None:
                answers.add("defeito" if chain.get("anomalous") else "boa")
            # A resposta principal: a primeira do `top` (ou os rótulos, ou a anomalia).
            top = (chain.get("top") or [{}])[0].get("label", "").lower()
            main = {top} if top else answers
            if not (main & self.chain_labels):
                return False
        return True

    def check(self, tracks: list[Track], now: float) -> list[Track]:
        """Os objetos que viram alerta agora."""
        fired = []
        for track in tracks:
            if track.alerted:
                continue
            if not self.matches(track.box):
                track.matched_since = None
                continue
            if track.matched_since is None:
                track.matched_since = now
            if now - track.matched_since < self.min_seconds:
                continue
            last = self.last_alert.get(track.label)
            track.alerted = True  # um alerta por objeto, mesmo calado pelo intervalo
            if last is not None and now - last < self.cooldown:
                continue
            self.last_alert[track.label] = now
            fired.append(track)
        return fired


def _snapshot(frame: Image.Image, box: dict, path: Path, caption: str) -> None:
    image = frame.copy()
    draw = ImageDraw.Draw(image)
    W, H = image.size
    x, y, w, h = box["box"]
    line = max(2, round(min(W, H) / 300))
    red = (239, 68, 68)
    draw.rectangle([x * W, y * H, (x + w) * W, (y + h) * H], outline=red, width=line)
    # A legenda legível em qualquer tamanho de vídeo: a letra acompanha a imagem, num fundo.
    size = max(14, round(min(W, H) / 32))
    try:
        font = ImageFont.load_default(size=size)
    except TypeError:  # Pillow antigo: a letra fixa
        font = ImageFont.load_default()
    left, top, right, bottom = draw.textbbox((0, 0), caption, font=font)
    tw, th = right - left, bottom - top
    tx = min(max(0, x * W), max(0, W - tw - 8))
    ty = y * H - th - 8 if y * H >= th + 8 else min(H - th - 8, (y + h) * H)
    draw.rectangle([tx, ty, tx + tw + 8, ty + th + 8], fill=red)
    draw.text((tx + 4 - left, ty + 4 - top), caption, fill=(255, 255, 255), font=font)
    image.thumbnail((1280, 1280))
    image.save(path, quality=88)


def _open(source: str):
    import cv2

    capture = cv2.VideoCapture(int(source) if source.isdigit() else source)
    if not capture.isOpened():
        raise RuntimeError(f"Não abriu {source}: confira o arquivo ou o endereço (e o usuário e a senha da câmera).")
    return capture


def run(job: dict) -> None:
    if job.get("motion"):
        # Um projeto de movimento: os pontos do corpo e as janelas (veja `motion.watch`).
        from .motion import watch as watch_motion

        return watch_motion(job)
    import cv2

    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    if meta["task"] not in ("detection", "segmentation", "keypoints"):
        raise RuntimeError("O vídeo e a câmera usam um modelo que acha caixas (detecção, segmentação ou pontos-chave).")
    session = _Timed(_session(onnx_path))
    _warm_up(session, meta)
    threshold = float(job.get("threshold", 0.5))
    predictor = Predictor(session, meta, onnx_path, threshold)
    chain = Chain(job["chain"]) if job.get("chain") else None
    rule = Rule(job.get("alert") or {})
    tracker = Tracker()
    every = max(0.04, float(job.get("every", 0.5)))
    events_dir = Path(job["events_dir"])
    events_dir.mkdir(parents=True, exist_ok=True)
    source = str(job["source"]).strip()
    live = "://" in source or source.isdigit()

    capture = _open(source)
    fps = capture.get(cv2.CAP_PROP_FPS) or 0.0
    frames = capture.get(cv2.CAP_PROP_FRAME_COUNT) or 0.0
    duration = frames / fps if fps > 0 and frames > 0 and not live else 0.0
    emit("opened", width=int(capture.get(cv2.CAP_PROP_FRAME_WIDTH)), height=int(capture.get(cv2.CAP_PROP_FRAME_HEIGHT)),
         fps=fps, seconds=duration, live=live)

    alerts = 0
    analyzed = 0
    times: list[float] = []
    next_at = 0.0
    started = time.monotonic()
    last_report = 0.0
    video_time = 0.0
    failures = 0
    while True:
        ok = capture.grab()
        if not ok:
            if not live:
                break
            failures += 1
            emit("stage", stage="camera", message=f"A câmera parou de mandar imagens: reabrindo ({failures})...")
            capture.release()
            time.sleep(min(30.0, 2.0 * failures))
            try:
                capture = _open(source)
            except RuntimeError as exc:
                emit("stage", stage="camera", message=str(exc))
            continue
        failures = 0
        if live:
            video_time = time.monotonic() - started
        else:
            pos = capture.get(cv2.CAP_PROP_POS_MSEC)
            video_time = pos / 1000.0 if pos and pos > 0 else video_time + (1.0 / fps if fps > 0 else every)
        if video_time + 1e-6 < next_at:
            continue
        next_at = video_time + every
        ok, bgr = capture.retrieve()
        if not ok or bgr is None:
            continue
        frame = Image.fromarray(cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB))
        t0 = time.perf_counter()
        result = predictor.predict(frame)
        if chain is not None:
            chain(frame, result)
        times.append((time.perf_counter() - t0) * 1000)
        analyzed += 1
        boxes = [b for b in result.get("boxes") or [] if float(b.get("score", 0.0)) >= threshold]
        seen = tracker.update(boxes, video_time)
        for track in rule.check(seen, video_time):
            alerts += 1
            box = track.box
            chain_text = (box.get("chain") or {}).get("text", "")
            caption = f"#{track.number} {box.get('label', '')}" + (f" > {chain_text}" if chain_text else "")
            snapshot = events_dir / f"alerta_{alerts:05d}.jpg"
            try:
                _snapshot(frame, box, snapshot, caption)
            except Exception:  # noqa: BLE001 - sem a foto, o alerta ainda vale
                snapshot = None
            clock = datetime.datetime.now().isoformat(timespec="seconds")
            payload = {
                "id": alerts, "time": round(video_time, 2), "clock": clock, "track": track.number,
                "label": box.get("label", ""), "score": round(float(box.get("score", 0.0)), 4), "chain": chain_text,
                "box": box["box"], "snapshot": str(snapshot) if snapshot else None, "source": source,
            }
            emit("alert", **payload)
        now = time.monotonic()
        if now - last_report >= 1.0:
            last_report = now
            emit("progress", fraction=min(1.0, video_time / duration) if duration else 0.0, time=round(video_time, 1),
                 tracks=len(tracker.tracks), objects=tracker.total, alerts=alerts,
                 avg_ms=sum(times[-50:]) / len(times[-50:]) if times else 0.0)
    capture.release()
    hours = video_time / 3600.0
    emit("done", seconds=round(video_time, 1), frames=analyzed, alerts=alerts,
         alerts_per_hour=round(alerts / hours, 2) if hours > 0 else 0.0, objects=tracker.total,
         avg_ms=sum(times) / len(times) if times else 0.0)
