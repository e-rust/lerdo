"""As cópias das imagens no treino: cada receita (uma linha da aba Cópias) é uma cadeia de
filtros que gera uma cópia de cada imagem de treino, com os efeitos somados.

O job traz `copies`: a lista das receitas, cada uma um dict com os filtros (o valor neutro
desliga o filtro):

- `rotate`: graus no sentido anti-horário; o quadro cresce para a imagem girada caber inteira
  (nada é cortado nem muda de proporção) e os cantos que sobram levam a cor `fill`;
- `flip`: `"none"`, `"h"` (espelho horizontal), `"v"` (vertical) ou `"hv"` (os dois);
- `brightness`, `contrast`, `saturation`: em %, de -100 a +100;
- `hue`: em graus, de -180 a 180;
- `gamma`: 1 é neutro (acima de 1 clareia os tons médios);
- `gray`: preto e branco (os 3 canais iguais: a entrada do modelo continua RGB);
- `blur`: o raio do desfoque gaussiano, em pixels;
- `sharpen`: a nitidez (máscara de nitidez), em %;
- `noise`: o ruído gaussiano, em % de 255;
- `jpeg`: a qualidade de uma compressão JPEG (0 desliga), como uma câmera ruim.

A ordem é sempre essa: a geometria (giro e espelho), as cores, o preto e branco, o desfoque e
a nitidez, o ruído e o JPEG. Depois a imagem segue o caminho de sempre (o letterbox).

Fica no nível do módulo (e a classe também): no Windows os processos do DataLoader recriam
as transformações pelo nome.
"""

import io
import math

from PIL import Image, ImageEnhance, ImageFilter, ImageOps

#: Os nomes das cores da tela.
COLOR_NAMES = {"#000000": "preto", "#FFFFFF": "branco", "#808080": "cinza", "#FF0000": "vermelho",
               "#00FF00": "verde", "#0000FF": "azul", "#FFFF00": "amarelo"}

#: Os filtros com o valor neutro (desligado).
NEUTRAL = {"rotate": 0.0, "fill": "#000000", "flip": "none", "brightness": 0.0, "contrast": 0.0,
           "saturation": 0.0, "hue": 0.0, "gamma": 1.0, "gray": False, "blur": 0.0, "sharpen": 0.0,
           "noise": 0.0, "jpeg": 0}

FLIP_NAMES = {"h": "espelho horizontal", "v": "espelho vertical", "hv": "espelho nos dois sentidos"}


def parse_color(text: str) -> tuple[int, int, int]:
    digits = (text or "#000000").strip().lstrip("#")
    if len(digits) == 3:
        digits = "".join(c * 2 for c in digits)
    return int(digits[0:2], 16), int(digits[2:4], 16), int(digits[4:6], 16)


def normalize(recipe: dict) -> dict:
    """A receita com todos os filtros (os que faltam, neutros) e o giro entre 0 e 360."""
    r = {**NEUTRAL, **(recipe or {})}
    r["rotate"] = float(r["rotate"]) % 360
    return r


def is_active(recipe: dict) -> bool:
    """A receita muda alguma coisa (uma receita toda neutra só repetiria a imagem)."""
    r = normalize(recipe)
    return any(r[k] != NEUTRAL[k] for k in NEUTRAL if k != "fill")


def recipes(copies) -> list[dict]:
    """As receitas do job que mudam alguma coisa."""
    return [normalize(r) for r in copies or [] if is_active(r)]


def _num(value: float) -> str:
    return f"{value:g}".replace(".", ",")


def _signed(value: float, unit: str) -> str:
    return f"{'+' if value > 0 else ''}{_num(value)}{unit}"


def label(recipe: dict) -> str:
    """O texto da receita ("45° · preto · preto e branco"), o mesmo da lista da tela."""
    r = normalize(recipe)
    parts = []
    if r["rotate"]:
        angle = f"{_num(r['rotate'])}°"
        if r["rotate"] in (90.0, 180.0, 270.0):
            parts.append(angle)
        else:
            fill = r["fill"].upper()
            parts.append(f"{angle} · {COLOR_NAMES.get(fill, fill)}")
    if r["flip"] in FLIP_NAMES:
        parts.append(FLIP_NAMES[r["flip"]])
    for key, name in (("brightness", "brilho"), ("contrast", "contraste"), ("saturation", "saturação")):
        if r[key]:
            parts.append(f"{name} {_signed(r[key], '%')}")
    if r["hue"]:
        parts.append(f"matiz {_signed(r['hue'], '°')}")
    if r["gamma"] != 1:
        parts.append(f"gama {_num(r['gamma'])}")
    if r["gray"]:
        parts.append("preto e branco")
    if r["blur"]:
        parts.append(f"desfoque {_num(r['blur'])} px")
    if r["sharpen"]:
        parts.append(f"nitidez {_num(r['sharpen'])}%")
    if r["noise"]:
        parts.append(f"ruído {_num(r['noise'])}%")
    if r["jpeg"]:
        parts.append(f"JPEG {int(r['jpeg'])}")
    return " · ".join(parts) or "sem filtro"


def apply(image: Image.Image, recipe: dict) -> Image.Image:
    """A imagem com os filtros da receita, na ordem do módulo."""
    r = normalize(recipe)
    image = image.convert("RGB")
    angle = r["rotate"]
    if angle in (90.0, 180.0, 270.0):  # sem interpolação: exato e sem cantos
        image = image.transpose({90.0: Image.Transpose.ROTATE_90, 180.0: Image.Transpose.ROTATE_180,
                                 270.0: Image.Transpose.ROTATE_270}[angle])
    elif angle:
        image = image.rotate(angle, resample=Image.BICUBIC, expand=True, fillcolor=parse_color(r["fill"]))
    if r["flip"] in ("h", "hv"):
        image = ImageOps.mirror(image)
    if r["flip"] in ("v", "hv"):
        image = ImageOps.flip(image)
    if r["brightness"]:
        image = ImageEnhance.Brightness(image).enhance(max(0.0, 1 + r["brightness"] / 100))
    if r["contrast"]:
        image = ImageEnhance.Contrast(image).enhance(max(0.0, 1 + r["contrast"] / 100))
    if r["saturation"]:
        image = ImageEnhance.Color(image).enhance(max(0.0, 1 + r["saturation"] / 100))
    if r["hue"]:
        h, s, v = image.convert("HSV").split()
        shift = round(r["hue"] / 360 * 256) % 256
        h = h.point(lambda x: (x + shift) % 256)
        image = Image.merge("HSV", (h, s, v)).convert("RGB")
    if r["gamma"] != 1 and r["gamma"] > 0:
        lut = [min(255, round(255 * (i / 255) ** (1 / r["gamma"]))) for i in range(256)]
        image = image.point(lut * 3)
    if r["gray"]:
        image = image.convert("L").convert("RGB")
    if r["blur"]:
        image = image.filter(ImageFilter.GaussianBlur(r["blur"]))
    if r["sharpen"]:
        image = image.filter(ImageFilter.UnsharpMask(radius=2, percent=int(r["sharpen"]), threshold=0))
    if r["noise"]:
        import numpy as np

        pixels = np.asarray(image, dtype=np.float32)
        pixels = pixels + np.random.default_rng().normal(0.0, r["noise"] / 100 * 255, pixels.shape)
        image = Image.fromarray(np.clip(pixels, 0, 255).astype(np.uint8))
    if r["jpeg"]:
        buffer = io.BytesIO()
        image.save(buffer, "JPEG", quality=max(1, min(100, int(r["jpeg"]))))
        buffer.seek(0)
        with Image.open(buffer) as compressed:
            image = compressed.convert("RGB")
    return image


def transform_boxes(boxes, size: tuple[int, int], new_size: tuple[int, int], recipe: dict):
    """As caixas `(classe, x, y, w, h)` em pixels, levadas para a imagem da receita (o giro e o
    espelho; os outros filtros não mexem nelas).

    No giro cada caixa vira o retângulo que contém os quatro cantos dela girados: num ângulo
    que não é múltiplo de 90° ela fica um pouco maior que o objeto (o formato só tem caixa reta).
    """
    r = normalize(recipe)
    w, h = size
    nw, nh = new_size
    cx, cy, ncx, ncy = w / 2, h / 2, nw / 2, nh / 2
    rad = math.radians(r["rotate"])
    cos, sin = math.cos(rad), math.sin(rad)

    def turn(x, y):
        # Anti-horário na tela (o y cresce para baixo): a direita vai para cima.
        dx, dy = x - cx, y - cy
        return ncx + dx * cos + dy * sin, ncy - dx * sin + dy * cos

    out = []
    for cls, x, y, bw, bh in boxes:
        corners = [turn(x, y), turn(x + bw, y), turn(x, y + bh), turn(x + bw, y + bh)]
        xs, ys = [p[0] for p in corners], [p[1] for p in corners]
        x0, y0 = max(0.0, min(xs)), max(0.0, min(ys))
        x1, y1 = min(float(nw), max(xs)), min(float(nh), max(ys))
        if x1 - x0 < 1 or y1 - y0 < 1:
            continue
        if r["flip"] in ("h", "hv"):
            x0, x1 = nw - x1, nw - x0
        if r["flip"] in ("v", "hv"):
            y0, y1 = nh - y1, nh - y0
        out.append((cls, x0, y0, x1 - x0, y1 - y0))
    return out


class Augment:
    """A transformação de imagem (torchvision) de uma receita, antes do resto."""

    def __init__(self, recipe: dict):
        self.recipe = normalize(recipe)

    def __call__(self, image: Image.Image) -> Image.Image:
        return apply(image, self.recipe)

    def __repr__(self) -> str:
        return f"Augment({label(self.recipe)})"


#: O lado maior da imagem da prévia (as caixas são proporcionais: o tamanho não muda nada).
PREVIEW_PX = 800


def preview(job: dict) -> None:
    """A prévia da aba Cópias: a imagem `image` passada por cada receita de `copies` (todas, na
    ordem da lista, mesmo as neutras), gravadas em `out_dir`. Um evento `copy` por receita, com
    as caixas (`boxes`, normalizadas de 0 a 1) levadas junto."""
    from pathlib import Path

    from .events import emit

    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    with Image.open(job["image"]) as im:
        image = im.convert("RGB")
    image.thumbnail((PREVIEW_PX, PREVIEW_PX))
    w, h = image.size
    boxes = [(int(c), x * w, y * h, bw * w, bh * h) for c, x, y, bw, bh in job.get("boxes") or []]
    for index, recipe in enumerate(job.get("copies") or []):
        target = out_dir / f"{index:02d}.png"
        try:
            copy = apply(image, recipe)
            copy.save(target)
            nw, nh = copy.size
            moved = [[c, x / nw, y / nh, bw / nw, bh / nh] for c, x, y, bw, bh in transform_boxes(boxes, (w, h), (nw, nh), recipe)]
            emit("copy", index=index, image=str(target), label=label(recipe), width=nw, height=nh, boxes=moved)
        except Exception as exc:  # noqa: BLE001 - uma receita ruim não para as outras
            emit("copy", index=index, label=label(recipe), error=str(exc))
    emit("done")
