"""A anotação assistida: o SAM (Segment Anything) contorna o objeto clicado.

`python -I -m lerdo_trainer segment --job job.json` carrega o modelo uma vez e fica esperando
os pedidos na entrada, um JSON por linha:

    {"id": 3, "image": "C:/.../a.jpg", "points": [[0.4, 0.5, 1], [0.6, 0.5, 0]], "box": [x, y, w, h]}

Os pontos e a caixa vêm de 0 a 1 da imagem; o terceiro número do ponto é 1 (o objeto) ou 0
(não é do objeto). A caixa é opcional. Para cada pedido sai um evento `mask` com o contorno (de 0
a 1), a caixa em volta dele e a nota do SAM (a confiança na máscara), ou com o `error`.

A imagem é lida e codificada uma vez: os pedidos seguintes na mesma imagem (refinar com mais
pontos) só rodam a parte leve do modelo. A entrada fechada (o app saiu ou desligou) encerra.

O job: `model` (o nome no Hugging Face: o SAM, o SlimSAM ou o SAM 2.1, que acha o contorno
melhor nas bordas finas), `device` (`auto` ou `cpu`). Os pesos vêm do Hugging
Face na primeira vez e ficam no cache do ambiente (`HF_HOME`, que o app aponta para a pasta do
ambiente).
"""

from __future__ import annotations

import json
import sys
import time

from .events import emit

#: O contorno devolvido tem no máximo tantos vértices (o resto é simplificado).
MAX_VERTICES = 80


def _polygon(mask, width: int, height: int):
    """O maior contorno da máscara, simplificado, de 0 a 1 (vazio: a máscara não tem nada)."""
    import cv2
    import numpy as np

    m = (np.asarray(mask) > 0).astype(np.uint8)
    contours, _ = cv2.findContours(m, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
    if not contours:
        return []
    biggest = max(contours, key=cv2.contourArea)
    if cv2.contourArea(biggest) < 4:
        return []
    perimeter = cv2.arcLength(biggest, True)
    epsilon = max(0.5, perimeter * 0.002)
    approx = cv2.approxPolyDP(biggest, epsilon, True)
    while len(approx) > MAX_VERTICES:
        epsilon *= 1.5
        approx = cv2.approxPolyDP(biggest, epsilon, True)
    if len(approx) < 3:
        return []
    return [[float(x) / width, float(y) / height] for x, y in approx.reshape(-1, 2)]


class Segmenter:
    def __init__(self, job: dict):
        import torch

        self.torch = torch
        self.name = job.get("model") or "facebook/sam-vit-base"
        wanted = job.get("device") or "auto"
        self.device = torch.device("cuda" if wanted != "cpu" and torch.cuda.is_available() else "cpu")
        emit("stage", stage="model", message=f"Carregando o {self.name} (na primeira vez, baixando)...")
        self.sam2 = "sam2" in self.name.lower()
        try:
            if self.sam2:
                from transformers import Sam2Model as Model, Sam2Processor as Processor
            else:
                from transformers import SamModel as Model, SamProcessor as Processor
        except Exception as exc:  # noqa: BLE001
            raise RuntimeError(f"A biblioteca transformers do ambiente não tem o SAM: {exc}") from exc
        self.proc = Processor.from_pretrained(self.name)
        self.model = Model.from_pretrained(self.name).to(self.device).eval()
        self.image_path = None
        self.image = None
        self.embeddings = None
        self.inputs = None

    def _encode(self, path: str):
        from PIL import Image, ImageOps

        if path == self.image_path:
            return
        image = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
        inputs = self.proc(image, return_tensors="pt").to(self.device)
        with self.torch.no_grad():
            self.embeddings = self.model.get_image_embeddings(inputs["pixel_values"])
        self.image_path, self.image, self.inputs = path, image, inputs

    def _sam2(self, points, box):
        """O SAM 2: a mesma conversa, com uma lista a mais (as imagens, os objetos, os pontos)."""
        w, h = self.image.size
        args = {}
        if points:
            args["input_points"] = [[[[float(p[0]) * w, float(p[1]) * h] for p in points]]]
            args["input_labels"] = [[[int(p[2]) if len(p) > 2 else 1 for p in points]]]
        if box:
            x, y, bw, bh = (float(v) for v in box)
            args["input_boxes"] = [[[x * w, y * h, (x + bw) * w, (y + bh) * h]]]
        inputs = self.proc(images=self.image, return_tensors="pt", **args).to(self.device)
        pixel_values = inputs.pop("pixel_values")
        with self.torch.no_grad():
            if self.embeddings is None:
                self.embeddings = self.model.get_image_embeddings(pixel_values)
            out = self.model(**inputs, image_embeddings=self.embeddings, multimask_output=True)
        masks = self.proc.post_process_masks(out.pred_masks.cpu(), inputs["original_sizes"].cpu())[0][0]
        scores = out.iou_scores[0, 0].float().cpu()
        return masks, scores

    def __call__(self, request: dict) -> dict:
        if self.sam2:
            if request["image"] != self.image_path:
                from PIL import Image, ImageOps

                self.image = ImageOps.exif_transpose(Image.open(request["image"])).convert("RGB")
                self.image_path, self.embeddings = request["image"], None
        else:
            self._encode(request["image"])
        w, h = self.image.size
        points = [p for p in request.get("points") or [] if len(p) >= 2]
        box = request.get("box")
        if not points and not box:
            raise ValueError("Sem ponto nem caixa no pedido.")
        if self.sam2:
            masks, scores = self._sam2(points, box)
            best = int(scores.argmax())
            polygon = _polygon(masks[best].numpy(), w, h)
            if not polygon:
                raise ValueError("O SAM não achou um objeto aí.")
            xs = [p[0] for p in polygon]
            ys = [p[1] for p in polygon]
            area = [min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys)]
            return {"polygon": polygon, "box": area, "score": round(float(scores[best]), 4)}
        args = {}
        if points:
            args["input_points"] = [[[float(p[0]) * w, float(p[1]) * h] for p in points]]
            args["input_labels"] = [[int(p[2]) if len(p) > 2 else 1 for p in points]]
        if box:
            x, y, bw, bh = (float(v) for v in box)
            args["input_boxes"] = [[[x * w, y * h, (x + bw) * w, (y + bh) * h]]]
        inputs = self.proc(self.image, return_tensors="pt", **args).to(self.device)
        inputs.pop("pixel_values", None)
        inputs["image_embeddings"] = self.embeddings
        with self.torch.no_grad():
            out = self.model(**inputs, multimask_output=True)
        masks = self.proc.image_processor.post_process_masks(
            out.pred_masks.cpu(), inputs["original_sizes"].cpu(), inputs["reshaped_input_sizes"].cpu()
        )[0][0]
        scores = out.iou_scores[0, 0].float().cpu()
        # Um ponto só é ambíguo (a parte ou o todo): das três máscaras, a de melhor nota.
        best = int(scores.argmax())
        polygon = _polygon(masks[best].numpy(), w, h)
        if not polygon:
            raise ValueError("O SAM não achou um objeto aí.")
        xs = [p[0] for p in polygon]
        ys = [p[1] for p in polygon]
        area = [min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys)]
        return {"polygon": polygon, "box": area, "score": round(float(scores[best]), 4)}


def run(job: dict) -> None:
    segmenter = Segmenter(job)
    emit("ready", device=str(segmenter.device), model=segmenter.name)
    stdin = open(sys.stdin.fileno(), encoding="utf-8", errors="replace", closefd=False)  # noqa: SIM115
    for line in stdin:
        line = line.strip()
        if not line:
            continue
        request_id = None
        try:
            request = json.loads(line)
            request_id = request.get("id")
            start = time.perf_counter()
            result = segmenter(request)
            emit("mask", id=request_id, ms=round((time.perf_counter() - start) * 1000, 1), **result)
        except Exception as exc:  # noqa: BLE001 - o erro de um pedido não derruba o worker
            emit("mask", id=request_id, error=str(exc) or type(exc).__name__)
