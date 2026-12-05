"""O peso base (o modelo pré-treinado de onde o treino parte), nesta ordem:

1. o arquivo em `base_models` (a pasta `models/base` do repositório ou ao lado do executável), em
   `models_cache` (o que já foi baixado do GitHub) ou no cache da biblioteca;
2. a fonte padrão da biblioteca (Hugging Face no timm, Roboflow no RF-DETR);
3. a pasta `models/base` do repositório do Lerdo no GitHub, se a fonte padrão falhar ou demorar.
"""

import os
import ssl
import threading
import urllib.error
import urllib.request
from pathlib import Path

from .events import Throttle, emit

REPO_URL = "https://github.com/e-rust/lerdo/raw/main/models/base/"
#: Menor que isto não é um modelo: é o ponteiro do Git LFS (um clone sem o `git lfs pull`).
MIN_BYTES = 10_000
#: Quantos segundos esperar a fonte padrão responder antes de ir ao GitHub.
WAIT = 15


def load(job: dict, name: str, url: str, cached, create):
    """O modelo de `create(caminho)`; com `None`, a biblioteca baixa o peso da fonte padrão dela.

    `url`: o arquivo na fonte padrão. `cached`: onde a biblioteca guarda o que já baixou."""
    folders = [job.get("base_models"), job.get("models_cache")]
    for path in [Path(f) / name for f in folders if f] + [Path(cached) if isinstance(cached, (str, Path)) else None]:
        if path is not None and path.is_file() and path.stat().st_size > MIN_BYTES:
            emit("stage", stage="prepare", message=f"Peso base: {name} (local)")
            return create(path)
    emit("stage", stage="prepare", message=f"Baixando o peso base: {name}")
    default_error = _unreachable(url)
    if default_error is None:
        try:
            return create(None)
        except Exception as exc:
            default_error = exc
    print(f"A fonte padrão do peso base falhou: {default_error}", flush=True)
    try:
        path = _download(name, Path(job.get("models_cache") or Path.home() / ".lerdo" / "models"))
    except urllib.error.HTTPError as exc:
        reason = "o arquivo não está lá" if exc.code == 404 else str(exc)
    except OSError as exc:
        reason = str(exc)
    else:
        return create(path)
    raise RuntimeError(f"Não foi possível baixar o peso base {name}. Confira a internet e tente de novo.\n"
                       f"Fonte padrão: {default_error}\nGitHub do Lerdo: {reason}")


def _unreachable(url: str):
    """O motivo de a fonte padrão não servir (`None`: ela respondeu), em no máximo `WAIT` segundos.

    As bibliotecas insistem por mais de um minuto; e o `timeout` da conexão vale por tentativa,
    por isso a thread."""
    result = [f"não respondeu em {WAIT} segundos"]

    def probe():
        try:
            request = urllib.request.Request(url, method="HEAD")
            with urllib.request.urlopen(request, timeout=WAIT, context=_context()):
                result[0] = None
        except OSError as exc:
            result[0] = exc

    thread = threading.Thread(target=probe, daemon=True)
    thread.start()
    thread.join(WAIT)
    return result[0]


def _context() -> ssl.SSLContext:
    context = ssl.create_default_context()
    try:
        import certifi

        context.load_verify_locations(certifi.where())
    except ImportError:
        pass
    return context


def _download(name: str, folder: Path) -> Path:
    emit("stage", stage="prepare", message=f"Baixando {name} do GitHub do Lerdo")
    folder.mkdir(parents=True, exist_ok=True)
    path, part, throttle = folder / name, folder / f"{name}.part", Throttle()
    try:
        with urllib.request.urlopen(REPO_URL + name, timeout=30, context=_context()) as response, part.open("wb") as file:
            total, done = int(response.headers.get("Content-Length") or 0), 0
            while chunk := response.read(1 << 20):
                done += file.write(chunk)
                if total and throttle.ready():
                    emit("stage", stage="prepare",
                         message=f"Baixando {name} do GitHub do Lerdo: {done * 100 // total}% de {total / 1e6:.0f} MB")
        if done < max(total, MIN_BYTES):
            raise OSError(f"o download parou em {done} de {total} bytes")
        os.replace(part, path)
    finally:
        part.unlink(missing_ok=True)
    return path
