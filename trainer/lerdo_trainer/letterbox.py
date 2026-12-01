"""Letterbox: a imagem inteira cabe no quadrado, sem recorte e sem mudar a proporção.

A imagem é reduzida (ou ampliada) até o lado maior ter o tamanho do quadrado e é centralizada
nele; o que sobra (faixas em cima e embaixo, ou dos lados) vira cinza. O treino, a validação e
o teste do ONNX usam esta mesma conta, e o `.json` ao lado do ONNX a descreve para quem usar o
modelo fora do Lerdo (`"resize": "letterbox"`).

Fica no nível do módulo (e as classes também): no Windows os processos do DataLoader recriam
as transformações pelo nome.
"""

from PIL import Image

#: O cinza das faixas (o mesmo do YOLO): neutro para a normalização do ImageNet.
PAD_GRAY = 114


def letterbox(image: Image.Image, size: int, fill: int = PAD_GRAY) -> tuple[Image.Image, float, int, int]:
    """Devolve a imagem no quadrado `size`×`size`, a escala e o deslocamento (x, y) dela nele."""
    w, h = image.size
    scale = size / max(w, h)
    nw, nh = max(1, round(w * scale)), max(1, round(h * scale))
    resized = image.resize((nw, nh), Image.BICUBIC)
    canvas = Image.new("RGB", (size, size), (fill, fill, fill))
    left, top = (size - nw) // 2, (size - nh) // 2
    canvas.paste(resized, (left, top))
    return canvas, scale, left, top


class Letterbox:
    """A transformação de imagem (torchvision) que faz o letterbox."""

    def __init__(self, size: int, fill: int = PAD_GRAY):
        self.size, self.fill = size, fill

    def __call__(self, image: Image.Image) -> Image.Image:
        return letterbox(image.convert("RGB"), self.size, self.fill)[0]

    def __repr__(self) -> str:
        return f"Letterbox(size={self.size}, fill={self.fill})"


def square_canvas(image: Image.Image, fill: int = PAD_GRAY) -> tuple[Image.Image, int, int]:
    """A imagem no centro de um quadrado do tamanho do lado maior, sem redimensionar.

    É o letterbox da detecção feito uma vez, nos arquivos do treino: o RF-DETR depois estica o
    quadrado para o tamanho dele, e esticar um quadrado para outro quadrado não muda a proporção.
    Devolve o deslocamento (x, y) da imagem, para mover as caixas junto.
    """
    w, h = image.size
    side = max(w, h)
    if w == h:
        return image.convert("RGB"), 0, 0
    canvas = Image.new("RGB", (side, side), (fill, fill, fill))
    left, top = (side - w) // 2, (side - h) // 2
    canvas.paste(image.convert("RGB"), (left, top))
    return canvas, left, top
