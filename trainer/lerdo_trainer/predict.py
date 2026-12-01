"""O comando `predict`: roda o ONNX gerado em imagens, como um programa de fora rodaria.

Usa só o ONNX Runtime, o NumPy e o PIL, com o pré-processamento do `.json` ao lado do
`.onnx`: o teste confere o arquivo que vai ser entregue, não o modelo do PyTorch.

Um evento `prediction` por imagem:
- classificação: `top` (as 3 categorias mais prováveis, `label` e `score`);
- detecção: `boxes` (`label`, `class`, `score` e `box` = x, y, w, h normalizados).
"""

import json
from pathlib import Path

import numpy as np
from PIL import Image

from .events import emit
from .letterbox import PAD_GRAY, letterbox


def _session(onnx_path: Path):
    import onnxruntime as ort

    return ort.InferenceSession(str(onnx_path), providers=["CPUExecutionProvider"])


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


def run(job: dict) -> None:
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    session = _session(onnx_path)
    threshold = float(job.get("threshold", 0.5))
    images = job["images"]
    emit("stage", stage="predict", message=f"Testando {len(images)} imagens")
    for i, path in enumerate(images, 1):
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
            if meta["task"] == "classification":
                result = _classification(session, meta, image)
            else:
                result = _detection(session, meta, image, threshold)
            emit("prediction", image=path, width=image.width, height=image.height, index=i,
                 total=len(images), **result)
        except Exception as exc:  # noqa: BLE001 - uma imagem ruim não para as outras
            emit("prediction", image=path, index=i, total=len(images), error=str(exc))
    emit("done")
