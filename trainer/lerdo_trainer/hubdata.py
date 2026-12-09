"""O comando `dataset`: baixa um dataset do Hugging Face e deixa no formato de um projeto do Lerdo.

Dois caminhos, conforme o que o repositório tem:

- **Arquivos soltos** (o que o Roboflow e muita gente sobem): as imagens com um COCO (`*.json` de
  anotações por pasta), um YOLO (`data.yaml` e as pastas `labels`) ou uma pasta por classe. Os
  arquivos são baixados como estão e juntados num lugar só (os COCO de cada divisão viram um
  `annotations.coco.json`; o YOLO de cada divisão vai para `images` e `labels`).
- **Parquet**: o Hugging Face converte todo dataset em parquet (a API do visualizador diz os
  arquivos e as colunas). Uma coluna de imagem com uma `ClassLabel` vira uma pasta por classe;
  uma lista de `ClassLabel` vira o CSV de vários rótulos; uma lista de objetos com `bbox` e a
  categoria vira YOLO (`images`, `labels`, `classes.txt`).

O job:
- `repo`: o dataset (`autor/nome`);
- `dest`: a pasta onde fica;
- `task`: a tarefa pedida (vazia: a que os dados permitem);
- `max_images`: no máximo quantas imagens (0: todas);
- `plan`: só diz o que vai baixar (o tamanho, a tarefa, as classes), sem baixar;
- `source_text`: o texto do `FONTE.txt` gravado junto (a página e a licença).

Os eventos:
- `plan`: `source` (`parquet`, `coco`, `yolo`, `folders`), `task`, `bytes`, `files`, `images`,
  `classes` (até 50 nomes), `class_count` e `notes`;
- `stage` (`message`) e `progress` (`fraction`, `message`);
- `done`: `task`, `data` (`dir`, `images`, `labels`, `annotations`, `classes`, `format`),
  `images`, `class_count` e `notes`.
"""

from __future__ import annotations

import io
import json
import re
import shutil
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path, PurePosixPath

from .events import Throttle, emit

HUB = "https://huggingface.co"
VIEWER = "https://datasets-server.huggingface.co"
HEADERS = {"User-Agent": "lerdo-dataset"}
IMAGE_EXT = {".jpg", ".jpeg", ".png", ".bmp", ".webp", ".gif", ".tif", ".tiff"}
# O nome de cada divisão no Lerdo (o teste só entra quando não há validação).
SPLITS = {
    "train": "train", "training": "train",
    "validation": "val", "valid": "val", "val": "val", "dev": "val",
    "test": "test", "testing": "test",
}
FOLDER_TASKS = {"classification", "anomaly", "similarity"}


class _Progress:
    """O andamento de uma etapa, no máximo duas vezes por segundo."""

    def __init__(self):
        self.throttle = Throttle(0.4)

    def __call__(self, fraction: float, message: str, force: bool = False):
        if force or self.throttle.ready():
            emit("progress", fraction=max(0.0, min(1.0, fraction)), message=message)


# ---- A rede ----


#: Um dataset já extraído (Roboflow, Kaggle): os "downloads" copiam daqui (veja `extdata`).
LOCAL: dict = {"root": None}


def _token() -> str | None:
    """O token do Hugging Face (o `HF_TOKEN` que o Lerdo passa, ou o arquivo do `HF_HOME`)."""
    import os

    token = (os.environ.get("HF_TOKEN") or "").strip()
    if token:
        return token
    home = os.environ.get("HF_HOME")
    if home:
        try:
            return (Path(home) / "token").read_text(encoding="utf-8").strip() or None
        except OSError:
            return None
    return None


def _headers(url: str) -> dict:
    """O token só vai para o próprio Hugging Face (os redirecionamentos para o CDN vão sem ele)."""
    host = urllib.parse.urlparse(url).hostname or ""
    token = _token()
    if token and (host == "huggingface.co" or host.endswith(".huggingface.co")):
        return {**HEADERS, "Authorization": f"Bearer {token}"}
    return dict(HEADERS)


def _request(url: str, extra: dict | None = None) -> urllib.request.Request:
    request = urllib.request.Request(url, headers=HEADERS)
    for k, v in {**_headers(url), **(extra or {})}.items():
        if k == "Authorization":
            request.add_unredirected_header(k, v)
        else:
            request.add_header(k, v)
    return request


def _open(url: str, timeout: float = 60):
    return urllib.request.urlopen(_request(url), timeout=timeout)


def _http_error(e: urllib.error.HTTPError, what: str) -> RuntimeError:
    if e.code in (401, 403):
        return RuntimeError(
            f"{what}: o dataset pede login e o aceite dos termos no Hugging Face. Aceite os termos na página "
            "com a sua conta e grave o token dela em Chaves de acesso (Datasets)."
        )
    if e.code == 404:
        return RuntimeError(f"{what}: não encontrado no Hugging Face.")
    body = e.read().decode("utf-8", "replace")[:300]
    return RuntimeError(f"{what}: o Hugging Face respondeu {e.code}. {body}")


def _json(url: str, what: str):
    try:
        with _open(url) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        raise _http_error(e, what) from None
    except urllib.error.URLError as e:
        raise RuntimeError(f"{what}: sem conexão com o Hugging Face ({e.reason}).") from None


def _download(url: str, path: Path, on_bytes=None):
    """Baixa para `path` (por um `.part`, que só vira o arquivo no fim)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".part")
    try:
        with _open(url, timeout=120) as r, open(tmp, "wb") as f:
            while True:
                chunk = r.read(1 << 20)
                if not chunk:
                    break
                f.write(chunk)
                if on_bytes:
                    on_bytes(len(chunk))
    except urllib.error.HTTPError as e:
        raise _http_error(e, PurePosixPath(urllib.parse.urlparse(url).path).name) from None
    tmp.replace(path)


class _RemoteFile(io.RawIOBase):
    """Um arquivo na internet lido aos pedaços (HTTP Range): com um limite de imagens, o parquet
    é lido só até onde precisa (o rodapé e os primeiros grupos de linhas), sem baixar tudo."""

    BLOCK = 4 << 20

    def __init__(self, url: str, size: int, on_bytes=None):
        super().__init__()
        self.url, self.size, self.pos, self.on_bytes = url, size, 0, on_bytes
        self.cache_start, self.cache = 0, b""

    def readable(self):
        return True

    def seekable(self):
        return True

    def tell(self):
        return self.pos

    def seek(self, offset, whence=io.SEEK_SET):
        base = {io.SEEK_SET: 0, io.SEEK_CUR: self.pos, io.SEEK_END: self.size}[whence]
        self.pos = max(0, base + offset)
        return self.pos

    def _fetch(self, start: int, end: int) -> bytes:
        request = _request(self.url, {"Range": f"bytes={start}-{end - 1}"})
        try:
            with urllib.request.urlopen(request, timeout=120) as r:
                data = r.read()
        except urllib.error.HTTPError as e:
            raise _http_error(e, "parquet") from None
        if self.on_bytes:
            self.on_bytes(len(data))
        return data

    def readinto(self, buffer) -> int:
        want = min(len(buffer), self.size - self.pos)
        if want <= 0:
            return 0
        start, end = self.pos, self.pos + want
        if not (self.cache_start <= start and end <= self.cache_start + len(self.cache)):
            # Lê um bloco a mais: o parquet faz muitas leituras pequenas seguidas.
            fetch_end = min(self.size, max(end, start + self.BLOCK))
            self.cache_start, self.cache = start, self._fetch(start, fetch_end)
        offset = start - self.cache_start
        chunk = self.cache[offset:offset + want]
        buffer[: len(chunk)] = chunk
        self.pos += len(chunk)
        return len(chunk)


def _quote(path: str) -> str:
    return urllib.parse.quote(path, safe="/")


def _tree(repo: str) -> list[tuple[str, int]]:
    """Os arquivos do repositório (o caminho e o tamanho), de página em página."""
    url = f"{HUB}/api/datasets/{repo}/tree/main?recursive=true&expand=false"
    files = []
    while url:
        try:
            with _open(url) as r:
                page = json.load(r)
                link = r.headers.get("Link") or ""
        except urllib.error.HTTPError as e:
            raise _http_error(e, repo) from None
        except urllib.error.URLError as e:
            raise RuntimeError(f"{repo}: sem conexão com o Hugging Face ({e.reason}).") from None
        files += [(x["path"], int(x.get("size") or 0)) for x in page if x.get("type") == "file"]
        match = re.search(r'<([^>]+)>;\s*rel="next"', link)
        url = match.group(1) if match else ""
    return files


def _raw_url(repo: str, path: str) -> str:
    return f"{HUB}/datasets/{repo}/resolve/main/{_quote(path)}"


# ---- Nomes ----


def _safe(name: str) -> str:
    """Um nome que serve de pasta no Windows."""
    name = re.sub(r'[<>:"/\\|?*\x00-\x1f]', "_", str(name)).strip(" .")
    return name or "_"


def _split_of(parts) -> str | None:
    for part in parts:
        split = SPLITS.get(part.lower())
        if split:
            return split
    return None


# ---- Arquivos soltos ----


def _detect_raw(files: list[tuple[str, int]], task: str):
    """O formato dos arquivos soltos: (`coco` | `yolo` | `folders` | None, detalhes)."""
    images = [(p, s) for p, s in files if PurePosixPath(p).suffix.lower() in IMAGE_EXT]
    if not images:
        return None, {}
    names = {p for p, _ in files}
    cocos = [
        p for p, _ in files
        if p.lower().endswith(".json") and ("annotation" in p.lower() or p.lower().endswith(".coco.json") or "instances" in p.lower())
    ]
    if cocos:
        return "coco", {"jsons": cocos, "images": images}
    yamls = [p for p in names if PurePosixPath(p).name.lower() in ("data.yaml", "data.yml")]
    labels = [p for p in names if p.lower().endswith(".txt") and "labels" in PurePosixPath(p).parts]
    if labels and any("images" in PurePosixPath(p).parts for p, _ in images):
        return "yolo", {"yaml": yamls[0] if yamls else "", "images": images, "labels": labels, "files": files}
    # Uma pasta por classe: cada imagem numa pasta (fora a da divisão), e pelo menos duas pastas.
    classes = set()
    for p, _ in images:
        parts = [x for x in PurePosixPath(p).parts[:-1] if x.lower() not in SPLITS]
        if not parts:
            return None, {}
        classes.add(parts[-1])
    if len(classes) >= 2:
        return "folders", {"images": images, "classes": sorted(classes)}
    return None, {}


def _split_rank(path: str) -> int:
    return {"train": 0, "val": 1, "test": 2}.get(_split_of(PurePosixPath(path).parts) or "", 3)


def _limit(items, max_images: int):
    """As primeiras imagens (o treino antes da validação e do teste)."""
    items = sorted(items, key=lambda item: _split_rank(item[0]))
    return items[:max_images] if max_images > 0 else items


def _download_many(repo: str, wanted: list[tuple[str, Path, int]], label: str, progress: _Progress):
    """Baixa vários arquivos em paralelo (o caminho no repositório, o destino, o tamanho)."""
    total = sum(size for _, _, size in wanted) or 1
    done = {"bytes": 0, "files": 0}

    def one(item):
        path, dest, _ = item
        if dest.is_file():
            done["bytes"] += item[2]
        elif LOCAL["root"] is not None:
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(Path(LOCAL["root"]) / path, dest)
            done["bytes"] += item[2]
        else:
            _download(_raw_url(repo, path), dest, lambda n: done.__setitem__("bytes", done["bytes"] + n))
        done["files"] += 1
        progress(done["bytes"] / total, f"{label}: {done['files']} de {len(wanted)} arquivos ({_mb(done['bytes'])} de {_mb(total)})")

    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(one, wanted))
    progress(1.0, f"{label}: {len(wanted)} arquivos ({_mb(total)})", force=True)


def _mb(n: int) -> str:
    return f"{n / 1e6:.0f} MB" if n >= 1e6 else f"{n / 1e3:.0f} KB"


def _plan_coco(repo: str, detail: dict, max_images: int, task: str) -> dict:
    sizes = {p: s for p, s in detail["images"]}
    images = _limit(detail["images"], max_images)
    return {
        "source": "coco",
        "task": task if task in ("detection", "segmentation", "keypoints") else "detection",
        "bytes": sum(s for _, s in images) + sum(sizes.get(j, 0) for j in detail["jsons"]),
        "files": len(images) + len(detail["jsons"]),
        "images": len(images),
        "classes": [],
        "class_count": 0,
        "notes": [f"Anotações COCO em {len(detail['jsons'])} arquivo(s), juntadas num só."],
    }


def _run_coco(repo: str, dest: Path, detail: dict, max_images: int, task: str, progress: _Progress) -> dict:
    emit("stage", message="Baixando as anotações COCO")
    _download_many(repo, [(j, dest / ".download" / j, 0) for j in detail["jsons"]], "Anotações", progress)
    # Pelo nome: as divisões repetem as categorias (com os pontos e o esqueleto, se houver).
    categories: dict[str, dict] = {}
    images, annotations, wanted = [], [], []
    has_seg = has_kpt = False
    for j in sorted(detail["jsons"], key=_split_rank):
        try:
            coco = json.loads((dest / ".download" / j).read_text(encoding="utf-8-sig"))
        except (OSError, ValueError):
            continue
        if not isinstance(coco, dict) or "images" not in coco:
            continue
        base = PurePosixPath(j).parent
        cat_map = {}
        for c in coco.get("categories", []):
            name = str(c.get("name", c.get("id")))
            if name not in categories:
                categories[name] = {**c, "id": len(categories) + 1, "name": name}
            cat_map[c["id"]] = categories[name]["id"]
        image_map = {}
        for img in coco.get("images", []):
            if max_images > 0 and len(images) >= max_images:
                break
            rel = str(base / img["file_name"]) if str(base) != "." else img["file_name"]
            new_id = len(images) + 1
            image_map[img["id"]] = new_id
            images.append({**img, "id": new_id, "file_name": rel})
            wanted.append(rel)
        for ann in coco.get("annotations", []):
            if ann.get("image_id") in image_map and ann.get("category_id") in cat_map:
                has_seg = has_seg or bool(ann.get("segmentation"))
                has_kpt = has_kpt or bool(ann.get("keypoints"))
                annotations.append({**ann, "id": len(annotations) + 1, "image_id": image_map[ann["image_id"]], "category_id": cat_map[ann["category_id"]]})
    if not images:
        raise RuntimeError("Os arquivos .json do dataset não são COCO (sem a lista de imagens).")
    sizes = dict(detail["images"])
    emit("stage", message="Baixando as imagens")
    _download_many(repo, [(p, dest / p, sizes.get(p, 0)) for p in wanted], "Imagens", progress)
    used = {a["category_id"] for a in annotations}
    parents = {c.get("supercategory") for c in categories.values()}
    drop = {c["id"] for c in categories.values() if c["id"] not in used and c["name"] in parents}
    remap = {}
    cats = []
    for c in categories.values():
        if c["id"] not in drop:
            remap[c["id"]] = len(cats) + 1
            cats.append({**c, "id": len(cats) + 1})
    for a in annotations:
        a["category_id"] = remap[a["category_id"]]
    out = {"images": images, "annotations": annotations, "categories": cats}
    path = dest / "annotations.coco.json"
    path.write_text(json.dumps(out), encoding="utf-8")
    shutil.rmtree(dest / ".download", ignore_errors=True)
    notes = []
    chosen = task if task in ("detection", "segmentation", "keypoints") else "detection"
    if chosen == "segmentation" and not has_seg:
        notes.append("O COCO não tem contornos: o projeto ficou como detecção.")
        chosen = "detection"
    if chosen == "keypoints" and not has_kpt:
        notes.append("O COCO não tem pontos-chave: o projeto ficou como detecção.")
        chosen = "detection"
    return {
        "task": chosen,
        "data": {"format": "coco", "images": str(dest), "annotations": str(path)},
        "images": len(images),
        "class_count": len(cats),
        "classes": [c["name"] for c in cats][:50],
        "notes": notes,
    }


def _yolo_names(dest: Path, detail: dict) -> tuple[list[str], dict]:
    """Os nomes das classes (e o kpt_shape e o flip_idx, se houver) do data.yaml ou do classes.txt."""
    if detail["yaml"]:
        import yaml

        data = yaml.safe_load((dest / ".download" / detail["yaml"]).read_text(encoding="utf-8-sig")) or {}
        names = data.get("names") or []
        if isinstance(names, dict):
            names = [names[k] for k in sorted(names, key=lambda k: int(k))]
        extra = {k: data[k] for k in ("kpt_shape", "flip_idx", "skeleton") if k in data}
        return [str(n) for n in names], extra
    for p, _ in detail["files"]:
        if PurePosixPath(p).name.lower() in ("classes.txt", "obj.names"):
            text = (dest / ".download" / p).read_text(encoding="utf-8-sig")
            return [line.strip() for line in text.splitlines() if line.strip()], {}
    return [], {}


def _plan_yolo(detail: dict, max_images: int, task: str) -> dict:
    images = _limit(detail["images"], max_images)
    sizes = dict(detail["files"])
    return {
        "source": "yolo",
        "task": task if task in ("detection", "segmentation", "keypoints") else "detection",
        "bytes": sum(s + sizes.get(_label_for(p), 0) for p, s in images),
        "files": len(images) * 2,
        "images": len(images),
        "classes": [],
        "class_count": 0,
        "notes": ["YOLO: as imagens e os .txt de cada divisão vão juntos para images e labels."],
    }


def _label_for(image_path: str) -> str:
    parts = list(PurePosixPath(image_path).parts)
    for i in range(len(parts) - 1, -1, -1):
        if parts[i] == "images":
            parts[i] = "labels"
            break
    return str(PurePosixPath(*parts).with_suffix(".txt"))


def _run_yolo(repo: str, dest: Path, detail: dict, max_images: int, task: str, progress: _Progress) -> dict:
    meta = [p for p, _ in detail["files"] if p == detail["yaml"] or PurePosixPath(p).name.lower() in ("classes.txt", "obj.names")]
    _download_many(repo, [(p, dest / ".download" / p, 0) for p in meta], "Classes", progress)
    names, extra = _yolo_names(dest, detail)
    labels = set(detail["labels"])
    images = [(p, s) for p, s in detail["images"] if _label_for(p) in labels] or detail["images"]
    images = _limit(images, max_images)
    wanted = []
    for p, s in images:
        split = _split_of(PurePosixPath(p).parts) or "all"
        flat = f"{split}_{PurePosixPath(p).name}"
        wanted.append((p, dest / "images" / flat, s))
        if _label_for(p) in labels:
            wanted.append((_label_for(p), dest / "labels" / (Path(flat).stem + ".txt"), 0))
    emit("stage", message="Baixando as imagens e os .txt")
    _download_many(repo, wanted, "Imagens", progress)
    # Contornos: alguma linha com mais de 5 números.
    has_seg = any(len(line.split()) > 5 for f in list((dest / "labels").glob("*.txt"))[:200] for line in f.read_text().splitlines())
    import yaml

    if not names:
        top = 0
        for f in (dest / "labels").glob("*.txt"):
            for line in f.read_text().splitlines():
                if line.split():
                    top = max(top, int(float(line.split()[0])))
        names = [str(i) for i in range(top + 1)]
        notes_names = ["O dataset não diz os nomes das classes: ficaram como números (renomeie na aba Anotar)."]
    else:
        notes_names = []
    classes = dest / "data.yaml"
    classes.write_text(yaml.safe_dump({"names": names, **extra}, allow_unicode=True), encoding="utf-8")
    shutil.rmtree(dest / ".download", ignore_errors=True)
    notes = notes_names
    chosen = task if task in ("detection", "segmentation", "keypoints") else "detection"
    if chosen == "keypoints" and "kpt_shape" not in extra:
        notes.append("O data.yaml não tem kpt_shape: o projeto ficou como detecção.")
        chosen = "detection"
    if chosen == "segmentation" and not has_seg:
        notes.append("Os .txt não têm contornos: o projeto ficou como detecção.")
        chosen = "detection"
    return {
        "task": chosen,
        "data": {"format": "yolo", "images": str(dest / "images"), "labels": str(dest / "labels"), "classes": str(classes)},
        "images": len(images),
        "class_count": len(names),
        "classes": names[:50],
        "notes": notes,
    }


def _folder_target(p: str) -> PurePosixPath:
    """O caminho de uma imagem de pasta por classe no Lerdo: `split/classe/arquivo` (a validação
    vira `val`) ou `classe/arquivo`."""
    parts = PurePosixPath(p).parts
    split = _split_of(parts[:-1])
    klass = [x for x in parts[:-1] if x.lower() not in SPLITS][-1]
    name = parts[-1]
    return PurePosixPath(split, _safe(klass), name) if split else PurePosixPath(_safe(klass), name)


def _folders_dir(dest: Path) -> tuple[Path, list[str]]:
    """A pasta base: a própria (com train e val), a train (só ela) ou a raiz."""
    notes = []
    if (dest / "train").is_dir() and (dest / "val").is_dir():
        return dest, notes
    if (dest / "train").is_dir():
        if (dest / "test").is_dir():
            (dest / "test").rename(dest / "val")
            notes.append("Sem validação no dataset: a divisão de teste virou a validação.")
            return dest, notes
        return dest / "train", notes
    return dest, notes


def _plan_folders(detail: dict, max_images: int, task: str) -> dict:
    images = _limit(detail["images"], max_images)
    return {
        "source": "folders",
        "task": task if task in FOLDER_TASKS else "classification",
        "bytes": sum(s for _, s in images),
        "files": len(images),
        "images": len(images),
        "classes": detail["classes"][:50],
        "class_count": len(detail["classes"]),
        "notes": ["Uma pasta por classe."],
    }


def _run_folders(repo: str, dest: Path, detail: dict, max_images: int, task: str, progress: _Progress) -> dict:
    images = detail["images"]
    if max_images > 0:
        # Um pouco de cada classe, e não só as primeiras.
        by_class: dict[str, list] = {}
        for item in images:
            by_class.setdefault(str(_folder_target(item[0]).parent), []).append(item)
        images, i = [], 0
        while len(images) < max_images and any(i < len(v) for v in by_class.values()):
            images += [v[i] for v in by_class.values() if i < len(v)][: max_images - len(images)]
            i += 1
    wanted = [(p, dest / Path(*_folder_target(p).parts), s) for p, s in images]
    emit("stage", message="Baixando as imagens")
    _download_many(repo, wanted, "Imagens", progress)
    base, notes = _folders_dir(dest)
    return {
        "task": task if task in FOLDER_TASKS else "classification",
        "data": {"dir": str(base)},
        "images": len(images),
        "class_count": len(detail["classes"]),
        "classes": detail["classes"][:50],
        "notes": notes,
    }


# ---- Parquet ----


def _kind(feature) -> str | None:
    return feature.get("_type") if isinstance(feature, dict) else None


def _inner(feature):
    """O que vai dentro de uma lista (`Sequence` ou `List`)."""
    return feature.get("feature") if _kind(feature) in ("Sequence", "List", "LargeList") else None


#: Os campos dos objetos com o contorno (polígonos do COCO) e com os pontos-chave.
SEG_FIELDS = ("segmentation", "segmentations", "polygon", "polygons", "segmentation_polygon")
KPT_FIELDS = ("keypoints", "keypoint", "kpts", "landmarks")


def _objects(features: dict):
    """A coluna dos objetos: (coluna, campo da caixa, campo da categoria, nomes, campo do
    contorno, campo dos pontos). A caixa pode faltar quando há o contorno ou os pontos (ela sai
    deles); os dois últimos são `None` quando o dataset não tem."""
    def element(v):
        # Num dicionário de listas, cada campo é a lista: o que importa é o tipo de dentro.
        return _inner(v) if _kind(v) in ("Sequence", "List", "LargeList") and _kind(_inner(v)) == "ClassLabel" else v

    for col, feature in features.items():
        inner = _inner(feature)
        if isinstance(inner, dict) and not _kind(inner):
            fields = inner  # Sequence({...}) ou List({...}): os campos de cada objeto
        elif isinstance(feature, dict) and not _kind(feature):
            fields = feature  # um dicionário de listas
        else:
            continue
        box = next((k for k in ("bbox", "bboxes", "box", "boxes") if k in fields), None)
        seg = next((k for k in SEG_FIELDS if k in fields), None)
        kpt = next((k for k in KPT_FIELDS if k in fields), None)
        if not box and not seg and not kpt:
            continue
        cat = next((k for k, v in fields.items() if _kind(element(v)) == "ClassLabel"), None)
        cat = cat or next((k for k in ("category", "category_id", "label", "labels", "class") if k in fields), None)
        if not cat:
            continue
        spec = element(fields[cat])
        names = list(spec.get("names") or []) if _kind(spec) == "ClassLabel" else []
        return col, box, cat, names, seg, kpt
    return None


def _analyze(features: dict, task: str):
    """O que os dados permitem: (tarefa, detalhes) ou um erro com as colunas."""
    image = next((k for k, v in features.items() if _kind(v) in ("Image", "Array2D", "Array3D")), None)
    if not image:
        raise RuntimeError("O dataset não tem uma coluna de imagem: não é de visão.")
    label = next((k for k, v in features.items() if _kind(v) == "ClassLabel"), None)
    multi = next((k for k, v in features.items() if _kind(_inner(v)) == "ClassLabel"), None)
    objects = _objects(features)
    options = []
    if objects:
        options.append("detection")
        if objects[4]:
            options.append("segmentation")
        if objects[5]:
            options.append("keypoints")
    if label:
        options.append("classification")
    if multi:
        options.append("multilabel")
    if not options:
        cols = ", ".join(f"{k} ({_kind(v) or 'campos'})" for k, v in features.items())
        raise RuntimeError(
            f"O Lerdo ainda não converte este dataset (colunas: {cols}). Dá para baixar pela página e montar o projeto à mão."
        )
    wanted = {"anomaly": "classification", "similarity": "classification"}.get(task, task)
    notes = []
    if wanted in ("segmentation", "keypoints") and wanted not in options and "detection" in options:
        what = "contornos" if wanted == "segmentation" else "pontos-chave"
        notes.append(f"Os objetos do dataset não têm {what}: só as caixas vêm, e o projeto ficou como detecção.")
        chosen = "detection"
    else:
        chosen = wanted if wanted in options else options[0]
        if task and chosen != wanted:
            notes.append(f"Os dados não servem para a tarefa pedida: o projeto ficou como {chosen}.")
        elif task in ("anomaly", "similarity") and chosen == "classification":
            chosen = task
    if chosen == "detection" and not task and objects and (objects[4] or objects[5]):
        what = " e ".join(w for w, f in (("contornos", objects[4]), ("pontos-chave", objects[5])) if f)
        notes.append(f"O dataset também tem {what}: escolha a tarefa para trazê-los.")
    detail = {"image": image}
    if chosen in BOX_TASKS:
        detail.update(zip(("objects", "box", "cat", "names", "seg", "kpt"), objects))
    elif chosen == "multilabel":
        detail.update(column=multi, names=list(_inner(features[multi]).get("names") or []))
    else:
        detail.update(column=label, names=list(features[label].get("names") or []))
    return chosen, detail, notes


def _viewer(repo: str):
    info = _json(f"{VIEWER}/info?dataset={urllib.parse.quote(repo, safe='')}", repo)
    configs = info.get("dataset_info") or {}
    if not configs:
        raise RuntimeError(f"O Hugging Face não tem as informações de {repo} (o visualizador do dataset falhou).")
    config = "default" if "default" in configs else next(iter(configs))
    parquet = _json(f"{VIEWER}/parquet?dataset={urllib.parse.quote(repo, safe='')}&config={urllib.parse.quote(config, safe='')}", repo)
    files = [f for f in parquet.get("parquet_files", []) if f.get("config") == config]
    if not files:
        raise RuntimeError(f"O Hugging Face ainda não converteu {repo} em parquet.")
    splits = configs[config].get("splits") or {}
    return config, configs[config].get("features") or {}, files, splits


def _order(files: list[dict]) -> list[dict]:
    """O treino primeiro, depois a validação e o teste (com um limite, o treino vem antes)."""
    rank = {"train": 0, "val": 1, "test": 2}
    return sorted(files, key=lambda f: (rank.get(SPLITS.get(f["split"].lower(), ""), 3), f["url"]))


def _plan_parquet(repo: str, task: str, max_images: int) -> dict:
    config, features, files, splits = _viewer(repo)
    chosen, detail, notes = _analyze(features, task)
    total = sum(int(s.get("num_examples") or 0) for s in splits.values())
    images = min(total, max_images) if max_images > 0 and total else (max_images or total)
    size = sum(int(f.get("size") or 0) for f in files)
    if max_images > 0 and total:
        # Os arquivos vêm em ordem e a conversão para no limite: a estimativa é proporcional.
        size = int(size * min(1.0, max_images / total * 1.15)) or size
    if config != "default":
        notes.append(f"Configuração do dataset: {config}.")
    # O parquet é lido por grupos de linhas inteiros: uma amostra baixa pelo menos um grupo.
    chunk = 0
    try:
        import pyarrow.parquet as pq

        first = _order(files)[0]
        meta = pq.ParquetFile(_RemoteFile(first["url"], int(first.get("size") or 0))).metadata
        chunk = int(int(first.get("size") or 0) / max(1, meta.num_row_groups))
        rows = max(1, meta.num_rows // max(1, meta.num_row_groups))
    except Exception:  # noqa: BLE001 - a estimativa fica sem o grupo
        rows = 0
    return {
        "source": "parquet",
        "task": chosen,
        "bytes": size,
        "chunk_bytes": chunk,
        "chunk_rows": rows,
        "files": len(files),
        "images": images,
        "classes": detail.get("names", [])[:50],
        "class_count": len(detail.get("names", [])),
        "notes": notes,
    }


def _image_bytes(value) -> tuple[bytes, str]:
    """Os bytes e a extensão de uma célula de imagem (os bytes como vieram, ou um PNG)."""
    if isinstance(value, dict) and value.get("bytes"):
        data = value["bytes"]
        ext = Path(value.get("path") or "").suffix.lower()
        if ext not in IMAGE_EXT:
            ext = ".jpg" if data[:2] == b"\xff\xd8" else ".png" if data[:4] == b"\x89PNG" else ".webp" if data[8:12] == b"WEBP" else ""
        if ext:
            return data, ext
        from PIL import Image

        out = io.BytesIO()
        Image.open(io.BytesIO(data)).save(out, "PNG")
        return out.getvalue(), ".png"
    if isinstance(value, list):
        import numpy as np
        from PIL import Image

        out = io.BytesIO()
        Image.fromarray(np.asarray(value, dtype=np.uint8)).save(out, "PNG")
        return out.getvalue(), ".png"
    raise RuntimeError("Uma célula de imagem veio vazia.")


#: As tarefas que vêm com os objetos (as caixas, e os contornos ou os pontos).
BOX_TASKS = ("detection", "segmentation", "keypoints")


def _objects_of(cell, detail: dict) -> list[dict]:
    """Os objetos de uma linha: `box`, `cat`, `seg` e `kpt` de cada um (a coluna pode ser lista de
    dicts ou dict de listas; o campo que o dataset não tem vem `None`)."""
    keys = {"box": detail.get("box"), "cat": detail.get("cat"), "seg": detail.get("seg"), "kpt": detail.get("kpt")}
    if isinstance(cell, dict):
        n = max((len(cell.get(k) or []) for k in keys.values() if k), default=0)
        return [{name: ((cell.get(k) or [None] * n) + [None] * n)[i] if k else None for name, k in keys.items()} for i in range(n)]
    if isinstance(cell, list):
        return [{name: o.get(k) if k else None for name, k in keys.items()} for o in cell if isinstance(o, dict)]
    return []


def _numbers(value) -> list | None:
    """Uma lista de números (ou `None`, se não for)."""
    if isinstance(value, (list, tuple)) and value and all(isinstance(v, (int, float)) and v is not None for v in value):
        return [float(v) for v in value]
    return None


def _polygon_of(seg, w: int, h: int) -> list[tuple[float, float]] | None:
    """O contorno de 0 a 1: os polígonos do COCO (o maior, se o objeto vem em pedaços), uma lista
    plana `x, y, x, y...` ou de pares. A máscara RLE (`counts`) não vem: `None`."""
    if not isinstance(seg, (list, tuple)) or not seg:
        return None
    flat = _numbers(seg)
    if flat is not None:
        pieces = [flat]
    elif all(_numbers(p) is not None and len(p) == 2 for p in seg):
        pieces = [[float(v) for p in seg for v in p]]
    else:
        pieces = [n for n in (_numbers(p) for p in seg) if n is not None]
    best, best_area = None, 0.0
    for piece in pieces:
        if len(piece) < 6:
            continue
        points = list(zip(piece[0::2], piece[1::2]))
        area = abs(sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]))) / 2
        if area > best_area:
            best, best_area = points, area
    if not best:
        return None
    norm = all(x <= 1.0 and y <= 1.0 for x, y in best)
    sx, sy = (1.0, 1.0) if norm else (float(w), float(h))
    return [(min(1.0, max(0.0, x / sx)), min(1.0, max(0.0, y / sy))) for x, y in best]


def _keypoints_of(kpt, w: int, h: int) -> list[tuple[float, float, int]] | None:
    """Os pontos de 0 a 1 com a visibilidade do COCO (0: sem marca, 1: escondido, 2: visível):
    lista plana `x, y, v` (ou `x, y`), ou de trios (ou pares)."""
    if not isinstance(kpt, (list, tuple)) or not kpt:
        return None
    flat = _numbers(kpt)
    if flat is not None:
        step = 3 if len(flat) % 3 == 0 else 2
        triples = [flat[i:i + step] for i in range(0, len(flat) - step + 1, step)]
    else:
        triples = [n for n in (_numbers(p) for p in kpt) if n is not None and len(n) in (2, 3)]
    if not triples:
        return None
    coords = [(t[0], t[1]) for t in triples if not (len(t) == 3 and t[2] == 0)]
    norm = bool(coords) and all(x <= 1.0 and y <= 1.0 for x, y in coords)
    sx, sy = (1.0, 1.0) if norm else (float(w), float(h))
    out = []
    for t in triples:
        v = int(t[2]) if len(t) == 3 else 2
        if v <= 0 or (t[0] == 0 and t[1] == 0 and len(t) == 2):
            out.append((0.0, 0.0, 0))
        else:
            out.append((min(1.0, max(0.0, t[0] / sx)), min(1.0, max(0.0, t[1] / sy)), min(2, v)))
    return out


def _object_line(obj: dict, w: int, h: int, fmt: str, k: int, task: str, kpt_count: int = 0) -> tuple[str | None, str]:
    """A linha YOLO do objeto na tarefa (`detection`, `segmentation` ou `keypoints`) e o que
    aconteceu: `ok`, `no_shape` (sem o contorno ou os pontos: só a caixa) ou `skip`."""
    polygon = _polygon_of(obj.get("seg"), w, h) if task == "segmentation" else None
    points = _keypoints_of(obj.get("kpt"), w, h) if task == "keypoints" else None
    box = obj.get("box")
    line = _yolo_line(box, w, h, fmt, k) if box is not None and len(box) == 4 else None
    if line is None:
        # Sem caixa: a que cerca o contorno ou os pontos marcados.
        xy = polygon or [(x, y) for x, y, v in points or [] if v > 0]
        if len(xy) >= 2:
            xs, ys = [x for x, _ in xy], [y for _, y in xy]
            if max(xs) > min(xs) and max(ys) > min(ys):
                line = f"{k} {(min(xs) + max(xs)) / 2:.6f} {(min(ys) + max(ys)) / 2:.6f} {max(xs) - min(xs):.6f} {max(ys) - min(ys):.6f}"
    if line is None:
        return None, "skip"
    if task == "segmentation":
        if polygon is None:
            # O contorno da própria caixa: o objeto não se perde.
            _, cx, cy, bw, bh = (float(v) for v in line.split())
            polygon = [(cx - bw / 2, cy - bh / 2), (cx + bw / 2, cy - bh / 2), (cx + bw / 2, cy + bh / 2), (cx - bw / 2, cy + bh / 2)]
            state = "no_shape"
        else:
            state = "ok"
        return f"{k} " + " ".join(f"{x:.6f} {y:.6f}" for x, y in polygon), state
    if task == "keypoints":
        state = "ok" if points else "no_shape"
        points = (points or [])[:kpt_count] + [(0.0, 0.0, 0)] * max(0, kpt_count - len(points or []))
        return line + "".join(f" {x:.6f} {y:.6f} {v}" for x, y, v in points), state
    return line, "ok"


def _box_format(samples) -> str:
    """`xywh` (o COCO, o padrão do Hugging Face), `xyxy` ou `norm` (de 0 a 1), pelas caixas."""
    boxes = [(b, w, h) for b, w, h in samples if b and len(b) == 4]
    if not boxes:
        return "xywh"
    if all(max(b) <= 1.0 for b, _, _ in boxes):
        return "norm"
    if any(b[2] < b[0] or b[3] < b[1] for b, _, _ in boxes):
        return "xywh"
    if any(b[0] + b[2] > w * 1.02 or b[1] + b[3] > h * 1.02 for b, w, h in boxes):
        return "xyxy"
    return "xywh"


def _yolo_line(b, w: int, h: int, fmt: str, k: int) -> str | None:
    x, y, a, c = (float(v) for v in b)
    if fmt == "norm":
        x, y, a, c = x * w, y * h, a * w, c * h
        fmt = "xywh" if a >= x or c >= y else "xyxy"
    if fmt == "xyxy":
        a, c = a - x, c - y
    x0, y0 = max(0.0, x), max(0.0, y)
    x1, y1 = min(float(w), x + a), min(float(h), y + c)
    if x1 - x0 < 1 or y1 - y0 < 1:
        return None
    return f"{k} {(x0 + x1) / 2 / w:.6f} {(y0 + y1) / 2 / h:.6f} {(x1 - x0) / w:.6f} {(y1 - y0) / h:.6f}"


def _picked_rows(parquet, column: str, quota: int, remaining: int, per_class: dict) -> list[int]:
    """Com limite, na classificação: as linhas deste arquivo que entram, um pouco de cada classe
    (os arquivos costumam vir ordenados pelo rótulo). Lê só a coluna dos rótulos."""
    labels = parquet.read(columns=[column]).column(0).to_pylist()
    picked = []
    for i, k in enumerate(labels):
        if len(picked) >= remaining:
            break
        if k is None or k < 0 or per_class.get(k, 0) >= quota:
            continue
        per_class[k] = per_class.get(k, 0) + 1
        picked.append(i)
    return picked


def _rows(parquet, columns: list[str], picked: list[int] | None):
    """As linhas do arquivo em lotes (com `picked`, só os grupos de linhas que têm as escolhidas)."""
    if picked is None:
        for batch in parquet.iter_batches(batch_size=64, columns=columns):
            yield batch.to_pylist()
        return
    wanted = set(picked)
    start = 0
    for group in range(parquet.num_row_groups):
        rows = parquet.metadata.row_group(group).num_rows
        inside = [i - start for i in range(start, start + rows) if i in wanted]
        if inside:
            table = parquet.read_row_group(group, columns=columns)
            yield [table.slice(i, 1).to_pylist()[0] for i in inside]
        start += rows


def _run_parquet(repo: str, dest: Path, task: str, max_images: int, progress: _Progress) -> dict:
    try:
        import pyarrow.parquet as pq
    except ImportError:
        raise RuntimeError("Falta o pyarrow no ambiente do Lerdo: prepare o ambiente de novo (página Ambiente).") from None
    from PIL import Image

    config, features, files, splits = _viewer(repo)
    chosen, detail, notes = _analyze(features, task)
    names = list(detail.get("names", []))
    present = {SPLITS.get(f["split"].lower(), "train") for f in files}
    has_val = "val" in present
    files = _order(files)
    total_bytes = sum(int(f.get("size") or 0) for f in files) or 1
    seen = {"bytes": 0}
    count = 0
    fmt = None
    kpt_count = 0
    no_shape = 0
    rows_csv = []
    per_class: dict[int, int] = {}
    mismatched = 0
    quota = max(1, -(-max_images // max(1, len(names)))) if max_images > 0 else 0
    folders_split = "train" in present and (has_val or "test" in present)
    download = dest / ".download"
    for index, f in enumerate(files):
        if max_images > 0 and count >= max_images:
            break
        split = SPLITS.get(f["split"].lower(), "train")
        if chosen in FOLDER_TASKS and split == "test":
            if has_val:
                continue
            split = "val"
        local = download / f"{index:04d}.parquet"
        label = f"Baixando o arquivo {index + 1} de {len(files)}"
        emit("stage", message=label)

        def counted(n, label=label):
            seen["bytes"] += n
            if max_images > 0:
                progress(count / max_images, f"{label}: {count} de {max_images} imagens ({_mb(seen['bytes'])} baixados)")
            else:
                progress(seen["bytes"] / total_bytes, f"{label}: {_mb(seen['bytes'])} de {_mb(total_bytes)}")

        if max_images > 0:
            # Com limite: só os pedaços que a conversão lê.
            source = _RemoteFile(f["url"], int(f.get("size") or 0), counted)
        else:
            if not local.is_file():
                _download(f["url"], local, counted)
            else:
                seen["bytes"] += int(f.get("size") or 0)
            source = local
        parquet = pq.ParquetFile(source)
        wanted_columns = [detail["image"], detail.get("column") or detail.get("objects")]
        if chosen in BOX_TASKS:
            wanted_columns += ["width", "height"]  # o tamanho em que as caixas foram feitas
        columns = [c for c in wanted_columns if c in parquet.schema_arrow.names]
        picked = None
        if chosen in FOLDER_TASKS and max_images > 0:
            picked = _picked_rows(parquet, detail["column"], quota, max_images - count, per_class)
        for rows in _rows(parquet, columns, picked):
            if max_images > 0 and count >= max_images:
                break  # o limite chegou: o resto do arquivo nem é lido
            if chosen in BOX_TASKS and fmt is None:
                samples = []
                for row in rows:
                    data, _ = _image_bytes(row[detail["image"]])
                    w, h = Image.open(io.BytesIO(data)).size
                    for obj in _objects_of(row.get(detail["objects"]), detail):
                        samples.append((obj["box"], w, h))
                        if chosen == "keypoints":
                            kpt_count = max(kpt_count, len(_keypoints_of(obj["kpt"], w, h) or []))
                fmt = _box_format(samples)
            for row in rows:
                if max_images > 0 and count >= max_images:
                    break
                if chosen in FOLDER_TASKS and (row.get(detail["column"]) is None or row[detail["column"]] < 0):
                    continue  # sem rótulo (o teste de alguns datasets vem com -1)
                data, ext = _image_bytes(row[detail["image"]])
                if chosen in BOX_TASKS and row.get("width") and row.get("height"):
                    # As caixas foram feitas noutro tamanho: não dá para acertá-las, a imagem fica de fora.
                    if Image.open(io.BytesIO(data)).size != (int(row["width"]), int(row["height"])):
                        mismatched += 1
                        continue
                count += 1
                stem = f"{split}_{count:06d}"
                if chosen in FOLDER_TASKS:
                    k = row[detail["column"]]
                    klass = _safe(names[k] if k < len(names) else str(k))
                    path = (dest / split / klass if folders_split else dest / klass) / (stem + ext)
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(data)
                elif chosen == "multilabel":
                    path = dest / "images" / (stem + ext)
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(data)
                    tags = [names[k] if k < len(names) else str(k) for k in (row.get(detail["column"]) or []) if k is not None and k >= 0]
                    rows_csv.append((path.name, ";".join(tags)))
                else:
                    path = dest / "images" / (stem + ext)
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(data)
                    w, h = Image.open(io.BytesIO(data)).size
                    lines = []
                    for obj in _objects_of(row.get(detail["objects"]), detail):
                        k = obj["cat"]
                        if k is None:
                            continue
                        if isinstance(k, str):
                            if k not in names:
                                names.append(k)
                            k = names.index(k)
                        elif k >= len(names) and not detail.get("names"):
                            names += [str(i) for i in range(len(names), k + 1)]
                        line, state = _object_line(obj, w, h, fmt or "xywh", int(k), chosen, kpt_count)
                        no_shape += state == "no_shape"
                        if line:
                            lines.append(line)
                    label_path = dest / "labels" / (stem + ".txt")
                    label_path.parent.mkdir(parents=True, exist_ok=True)
                    label_path.write_text("\n".join(lines) + ("\n" if lines else ""), encoding="utf-8")
                if count % 25 == 0:
                    fraction = count / max_images if max_images > 0 else seen["bytes"] / total_bytes
                    progress(fraction, f"{label}: {count} imagens gravadas ({_mb(seen['bytes'])} baixados)")
        # No Windows o arquivo aberto não sai: fecha antes de apagar.
        close = getattr(parquet, "close", None)
        if close:
            close()
        local.unlink(missing_ok=True)
    shutil.rmtree(download, ignore_errors=True)
    if count == 0:
        raise RuntimeError("Nenhuma imagem foi gravada.")
    progress(1.0, f"{count} imagens gravadas", force=True)
    if chosen in FOLDER_TASKS:
        if not has_val and (dest / "val").is_dir():
            notes.append("Sem validação no dataset: a divisão de teste virou a validação.")
        base, more = _folders_dir(dest)
        return {"task": chosen, "data": {"dir": str(base)}, "images": count, "class_count": len(names), "classes": names[:50], "notes": notes + more}
    if chosen == "multilabel":
        csv = dest / "rotulos.csv"
        with open(csv, "w", encoding="utf-8", newline="") as out:
            out.write("arquivo,rotulos\n")
            for name, tags in rows_csv:
                out.write(f'{name},"{tags}"\n')
        return {"task": chosen, "data": {"images": str(dest / "images"), "annotations": str(csv)}, "images": count, "class_count": len(names), "classes": names[:50], "notes": notes}
    if chosen == "keypoints" and kpt_count == 0:
        notes.append("Os objetos vieram sem pontos-chave: o projeto ficou como detecção.")
        chosen = "detection"
    if chosen == "keypoints":
        import yaml

        classes = dest / "data.yaml"
        point_names = [f"p{i + 1}" for i in range(kpt_count)]
        classes.write_text(
            yaml.safe_dump({"names": names, "kpt_shape": [kpt_count, 3], "kpt_names": point_names}, allow_unicode=True), encoding="utf-8"
        )
        notes.append(f"{kpt_count} pontos por objeto, com os nomes p1, p2... (renomeie e ligue o esqueleto na aba Anotar).")
    else:
        classes = dest / "classes.txt"
        classes.write_text("\n".join(names) + "\n", encoding="utf-8")
    if no_shape:
        what = "contorno (ficou o da caixa)" if chosen == "segmentation" else "pontos marcados"
        notes.append(f"{no_shape} objeto(s) sem {what}.")
    if fmt == "xyxy":
        notes.append("As caixas vieram como x1, y1, x2, y2 e foram convertidas.")
    if mismatched:
        notes.append(f"{mismatched} imagem(ns) ficaram de fora: o tamanho delas não é o que o dataset diz, e as caixas não batem.")
    return {
        "task": chosen,
        "data": {"format": "yolo", "images": str(dest / "images"), "labels": str(dest / "labels"), "classes": str(classes)},
        "images": count,
        "class_count": len(names),
        "classes": names[:50],
        "notes": notes,
    }


# ---- A entrada ----


def run(job: dict) -> None:
    repo = str(job["repo"]).strip()
    if str(job.get("task") or "") in ("tabular", "forecast", "patterns") or repo.startswith(("openml:", "url:")):
        from .tabhub import run as tables

        tables(job)
        return
    if repo.startswith(("roboflow:", "kaggle:")):
        from .extdata import run as external

        external(job)
        return
    task = str(job.get("task") or "")
    max_images = int(job.get("max_images") or 0)
    emit("stage", message="Lendo o dataset no Hugging Face")
    files = _tree(repo)
    raw, detail = _detect_raw(files, task)
    if job.get("plan"):
        if raw == "coco":
            plan = _plan_coco(repo, detail, max_images, task)
        elif raw == "yolo":
            plan = _plan_yolo(detail, max_images, task)
        elif raw == "folders":
            plan = _plan_folders(detail, max_images, task)
        else:
            plan = _plan_parquet(repo, task, max_images)
        emit("plan", **plan)
        return
    dest = Path(job["dest"])
    dest.mkdir(parents=True, exist_ok=True)
    progress = _Progress()
    if raw == "coco":
        result = _run_coco(repo, dest, detail, max_images, task, progress)
    elif raw == "yolo":
        result = _run_yolo(repo, dest, detail, max_images, task, progress)
    elif raw == "folders":
        result = _run_folders(repo, dest, detail, max_images, task, progress)
    else:
        result = _run_parquet(repo, dest, task, max_images, progress)
    if job.get("source_text"):
        (dest / "FONTE.txt").write_text(str(job["source_text"]), encoding="utf-8")
    emit("done", **result)
