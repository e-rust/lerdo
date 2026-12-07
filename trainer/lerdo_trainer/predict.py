"""O comando `predict`: roda o ONNX gerado em imagens, como um programa de fora rodaria.

Usa só o ONNX Runtime, o NumPy e o PIL, com o pré-processamento do `.json` ao lado do
`.onnx`: o teste confere o arquivo que vai ser entregue, não o modelo do PyTorch.

Um evento `prediction` por imagem:
- classificação: `top` (as 3 categorias mais prováveis, `label` e `score`);
- detecção: `boxes` (`label`, `class`, `score` e `box` = x, y, w, h normalizados).

Cada evento traz também o tempo da imagem, sem a leitura do arquivo: `ms` (o caminho inteiro:
o letterbox, o modelo e as caixas, como um programa de fora faria) e `model_ms` (só o
`session.run`). Antes da primeira imagem o modelo roda uma vez em branco (o aquecimento), para
a primeira não sair lenta. No fim, o `done` traz a média (`avg_ms`, `avg_model_ms`).

Também, conforme a tarefa: `labels` (vários rótulos: os que passam do limiar de cada um),
`score`, `anomalous` e `heatmap` (anomalia: o arquivo da imagem com o mapa por cima), `neighbors`
(semelhança: as imagens do projeto mais parecidas), e o `polygon` (segmentação) ou os
`keypoints` (pontos-chave) de cada caixa. Toda imagem traz `uncertainty` (de 0 a 1): a dúvida
do modelo, que ordena as imagens a rotular primeiro (o aprendizado ativo).

Com `tiles` no job (`{"size": px, "overlap": 0..0,5}`), a detecção (e a segmentação e os
pontos-chave) roda também em ladrilhos da imagem original, além da imagem inteira, e junta as
caixas (as repetidas saem pela maior sobreposição): acha objetos pequenos em fotos grandes.

Com `chain` no job (`onnx`, `margin`, `align`, `max_boxes`), cada caixa achada é recortada (com
a folga `margin` em volta) e o recorte vai para o segundo modelo (classificação, vários rótulos,
semelhança ou anomalia): a caixa ganha `chain` com `text` (a resposta em poucas palavras), `top`,
`labels`, `anomalous`/`score` ou `neighbors`, e `ms`. Com `align` ([a, b], nos pontos-chave), o
recorte é girado antes para os pontos `a` e `b` ficarem na horizontal (os olhos de um rosto). A
imagem traz `chain_ms` (o tempo do segundo modelo em todas as caixas dela).

`benchmark` mede o mesmo em algumas imagens, no fim do treino (o tempo médio vira métrica).

Com `copies` e `variants_dir` no job, cada imagem também é testada em cada receita de filtros
(veja `augment.py`): a cópia é gravada em `variants_dir` (a tela mostra o arquivo dela) e o
evento traz `source` (a imagem de onde saiu) e `variant` ("45° · preto · preto e branco").
"""

import json
import math
import random
import time
from pathlib import Path

import numpy as np
from PIL import Image

from .events import emit
from .letterbox import PAD_GRAY, letterbox
from .augment import apply, crop_box, label, recipes, shrink


def _session(onnx_path: Path):
    import onnxruntime as ort

    return ort.InferenceSession(str(onnx_path), providers=["CPUExecutionProvider"])


class _Timed:
    """A sessão com o relógio no `run`: guarda quanto o último `run` levou, em ms."""

    def __init__(self, session):
        self.session = session
        self.last_ms = 0.0

    def run(self, *args, **kwargs):
        started = time.perf_counter()
        try:
            return self.session.run(*args, **kwargs)
        finally:
            self.last_ms = (time.perf_counter() - started) * 1000

    def __getattr__(self, name):
        return getattr(self.session, name)


def _warm_up(session, meta: dict) -> None:
    """Uma rodada em branco: a primeira chamada do ONNX Runtime prepara o grafo e sai lenta."""
    inp = meta["input"]
    h, w = inp["size"]
    session.run(None, {inp["name"]: np.zeros((1, 3, int(h), int(w)), dtype=np.float32)})


def _timed_predict(session: _Timed, predictor: "Predictor", image: Image.Image) -> dict:
    started = time.perf_counter()
    result = predictor.predict(image)
    result["ms"] = (time.perf_counter() - started) * 1000
    result["model_ms"] = session.last_ms
    return result


def benchmark(onnx_path: Path, images, limit: int = 20) -> dict:
    """O tempo médio por imagem do ONNX (na CPU, pelo ONNX Runtime), em até `limit` imagens.

    Devolve `avg_ms` (o caminho inteiro), `avg_model_ms` (só o modelo), `images` (quantas) e
    `device`; vazio se não deu para medir.
    """
    meta = json.loads(Path(onnx_path).with_suffix(".json").read_text(encoding="utf-8"))
    session = _Timed(_session(Path(onnx_path)))
    _warm_up(session, meta)
    predictor = Predictor(session, meta, Path(onnx_path), 0.5)
    total, model, count = 0.0, 0.0, 0
    for path in list(images)[:limit]:
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
        except Exception:  # noqa: BLE001 - uma imagem ruim fica de fora
            continue
        result = _timed_predict(session, predictor, image)
        total += result["ms"]
        model += result["model_ms"]
        count += 1
    if not count:
        return {}
    return {"avg_ms": total / count, "avg_model_ms": model / count, "images": count, "device": "CPU"}


def prepare_input(meta: dict, image: Image.Image) -> np.ndarray:
    """A entrada do ONNX `[1, 3, H, W]` de uma imagem, pelo pré-processamento do `.json` (o
    letterbox e a normalização)."""
    inp = meta["input"]
    h, w = inp["size"]
    if inp.get("resize") == "letterbox":
        return _normalize(letterbox(image, w, int(inp.get("pad", PAD_GRAY)))[0], inp)
    return _normalize(image.resize((w, h), Image.BILINEAR), inp)


def _normalize(image: Image.Image, inp: dict) -> np.ndarray:
    x = np.asarray(image, dtype=np.float32) * float(inp.get("scale", 1 / 255))
    x = (x - np.array(inp["mean"], dtype=np.float32)) / np.array(inp["std"], dtype=np.float32)
    return x.transpose(2, 0, 1)[None]


def _classification(session, meta: dict, image: Image.Image) -> dict:
    inp = meta["input"]
    h, w = inp["size"]
    if inp.get("resize") == "letterbox":
        image = letterbox(image, w, int(inp.get("pad", PAD_GRAY)))[0]
    else:
        # ONNX de antes do letterbox: como o timm na validação, o lado menor vai a
        # size/crop_pct e o centro é cortado.
        crop = inp.get("crop_pct") or 1.0
        short = int(round(h / crop))
        iw, ih = image.size
        scale = short / min(iw, ih)
        resample = Image.BICUBIC if inp.get("interpolation") == "bicubic" else Image.BILINEAR
        image = image.resize((max(w, round(iw * scale)), max(h, round(ih * scale))), resample)
        left, top = (image.width - w) // 2, (image.height - h) // 2
        image = image.crop((left, top, left + w, top + h))
    probs = session.run(None, {inp["name"]: _normalize(image, inp)})[0][0]
    order = np.argsort(-probs)[:3]
    labels = meta["labels"]
    return {"top": [{"label": labels[i], "score": float(probs[i])} for i in order]}


def _detection(session, meta: dict, image: Image.Image, threshold: float) -> dict:
    inp = meta["input"]
    h, w = inp["size"]
    iw, ih = image.size
    if inp.get("resize") == "letterbox":
        square, scale, left, top = letterbox(image, w, int(inp.get("pad", PAD_GRAY)))
        x = _normalize(square, inp)

        def to_image(bx, by, bw, bh):
            """Do quadrado (0..1) para a imagem original (0..1), cortando o que cai nas faixas."""
            x0 = max(0.0, (bx * w - left) / (scale * iw))
            y0 = max(0.0, (by * h - top) / (scale * ih))
            x1 = min(1.0, ((bx + bw) * w - left) / (scale * iw))
            y1 = min(1.0, ((by + bh) * h - top) / (scale * ih))
            return [x0, y0, x1 - x0, y1 - y0] if x1 > x0 and y1 > y0 else None
    else:
        # ONNX de antes do letterbox: a imagem esticada; as caixas já valem para ela.
        x = _normalize(image.resize((w, h), Image.BILINEAR), inp)

        def to_image(bx, by, bw, bh):
            return [bx, by, bw, bh]
    names = [o.name for o in session.get_outputs()]
    out = dict(zip(names, session.run(None, {inp["name"]: x})))
    boxes, logits = out["dets"][0], out["labels"][0]
    labels = meta["labels"]
    # O RF-DETR tem uma saída a mais que as classes (o "sem objeto"): fica de fora.
    probs = 1 / (1 + np.exp(-logits[:, : len(labels)]))
    found = []
    for q in range(probs.shape[0]):
        cls = int(probs[q].argmax())
        score = float(probs[q, cls])
        if score < threshold:
            continue
        cx, cy, bw, bh = (float(v) for v in boxes[q])
        box = to_image(cx - bw / 2, cy - bh / 2, bw, bh)
        if box is None:
            continue
        found.append({"label": labels[cls], "class": cls, "score": score, "box": box})
    found.sort(key=lambda b: -b["score"])
    # A melhor confiança da imagem, passe ou não do limite: "nenhuma caixa" com a melhor em 45%
    # diz que é o limite que está alto, e não que o modelo não viu nada.
    return {"boxes": found, "best_score": float(probs.max()) if probs.size else 0.0}


def _multilabel(session, meta: dict, image: Image.Image) -> dict:
    """Vários rótulos: cada um com a probabilidade dele; passam os que chegam ao limiar de cada
    rótulo (do `.json`, afinado na validação)."""
    inp = meta["input"]
    probs = session.run(None, {inp["name"]: prepare_input(meta, image)})[0][0]
    labels = meta["labels"]
    thresholds = meta.get("thresholds") or [0.5] * len(labels)
    order = np.argsort(-probs)
    chosen = [{"label": labels[i], "score": float(probs[i]), "threshold": float(thresholds[i])}
              for i in order if probs[i] >= thresholds[i]]
    return {"labels": chosen, "top": [{"label": labels[i], "score": float(probs[i])} for i in order[:5]],
            "_probs": probs, "_thresholds": thresholds}


def _iou(a, b) -> float:
    ax1, ay1, bx1, by1 = a[0] + a[2], a[1] + a[3], b[0] + b[2], b[1] + b[3]
    w = max(0.0, min(ax1, bx1) - max(a[0], b[0]))
    h = max(0.0, min(ay1, by1) - max(a[1], b[1]))
    inter = w * h
    union = a[2] * a[3] + b[2] * b[3] - inter
    return inter / union if union > 0 else 0.0


def _tiled(fn, image: Image.Image, tiles: dict) -> dict:
    """`fn(imagem)` na imagem inteira e em ladrilhos dela (o lado `size` px, com `overlap` de
    sobreposição); as caixas voltam para a imagem inteira e as repetidas (sobreposição de 50% ou
    mais com uma de confiança maior, da mesma classe) saem."""
    whole = fn(image)
    side = int(tiles.get("size") or 640)
    overlap = min(0.5, max(0.0, float(tiles.get("overlap", 0.2))))
    iw, ih = image.size
    if max(iw, ih) <= side:
        return whole
    step = max(1, int(side * (1 - overlap)))
    xs = list(range(0, max(1, iw - side) + 1, step))
    ys = list(range(0, max(1, ih - side) + 1, step))
    if xs[-1] + side < iw:
        xs.append(iw - side)
    if ys[-1] + side < ih:
        ys.append(ih - side)
    boxes = list(whole.get("boxes", []))
    best = whole.get("best_score", 0.0)
    for top in ys:
        for left in xs:
            right, bottom = min(iw, left + side), min(ih, top + side)
            part = fn(image.crop((left, top, right, bottom)))
            best = max(best, part.get("best_score", 0.0))
            tw, th = right - left, bottom - top

            def back(x, y):
                return [(left + x * tw) / iw, (top + y * th) / ih]

            for found in part.get("boxes", []):
                x, y, w, h = found["box"]
                moved = dict(found, box=[(left + x * tw) / iw, (top + y * th) / ih, w * tw / iw, h * th / ih])
                if "polygon" in found:
                    moved["polygon"] = [back(px, py) for px, py in found["polygon"]]
                if "keypoints" in found:
                    moved["keypoints"] = [back(px, py) + [s] for px, py, s in found["keypoints"]]
                boxes.append(moved)
    boxes.sort(key=lambda b: -b["score"])
    kept = []
    for b in boxes:
        if all(k["class"] != b["class"] or _iou(k["box"], b["box"]) < 0.5 for k in kept):
            kept.append(b)
    return dict(whole, boxes=kept, best_score=best, tiles=len(xs) * len(ys))


def _doubt(score: float, threshold: float) -> float:
    """1 no limiar (o modelo não sabe), 0 nas pontas (0 ou 1: certeza para um lado ou outro).
    Cada lado mede pela distância até a ponta dele: com o limiar em 0,85, 0,99 já é quase certeza."""
    threshold = min(max(threshold, 1e-6), 1 - 1e-6)
    side = (score - threshold) / (1 - threshold) if score >= threshold else (threshold - score) / threshold
    return max(0.0, 1 - min(1.0, side))


def _uncertainty(task: str, result: dict, threshold: float) -> float:
    """A dúvida do modelo nesta imagem, de 0 a 1: as de maior dúvida são as que mais ensinam
    quando rotuladas (o aprendizado ativo)."""
    if task == "classification":
        scores = [t["score"] for t in result.get("top", [])] + [0.0, 0.0]
        return 1 - (scores[0] - scores[1])
    if task == "multilabel":
        probs, thresholds = result.get("_probs"), result.get("_thresholds")
        return max((_doubt(float(p), float(t)) for p, t in zip(probs, thresholds)), default=0.0)
    if task == "similarity":
        scores = [t["score"] for t in result.get("top", [])] + [0.0, 0.0]
        total = sum(scores[:2]) or 1.0
        return 1 - (scores[0] - scores[1]) / total
    if task == "anomaly":
        # A nota não vai de 0 a 1: conta a razão até o limiar (1 no limiar; 0 na metade ou no dobro).
        score, threshold = float(result.get("score", 0.0)), float(result.get("threshold", 1.0))
        if score <= 0 or threshold <= 0:
            return 0.0
        return max(0.0, 1 - abs(math.log(score / threshold)) / math.log(2))
    scores = result.get("_scores")
    if scores is None:
        scores = [b["score"] for b in result.get("boxes", [])] + [result.get("best_score", 0.0)]
    return max((_doubt(float(s), threshold) for s in scores if s >= 0.05), default=0.0)


class Predictor:
    """O modelo pronto para responder imagem a imagem, conforme a tarefa do `.json`."""

    def __init__(self, session, meta: dict, onnx_path: Path, threshold: float, tiles=None):
        self.session, self.meta, self.threshold = session, meta, threshold
        self.task = meta["task"]
        self.tiles = tiles if self.task in ("detection", "segmentation", "keypoints") and tiles else None
        self.index = None
        if self.task == "similarity":
            from .similarity import load_index

            self.index = load_index(onnx_path)

    def _raw(self, image: Image.Image) -> dict:
        task, session, meta = self.task, self.session, self.meta
        if task == "classification":
            return _classification(session, meta, image)
        if task == "multilabel":
            return _multilabel(session, meta, image)
        if task == "anomaly":
            from .anomaly import predict_one

            return predict_one(session, meta, image)
        if task == "similarity":
            from .similarity import predict_one

            return predict_one(session, meta, image, self.index)
        if task == "segmentation":
            from .predict_shapes import segmentation

            return segmentation(session, meta, image, self.threshold)
        if task == "keypoints":
            from .predict_shapes import keypoints

            return keypoints(session, meta, image, self.threshold)
        return _detection(session, meta, image, self.threshold)

    def predict(self, image: Image.Image) -> dict:
        result = _tiled(self._raw, image, self.tiles) if self.tiles else self._raw(image)
        result["uncertainty"] = _uncertainty(self.task, result, self.threshold)
        for key in [k for k in result if k.startswith("_")]:
            del result[key]
        return result


class Chain:
    """O segundo modelo da cadeia: responde sobre o recorte de cada caixa."""

    def __init__(self, cfg: dict):
        path = Path(cfg["onnx"])
        meta = json.loads(path.with_suffix(".json").read_text(encoding="utf-8"))
        self.session = _Timed(_session(path))
        _warm_up(self.session, meta)
        self.task = meta["task"]
        self.predictor = Predictor(self.session, meta, path, float(cfg.get("threshold", 0.5)))
        self.margin = max(0.0, float(cfg.get("margin", 0.1)))
        align = cfg.get("align")
        self.align = (int(align[0]), int(align[1])) if isinstance(align, (list, tuple)) and len(align) == 2 else None
        self.max_boxes = int(cfg.get("max_boxes", 20))

    def crop(self, image: Image.Image, box: dict) -> Image.Image:
        """O recorte da caixa com a folga; com `align`, girado para os dois pontos ficarem na
        horizontal (em volta do centro da caixa)."""
        W, H = image.size
        x, y, w, h = (float(v) for v in box["box"])
        cx, cy = (x + w / 2) * W, (y + h / 2) * H
        half_w, half_h = w * W * (1 + 2 * self.margin) / 2, h * H * (1 + 2 * self.margin) / 2
        points = box.get("keypoints") or []
        if self.align and max(self.align) < len(points):
            (ax, ay, ac), (bx, by, bc) = points[self.align[0]][:3], points[self.align[1]][:3]
            if ac > 0 and bc > 0 and (ax, ay) != (bx, by):
                angle = math.degrees(math.atan2((by - ay) * H, (bx - ax) * W))
                # O PIL gira no sentido anti-horário: desfaz a inclinação da linha.
                image = image.rotate(angle, resample=Image.BILINEAR, center=(cx, cy), fillcolor=PAD_GRAY)
        left, top = max(0, int(round(cx - half_w))), max(0, int(round(cy - half_h)))
        right, bottom = min(W, int(round(cx + half_w))), min(H, int(round(cy + half_h)))
        if right - left < 2 or bottom - top < 2:
            raise ValueError("caixa pequena demais para recortar")
        return image.crop((left, top, right, bottom))

    @staticmethod
    def text(task: str, r: dict) -> str:
        """A resposta em poucas palavras, para a legenda da caixa."""
        if task == "anomaly":
            return f"{'defeito' if r.get('anomalous') else 'boa'} ({float(r.get('score', 0.0)):.2f})"
        if task == "multilabel":
            labels = [t["label"] for t in r.get("labels") or []]
            return ", ".join(labels) if labels else "nenhum rótulo"
        top = r.get("top") or []
        return f"{top[0]['label']} {float(top[0]['score']) * 100:.0f}%" if top else "?"

    def __call__(self, image: Image.Image, result: dict) -> float:
        """Passa as caixas (as de maior confiança primeiro) pelo segundo modelo; devolve o tempo."""
        total = 0.0
        boxes = sorted(result.get("boxes") or [], key=lambda b: -float(b.get("score", 0.0)))[: self.max_boxes]
        for box in boxes:
            started = time.perf_counter()
            try:
                r = self.predictor.predict(self.crop(image, box))
            except Exception as exc:  # noqa: BLE001 - uma caixa ruim não para as outras
                box["chain"] = {"error": str(exc), "text": "erro"}
                continue
            ms = (time.perf_counter() - started) * 1000
            total += ms
            r.pop("map", None)
            if "neighbors" in r:
                r["neighbors"] = r["neighbors"][:3]
            box["chain"] = {"text": self.text(self.task, r), "task": self.task, "ms": ms,
                            **{k: r[k] for k in ("top", "labels", "anomalous", "score", "neighbors") if k in r}}
        return total


def run(job: dict) -> None:
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    session = _Timed(_session(onnx_path))
    _warm_up(session, meta)
    threshold = float(job.get("threshold", 0.5))
    predictor = Predictor(session, meta, onnx_path, threshold, job.get("tiles"))
    chain = Chain(job["chain"]) if job.get("chain") and meta["task"] in ("detection", "segmentation", "keypoints") else None
    heatmaps = Path(job["heatmaps_dir"]) if job.get("heatmaps_dir") and meta["task"] == "anomaly" else None
    if heatmaps is not None:
        heatmaps.mkdir(parents=True, exist_ok=True)
    images = job["images"]
    turns = recipes(job.get("copies")) if job.get("variants_dir") else []
    out_dir = Path(job["variants_dir"]) if turns else None
    if out_dir is not None:
        out_dir.mkdir(parents=True, exist_ok=True)
    total = len(images) * (1 + len(turns))
    emit("stage", stage="predict", message=f"Testando {total} imagens")
    done = 0
    times, model_times = [], []

    def timed(image):
        started = time.perf_counter()
        result = predictor.predict(image)
        result["ms"] = (time.perf_counter() - started) * 1000
        result["model_ms"] = session.last_ms
        if chain is not None:
            result["chain_ms"] = chain(image, result)
        times.append(result["ms"])
        model_times.append(result["model_ms"])
        if heatmaps is not None and "map" in result:
            from .anomaly import heatmap_image

            target = heatmaps / f"{len(times):04d}.png"
            heatmap_image(image, result.pop("map"), float(result.get("threshold", 0.5))).save(target)
            result["heatmap"] = str(target)
        result.pop("map", None)
        return result

    for i, path in enumerate(images, 1):
        done += 1
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
            result = timed(image)
            emit("prediction", image=path, width=image.width, height=image.height, index=done,
                 total=total, **result)
        except Exception as exc:  # noqa: BLE001 - uma imagem ruim não para as outras
            emit("prediction", image=path, index=done, total=total, error=str(exc))
            continue
        for k, recipe in enumerate(turns):
            done += 1
            target = out_dir / f"{i:04d}_{k:02d}.png"
            try:
                # A semente fixa: o mesmo teste recorta sempre o mesmo pedaço.
                rng = random.Random(f"{Path(path).name}:{k}")
                turned, _ = shrink(apply(image, recipe, crop_box(image.size, recipe, rng)), recipe, rng)
                turned.save(target)
                result = timed(turned)
                emit("prediction", image=str(target), source=path, variant=label(recipe), width=turned.width,
                     height=turned.height, index=done, total=total, **result)
            except Exception as exc:  # noqa: BLE001
                emit("prediction", image=str(target), source=path, variant=label(recipe), index=done,
                     total=total, error=str(exc))
    if times:
        emit("done", avg_ms=sum(times) / len(times), avg_model_ms=sum(model_times) / len(model_times),
             images=len(times), device="CPU")
    else:
        emit("done")
