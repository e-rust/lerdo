"""Os dados de detecção, segmentação e pontos-chave: lê YOLO (.txt) ou COCO (.json) e grava o
formato que o RF-DETR treina.

Saída em `<out>/`: `train/`, `valid/` e `test/` (a mesma da validação), cada uma com as imagens
e o `_annotations.coco.json`. As categorias seguem a Roboflow: a raiz no id 0 e as classes nos
ids 1..N, na ordem de `names` (o modelo as numera de 0 a N-1). As imagens entram por link
físico quando o disco deixa (sem copiar), senão por cópia.

Formatos de entrada (`job["data"]`):
- `{"format": "yolo", "images": pasta, "labels": pasta (opcional: a mesma das imagens, ou
  uma `labels` irmã), "classes": arquivo (opcional: classes.txt, obj.names, data.yaml)}`;
  cada imagem com um `.txt` de mesmo nome, uma caixa por linha: `classe cx cy w h` (0..1).
  Sem o `.txt`, a imagem conta como "sem objetos"; com `"skip_unseen": true` (anotado na aba
  Anotar do Lerdo), ela ainda não foi vista e fica fora do treino.
- `{"format": "coco", "images": pasta, "annotations": arquivo.json}`.

Na segmentação (`task="segmentation"`) cada objeto tem o contorno: no YOLO-seg a linha é
`classe x1 y1 x2 y2 ...` (0..1; uma linha de caixa vira o retângulo), no COCO o `segmentation` em
polígonos (o RLE vira o contorno da máscara). Nos pontos-chave (`task="keypoints"`): o YOLO-pose
(`classe cx cy w h x1 y1 v1 ...`, com o `kpt_shape` do `data.yaml` e, se houver, `kpt_names`,
`skeleton` e `flip_idx`) ou o COCO keypoints (`categories[].keypoints` com os nomes, `skeleton` e
`annotations[].keypoints` = [x, y, v] por ponto). Os contornos e os pontos andam junto com a
imagem no letterbox e nas cópias com filtros (veja `augment.map_shapes`).
"""

import json
import os
import random
import shutil
from pathlib import Path

from PIL import Image

from . import groups
from .events import emit
from .imgcache import stream
from .letterbox import square_canvas
from .perf import readers
from .augment import (apply, crop_box, map_shapes, mirrors, polygon_area, recipes, shrink, shrink_shapes,
                      transform_boxes, transform_shapes)

#: As tarefas cujos objetos têm forma (contorno ou pontos) além da caixa.
SHAPE_TASKS = ("segmentation", "keypoints")

IMAGE_EXTS = {".jpg", ".jpeg", ".png", ".bmp", ".webp", ".tif", ".tiff"}


def _images(folder: Path) -> list[Path]:
    return sorted(p for p in folder.rglob("*") if p.suffix.lower() in IMAGE_EXTS and p.is_file())


def _image_size(path: Path) -> tuple[int, int]:
    from PIL import Image

    with Image.open(path) as im:  # só o cabeçalho é lido
        return im.size


def _read_names(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    if path.suffix.lower() in (".yaml", ".yml"):
        import yaml

        names = yaml.safe_load(text).get("names", [])
        if isinstance(names, dict):  # {0: "gato", 1: "cão"}
            return [names[k] for k in sorted(names)]
        return list(names)
    return [line.strip() for line in text.splitlines() if line.strip()]


def _find_names(data: dict, images: Path, labels: Path) -> list[str] | None:
    if data.get("classes"):
        return _read_names(Path(data["classes"]))
    for folder in (labels, images, images.parent):
        for name in ("classes.txt", "obj.names", "data.yaml", "data.yml"):
            if (folder / name).is_file():
                return _read_names(folder / name)
    return None


def _find_yaml(data: dict, images: Path, labels: Path) -> Path | None:
    """O `data.yaml` do YOLO (o do `classes`, ou o primeiro achado perto das imagens)."""
    if data.get("classes") and Path(data["classes"]).suffix.lower() in (".yaml", ".yml"):
        return Path(data["classes"])
    for folder in (labels, images, images.parent, labels.parent):
        for name in ("data.yaml", "data.yml"):
            if (folder / name).is_file():
                return folder / name
    return None


def _pose_schema(path: Path | None) -> dict:
    """O que o `data.yaml` diz dos pontos: `count` e `dim` (do `kpt_shape`), `names`, `skeleton`
    (pares a partir de 0) e `flip_idx`; vazio sem o arquivo ou sem o `kpt_shape`."""
    if path is None:
        return {}
    import yaml

    meta = yaml.safe_load(path.read_text(encoding="utf-8")) or {}
    shape = meta.get("kpt_shape")
    if not shape:
        return {}
    count, dim = int(shape[0]), int(shape[1]) if len(shape) > 1 else 3
    names = meta.get("kpt_names")
    if isinstance(names, dict):  # o Ultralytics guarda por classe: {0: [...]}
        names = next(iter(names.values()), None)
    flip = meta.get("flip_idx")
    return {
        "count": count, "dim": dim,
        "names": [str(n) for n in names] if isinstance(names, list) and len(names) == count else None,
        "skeleton": [[int(a), int(b)] for a, b in meta.get("skeleton") or []],
        "flip_idx": [int(i) for i in flip] if isinstance(flip, list) and sorted(map(int, flip)) == list(range(count))
        else None,
    }


def _rect(x: float, y: float, w: float, h: float) -> list:
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


def _bounds(points) -> tuple[float, float, float, float]:
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    return min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys)


def _shape_sample(path: Path, width: int, height: int, shapes: list) -> dict:
    """A amostra com formas: as `boxes` (para o recorte e a contagem) e as `shapes` (veja `augment.map_shapes`)."""
    return {"path": path, "width": width, "height": height, "shapes": shapes,
            "boxes": [(s["cls"], *s["box"]) for s in shapes]}


def load_yolo(data: dict, task: str = "detection") -> tuple[list[str], list[dict], dict]:
    """Os nomes, as amostras e, nos pontos-chave, o esquema dos pontos (veja `_pose_schema`)."""
    images = Path(data["images"])
    labels = Path(data["labels"]) if data.get("labels") else None
    if labels is None:
        sibling = images.parent / "labels"
        labels = sibling if sibling.is_dir() else images
    pose = _pose_schema(_find_yaml(data, images, labels)) if task == "keypoints" else {}
    samples, max_class = [], -1
    # Anotado no Lerdo: uma imagem sem .txt ainda não foi vista (não é "sem objetos") e fica de fora.
    skip_unseen = bool(data.get("skip_unseen"))
    for image in _images(images):
        rel = image.relative_to(images).with_suffix(".txt")
        label = labels / rel
        if skip_unseen and not label.is_file():
            continue
        rows = []
        if label.is_file():
            for line in label.read_text(encoding="utf-8").splitlines():
                parts = line.split()
                if len(parts) < 5:
                    continue
                if task == "keypoints" and not pose:  # sem o data.yaml: a conta pela primeira linha
                    extra = len(parts) - 5
                    dim = 3 if extra % 3 == 0 else 2
                    pose = {"count": extra // dim, "dim": dim, "names": None, "skeleton": [], "flip_idx": None}
                rows.append((int(float(parts[0])), [float(v) for v in parts[1:]]))
                max_class = max(max_class, rows[-1][0])
        width, height = _image_size(image)
        if task == "segmentation":
            shapes = []
            for cls, values in rows:
                if len(values) == 4:  # uma linha de caixa: o retângulo é o contorno
                    cx, cy, w, h = values
                    poly = _rect((cx - w / 2) * width, (cy - h / 2) * height, w * width, h * height)
                elif len(values) >= 6 and len(values) % 2 == 0:
                    poly = [(values[i] * width, values[i + 1] * height) for i in range(0, len(values), 2)]
                else:
                    continue
                shapes.append({"cls": cls, "box": _bounds(poly), "polygons": [poly], "keypoints": None})
            samples.append(_shape_sample(image, width, height, shapes))
        elif task == "keypoints":
            shapes = []
            count, dim = pose["count"], pose["dim"]
            for cls, values in rows:
                cx, cy, w, h = values[:4]
                points = []
                for k in range(count):
                    raw = values[4 + k * dim: 4 + (k + 1) * dim]
                    if len(raw) < 2:
                        points.append((0.0, 0.0, 0))
                        continue
                    v = int(raw[2]) if dim == 3 and len(raw) > 2 else (0 if raw[0] == 0 and raw[1] == 0 else 2)
                    points.append((raw[0] * width, raw[1] * height, v) if v > 0 else (0.0, 0.0, 0))
                box = ((cx - w / 2) * width, (cy - h / 2) * height, w * width, h * height)
                shapes.append({"cls": cls, "box": box, "polygons": None, "keypoints": points})
            samples.append(_shape_sample(image, width, height, shapes))
        else:
            samples.append({
                "path": image, "width": width, "height": height,
                "boxes": [(c, (v[0] - v[2] / 2) * width, (v[1] - v[3] / 2) * height, v[2] * width, v[3] * height)
                          for c, v in rows],
            })
    names = _find_names(data, images, labels) or [f"classe_{i}" for i in range(max_class + 1)]
    if max_class >= len(names):
        raise ValueError(f"Há caixas da classe {max_class}, mas só {len(names)} nomes de classe.")
    info = {}
    if task == "keypoints":
        if not pose or pose["count"] <= 0:
            raise ValueError("Pontos-chave sem o número de pontos: ponha o kpt_shape no data.yaml.")
        info = {"names": pose["names"] or [f"ponto_{i + 1}" for i in range(pose["count"])],
                "skeleton": pose["skeleton"], "flip_idx": pose["flip_idx"]}
    return names, samples, info


def _rle_polygons(segmentation, height: int, width: int) -> list:
    """Os contornos de uma máscara em RLE (o COCO a usa para multidões e máscaras com buraco)."""
    import cv2
    import numpy as np
    from pycocotools import mask as coco_mask

    rle = segmentation
    if isinstance(segmentation.get("counts"), list):
        rle = coco_mask.frPyObjects(segmentation, height, width)
    mask = np.ascontiguousarray(coco_mask.decode(rle)).astype(np.uint8)
    if mask.ndim == 3:
        mask = mask.max(axis=2)
    contours, _ = cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
    return [[(float(x), float(y)) for x, y in c.reshape(-1, 2)] for c in contours if len(c) >= 3]


def _flip_from_names(names: list[str]) -> list[int] | None:
    """A troca no espelho tirada dos nomes ("olho_esquerdo" ↔ "olho_direito", "left_eye" ↔
    "right_eye"); `None` se nenhum nome tem lado."""
    import re

    sides = (("left", "right"), ("esquerdo", "direito"), ("esquerda", "direita"), ("esq", "dir"), ("l", "r"))
    tokens = [re.split(r"[^a-z0-9]+", n.lower()) for n in names]
    index = {"_".join(t): i for i, t in enumerate(tokens)}
    flip, found = list(range(len(names))), False
    for i, words in enumerate(tokens):
        for a, b in sides:
            if words.count(a) + words.count(b) != 1:
                continue
            other = "_".join(b if w == a else a if w == b else w for w in words)
            j = index.get(other)
            if j is not None and j != i:
                flip[i], found = j, True
            break
    return flip if found else None


def load_coco(data: dict, task: str = "detection") -> tuple[list[str], list[dict], dict]:
    """Os nomes, as amostras e, nos pontos-chave, os nomes dos pontos, o esqueleto e a troca."""
    images = Path(data["images"])
    coco = json.loads(Path(data["annotations"]).read_text(encoding="utf-8"))
    categories = sorted(coco.get("categories", []), key=lambda c: c["id"])
    remap = {c["id"]: i for i, c in enumerate(categories)}
    names = [c["name"] for c in categories]
    info = {}
    if task == "keypoints":
        # Um esquema só para todas as classes: o da categoria com mais pontos nomeados, ou o
        # maior vetor das anotações.
        named = max((c.get("keypoints") or [] for c in categories), key=len, default=[])
        count = max([len(named)] + [len(a.get("keypoints") or []) // 3 for a in coco.get("annotations", [])])
        if count <= 0:
            raise ValueError("O COCO não tem pontos-chave (categories[].keypoints ou annotations[].keypoints).")
        source = next((c for c in categories if (c.get("keypoints") or []) == named), {})
        point_names = [str(n) for n in named] if len(named) == count else [f"ponto_{i + 1}" for i in range(count)]
        info = {"names": point_names,
                # No COCO o esqueleto conta os pontos a partir de 1.
                "skeleton": [[int(a) - 1, int(b) - 1] for a, b in source.get("skeleton") or []],
                "flip_idx": _flip_from_names(point_names)}
    sizes = {img["id"]: (img.get("width"), img.get("height")) for img in coco.get("images", [])}
    by_image: dict[int, list] = {}
    skipped = {"rle": 0, "box": 0}
    for ann in coco.get("annotations", []):
        if ann.get("iscrowd"):
            continue
        cls, (x, y, w, h) = remap[ann["category_id"]], ann["bbox"]
        if task == "segmentation":
            seg = ann.get("segmentation")
            polygons = []
            if isinstance(seg, list):
                polygons = [[(float(p[i]), float(p[i + 1])) for i in range(0, len(p) - 1, 2)]
                            for p in seg if isinstance(p, list) and len(p) >= 6]
            elif isinstance(seg, dict) and "counts" in seg:
                try:
                    height, width = seg.get("size") or sizes.get(ann["image_id"], (None, None))[::-1]
                    polygons = _rle_polygons(seg, int(height), int(width))
                except Exception:  # noqa: BLE001 - um RLE ruim vira o retângulo, com aviso
                    skipped["rle"] += 1
            if not polygons:  # sem contorno: o retângulo da caixa
                skipped["box"] += 1
                polygons = [_rect(x, y, w, h)]
            shape = {"cls": cls, "box": _bounds([p for poly in polygons for p in poly]), "polygons": polygons,
                     "keypoints": None}
        elif task == "keypoints":
            raw = list(ann.get("keypoints") or [])
            raw += [0] * (len(info["names"]) * 3 - len(raw))
            points = [(float(raw[i]), float(raw[i + 1]), int(raw[i + 2])) if raw[i + 2] > 0 else (0.0, 0.0, 0)
                      for i in range(0, len(info["names"]) * 3, 3)]
            shape = {"cls": cls, "box": (x, y, w, h), "polygons": None, "keypoints": points}
        else:
            shape = (cls, x, y, w, h)
        by_image.setdefault(ann["image_id"], []).append(shape)
    if skipped["box"]:
        emit("stage", stage="prepare",
             message=f"{skipped['box']} objetos sem contorno usável: o retângulo da caixa fica no lugar"
                     + (f" ({skipped['rle']} com RLE que não deu para ler)" if skipped["rle"] else ""))
    samples = []
    for img in coco.get("images", []):
        path = images / img["file_name"]
        if not path.is_file():
            path = images / Path(img["file_name"]).name
        if not path.is_file():
            continue
        width, height = img.get("width"), img.get("height")
        if not width or not height:
            width, height = _image_size(path)
        found = by_image.get(img["id"], [])
        if task in SHAPE_TASKS:
            samples.append(_shape_sample(path, width, height, found))
        else:
            samples.append({"path": path, "width": width, "height": height, "boxes": found})
    return names, samples, info


def _place(src: Path, dst: Path) -> None:
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def _fit(im: Image.Image, limit: int) -> Image.Image:
    """A imagem RGB com o lado maior até `limit` (0: como é)."""
    if limit and max(im.size) > limit:
        scale = limit / max(im.size)
        size = tuple(max(1, round(v * scale)) for v in im.size)
        return im.convert("RGB").resize(size, Image.BICUBIC, reducing_gap=3.0)
    return im.convert("RGB")


def _render(task: tuple[dict, Path, int]) -> tuple[int, int, int, int, int, list]:
    """Grava uma imagem (a original ou a cópia com filtros) já no quadrado; roda num dos processos.

    O RF-DETR estica o quadrado para o tamanho dele, e esticar um quadrado para outro não muda a
    proporção. A imagem é reduzida a `limit` antes dos filtros e de gravar: o treino nunca usa
    mais que isso, e filtrar, gravar e reabrir (a cada época) o arquivo inteiro custava 10x mais.
    Devolve o lado, o deslocamento (x, y), o tamanho da imagem nele e as caixas.
    """
    sample, dest, limit = task
    if "shapes" in sample:
        return _render_shapes(task)
    w, h, boxes, recipe = sample["width"], sample["height"], sample["boxes"], sample.get("augment")
    if not recipe and w == h and (not limit or w <= limit):
        _place(sample["path"], dest)  # já serve: entra por link, sem copiar
        return w, 0, 0, w, h, boxes
    with Image.open(sample["path"]) as im:
        crop = None
        if recipe:
            # Um pedaço por imagem e receita, sempre o mesmo, com todas as caixas inteiras dentro.
            # Sai do arquivo inteiro: um pedaço pequeno não perde resolução.
            rng = random.Random(f"{sample['path'].name}:{json.dumps(recipe, sort_keys=True)}")
            crop = crop_box(im.size, recipe, rng, boxes)
        if crop:
            im = im.crop(crop)
            boxes = [(c, x - crop[0], y - crop[1], bw, bh) for c, x, y, bw, bh in boxes]
            w, h = im.size
        elif limit:
            im.draft("RGB", (limit, limit))  # no JPEG, a leitura já sai reduzida
        image = _fit(im, limit)
    sx, sy = image.width / w, image.height / h
    boxes = [(c, x * sx, y * sy, bw * sx, bh * sy) for c, x, y, bw, bh in boxes]
    if recipe:
        before = image.size
        image = apply(image, recipe)
        image, boxes = shrink(image, recipe, rng, transform_boxes(boxes, before, image.size, recipe))
    square, left, top = _save_square(image, dest)
    return square.width, left, top, image.width, image.height, boxes


def _save_square(image: Image.Image, dest: Path) -> tuple[Image.Image, int, int]:
    square, left, top = square_canvas(image)
    if dest.suffix in (".jpg", ".jpeg"):
        square.save(dest, quality=95)
    else:
        square.save(dest, **({"compress_level": 1} if dest.suffix == ".png" else {}))
    return square, left, top


def _render_shapes(task: tuple[dict, Path, int]) -> tuple[int, int, int, int, int, list]:
    """O `_render` da segmentação e dos pontos-chave: os contornos e os pontos andam junto com a
    imagem no recorte, na redução, no giro, no espelho e no tamanho. Devolve as formas no lugar
    das caixas."""
    sample, dest, limit = task
    w, h, shapes, recipe = sample["width"], sample["height"], sample["shapes"], sample.get("augment")
    if not recipe and w == h and (not limit or w <= limit):
        _place(sample["path"], dest)
        return w, 0, 0, w, h, shapes
    with Image.open(sample["path"]) as im:
        crop = None
        if recipe:
            rng = random.Random(f"{sample['path'].name}:{json.dumps(recipe, sort_keys=True)}")
            crop = crop_box(im.size, recipe, rng, sample["boxes"])
        if crop:
            im = im.crop(crop)
            shapes = map_shapes(shapes, lambda x, y: (x - crop[0], y - crop[1]))
            w, h = im.size
        elif limit:
            im.draft("RGB", (limit, limit))
        image = _fit(im, limit)
    sx, sy = image.width / w, image.height / h
    shapes = map_shapes(shapes, lambda x, y: (x * sx, y * sy))
    if recipe:
        before = image.size
        image = apply(image, recipe)
        shapes = transform_shapes(shapes, before, image.size, recipe, flip_idx=sample.get("flip_idx"))
        image, shapes = shrink_shapes(image, recipe, rng, shapes)
    square, left, top = _save_square(image, dest)
    return square.width, left, top, image.width, image.height, shapes


def _render_all(tasks: list, workers) -> list:
    """`_render` em cada tarefa, com `workers` processos (0: o automático; abrir, girar e gravar o PNG de cada
    arquivo inteiro é o que demora: um núcleo por imagem)."""
    return list(stream(_render, tasks, readers(workers, len(tasks))))


def _shape_annotation(shape: dict) -> dict:
    """A anotação COCO de uma forma já no quadrado: o contorno (segmentação) ou os pontos."""
    x, y, w, h = shape["box"]
    ann = {"category_id": shape["cls"] + 1, "bbox": [x, y, w, h], "area": w * h, "iscrowd": 0}
    if shape.get("polygons") is not None:
        ann["segmentation"] = [[v for point in poly for v in point] for poly in shape["polygons"]]
        ann["area"] = sum(polygon_area(poly) for poly in shape["polygons"])
    if shape.get("keypoints") is not None:
        ann["keypoints"] = [v for point in shape["keypoints"] for v in point]
        ann["num_keypoints"] = sum(1 for point in shape["keypoints"] if point[2] > 0)
    return ann


def _write_split(folder: Path, names: list[str], samples: list[dict], workers=0, limit: int = 0,
                 keypoints: dict | None = None) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    images, annotations, ann_id = [], [], 1
    # Cada imagem diferente é gravada uma vez, em paralelo; a repetida (poucas imagens) vira um
    # link para a primeira.
    dests, first, tasks, results = [], {}, [], {}
    for image_id, sample in enumerate(samples, 1):
        suffix = sample["path"].suffix.lower()
        if suffix not in (".jpg", ".jpeg", ".png", ".bmp", ".webp") or sample.get("augment"):
            suffix = ".png"  # o TIFF quadrado e as cópias giradas vão como PNG
        dest = folder / f"{image_id:06d}{suffix}"
        dests.append(dest)
        key = (sample["path"], json.dumps(sample.get("augment"), sort_keys=True))
        if key not in first:
            first[key] = image_id
            tasks.append((image_id, (sample, dest, limit)))
    for (image_id, _), result in zip(tasks, _render_all([t for _, t in tasks], workers)):
        results[image_id] = result
    for image_id, sample in enumerate(samples, 1):
        file_name = dests[image_id - 1].name
        origin = first[(sample["path"], json.dumps(sample.get("augment"), sort_keys=True))]
        if origin != image_id:
            _place(dests[origin - 1], dests[image_id - 1])
        side, left, top, width, height, boxes = results[origin]
        images.append({"id": image_id, "file_name": file_name, "width": side, "height": side})
        if "shapes" in sample:
            # As formas cortadas na imagem e levadas junto com ela para o quadrado.
            placed = map_shapes(boxes, lambda x, y: (x + left, y + top), (left, top, left + width, top + height))
            for shape in placed:
                annotations.append({"id": ann_id, "image_id": image_id, **_shape_annotation(shape)})
                ann_id += 1
            continue
        for cls, x, y, w, h in boxes:
            # Corta a caixa na imagem: anotação que passa da borda quebra a perda do DETR.
            x0, y0 = max(0.0, x), max(0.0, y)
            x1, y1 = min(float(width), x + w), min(float(height), y + h)
            if x1 - x0 < 1 or y1 - y0 < 1:
                continue
            # A caixa anda junto com a imagem no quadrado.
            annotations.append({"id": ann_id, "image_id": image_id, "category_id": cls + 1,
                                "bbox": [x0 + left, y0 + top, x1 - x0, y1 - y0],
                                "area": (x1 - x0) * (y1 - y0), "iscrowd": 0})
            ann_id += 1
    # Como a Roboflow exporta (o formato que o RF-DETR mais usa e testa): uma raiz sem anotações
    # no id 0 e as classes de 1 a N sob ela; o RF-DETR tira a raiz e numera as classes de 0 a N-1.
    categories = [{"id": 0, "name": "objetos", "supercategory": "none"}]
    categories += [{"id": i + 1, "name": n, "supercategory": "objetos"} for i, n in enumerate(names)]
    if keypoints:
        # Nos pontos-chave o RF-DETR não tira a raiz (ela ocuparia uma classe sem pontos): só as
        # classes, cada uma com os nomes dos pontos e o esqueleto (no COCO, contado a partir de 1).
        categories = [{"id": i + 1, "name": n, "supercategory": "none", "keypoints": keypoints["names"],
                       "skeleton": [[a + 1, b + 1] for a, b in keypoints["skeleton"]]}
                      for i, n in enumerate(names)]
    coco = {"images": images, "annotations": annotations, "categories": categories}
    (folder / "_annotations.coco.json").write_text(json.dumps(coco), encoding="utf-8")


def prepare(data: dict, out: Path, min_train: int = 0, copies: list | None = None, workers=0,
            limit: int = 0, task: str = "detection") -> dict:
    """Converte e divide os dados; devolve o resumo (classes, imagens e caixas por divisão).

    `min_train`: com menos imagens de treino que isso, elas se repetem (cada cópia é um link
    para o mesmo arquivo) até chegar lá: o RF-DETR não tem amostragem com reposição.
    `copies`: as receitas de filtros, uma cópia a mais de cada imagem de treino por receita,
    com as caixas levadas junto (veja `augment.py`); a validação fica com as imagens como são.
    `limit`: o lado maior que o treino usa (0: sem reduzir).
    `workers`: os processos que gravam as imagens (0: o automático de `perf.py`).
    `task`: `detection`, `segmentation` ou `keypoints`; nos pontos-chave o resumo traz também
    `keypoints` (`names`, `skeleton` com pares a partir de 0 e `flip_idx`).
    """
    loader = load_coco if data.get("format") == "coco" else load_yolo
    names, samples, info = loader(data, task)
    if not names:
        raise ValueError("Nenhuma categoria encontrada nas anotações.")
    if len(samples) < 2:
        raise ValueError("Imagens de menos: são precisas pelo menos duas.")

    # Os quadros de um vídeo ficam juntos, no treino ou na validação (`groups.py`).
    train, val = groups.split(samples, float(data.get("val_fraction", 0.2)), key=lambda s: s["path"], rng=random.Random(42))
    message = groups.describe(samples, key=lambda s: s["path"])
    if message:
        emit("stage", stage="prepare", message=message)
    active = recipes(copies)
    if task == "keypoints":
        if info.get("flip_idx"):
            train = [{**s, "flip_idx": info["flip_idx"]} for s in train]
        elif any(mirrors(r) for r in active):
            emit("stage", stage="prepare",
                 message="Cópias com espelho sem o flip_idx no data.yaml: os pontos de um lado (o olho "
                         "esquerdo, por exemplo) ficam com o nome do outro na cópia espelhada")
    extra = [{**s, "augment": recipe} for recipe in active for s in train]
    train = train + extra

    unique_train = len(train)
    if 0 < unique_train < min_train:
        train = (train * -(-min_train // unique_train))[:max(min_train, unique_train)]

    if out.exists():
        shutil.rmtree(out)
    schema = info if task == "keypoints" else None
    _write_split(out / "train", names, train, workers, limit, schema)
    _write_split(out / "valid", names, val, workers, limit, schema)
    _write_split(out / "test", names, val, workers, limit, schema)
    summary = {
        "classes": names,
        "train": len(train),
        "train_images": unique_train,
        "copies": len(extra),
        "val": len(val),
        "boxes": sum(len(s["boxes"]) for s in samples),
    }
    if schema:
        summary["keypoints"] = schema
    return summary
