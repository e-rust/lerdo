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

`benchmark` mede o mesmo em algumas imagens, no fim do treino (o tempo médio vira métrica).

Com `copies` e `variants_dir` no job, cada imagem também é testada em cada receita de filtros
(veja `augment.py`): a cópia é gravada em `variants_dir` (a tela mostra o arquivo dela) e o
evento traz `source` (a imagem de onde saiu) e `variant` ("45° · preto · preto e branco").
"""

import json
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


def _timed_predict(session: _Timed, meta: dict, image: Image.Image, threshold: float) -> dict:
    started = time.perf_counter()
    result = _predict(session, meta, image, threshold)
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
    total, model, count = 0.0, 0.0, 0
    for path in list(images)[:limit]:
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
        except Exception:  # noqa: BLE001 - uma imagem ruim fica de fora
            continue
        result = _timed_predict(session, meta, image, 0.5)
        total += result["ms"]
        model += result["model_ms"]
        count += 1
    if not count:
        return {}
    return {"avg_ms": total / count, "avg_model_ms": model / count, "images": count, "device": "CPU"}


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


def _predict(session, meta: dict, image: Image.Image, threshold: float) -> dict:
    if meta["task"] == "classification":
        return _classification(session, meta, image)
    return _detection(session, meta, image, threshold)


def run(job: dict) -> None:
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    session = _Timed(_session(onnx_path))
    _warm_up(session, meta)
    threshold = float(job.get("threshold", 0.5))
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
        result = _timed_predict(session, meta, image, threshold)
        times.append(result["ms"])
        model_times.append(result["model_ms"])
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
