"""A predição da segmentação e dos pontos-chave pelo ONNX do RF-DETR, como `predict._detection`.

Só o ONNX Runtime, o NumPy, o PIL e o OpenCV, com o pré-processamento do `.json` ao lado do
`.onnx`. A imagem vai ao quadrado do letterbox, e tudo volta para a imagem original em 0..1:

- `segmentation`: cada objeto com `polygon` (o contorno da máscara, simplificado até
  `MAX_POLYGON` pontos);
- `keypoints`: cada objeto com `keypoints` (`[x, y, confiança]` por ponto, na ordem de
  `meta["keypoint_names"]`).

`decode` dá as mesmas saídas em pixels da imagem, com as máscaras inteiras: é o que o fim do
treino usa para medir o AP de cada classe.
"""

import math

import numpy as np
from PIL import Image

from .letterbox import PAD_GRAY, letterbox

#: O máximo de pontos do contorno devolvido.
MAX_POLYGON = 64
#: O lado mínimo da máscara de onde sai o contorno: a do modelo tem 1/4 da entrada, e
#: ampliada (com a interpolação dos logits) o contorno sai liso, sem degraus.
POLYGON_SIDE = 640
#: Quanto a incerteza dos pontos pesa na confiança do objeto (o `postprocess_trace_alpha` do
#: RF-DETR): o mesmo número que a validação do treino usa.
TRACE_ALPHA = 0.2


def _normalize(image: Image.Image, inp: dict) -> np.ndarray:
    x = np.asarray(image, dtype=np.float32) * float(inp.get("scale", 1 / 255))
    x = (x - np.array(inp["mean"], dtype=np.float32)) / np.array(inp["std"], dtype=np.float32)
    return x.transpose(2, 0, 1)[None]


def _sigmoid(x):
    return 1 / (1 + np.exp(-x))


def _run(session, meta: dict, image: Image.Image) -> tuple[dict, dict]:
    """As saídas do ONNX (sem o lote) e a geometria do letterbox: o lado do quadrado, a escala, o
    deslocamento da imagem nele e o tamanho dela."""
    inp = meta["input"]
    side = int(inp["size"][1])
    square, scale, left, top = letterbox(image, side, int(inp.get("pad", PAD_GRAY)))
    names = [o.name for o in session.get_outputs()]
    out = {k: v[0] for k, v in zip(names, session.run(None, {inp["name"]: _normalize(square, inp)}))}
    iw, ih = image.size
    return out, {"side": side, "scale": scale, "left": left, "top": top, "iw": iw, "ih": ih}


def _to_image(geo: dict, x, y):
    """Do quadrado (0..1) para a imagem original, em pixels."""
    return ((np.asarray(x) * geo["side"] - geo["left"]) / geo["scale"],
            (np.asarray(y) * geo["side"] - geo["top"]) / geo["scale"])


def _box(geo: dict, cxcywh) -> list[float] | None:
    """A caixa `x, y, w, h` em pixels da imagem original, cortada nela (`None` se cai fora)."""
    cx, cy, w, h = (float(v) for v in cxcywh)
    (x0, x1), (y0, y1) = _to_image(geo, [cx - w / 2, cx + w / 2], [cy - h / 2, cy + h / 2])
    x0, y0 = max(0.0, float(x0)), max(0.0, float(y0))
    x1, y1 = min(float(geo["iw"]), float(x1)), min(float(geo["ih"]), float(y1))
    return [x0, y0, x1 - x0, y1 - y0] if x1 > x0 and y1 > y0 else None


def _mask(geo: dict, logits: np.ndarray, width: int, height: int) -> np.ndarray:
    """Os logits da máscara de um objeto (no quadrado, 1/4 da entrada) levados para a imagem
    original em `width`×`height`, já sem as faixas do letterbox. Positivo é objeto."""
    import cv2

    mh, mw = logits.shape
    # Cada pixel (u, v) da saída é um ponto da imagem original; no quadrado ele fica em
    # left + x * escala, e na máscara em (quadrado * mw / lado). O warp interpola os logits.
    fx = geo["iw"] / width * geo["scale"] * mw / geo["side"]
    fy = geo["ih"] / height * geo["scale"] * mh / geo["side"]
    matrix = np.array([[fx, 0, (0.5 * geo["iw"] / width * geo["scale"] + geo["left"]) * mw / geo["side"] - 0.5],
                       [0, fy, (0.5 * geo["ih"] / height * geo["scale"] + geo["top"]) * mh / geo["side"] - 0.5]],
                      dtype=np.float64)
    return cv2.warpAffine(logits.astype(np.float32), matrix, (int(width), int(height)),
                          flags=cv2.INTER_LINEAR | cv2.WARP_INVERSE_MAP, borderMode=cv2.BORDER_REPLICATE)


def _polygon(geo: dict, logits: np.ndarray) -> list[list[float]]:
    """O contorno da máscara (a maior parte dela), com até `MAX_POLYGON` pontos, em 0..1 da
    imagem original."""
    import cv2

    iw, ih = geo["iw"], geo["ih"]
    zoom = POLYGON_SIDE / max(iw, ih)
    width, height = max(1, round(iw * zoom)), max(1, round(ih * zoom))
    mask = (_mask(geo, logits, width, height) > 0).astype(np.uint8)
    contours, _ = cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
    if not contours:
        return []
    contour = max(contours, key=cv2.contourArea)
    epsilon = 0.5
    while len(contour) > MAX_POLYGON:  # simplifica até caber, com a menor perda possível
        contour = cv2.approxPolyDP(contour, epsilon, True)
        epsilon *= 1.5
    return [[float(x) / width, float(y) / height] for x, y in contour.reshape(-1, 2)]


def _trace_fused(score: float, points: np.ndarray) -> float:
    """A confiança do objeto com a incerteza dos pontos, como o pós-processamento do RF-DETR
    (`_apply_keypoint_trace_fusion`): pontos incertos baixam a confiança. Sem as colunas da
    incerteza (4 a 6), a confiança fica como veio."""
    if points.shape[-1] < 7 or score <= 0:
        return score
    log_l11, l21, log_l22 = points[:, 4].astype(np.float64), points[:, 5].astype(np.float64), points[:, 6]
    weight = _sigmoid(points[:, 2].astype(np.float64))
    t1, t2 = -2.0 * log_l11, -2.0 * log_l22
    t3 = 2.0 * np.log(np.maximum(np.abs(l21), 1e-12)) + t1 + t2
    trace = np.logaddexp(np.logaddexp(t1, t2), t3)
    log_w = np.log(np.maximum(weight, 1e-12))
    log_mean = np.logaddexp.reduce(trace + log_w) - np.logaddexp.reduce(log_w)
    fused = 1 / (1 + math.exp(-(math.log(score) - TRACE_ALPHA * float(log_mean))))
    return min(fused, float(np.nextafter(1.0, 0.0)))


def _points(meta: dict, out: dict, geo: dict, query: int, cls: int) -> tuple[np.ndarray, np.ndarray]:
    """Os pontos da classe `cls` na consulta `query`: as linhas cruas do ONNX e `[x, y, confiança]`
    em pixels da imagem original."""
    raw = out["keypoints"][query]
    # Todas as classes têm os mesmos pontos, cada uma com o seu bloco (o RF-DETR pode pôr um
    # bloco a mais, vazio, no fim).
    count = len(meta.get("keypoint_names") or []) or raw.shape[0] // len(meta["labels"])
    rows = raw[cls * count: (cls + 1) * count]
    x, y = _to_image(geo, rows[:, 0], rows[:, 1])
    return rows, np.stack([x, y, _sigmoid(rows[:, 2])], axis=1)


def _scores(meta: dict, out: dict) -> np.ndarray:
    # O RF-DETR tem uma saída a mais que as classes (o "sem objeto"): fica de fora.
    return _sigmoid(out["labels"][:, : len(meta["labels"])])


def _found(meta: dict, out: dict, threshold: float):
    """As consultas acima do limite (a melhor classe de cada uma), da mais confiante para a menos,
    e a melhor confiança da imagem."""
    probs = _scores(meta, out)
    classes = probs.argmax(axis=1)
    best = probs[np.arange(len(classes)), classes]
    order = [int(q) for q in np.argsort(-best, kind="stable") if best[q] >= threshold]
    return order, classes, best, float(probs.max()) if probs.size else 0.0


def segmentation(session, meta: dict, image: Image.Image, threshold: float) -> dict:
    """Os objetos da imagem com a caixa e o contorno, em 0..1 da imagem original."""
    out, geo = _run(session, meta, image)
    order, classes, best, top = _found(meta, out, threshold)
    labels, iw, ih = meta["labels"], geo["iw"], geo["ih"]
    found = []
    for q in order:
        box = _box(geo, out["dets"][q])
        if box is None:
            continue
        cls = int(classes[q])
        found.append({"label": labels[cls], "class": cls, "score": float(best[q]),
                      "box": [box[0] / iw, box[1] / ih, box[2] / iw, box[3] / ih],
                      "polygon": _polygon(geo, out["masks"][q])})
    return {"boxes": found, "best_score": top}


def keypoints(session, meta: dict, image: Image.Image, threshold: float) -> dict:
    """Os objetos da imagem com a caixa e os pontos, em 0..1 da imagem original."""
    out, geo = _run(session, meta, image)
    probs = _scores(meta, out)
    labels, iw, ih = meta["labels"], geo["iw"], geo["ih"]
    found, top = [], 0.0
    for q in range(probs.shape[0]):
        cls = int(probs[q].argmax())
        rows, points = _points(meta, out, geo, q, cls)
        score = _trace_fused(float(probs[q, cls]), rows)
        top = max(top, score)
        if score < threshold:
            continue
        box = _box(geo, out["dets"][q])
        if box is None:
            continue
        found.append({"label": labels[cls], "class": cls, "score": score,
                      "box": [box[0] / iw, box[1] / ih, box[2] / iw, box[3] / ih],
                      "keypoints": [[min(1.0, max(0.0, float(x) / iw)), min(1.0, max(0.0, float(y) / ih)), float(c)]
                                    for x, y, c in points]})
    found.sort(key=lambda b: -b["score"])
    # O esqueleto (pares de pontos, a partir de 0) vai junto: a tela liga os pontos com ele.
    return {"boxes": found, "best_score": top, "skeleton": meta.get("skeleton") or []}


def decode(session, meta: dict, image: Image.Image, top: int = 100) -> list[dict]:
    """As `top` melhores combinações consulta × classe (como o pós-processamento do RF-DETR na
    validação), em pixels da imagem original: `class`, `score`, `box` (x, y, w, h) e, conforme a
    tarefa, `mask` (booleana, do tamanho da imagem) ou `keypoints` (`[x, y, confiança]`)."""
    out, geo = _run(session, meta, image)
    probs = _scores(meta, out)
    flat = probs.reshape(-1)
    picked = np.argsort(-flat, kind="stable")[:top]
    results = []
    for index in picked:
        q, cls = divmod(int(index), probs.shape[1])
        box = _box(geo, out["dets"][q])
        if box is None:
            continue
        item = {"class": cls, "score": float(flat[index]), "box": box}
        if "masks" in out:
            item["mask"] = _mask(geo, out["masks"][q], geo["iw"], geo["ih"]) > 0
        if "keypoints" in out:
            rows, points = _points(meta, out, geo, q, cls)
            item["score"] = _trace_fused(item["score"], rows)
            item["keypoints"] = points
        results.append(item)
    return results
