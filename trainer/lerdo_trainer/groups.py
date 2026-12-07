"""A divisão entre treino e validação por grupo: os quadros de um mesmo vídeo, ou o grupo que o
projeto escolher (`split_group` no Avançado): a subpasta (uma pasta por pessoa, lote ou câmera)
ou o começo do nome do arquivo, até o primeiro `_`, `-` ou espaço (`joao_001.jpg`,
`camera3-0812.jpg`).

A importação de vídeos do Lerdo (`video.rs`) grava cada quadro como `<vídeo>__<segundos>s.jpg`.
Quadros vizinhos são quase iguais: se uns caem no treino e outros na validação, a validação mede
memória, não acerto, e o número sai otimista. Aqui os quadros de um vídeo ficam juntos: o vídeo
inteiro vai para o treino ou para a validação.

Imagens do mesmo grupo se parecem (a mesma pessoa, o mesmo lote, o mesmo fundo): separadas, a
validação também sai otimista. Com um grupo só, não há o que separar: vale o sorteio de cada
imagem. Quando nenhum grupo cabe na fração, o menor vai inteiro para a validação.

Sem quadros de vídeo (e sem grupo escolhido), o sorteio é o de antes (mesma semente, mesma ordem): os projetos de imagens
não mudam de resultado.

Quando nenhum vídeo cabe na validação (um vídeo só, ou vídeos grandes demais para a fração), a
validação fica com o trecho final de cada vídeo (pelo tempo), e o quadro logo antes do trecho sai
dos dois lados, como folga.
"""

from __future__ import annotations

import math
import random
import re
from pathlib import Path

_FRAME = re.compile(r"^(?P<video>.+)__(?P<seconds>\d+(?:\.\d+)?)s$")
_PREFIX = re.compile(r"^(?P<prefix>.+?)[_\-\s]")

#: Os grupos possíveis: só os vídeos (o padrão), a subpasta ou o começo do nome.
MODES = ("video", "folder", "prefix")
_mode = "video"


def configure(mode) -> None:
    """O grupo escolhido no projeto (`split_group`); um valor estranho vale o padrão."""
    global _mode
    _mode = mode if mode in MODES else "video"


def mode() -> str:
    return _mode


def frame_of(path) -> tuple[str, float] | None:
    """O vídeo e o instante de um quadro, pelo nome (`None`: não é quadro de vídeo)."""
    match = _FRAME.match(Path(str(path)).stem)
    return (match["video"], float(match["seconds"])) if match else None


def group_of(path) -> str:
    """O grupo da imagem: a subpasta (no modo `folder`), o vídeo (com a pasta), o começo do nome
    (no modo `prefix`) ou a própria imagem."""
    p = Path(str(path))
    if _mode == "folder":
        return str(p.parent)
    frame = frame_of(p)
    if frame:
        return str(p.parent / frame[0])
    if _mode == "prefix":
        match = _PREFIX.match(p.stem)
        if match:
            return str(p.parent / match["prefix"])
    return str(p)


def describe(items, key=lambda x: x) -> str | None:
    """A linha do log sobre a divisão (`None`: o sorteio de cada imagem)."""
    items = list(items)
    count = len({group_of(key(item)) for item in items})
    if _mode == "folder" and 2 <= count < len(items):
        return f"{count} subpasta(s): treino e validação separados por subpasta (as imagens de uma ficam juntas)"
    if _mode == "prefix" and 2 <= count < len(items):
        return f"{count} grupo(s) pelo começo do nome: treino e validação separados por grupo"
    videos = video_count(items, key)
    if videos:
        return f"Quadros de {videos} vídeo(s): treino e validação separados por vídeo (os quadros de um vídeo ficam juntos)"
    return None


def video_count(items, key=lambda x: x) -> int:
    """Quantos vídeos diferentes há entre as imagens."""
    return len({group_of(key(item)) for item in items if frame_of(key(item))})


def split(items, fraction: float, key=lambda x: x, rng: random.Random | None = None, at_least_one: bool = True):
    """(treino, validação). `key` dá o caminho de cada item; `rng`, o sorteio (semente 42 se não
    vier); `at_least_one`: a validação tem pelo menos uma imagem (com 2 ou mais)."""
    items = list(items)
    rng = rng or random.Random(42)
    n = len(items)
    if n < 2:
        return items, []
    target = round(n * fraction)
    if at_least_one:
        target = max(1, target)

    groups: dict[str, list[int]] = {}
    for index, item in enumerate(items):
        groups.setdefault(group_of(key(item)), []).append(index)

    if len(groups) == n or len(groups) < 2:
        # Nenhum grupo (ou um só, que não dá para separar): o sorteio de sempre.
        order = items[:]
        rng.shuffle(order)
        return order[target:], order[:target]

    names = list(groups)
    rng.shuffle(names)
    val: list[int] = []
    taken: set[str] = set()
    # Vídeos inteiros (e imagens soltas) até a fração, sem passar muito dela.
    limit = max(target * 1.5, target + 1)
    for name in names:
        if len(val) >= target:
            break
        members = groups[name]
        if len(val) + len(members) <= limit:
            val += members
            taken.add(name)

    gap: list[int] = []
    missing = target - len(val)
    if missing > target / 2:
        # Nenhum vídeo coube: o fim de cada um vai para a validação.
        is_video = lambda name: all(frame_of(key(items[i])) for i in groups[name])  # noqa: E731
        left = [name for name in names if name not in taken and len(groups[name]) > 2 and is_video(name)]
        frames = sum(len(groups[name]) for name in left)
        if not left and not val:
            # Grupos grandes demais (pessoas, lotes): o menor vai inteiro para a validação.
            smallest = min((name for name in names if name not in taken), key=lambda name: len(groups[name]))
            val += groups[smallest]
        for name in left:
            members = sorted(groups[name], key=lambda i: frame_of(key(items[i]))[1] if frame_of(key(items[i])) else 0.0)
            count = min(len(members) - 2, max(1, math.ceil(len(members) * missing / frames)))
            val += members[-count:]
            gap.append(members[-count - 1])

    chosen = set(val) | set(gap)
    train = [items[i] for i in range(n) if i not in chosen]
    rng.shuffle(train)
    return train, [items[i] for i in val]
