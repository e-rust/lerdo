"""A leitura das imagens da classificação: cada arquivo é aberto uma vez só, no começo do treino,
por vários processos ao mesmo tempo, e fica na memória (na da GPU, se couber).

- treino: a imagem reduzida até o lado maior ter `WORK_SCALE` vezes a entrada do modelo (as
  cópias e as cores são feitas depois, a cada época, em `gpuaug.py`);
- validação: a imagem já no letterbox da entrada, a mesma conta do ONNX (`letterbox.py`).

Só PIL e numpy aqui: no Windows cada processo nasce do zero (spawn), e importar o PyTorch em
cada um custaria segundos.
"""

import numpy as np
from PIL import Image

from .letterbox import letterbox

Image.MAX_IMAGE_PIXELS = None

#: O lado maior das imagens de treino guardadas, em vezes a entrada do modelo: sobra resolução
#: para o giro e os filtros, e o letterbox reduz no fim.
WORK_SCALE = 2


def load_train(args: tuple[str, int]) -> tuple[np.ndarray, int]:
    """A imagem reduzida (uint8, altura × largura × 3) e o lado maior do arquivo."""
    path, side = args
    with Image.open(path) as im:
        full = max(im.size)
        if full > side:
            im.draft("RGB", (side, side))  # no JPEG, a leitura já sai reduzida
        image = im.convert("RGB")
    w, h = image.size
    if max(w, h) > side:
        scale = side / max(w, h)
        image = image.resize((max(1, round(w * scale)), max(1, round(h * scale))), Image.BICUBIC,
                             reducing_gap=3.0)
    return np.array(image, dtype=np.uint8), full


def load_val(args: tuple[str, int]) -> np.ndarray:
    """A imagem no letterbox da entrada (uint8, lado × lado × 3), como o ONNX a recebe."""
    path, size = args
    with Image.open(path) as im:
        image = im.convert("RGB")
    return np.array(letterbox(image, size)[0], dtype=np.uint8)


def load(task: tuple[str, str, int]):
    """Uma tarefa da leitura: `("train", arquivo, lado)` ou `("val", arquivo, lado)`."""
    kind, path, side = task
    return load_train((path, side)) if kind == "train" else load_val((path, side))


def stream(fn, tasks: list, workers: int):
    """`fn` em cada tarefa, com `workers` processos, um resultado por vez e na ordem das tarefas."""
    if workers <= 1 or len(tasks) < 2:
        yield from map(fn, tasks)
        return
    import multiprocessing as mp

    with mp.get_context("spawn").Pool(min(workers, len(tasks))) as pool:
        yield from pool.imap(fn, tasks, chunksize=2)
