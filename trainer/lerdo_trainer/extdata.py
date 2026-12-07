"""Os datasets do Roboflow Universe e do Kaggle: baixa o zip, extrai e converte como o `hubdata`.

O `repo` do job diz a fonte:
- `roboflow:espaco/projeto/versao`: a versão exportada pelo Roboflow (YOLOv8 nas tarefas de
  caixas, contornos e pontos; uma pasta por classe na classificação). A chave vem do Lerdo em
  `LERDO_ROBOFLOW_KEY`;
- `kaggle:autor/nome`: o zip do dataset inteiro. A entrada vem em `LERDO_KAGGLE_AUTH` (o
  cabeçalho `Authorization` pronto: Bearer do token novo ou Basic do kaggle.json).

O plano não baixa nada: o Roboflow diz as imagens e as classes da versão; o Kaggle, o tamanho.
Ao baixar, o zip é extraído em `dest/.extract` e os mesmos conversores do Hugging Face (COCO,
YOLO, uma pasta por classe) leem dali, copiando em vez de baixar (`hubdata.LOCAL`).
"""

from __future__ import annotations

import json
import os
import shutil
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path, PurePosixPath

from . import hubdata
from .events import emit

ROBOFLOW_API = "https://api.roboflow.com"
KAGGLE_API = "https://www.kaggle.com/api/v1"
HEADERS = {"User-Agent": "lerdo-dataset"}

#: O tipo do projeto no Roboflow → a tarefa do Lerdo.
ROBOFLOW_TASKS = {
    "object-detection": "detection",
    "instance-segmentation": "segmentation",
    "keypoint-detection": "keypoints",
    "classification": "classification",
    "single-label-classification": "classification",
}
#: Sem o tamanho na API do Roboflow: uma estimativa por imagem (as exportações são JPEG ~640 px).
ROBOFLOW_BYTES_PER_IMAGE = 60_000


def _request(url: str, auth: str | None = None) -> urllib.request.Request:
    request = urllib.request.Request(url, headers=HEADERS)
    if auth:
        # Só para o próprio site: o redirecionamento para o armazenamento vai sem a chave.
        request.add_unredirected_header("Authorization", auth)
    return request


def _get_json(url: str, what: str, auth: str | None = None, hide: str = "") -> dict:
    try:
        with urllib.request.urlopen(_request(url, auth), timeout=60) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        body = e.read().decode("utf-8", "replace")[:300]
        if hide:
            body = body.replace(hide, "***")
        if e.code in (401, 403):
            raise RuntimeError(f"{what}: a chave foi recusada ou a conta não tem acesso (confira em Chaves de acesso).") from None
        if e.code == 404:
            raise RuntimeError(f"{what}: não encontrado.") from None
        raise RuntimeError(f"{what}: o servidor respondeu {e.code}. {body}") from None
    except urllib.error.URLError as e:
        raise RuntimeError(f"{what}: sem conexão ({e.reason}).") from None


def _download(url: str, path: Path, what: str, auth: str | None = None, total: int = 0):
    """Baixa o zip para `path` (por um `.part`), com o andamento."""
    progress = hubdata._Progress()
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".part")
    done = 0
    try:
        with urllib.request.urlopen(_request(url, auth), timeout=120) as r, open(tmp, "wb") as f:
            total = int(r.headers.get("Content-Length") or 0) or total
            while True:
                chunk = r.read(1 << 20)
                if not chunk:
                    break
                f.write(chunk)
                done += len(chunk)
                size = f" de {hubdata._mb(total)}" if total else ""
                progress(done / total if total else 0.0, f"{what}: {hubdata._mb(done)}{size}")
    except urllib.error.HTTPError as e:
        tmp.unlink(missing_ok=True)
        if e.code in (401, 403):
            raise RuntimeError(f"{what}: a chave foi recusada ou é preciso aceitar as regras do dataset na página.") from None
        raise RuntimeError(f"{what}: o servidor respondeu {e.code}.") from None
    except urllib.error.URLError as e:
        tmp.unlink(missing_ok=True)
        raise RuntimeError(f"{what}: sem conexão ({e.reason}).") from None
    tmp.replace(path)
    progress(1.0, f"{what}: {hubdata._mb(done)}", force=True)


def _extract(archive: Path, into: Path) -> list[tuple[str, int]]:
    """Extrai o zip (sem deixar nada sair da pasta) e devolve os arquivos (caminho, tamanho)."""
    emit("stage", message="Extraindo o zip")
    if not zipfile.is_zipfile(archive):
        raise RuntimeError("O arquivo baixado não é um zip.")
    root = into.resolve()
    with zipfile.ZipFile(archive) as z:
        for info in z.infolist():
            target = (into / info.filename).resolve()
            if root != target and root not in target.parents:
                raise RuntimeError(f"O zip tem um caminho que sai da pasta: {info.filename}")
        z.extractall(into)
    files = []
    for path in into.rglob("*"):
        if path.is_file():
            files.append((path.relative_to(into).as_posix(), path.stat().st_size))
    return files


# ---- Roboflow ----


def _roboflow_parts(repo: str) -> tuple[str, str, str]:
    parts = repo.removeprefix("roboflow:").strip("/").split("/")
    if len(parts) != 3 or not all(parts):
        raise RuntimeError("O dataset do Roboflow é espaco/projeto/versao.")
    return parts[0], parts[1], parts[2]


def _roboflow_key() -> str:
    key = (os.environ.get("LERDO_ROBOFLOW_KEY") or "").strip()
    if not key:
        raise RuntimeError("Grave a chave da API do Roboflow em Chaves de acesso (Datasets).")
    return key


def _roboflow_info(repo: str) -> tuple[dict, str]:
    ws, proj, ver = _roboflow_parts(repo)
    key = _roboflow_key()
    url = f"{ROBOFLOW_API}/{ws}/{proj}/{ver}?" + urllib.parse.urlencode({"api_key": key})
    return _get_json(url, f"Roboflow {ws}/{proj}/{ver}", hide=key), key


def _roboflow_task(info: dict, task: str) -> str:
    kind = str((info.get("project") or {}).get("type") or "")
    found = ROBOFLOW_TASKS.get(kind, "detection")
    if task and task != found and not (found == "segmentation" and task == "detection"):
        return found
    return task or found


def _roboflow_plan(job: dict) -> dict:
    task = str(job.get("task") or "")
    info, _ = _roboflow_info(str(job["repo"]))
    project, version = info.get("project") or {}, info.get("version") or {}
    chosen = _roboflow_task(info, task)
    classes = project.get("classes") or version.get("classes") or {}
    names = sorted(classes) if isinstance(classes, dict) else [str(c) for c in classes]
    images = int(version.get("images") or project.get("images") or 0)
    max_images = int(job.get("max_images") or 0)
    notes = [f"Tamanho estimado (~{ROBOFLOW_BYTES_PER_IMAGE // 1000} KB por imagem): o Roboflow não diz o do zip."]
    if task and chosen != task:
        notes.append(f"O projeto do Roboflow é de {chosen}: o projeto do Lerdo fica assim.")
    if max_images:
        notes.append("O Roboflow exporta a versão inteira: o zip vem todo e o limite vale para o que entra no projeto.")
    bytes_ = images * ROBOFLOW_BYTES_PER_IMAGE
    return {
        "source": "zip-folders" if chosen == "classification" else "zip-yolo",
        "task": chosen,
        "bytes": bytes_,
        "chunk_bytes": bytes_,
        "files": images,
        "images": images,
        "classes": names[:50],
        "class_count": len(names),
        "notes": notes,
    }


def _roboflow_zip(job: dict, archive: Path) -> str:
    repo = str(job["repo"])
    info, key = _roboflow_info(repo)
    task = _roboflow_task(info, str(job.get("task") or ""))
    ws, proj, ver = _roboflow_parts(repo)
    fmt = "folder" if task == "classification" else "yolov8"
    url = f"{ROBOFLOW_API}/{ws}/{proj}/{ver}/{fmt}?" + urllib.parse.urlencode({"api_key": key})
    emit("stage", message=f"Pedindo a exportação {fmt} ao Roboflow")
    started = time.monotonic()
    while True:
        answer = _get_json(url, f"Roboflow {ws}/{proj}/{ver}", hide=key)
        link = (answer.get("export") or {}).get("link")
        if link:
            break
        if time.monotonic() - started > 900:
            raise RuntimeError("O Roboflow não terminou a exportação em 15 minutos: tente de novo mais tarde.")
        emit("stage", message=f"O Roboflow está gerando a exportação ({int(time.monotonic() - started)} s)...")
        time.sleep(4)
    _download(link, archive, "Baixando o zip do Roboflow")
    return task


# ---- Kaggle ----


def _kaggle_ref(repo: str) -> str:
    ref = repo.removeprefix("kaggle:").strip("/")
    if ref.count("/") != 1:
        raise RuntimeError("O dataset do Kaggle é autor/nome.")
    return ref


def _kaggle_auth() -> str:
    auth = (os.environ.get("LERDO_KAGGLE_AUTH") or "").strip()
    if not auth:
        raise RuntimeError("Grave a entrada do Kaggle (o token ou o usuario:chave) em Chaves de acesso (Datasets).")
    return auth


def _kaggle_size(ref: str, auth: str) -> int:
    try:
        info = _get_json(f"{KAGGLE_API}/datasets/view/{ref}", f"Kaggle {ref}", auth)
    except RuntimeError:
        return 0
    return int(info.get("totalBytes") or 0)


def _kaggle_plan(job: dict) -> dict:
    ref = _kaggle_ref(str(job["repo"]))
    size = _kaggle_size(ref, _kaggle_auth())
    task = str(job.get("task") or "") or "detection"
    return {
        "source": "zip",
        "task": task,
        "bytes": size,
        "chunk_bytes": size,
        "files": 0,
        "images": 0,
        "classes": [],
        "class_count": 0,
        "notes": [
            "O Kaggle baixa o dataset inteiro num zip; o formato (COCO, YOLO ou uma pasta por classe) "
            "é visto depois de extrair, e o limite de imagens vale para o que entra no projeto.",
        ],
    }


def _kaggle_zip(job: dict, archive: Path) -> str:
    ref = _kaggle_ref(str(job["repo"]))
    auth = _kaggle_auth()
    size = _kaggle_size(ref, auth)
    _download(f"{KAGGLE_API}/datasets/download/{ref}", archive, "Baixando o zip do Kaggle", auth, size)
    return str(job.get("task") or "")


# ---- A entrada ----


def run(job: dict) -> None:
    repo = str(job["repo"]).strip()
    roboflow = repo.startswith("roboflow:")
    if job.get("plan"):
        emit("stage", message="Lendo o dataset no Roboflow" if roboflow else "Lendo o dataset no Kaggle")
        emit("plan", **(_roboflow_plan(job) if roboflow else _kaggle_plan(job)))
        return
    dest = Path(job["dest"])
    dest.mkdir(parents=True, exist_ok=True)
    archive = dest / ".download.zip"
    extracted = dest / ".extract"
    try:
        task = _roboflow_zip(job, archive) if roboflow else _kaggle_zip(job, archive)
        shutil.rmtree(extracted, ignore_errors=True)
        files = _extract(archive, extracted)
        archive.unlink(missing_ok=True)
        raw, detail = hubdata._detect_raw(files, task)
        if raw is None:
            kinds = sorted({PurePosixPath(p).suffix.lower() for p, _ in files if PurePosixPath(p).suffix})[:12]
            raise RuntimeError(
                "O zip não tem imagens num formato que o Lerdo leia (COCO, YOLO ou uma pasta por classe). "
                f"Tipos de arquivo dentro: {', '.join(kinds) or 'nenhum'}."
            )
        max_images = int(job.get("max_images") or 0)
        progress = hubdata._Progress()
        hubdata.LOCAL["root"] = extracted
        emit("stage", message=f"Montando o projeto ({raw})")
        try:
            if raw == "coco":
                result = hubdata._run_coco(repo, dest, detail, max_images, task, progress)
            elif raw == "yolo":
                result = hubdata._run_yolo(repo, dest, detail, max_images, task, progress)
            else:
                result = hubdata._run_folders(repo, dest, detail, max_images, task, progress)
        finally:
            hubdata.LOCAL["root"] = None
    finally:
        archive.unlink(missing_ok=True)
        Path(str(archive) + ".part").unlink(missing_ok=True)
        shutil.rmtree(extracted, ignore_errors=True)
    if job.get("source_text"):
        (dest / "FONTE.txt").write_text(str(job["source_text"]), encoding="utf-8")
    emit("done", **result)
