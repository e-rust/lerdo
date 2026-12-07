"""As cópias das imagens no treino: cada receita (uma linha da aba Cópias) é uma cadeia de
filtros que gera uma cópia de cada imagem de treino, com os efeitos somados.

O job traz `copies`: a lista das receitas, cada uma um dict com os filtros (o valor neutro
desliga o filtro):

- `crop_min`, `crop_max`: o recorte, em % de cada lado que sobra (10 a 100; 100 nos dois
  desliga). A fração é sorteada entre os dois; `crop_aspect`: `"livre"` sorteia a largura e a
  altura separadas, `"manter"` usa a mesma nas duas; `crop_anchor`: de onde sai o pedaço
  (`"aleatorio"`, `"centro"`, `"topo"`, `"base"`, `"esquerda"`, `"direita"`);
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
- `jpeg`: a qualidade de uma compressão JPEG (0 desliga), como uma câmera ruim;
- `size_min`, `size_max`: o tamanho da imagem no quadro, em % (10 a 100; 100 nos dois desliga),
  sorteado entre os dois: ela diminui inteira, no centro, e o resto fica no cinza do letterbox.

A ordem é sempre essa: o recorte (a foto já chega cortada), a geometria (giro e espelho), as cores, o preto e branco, o desfoque e
a nitidez, o ruído, o JPEG e o tamanho. Depois a imagem segue o caminho de sempre (o letterbox).

Na classificação o treino usa os mesmos filtros feitos na GPU (`gpuaug.py`), com um recorte
sorteado a cada época; na detecção, no teste e na prévia é o código daqui.
"""

import io
import math
import random

from PIL import Image, ImageEnhance, ImageFilter, ImageOps

from .letterbox import PAD_GRAY

#: Os nomes das cores da tela.
COLOR_NAMES = {"#000000": "preto", "#FFFFFF": "branco", "#808080": "cinza", "#FF0000": "vermelho",
               "#00FF00": "verde", "#0000FF": "azul", "#FFFF00": "amarelo"}

#: Os filtros com o valor neutro (desligado).
NEUTRAL = {"crop_min": 100.0, "crop_max": 100.0, "crop_anchor": "aleatorio", "crop_aspect": "livre",
           "rotate": 0.0, "fill": "#000000", "flip": "none", "brightness": 0.0, "contrast": 0.0,
           "saturation": 0.0, "hue": 0.0, "gamma": 1.0, "gray": False, "blur": 0.0, "sharpen": 0.0,
           "noise": 0.0, "jpeg": 0, "size_min": 100.0, "size_max": 100.0}

#: As opções que sozinhas não mudam a imagem.
PASSIVE = ("fill", "crop_min", "crop_max", "crop_anchor", "crop_aspect", "size_min", "size_max")

#: De onde sai o pedaço do recorte: a posição (x, y) de 0 a 1, `None` para sortear.
ANCHORS = {"aleatorio": (None, None), "centro": (0.5, 0.5), "topo": (None, 0.0), "base": (None, 1.0),
           "esquerda": (0.0, None), "direita": (1.0, None)}

ANCHOR_NAMES = {"aleatorio": "aleatório", "centro": "centro", "topo": "topo", "base": "base",
                "esquerda": "esquerda", "direita": "direita"}

FLIP_NAMES = {"h": "espelho horizontal", "v": "espelho vertical", "hv": "espelho nos dois sentidos"}


def parse_color(text: str) -> tuple[int, int, int]:
    digits = (text or "#000000").strip().lstrip("#")
    if len(digits) == 3:
        digits = "".join(c * 2 for c in digits)
    return int(digits[0:2], 16), int(digits[2:4], 16), int(digits[4:6], 16)


def normalize(recipe: dict) -> dict:
    """A receita com todos os filtros (os que faltam, neutros), o giro entre 0 e 360 e o recorte
    e o tamanho de 10 a 100, com o menor antes do maior."""
    r = {**NEUTRAL, **(recipe or {})}
    r["rotate"] = float(r["rotate"]) % 360
    for name in ("crop", "size"):
        pair = [min(100.0, max(10.0, float(r[f"{name}_{end}"]))) for end in ("min", "max")]
        r[f"{name}_min"], r[f"{name}_max"] = min(pair), max(pair)
    return r


def is_active(recipe: dict) -> bool:
    """A receita muda alguma coisa (uma receita toda neutra só repetiria a imagem)."""
    r = normalize(recipe)
    return has_crop(r) or r["size_min"] < 100 or any(r[k] != NEUTRAL[k] for k in NEUTRAL if k not in PASSIVE)


def has_crop(r: dict) -> bool:
    """A receita (já normalizada) recorta: com `crop_min` em 100 sobra a imagem inteira."""
    return r["crop_min"] < 100


def crop_box(size: tuple[int, int], recipe: dict, rng=random, boxes=None) -> tuple[int, int, int, int] | None:
    """O pedaço sorteado `(x0, y0, x1, y1)` em pixels, ou `None` sem recorte.

    `boxes` (`(classe, x, y, w, h)`): as anotações; o pedaço cresce e anda até conter todas
    inteiras (uma caixa cortada ensinaria o detector a marcar meio objeto).
    """
    r = normalize(recipe)
    if not has_crop(r):
        return None
    fw = rng.uniform(r["crop_min"], r["crop_max"]) / 100
    fh = fw if r["crop_aspect"] == "manter" else rng.uniform(r["crop_min"], r["crop_max"]) / 100
    spots = ANCHORS.get(r["crop_anchor"], ANCHORS["aleatorio"])
    spans = []
    for axis, (full, fraction, spot) in enumerate(zip(size, (fw, fh), spots)):
        low = min((b[1 + axis] for b in boxes), default=full) if boxes else full
        high = max((b[1 + axis] + b[3 + axis] for b in boxes), default=0) if boxes else 0
        low, high = max(0, math.floor(low)), min(full, math.ceil(high))
        length = max(1, round(full * fraction), high - low)
        start = round((full - length) * (rng.random() if spot is None else spot))
        if high > low:  # dentro do que ainda contém todas as caixas
            start = max(high - length, min(start, low))
        start = max(0, min(start, full - length))
        spans.append((start, start + length))
    (x0, x1), (y0, y1) = spans
    return None if (x0, y0, x1, y1) == (0, 0, *size) else (x0, y0, x1, y1)


def size_factor(recipe: dict, rng=random) -> float:
    """O tamanho sorteado da imagem no quadro (1: inteiro). A receita já vem normalizada."""
    return rng.uniform(recipe["size_min"], recipe["size_max"]) / 100 if recipe["size_min"] < 100 else 1.0


def _shrunk(image: Image.Image, factor: float) -> tuple[Image.Image, int, int, float, float]:
    """A imagem reduzida a `factor` no centro do mesmo quadro: o quadro, o deslocamento e a escala."""
    w, h = image.size
    nw, nh = max(1, round(w * factor)), max(1, round(h * factor))
    left, top = (w - nw) // 2, (h - nh) // 2
    canvas = Image.new("RGB", (w, h), (PAD_GRAY,) * 3)
    canvas.paste(image.convert("RGB").resize((nw, nh), Image.BICUBIC), (left, top))
    return canvas, left, top, nw / w, nh / h


def shrink(image: Image.Image, recipe: dict, rng=random, boxes=()) -> tuple[Image.Image, list]:
    """O último filtro: a imagem menor no centro do mesmo quadro, com as caixas `(classe, x, y, w, h)`
    em pixels levadas junto."""
    factor = size_factor(normalize(recipe), rng)
    if factor >= 1:
        return image, list(boxes)
    canvas, left, top, sx, sy = _shrunk(image, factor)
    return canvas, [(c, left + x * sx, top + y * sy, bw * sx, bh * sy) for c, x, y, bw, bh in boxes]


def shrink_shapes(image: Image.Image, recipe: dict, rng=random, shapes=()) -> tuple[Image.Image, list]:
    """O `shrink` com as formas (veja `map_shapes`): os contornos e os pontos encolhem junto."""
    factor = size_factor(normalize(recipe), rng)
    if factor >= 1:
        return image, list(shapes)
    canvas, left, top, sx, sy = _shrunk(image, factor)
    return canvas, map_shapes(shapes, lambda x, y: (left + x * sx, top + y * sy))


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
    if has_crop(r):
        low, high = _num(r["crop_min"]), _num(r["crop_max"])
        text = f"recorte {low}%" if low == high else f"recorte {low}–{high}%"
        parts.append(f"{text} · {ANCHOR_NAMES.get(r['crop_anchor'], 'aleatório')}")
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
    if r["size_min"] < 100:
        low, high = _num(r["size_min"]), _num(r["size_max"])
        parts.append(f"tamanho {low}%" if low == high else f"tamanho {low}–{high}%")
    return " · ".join(parts) or "sem filtro"


def apply(image: Image.Image, recipe: dict, crop=None) -> Image.Image:
    """A imagem com os filtros da receita, na ordem do módulo. `crop`: o pedaço já sorteado por
    `crop_box` (quem leva as caixas junto sorteia antes; sem ele, a imagem não é recortada)."""
    r = normalize(recipe)
    if crop:
        image = image.crop(crop)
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


def transform_boxes(boxes, size: tuple[int, int], new_size: tuple[int, int], recipe: dict, crop=None):
    """As caixas `(classe, x, y, w, h)` em pixels, levadas para a imagem da receita (o recorte
    `crop`, o giro e o espelho; os outros filtros não mexem nelas).

    No giro cada caixa vira o retângulo que contém os quatro cantos dela girados: num ângulo
    que não é múltiplo de 90° ela fica um pouco maior que o objeto (o formato só tem caixa reta).
    """
    move = point_mapper(size, new_size, recipe, crop)
    nw, nh = new_size
    out = []
    for cls, x, y, bw, bh in boxes:
        corners = [move(x, y), move(x + bw, y), move(x, y + bh), move(x + bw, y + bh)]
        xs, ys = [p[0] for p in corners], [p[1] for p in corners]
        x0, y0 = max(0.0, min(xs)), max(0.0, min(ys))
        x1, y1 = min(float(nw), max(xs)), min(float(nh), max(ys))
        if x1 - x0 < 1 or y1 - y0 < 1:
            continue
        out.append((cls, x0, y0, x1 - x0, y1 - y0))
    return out


def point_mapper(size: tuple[int, int], new_size: tuple[int, int], recipe: dict, crop=None):
    """A função `(x, y) -> (x, y)` que leva um ponto em pixels para a imagem da receita: o
    recorte `crop`, o giro (com o quadro que cresce, como em `apply`) e o espelho."""
    r = normalize(recipe)
    ox, oy = (crop[0], crop[1]) if crop else (0, 0)
    if crop:
        size = (crop[2] - crop[0], crop[3] - crop[1])
    w, h = size
    nw, nh = new_size
    cx, cy, ncx, ncy = w / 2, h / 2, nw / 2, nh / 2
    rad = math.radians(r["rotate"])
    cos, sin = math.cos(rad), math.sin(rad)
    mirror_x, mirror_y = r["flip"] in ("h", "hv"), r["flip"] in ("v", "hv")

    def move(x, y):
        # Anti-horário na tela (o y cresce para baixo): a direita vai para cima.
        dx, dy = x - ox - cx, y - oy - cy
        x, y = ncx + dx * cos + dy * sin, ncy - dx * sin + dy * cos
        return (nw - x if mirror_x else x), (nh - y if mirror_y else y)

    return move


def mirrors(recipe: dict) -> bool:
    """A receita espelha a imagem (troca a esquerda com a direita dos objetos).

    O espelho nos dois sentidos é um giro de 180°: os lados ficam onde estavam.
    """
    return normalize(recipe)["flip"] in ("h", "v")


# As formas da segmentação e dos pontos-chave: um dict por objeto, em pixels, com `cls`, `box`
# (x, y, w, h), `polygons` (os contornos, cada um uma lista de (x, y); `None` na detecção por
# pontos) e `keypoints` (uma lista de (x, y, v), v = 0 ausente, 1 escondido, 2 visível; `None`
# na segmentação).


def _clip_polygon(points: list, x0: float, y0: float, x1: float, y1: float) -> list:
    """O contorno cortado no retângulo (Sutherland–Hodgman): o pedaço que sai da imagem some, e
    não fica achatado na borda."""
    def cut(points, inside, cross):
        out = []
        for i, current in enumerate(points):
            previous = points[i - 1]
            if inside(current):
                if not inside(previous):
                    out.append(cross(previous, current))
                out.append(current)
            elif inside(previous):
                out.append(cross(previous, current))
        return out

    def at_x(edge):
        return lambda p, q: (edge, p[1] + (q[1] - p[1]) * (edge - p[0]) / (q[0] - p[0]))

    def at_y(edge):
        return lambda p, q: (p[0] + (q[0] - p[0]) * (edge - p[1]) / (q[1] - p[1]), edge)

    for inside, cross in ((lambda p: p[0] >= x0, at_x(x0)), (lambda p: p[0] <= x1, at_x(x1)),
                          (lambda p: p[1] >= y0, at_y(y0)), (lambda p: p[1] <= y1, at_y(y1))):
        if not points:
            break
        points = cut(points, inside, cross)
    return points


def polygon_area(points: list) -> float:
    """A área do contorno (a fórmula do laço)."""
    return abs(sum(points[i - 1][0] * p[1] - p[0] * points[i - 1][1] for i, p in enumerate(points))) / 2


def map_shapes(shapes, move, bounds=None, swap=None) -> list:
    """As formas com cada ponto levado por `move(x, y)`.

    `bounds` (x0, y0, x1, y1): os contornos são cortados nele, e o ponto-chave que cai fora vira
    ausente (v = 0); a forma que some inteira sai da lista. `swap`: a troca dos pontos-chave no
    espelho (`swap[i]` é o ponto que vai para o lugar `i`: o olho direito vira o esquerdo).
    A caixa sai dos contornos levados (justa no objeto, mesmo girado); sem contorno, ela é o
    retângulo que contém os quatro cantos levados.
    """
    out = []
    for shape in shapes:
        polygons, keypoints = shape.get("polygons"), shape.get("keypoints")
        if polygons is not None:
            moved = [[move(x, y) for x, y in poly] for poly in polygons]
            if bounds:
                moved = [_clip_polygon(poly, *bounds) for poly in moved]
            moved = [poly for poly in moved if len(poly) >= 3 and polygon_area(poly) >= 0.5]
            if not moved:
                continue
            xs = [p[0] for poly in moved for p in poly]
            ys = [p[1] for poly in moved for p in poly]
            x0, y0, x1, y1 = min(xs), min(ys), max(xs), max(ys)
        else:
            moved = None
            x, y, w, h = shape["box"]
            corners = [move(x, y), move(x + w, y), move(x, y + h), move(x + w, y + h)]
            x0, y0 = min(p[0] for p in corners), min(p[1] for p in corners)
            x1, y1 = max(p[0] for p in corners), max(p[1] for p in corners)
        if bounds:
            x0, y0 = max(x0, bounds[0]), max(y0, bounds[1])
            x1, y1 = min(x1, bounds[2]), min(y1, bounds[3])
        if x1 - x0 < 1 or y1 - y0 < 1:
            continue
        points = None
        if keypoints is not None:
            points = []
            for x, y, v in keypoints:
                if v > 0:
                    x, y = move(x, y)
                    if bounds and not (bounds[0] <= x <= bounds[2] and bounds[1] <= y <= bounds[3]):
                        x, y, v = 0.0, 0.0, 0
                points.append((x, y, v) if v > 0 else (0.0, 0.0, 0))
            if swap:
                points = [points[j] for j in swap]
        out.append({**shape, "box": (x0, y0, x1 - x0, y1 - y0), "polygons": moved, "keypoints": points})
    return out


def transform_shapes(shapes, size: tuple[int, int], new_size: tuple[int, int], recipe: dict, crop=None,
                     flip_idx=None) -> list:
    """As formas levadas para a imagem da receita (o recorte, o giro e o espelho), como
    `transform_boxes` faz com as caixas. `flip_idx`: a troca dos pontos-chave no espelho
    (o `flip_idx` do YOLO); sem ela os pontos só mudam de lugar e não de nome."""
    swap = flip_idx if flip_idx and mirrors(recipe) else None
    return map_shapes(shapes, point_mapper(size, new_size, recipe, crop), (0.0, 0.0, *map(float, new_size)), swap)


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
            # A semente fixa: a prévia não muda a cada clique.
            rng = random.Random(42 + index)
            crop = crop_box((w, h), recipe, rng, boxes)
            copy = apply(image, recipe, crop)
            nw, nh = copy.size
            copy, moved = shrink(copy, recipe, rng, transform_boxes(boxes, (w, h), (nw, nh), recipe, crop))
            copy.save(target)
            moved = [[c, x / nw, y / nh, bw / nw, bh / nh] for c, x, y, bw, bh in moved]
            emit("copy", index=index, image=str(target), label=label(recipe), width=nw, height=nh, boxes=moved)
        except Exception as exc:  # noqa: BLE001 - uma receita ruim não para as outras
            emit("copy", index=index, label=label(recipe), error=str(exc))
    emit("done")
