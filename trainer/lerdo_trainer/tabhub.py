"""O comando `dataset` para as tarefas de tabela (Tabela, Série no tempo, Padrões).

Uma tabela vira um arquivo só na pasta do dataset; o projeto aponta para ele, com a coluna a
prever (ou só para medir, nos padrões) já escolhida quando a fonte diz qual é.

O `repo` do job diz a fonte:
- `openml:<id>` (ou `openml:<nome>/<id>`): o parquet do OpenML (sem chave); a coluna a prever é a
  `default_target_attribute` do dataset;
- `url:<endereço>[#coluna]`: um CSV, parquet, Excel ou zip com um deles (as bases conhecidas); a
  coluna depois do `#` é a resposta;
- `kaggle:autor/nome`: o zip do Kaggle (a entrada vem como no `extdata`); fica o maior arquivo de
  tabela de dentro;
- `autor/nome`: o Hugging Face, pelos parquets que ele mesmo converte (o treino, ou a primeira
  divisão, juntando as partes num arquivo só).

O plano diz `source` (`table`), `task`, `bytes`, `rows` e `columns` (quando a fonte diz) e as
notas; o `done`, `data` (`file`, `target`), `rows` e `columns`.
"""

from __future__ import annotations

import json
import re
import shutil
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path, PurePosixPath

from . import hubdata
from .events import emit

TABLE_TASKS = {"tabular", "forecast", "patterns"}
OPENML_API = "https://www.openml.org/api/v1/json"
TABLE_EXT = (".parquet", ".pq", ".csv", ".tsv", ".xlsx", ".xls", ".txt", ".data")
HEADERS = {"User-Agent": "lerdo-dataset"}


def _get(url: str, what: str) -> dict:
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=60) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        raise RuntimeError(f"{what}: o servidor respondeu {e.code}.") from None
    except urllib.error.URLError as e:
        raise RuntimeError(f"{what}: sem conexão ({e.reason}).") from None


def _size(url: str) -> int:
    """O tamanho pelo cabeçalho (0: o servidor não diz)."""
    try:
        request = urllib.request.Request(url, headers=HEADERS, method="HEAD")
        with urllib.request.urlopen(request, timeout=30) as r:
            return int(r.headers.get("Content-Length") or 0)
    except (urllib.error.URLError, ValueError, OSError):
        return 0


def _fetch(url: str, path: Path, what: str, total: int = 0) -> None:
    """Baixa com o andamento (o mesmo do Kaggle e do Roboflow)."""
    from .extdata import _download

    _download(url, path, what, None, total)


# ---- As fontes ----


def _openml_id(repo: str) -> str:
    ref = repo.removeprefix("openml:").strip("/")
    did = ref.rsplit("/", 1)[-1]
    if not did.isdigit():
        raise RuntimeError("O dataset do OpenML é openml:<número> (o número da página do dataset).")
    return did


def _openml(repo: str) -> dict:
    did = _openml_id(repo)
    info = _get(f"{OPENML_API}/data/{did}", f"OpenML {did}").get("data_set_description") or {}
    url = info.get("parquet_url") or ""
    if not url:
        raise RuntimeError(f"O OpenML não tem o parquet do dataset {did}.")
    rows = columns = 0
    try:
        qualities = _get(f"{OPENML_API}/data/qualities/{did}", f"OpenML {did}")
        for q in qualities.get("data_qualities", {}).get("quality", []):
            if q.get("name") == "NumberOfInstances":
                rows = int(float(q.get("value") or 0))
            elif q.get("name") == "NumberOfFeatures":
                columns = int(float(q.get("value") or 0))
    except (RuntimeError, ValueError):
        pass
    target = str(info.get("default_target_attribute") or "").split(",")[0].strip()
    name = re.sub(r"[^\w.-]+", "_", str(info.get("name") or f"openml_{did}"))
    return {"url": url, "file": f"{name}.parquet", "target": target, "rows": rows, "columns": columns}


def _url(repo: str) -> dict:
    url, _, target = repo.removeprefix("url:").partition("#")
    name = PurePosixPath(urllib.parse.unquote(urllib.parse.urlparse(url).path)).name or "tabela.csv"
    return {"url": url, "file": re.sub(r"[^\w.+-]+", "_", name), "target": target.strip(), "rows": 0, "columns": 0}


def _hf_files(repo: str) -> list[dict]:
    """Os parquets de uma divisão só (o treino, se houver), da configuração padrão."""
    _config, _features, files, _splits = hubdata._viewer(repo)
    files = hubdata._order(files)
    split = files[0]["split"]
    return [f for f in files if f["split"] == split]


def _table_in(files: list[tuple[str, int]]) -> str | None:
    """O maior arquivo de tabela de um zip extraído."""
    tables = [(p, n) for p, n in files if PurePosixPath(p).suffix.lower() in TABLE_EXT and not PurePosixPath(p).name.startswith(".")]
    return max(tables, key=lambda t: t[1])[0] if tables else None


# ---- O plano e o download ----


def _plan(job: dict) -> dict:
    repo = str(job["repo"]).strip()
    task = str(job.get("task") or "tabular")
    notes: list[str] = []
    rows = columns = 0
    if repo.startswith("openml:"):
        emit("stage", message="Lendo o dataset no OpenML")
        info = _openml(repo)
        size, rows, columns = _size(info["url"]), info["rows"], info["columns"]
        if info["target"]:
            notes.append(f'A coluna a prever sugerida pelo OpenML é "{info["target"]}" (dá para trocar na aba Dados).')
        notes.append("O OpenML às vezes troca os nomes das colunas (V1, V2...): confira na aba Dados.")
    elif repo.startswith("url:"):
        emit("stage", message="Conferindo o arquivo")
        info = _url(repo)
        size = _size(info["url"])
        if info["target"]:
            notes.append(f'A coluna a prever é "{info["target"]}".')
    elif repo.startswith("kaggle:"):
        from . import extdata

        emit("stage", message="Lendo o dataset no Kaggle")
        size = extdata._kaggle_size(extdata._kaggle_ref(repo), extdata._kaggle_auth())
        notes.append("O Kaggle baixa o zip inteiro; fica o maior arquivo de tabela de dentro (CSV, Excel ou parquet).")
    else:
        emit("stage", message="Lendo o dataset no Hugging Face")
        files = _hf_files(repo)
        size = sum(int(f.get("size") or 0) for f in files)
        notes.append(f'Vem a divisão "{files[0]["split"]}" do Hugging Face, num parquet só.')
    if task == "forecast":
        notes.append("Na aba Dados, escolha a coluna da data e a da série, se houver várias.")
    elif task == "patterns":
        notes.append("Nos padrões, a coluna sugerida fica só para medir (fora do treino); escolha (nenhuma) se não quiser medir.")
    return {
        "source": "table",
        "task": task,
        "bytes": size,
        "chunk_bytes": size,
        "files": 1,
        "images": 0,
        "rows": rows,
        "columns": columns,
        "classes": [],
        "class_count": 0,
        "notes": notes,
    }


def _download(job: dict, dest: Path) -> tuple[Path, str]:
    repo = str(job["repo"]).strip()
    if repo.startswith(("openml:", "url:")):
        info = _openml(repo) if repo.startswith("openml:") else _url(repo)
        path = dest / info["file"]
        _fetch(info["url"], path, "Baixando a tabela", _size(info["url"]))
        if path.suffix.lower() == ".zip":
            return _from_zip(path, dest), info["target"]
        return path, info["target"]
    if repo.startswith("kaggle:"):
        from . import extdata

        archive = dest / ".download.zip"
        extdata._kaggle_zip(job, archive)
        return _from_zip(archive, dest), ""
    files = _hf_files(repo)
    total = sum(int(f.get("size") or 0) for f in files)
    parts = []
    done = 0
    progress = hubdata._Progress()
    for i, f in enumerate(files):
        part = dest / ".parts" / f"{i:04d}.parquet"

        def on_bytes(n: int) -> None:
            nonlocal done
            done += n
            progress(done / total if total else 0.0, f"Baixando a tabela: {hubdata._mb(done)} de {hubdata._mb(total)}")

        hubdata._download(f["url"], part, on_bytes)
        parts.append(part)
    name = re.sub(r"[^\w.-]+", "_", repo.rsplit("/", 1)[-1]) or "tabela"
    path = dest / f"{name}.parquet"
    if len(parts) == 1:
        parts[0].replace(path)
    else:
        import pyarrow.parquet as pq
        import pyarrow as pa

        emit("stage", message="Juntando as partes")
        pq.write_table(pa.concat_tables([pq.read_table(p) for p in parts], promote_options="default"), path)
    shutil.rmtree(dest / ".parts", ignore_errors=True)
    return path, ""


def _from_zip(archive: Path, dest: Path) -> Path:
    from . import extdata

    extracted = dest / ".extract"
    shutil.rmtree(extracted, ignore_errors=True)
    try:
        files = extdata._extract(archive, extracted)
        inner = _table_in(files)
        if inner is None:
            kinds = sorted({PurePosixPath(p).suffix.lower() for p, _ in files if PurePosixPath(p).suffix})[:12]
            raise RuntimeError(f"O zip não tem uma tabela (CSV, Excel ou parquet). Tipos de arquivo dentro: {', '.join(kinds) or 'nenhum'}.")
        path = dest / re.sub(r"[^\w.+-]+", "_", PurePosixPath(inner).name)
        shutil.move(str(extracted / inner), path)
        return path
    finally:
        archive.unlink(missing_ok=True)
        Path(str(archive) + ".part").unlink(missing_ok=True)
        shutil.rmtree(extracted, ignore_errors=True)


def _shape(path: Path) -> tuple[int, int]:
    """As linhas e as colunas do arquivo baixado (para o aviso no fim)."""
    try:
        if path.suffix.lower() in (".parquet", ".pq"):
            import pyarrow.parquet as pq

            meta = pq.ParquetFile(path).metadata
            return meta.num_rows, meta.num_columns
        from .tabdata import read_table

        data = read_table({"path": str(path)})
        return len(data), len(data.columns)
    except Exception:  # noqa: BLE001 - só o aviso: o projeto lê de novo
        return 0, 0


def run(job: dict) -> None:
    if job.get("plan"):
        emit("plan", **_plan(job))
        return
    dest = Path(job["dest"])
    dest.mkdir(parents=True, exist_ok=True)
    path, target = _download(job, dest)
    if job.get("source_text"):
        (dest / "FONTE.txt").write_text(str(job["source_text"]), encoding="utf-8")
    rows, columns = _shape(path)
    if rows and target and path.suffix.lower() in (".parquet", ".pq"):
        import pyarrow.parquet as pq

        if target not in pq.ParquetFile(path).schema.names:
            target = ""
    emit(
        "done",
        task=str(job.get("task") or "tabular"),
        data={"file": str(path), "target": target},
        rows=rows,
        columns=columns,
        images=0,
        class_count=0,
        notes=[],
    )
