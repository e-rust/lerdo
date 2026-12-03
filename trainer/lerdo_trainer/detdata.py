"""Os dados de detecção: lê YOLO (.txt) ou COCO (.json) e grava o formato que o RF-DETR treina.

Saída em `<out>/`: `train/`, `valid/` e `test/` (a mesma da validação), cada uma com as imagens
e o `_annotations.coco.json`. As categorias seguem a Roboflow: a raiz no id 0 e as classes nos
ids 1..N, na ordem de `names` (o modelo as numera de 0 a N-1). As imagens entram por link
físico quando o disco deixa (sem copiar), senão por cópia.

Formatos de entrada (`job["data"]`):
- `{"format": "yolo", "images": pasta, "labels": pasta (opcional: a mesma das imagens, ou
  uma `labels` irmã), "classes": arquivo (opcional: classes.txt, obj.names, data.yaml)}`;
  cada imagem com um `.txt` de mesmo nome, uma caixa por linha: `classe cx cy w h` (0..1).
- `{"format": "coco", "images": pasta, "annotations": arquivo.json}`.
"""

import json
import os
import random
import shutil
from pathlib import Path

from PIL import Image

from .letterbox import square_canvas
from .augment import apply, recipes, transform_boxes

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


def load_yolo(data: dict) -> tuple[list[str], list[dict]]:
    images = Path(data["images"])
    labels = Path(data["labels"]) if data.get("labels") else None
    if labels is None:
        sibling = images.parent / "labels"
        labels = sibling if sibling.is_dir() else images
    samples, max_class = [], -1
    for image in _images(images):
        rel = image.relative_to(images).with_suffix(".txt")
        label = labels / rel
        boxes = []
        if label.is_file():
            for line in label.read_text(encoding="utf-8").splitlines():
                parts = line.split()
                if len(parts) < 5:
                    continue
                cls = int(float(parts[0]))
                cx, cy, w, h = map(float, parts[1:5])
                boxes.append((cls, cx, cy, w, h))
                max_class = max(max_class, cls)
        width, height = _image_size(image)
        samples.append({
            "path": image, "width": width, "height": height,
            "boxes": [(c, (cx - w / 2) * width, (cy - h / 2) * height, w * width, h * height)
                      for c, cx, cy, w, h in boxes],
        })
    names = _find_names(data, images, labels) or [f"classe_{i}" for i in range(max_class + 1)]
    if max_class >= len(names):
        raise ValueError(f"Há caixas da classe {max_class}, mas só {len(names)} nomes de classe.")
    return names, samples


def load_coco(data: dict) -> tuple[list[str], list[dict]]:
    images = Path(data["images"])
    coco = json.loads(Path(data["annotations"]).read_text(encoding="utf-8"))
    categories = sorted(coco.get("categories", []), key=lambda c: c["id"])
    remap = {c["id"]: i for i, c in enumerate(categories)}
    names = [c["name"] for c in categories]
    by_image: dict[int, list] = {}
    for ann in coco.get("annotations", []):
        if ann.get("iscrowd"):
            continue
        x, y, w, h = ann["bbox"]
        by_image.setdefault(ann["image_id"], []).append((remap[ann["category_id"]], x, y, w, h))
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
        samples.append({"path": path, "width": width, "height": height,
                        "boxes": by_image.get(img["id"], [])})
    return names, samples


def _place(src: Path, dst: Path) -> None:
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def _write_image(sample: dict, dest: Path, cache: dict) -> tuple[int, int, int]:
    """Grava a imagem já no quadrado (letterbox) e devolve o lado e o deslocamento (x, y).

    A imagem quadrada entra por link, sem copiar. As outras vão para o centro de um quadrado
    cinza do lado maior: o RF-DETR depois estica o quadrado, e esticar um quadrado para outro
    não muda a proporção. `cache`: a mesma imagem repetida (poucas imagens) é gravada uma vez.
    """
    src = sample["path"]
    w, h = sample["width"], sample["height"]
    if w == h:
        _place(src, dest)
        return w, 0, 0
    if src in cache:
        first, side, left, top = cache[src]
        _place(first, dest)
        return side, left, top
    with Image.open(src) as im:
        square, left, top = square_canvas(im)
    if dest.suffix in (".jpg", ".jpeg"):
        square.save(dest, quality=95)
    else:
        dest = dest.with_suffix(".png") if dest.suffix not in (".png", ".bmp", ".webp") else dest
        square.save(dest)
    cache[src] = (dest, square.width, left, top)
    return square.width, left, top


def _write_copy(sample: dict, dest: Path, cache: dict) -> tuple[int, int, int, int, int, list]:
    """Uma cópia com filtros (`sample["augment"]` = a receita), já no quadrado, em PNG.

    Devolve o lado, o deslocamento (x, y), o tamanho da imagem girada e as caixas giradas.
    `cache`: a mesma cópia repetida (poucas imagens) é gravada uma vez.
    """
    recipe = sample["augment"]
    key = (sample["path"], json.dumps(recipe, sort_keys=True))
    if key in cache:
        first, *rest = cache[key]
        _place(first, dest)
        return tuple(rest)
    with Image.open(sample["path"]) as im:
        turned = apply(im, recipe)
    boxes = transform_boxes(sample["boxes"], (sample["width"], sample["height"]), turned.size, recipe)
    square, left, top = square_canvas(turned)
    square.save(dest)
    result = (square.width, left, top, turned.width, turned.height, boxes)
    cache[key] = (dest, *result)
    return result


def _write_split(folder: Path, names: list[str], samples: list[dict]) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    images, annotations, ann_id, cache = [], [], 1, {}
    for image_id, sample in enumerate(samples, 1):
        suffix = sample["path"].suffix.lower()
        if suffix not in (".jpg", ".jpeg", ".png", ".bmp", ".webp") or sample.get("augment"):
            suffix = ".png"  # o TIFF quadrado e as cópias giradas vão como PNG
        file_name = f"{image_id:06d}{suffix}"
        if sample.get("augment"):
            side, left, top, width, height, boxes = _write_copy(sample, folder / file_name, cache)
        else:
            side, left, top = _write_image(sample, folder / file_name, cache)
            width, height, boxes = sample["width"], sample["height"], sample["boxes"]
        images.append({"id": image_id, "file_name": file_name, "width": side, "height": side})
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
    coco = {"images": images, "annotations": annotations, "categories": categories}
    (folder / "_annotations.coco.json").write_text(json.dumps(coco), encoding="utf-8")


def prepare(data: dict, out: Path, min_train: int = 0, copies: list | None = None) -> dict:
    """Converte e divide os dados; devolve o resumo (classes, imagens e caixas por divisão).

    `min_train`: com menos imagens de treino que isso, elas se repetem (cada cópia é um link
    para o mesmo arquivo) até chegar lá: o RF-DETR não tem amostragem com reposição.
    `copies`: as receitas de filtros, uma cópia a mais de cada imagem de treino por receita,
    com as caixas levadas junto (veja `augment.py`); a validação fica com as imagens como são.
    """
    if data.get("format") == "coco":
        names, samples = load_coco(data)
    else:
        names, samples = load_yolo(data)
    if not names:
        raise ValueError("Nenhuma categoria encontrada nas anotações.")
    if len(samples) < 2:
        raise ValueError("Imagens de menos: são precisas pelo menos duas.")

    rng = random.Random(42)
    rng.shuffle(samples)
    n_val = max(1, round(len(samples) * float(data.get("val_fraction", 0.2))))
    val, train = samples[:n_val], samples[n_val:]
    extra = [{**s, "augment": recipe} for recipe in recipes(copies) for s in train]
    train = train + extra

    unique_train = len(train)
    if 0 < unique_train < min_train:
        train = (train * -(-min_train // unique_train))[:max(min_train, unique_train)]

    if out.exists():
        shutil.rmtree(out)
    _write_split(out / "train", names, train)
    _write_split(out / "valid", names, val)
    _write_split(out / "test", names, val)
    return {
        "classes": names,
        "train": len(train),
        "train_images": unique_train,
        "copies": len(extra),
        "val": len(val),
        "boxes": sum(len(s["boxes"]) for s in samples),
    }
