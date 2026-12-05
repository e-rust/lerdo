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

from .imgcache import stream
from .letterbox import square_canvas
from .perf import readers
from .augment import apply, crop_box, recipes, shrink, transform_boxes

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
    square, left, top = square_canvas(image)
    if dest.suffix in (".jpg", ".jpeg"):
        square.save(dest, quality=95)
    else:
        square.save(dest, **({"compress_level": 1} if dest.suffix == ".png" else {}))
    return square.width, left, top, image.width, image.height, boxes


def _render_all(tasks: list, workers) -> list:
    """`_render` em cada tarefa, com `workers` processos (0: o automático; abrir, girar e gravar o PNG de cada
    arquivo inteiro é o que demora: um núcleo por imagem)."""
    return list(stream(_render, tasks, readers(workers, len(tasks))))


def _write_split(folder: Path, names: list[str], samples: list[dict], workers=0, limit: int = 0) -> None:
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


def prepare(data: dict, out: Path, min_train: int = 0, copies: list | None = None, workers=0,
            limit: int = 0) -> dict:
    """Converte e divide os dados; devolve o resumo (classes, imagens e caixas por divisão).

    `min_train`: com menos imagens de treino que isso, elas se repetem (cada cópia é um link
    para o mesmo arquivo) até chegar lá: o RF-DETR não tem amostragem com reposição.
    `copies`: as receitas de filtros, uma cópia a mais de cada imagem de treino por receita,
    com as caixas levadas junto (veja `augment.py`); a validação fica com as imagens como são.
    `limit`: o lado maior que o treino usa (0: sem reduzir).
    `workers`: os processos que gravam as imagens (0: o automático de `perf.py`).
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
    _write_split(out / "train", names, train, workers, limit)
    _write_split(out / "valid", names, val, workers, limit)
    _write_split(out / "test", names, val, workers, limit)
    return {
        "classes": names,
        "train": len(train),
        "train_images": unique_train,
        "copies": len(extra),
        "val": len(val),
        "boxes": sum(len(s["boxes"]) for s in samples),
    }
