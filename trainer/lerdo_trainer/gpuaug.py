"""As cópias, as cores, o espelho e o letterbox do treino de classificação feitos no lote inteiro
de uma vez, na GPU quando houver: o processador só lê os arquivos uma vez (veja `imgcache.py`) e
quase não trabalha durante o treino.

As imagens de treino ficam num bloco só, `[n, 3, L, L]` em uint8 (`L`: o lado guardado), cada
uma no canto de cima à esquerda do seu quadrado, com a borda repetida no resto (`Bank`). Um lote:

1. os filtros de cor de cada receita (`augment.py`: brilho, contraste, saturação, matiz, gama,
   preto e branco, desfoque, nitidez, ruído e JPEG), um grupo por receita;
2. o giro, os espelhos (os da receita e, na variação padrão, metade das imagens na horizontal) e o letterbox numa amostragem só (`grid_sample`) para o lote
   inteiro, com os cantos do giro na cor `fill` e as faixas em cinza; amostra no dobro do lado
   e reduz pela média de 2×2, para não serrilhar;
3. brilho, contraste e saturação sorteados por imagem (o `ColorJitter(0.2, 0.2, 0.2)`), com a
   variação padrão ligada, e a normalização.

As diferenças para a versão em PIL (o resultado é o mesmo efeito, não os mesmos pixels):
- o recorte sorteia um pedaço a cada uso e sai na amostragem, depois dos filtros de cor;
- tudo na imagem já reduzida (o lado maior `imgcache.WORK_SCALE` vezes a entrada do modelo); o
  desfoque e a nitidez, que são em pixels, levam o raio para essa escala a partir da prévia da
  aba Cópias (`augment.PREVIEW_PX`), então o efeito fica como o da prévia;
- as cores e o JPEG vêm antes do giro (no PIL, depois): os cantos do giro ficam com a cor
  `fill` pura;
- o giro e a redução são bilineares com a média de 2×2 (no PIL, bicúbica);
- o ColorJitter sorteia a ordem das três cores por imagem; aqui, por lote.
"""

import gc
import io
import math
import os
import random
import shutil
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import torch
import torch.nn.functional as nnf
from PIL import Image
from torchvision.transforms.v2 import functional as F

from .augment import crop_box, parse_color
from .letterbox import PAD_GRAY
from .perf import side_queue

#: A força das cores sorteadas em cada imagem, com a variação padrão (o `ColorJitter(0.2, 0.2, 0.2)`).
JITTER = 0.2
#: Os filtros que mexem nos pixels (e não na geometria).
COLOR_KEYS = ("brightness", "contrast", "saturation", "hue", "gray", "blur", "sharpen", "noise", "jpeg")

_THREADS = ThreadPoolExecutor(max(2, min(8, (os.cpu_count() or 4) // 2)))


def to_device(tensor: torch.Tensor, device) -> torch.Tensor:
    """O tensor da CPU no aparelho sem esperar (pela memória fixa, a "pinned")."""
    if tensor.is_cuda or not side_queue(device):
        return tensor.to(device)
    return tensor.pin_memory().to(device, non_blocking=True)


class Bank:
    """As imagens uint8 num bloco só, `[n, 3, side, side]`: na GPU, na memória ou num arquivo
    temporário (`path`), conforme `place`. Entram uma a uma (`put`), sem uma segunda cópia."""

    def __init__(self, n: int, side: int, place: str, path, device):
        self.path = path if place == "disk" else None
        shape = (n, 3, side, side)
        if place == "disk":
            free = shutil.disk_usage(path.parent).free
            need = n * 3 * side * side
            if need > free:
                raise ValueError(f"As imagens do treino pedem {need / 1024 ** 3:.0f} GB livres no disco (há {free / 1024 ** 3:.0f}).")
            self.data = torch.from_numpy(np.memmap(path, dtype=np.uint8, mode="w+", shape=shape))
        else:
            self.data = torch.empty(shape, dtype=torch.uint8, device=device if place == "gpu" else "cpu")
        self.sizes = torch.empty((n, 2), dtype=torch.long)  # altura e largura de cada uma, na CPU

    def put(self, k: int, image) -> None:
        """A imagem (numpy, altura × largura × 3) no canto de cima à esquerda, com a borda repetida
        no resto (o desfoque não puxa preto para dentro)."""
        h, w, _ = image.shape
        side = self.data.shape[-1]
        self.sizes[k, 0], self.sizes[k, 1] = h, w
        if h < side or w < side:
            image = np.pad(image, ((0, side - h), (0, side - w), (0, 0)), mode="edge")
        self.data[k] = torch.from_numpy(np.ascontiguousarray(image.transpose(2, 0, 1)))

    def close(self) -> None:
        self.data = None
        if self.path is not None:
            gc.collect()  # o Windows só apaga o arquivo sem o mapa dele
            try:
                self.path.unlink(missing_ok=True)
            except OSError:
                pass


def _gray(x: torch.Tensor) -> torch.Tensor:
    """O cinza (ITU-R 601, o do PIL e do torchvision) de um lote [n, 3, a, l] → [n, 1, a, l]."""
    return 0.299 * x[:, 0:1] + 0.587 * x[:, 1:2] + 0.114 * x[:, 2:3]


def _region(sizes: torch.Tensor, side: int, device) -> torch.Tensor:
    """A máscara [n, 1, side, side] de onde cada imagem está no bloco (canto de cima à esquerda)."""
    hw = to_device(sizes, device).view(-1, 2, 1, 1)
    ys = torch.arange(side, device=device).view(1, side, 1)
    xs = torch.arange(side, device=device).view(1, 1, side)
    return ((ys < hw[:, 0]) & (xs < hw[:, 1])).unsqueeze(1)


def _blur(x: torch.Tensor, sigma: float) -> torch.Tensor:
    if sigma < 0.05:
        return x
    kernel = 2 * math.ceil(3 * sigma) + 1
    side = min(x.shape[-2:])
    if kernel >= side:  # o reflexo da borda pede o núcleo menor que a imagem
        kernel = side - 1 if side % 2 == 0 else side - 2
    if kernel < 3:
        return x
    return F.gaussian_blur(x, [kernel, kernel], [sigma, sigma])


def _jpeg_one(pixels, quality: int):
    buffer = io.BytesIO()
    Image.fromarray(pixels).save(buffer, "JPEG", quality=quality)
    buffer.seek(0)
    return np.asarray(Image.open(buffer).convert("RGB"))


def _jpeg(x: torch.Tensor, sizes: torch.Tensor, quality: int) -> torch.Tensor:
    """O grupo comprimido e lido de volta em JPEG, na CPU (as imagens já estão reduzidas), pelo
    PIL em várias threads (ele solta o GIL). Não pelo torchvision: o do ROCm vem sem JPEG, e o
    nvJPEG da GPU gravava em memória que o PyTorch já tinha dado a outro tensor.
    """
    pixels = (x * 255).round().clamp(0, 255).to(torch.uint8)
    if pixels.is_cuda and not side_queue(pixels.device):
        pixels = pixels.cpu()
    elif pixels.is_cuda:
        # Cópia assíncrona e espera pelo evento: o `.cpu()` esperaria a GPU segurando o GIL, e o
        # laço do treino, na outra thread, ficaria parado junto.
        host = torch.empty(pixels.shape, dtype=torch.uint8, pin_memory=True)
        host.copy_(pixels, non_blocking=True)
        done = torch.cuda.Event()
        done.record()
        done.synchronize()
        pixels = host
    out = pixels.clone()
    quality = max(1, min(100, int(quality)))
    sides = sizes.tolist()
    crops = [pixels[k, :, :h, :w].permute(1, 2, 0).contiguous().numpy() for k, (h, w) in enumerate(sides)]
    for k, back in enumerate(_THREADS.map(_jpeg_one, crops, [quality] * len(crops))):
        h, w = sides[k]
        out[k, :, :h, :w] = torch.from_numpy(back.copy()).permute(2, 0, 1)
    return to_device(out, x.device).float() / 255


def colors(x: torch.Tensor, r: dict, pixel_scale: float, region: torch.Tensor, sizes: torch.Tensor) -> torch.Tensor:
    """Os filtros de cor da receita `r` (já normalizada) num grupo [m, 3, L, L] de 0 a 1.

    `pixel_scale`: quanto 1 px da prévia vale nestas imagens (o desfoque e a nitidez);
    `region`: onde cada imagem está (o contraste usa a média só dela); `sizes`: os tamanhos.
    """
    if r["brightness"]:
        x = (x * max(0.0, 1 + r["brightness"] / 100)).clamp(0, 1)
    if r["contrast"]:
        f = max(0.0, 1 + r["contrast"] / 100)
        area = region.sum(dim=(2, 3), keepdim=True).clamp(min=1)
        mean = (_gray(x) * region).sum(dim=(2, 3), keepdim=True) / area
        x = (f * x + (1 - f) * mean).clamp(0, 1)
    if r["saturation"]:
        f = max(0.0, 1 + r["saturation"] / 100)
        x = (f * x + (1 - f) * _gray(x)).clamp(0, 1)
    if r["hue"]:
        x = F.adjust_hue(x, max(-0.5, min(0.5, r["hue"] / 360)))
    if r["gamma"] != 1 and r["gamma"] > 0:
        x = x.clamp(min=0) ** (1 / r["gamma"])  # o PIL: 255 * (i / 255) ** (1 / gama)
    if r["gray"]:
        x = _gray(x).expand(-1, 3, -1, -1).contiguous()
    if r["blur"]:
        x = _blur(x, r["blur"] * pixel_scale)
    if r["sharpen"]:  # a máscara de nitidez do PIL: raio 2, sem limiar
        x = (x + r["sharpen"] / 100 * (x - _blur(x, 2 * pixel_scale))).clamp(0, 1)
    if r["noise"]:
        x = (x + torch.randn_like(x) * (r["noise"] / 100)).clamp(0, 1)
    if r["jpeg"]:
        x = _jpeg(x, sizes, r["jpeg"])
    return x


def _geometry(sizes, recipes, size: int, augment: bool):
    """Por imagem: o pedaço do recorte (sorteado a cada uso), o giro (cos, sen), os espelhos da receita, o tamanho da imagem girada, a escala
    e o lugar no quadrado do letterbox (a conta de `letterbox.letterbox` no tamanho girado)."""
    rows = []
    for (h, w), r in zip(sizes.tolist(), recipes):
        crop = crop_box((w, h), r) if r else None
        x0, y0 = crop[:2] if crop else (0, 0)
        if crop:
            w, h = crop[2] - x0, crop[3] - y0
        angle = r["rotate"] if r else 0.0
        if angle in (0.0, 90.0, 180.0, 270.0):  # exato: sem o resto do seno e do cosseno
            cos, sin = {0.0: (1, 0), 90.0: (0, 1), 180.0: (-1, 0), 270.0: (0, -1)}[angle]
        else:
            rad = math.radians(angle)
            cos, sin = math.cos(rad), math.sin(rad)
        rw, rh = abs(w * cos) + abs(h * sin), abs(w * sin) + abs(h * cos)
        scale = size / max(rw, rh)
        nw, nh = max(1, round(rw * scale)), max(1, round(rh * scale))
        flip = r["flip"] if r else "none"
        # O espelho sorteado soma ao da receita (os dois juntos se anulam).
        mirror = (flip in ("h", "hv")) != (augment and random.random() < 0.5)
        fill = parse_color(r["fill"]) if r else (0, 0, 0)
        rows.append([cos, sin, w, h, rw, rh, scale, (size - nw) // 2, (size - nh) // 2, nw, nh,
                     mirror, flip in ("v", "hv"), *(c / 255 for c in fill), x0, y0])
    return torch.tensor(rows, dtype=torch.float32)


def make_batch(block, sizes, picks, recipes, pixel_scale, size, mean, std, augment=False,
               fill=PAD_GRAY, device=None) -> torch.Tensor:
    """O lote pronto para o modelo [n, 3, size, size], no `device` (o do bloco, se não vier).

    `block`, `sizes`: as imagens do `Bank`; `picks`: (imagem, receita) de cada item, a receita
    -1 é a imagem como ela é; `recipes`: as receitas normalizadas; `pixel_scale`: por imagem.
    `augment`: a variação padrão, o espelho horizontal e as cores sorteados em cada imagem.
    """
    dev = device or block.device
    side = block.shape[-1]
    index = [i for i, _ in picks]
    x = block.index_select(0, to_device(torch.tensor(index), block.device))
    x = to_device(x, dev).float() / 255
    hw = sizes[index]

    # 1. Os filtros de cor, um grupo por receita.
    groups: dict[int, list[int]] = {}
    for k, (_, r) in enumerate(picks):
        if r >= 0 and (any(recipes[r][key] for key in COLOR_KEYS) or recipes[r]["gamma"] != 1):
            groups.setdefault(r, []).append(k)
    # O JPEG passa pela CPU e espera a GPU: primeiro, quando há pouco na fila para esperar.
    for r in sorted(groups, key=lambda g: not recipes[g]["jpeg"]):
        ks = groups[r]
        where = to_device(torch.tensor(ks), dev)
        part = hw[ks]
        scale = sum(pixel_scale[index[k]] for k in ks) / len(ks)
        x.index_copy_(0, where, colors(x.index_select(0, where), recipes[r], scale,
                                       _region(part, side, dev), part))

    # 2. O giro, os espelhos e o letterbox numa amostragem só, no dobro do lado.
    g = to_device(_geometry(hw, [recipes[r] if r >= 0 else None for _, r in picks], size, augment), dev)
    n, big = len(picks), 2 * size
    col = lambda j: g[:, j].view(n, 1, 1)  # noqa: E731
    cos, sin, w, h, rw, rh = col(0), col(1), col(2), col(3), col(4), col(5)
    scale, left, top, nw, nh = col(6) * 2, col(7) * 2, col(8) * 2, col(9) * 2, col(10) * 2
    u = torch.arange(big, device=dev, dtype=torch.float32).view(1, 1, big) + 0.5
    v = torch.arange(big, device=dev, dtype=torch.float32).view(1, big, 1) + 0.5
    px = (u - left) / scale  # o ponto na imagem girada
    py = (v - top) / scale
    px = torch.where(col(11) > 0, rw - px, px)
    py = torch.where(col(12) > 0, rh - py, py)
    dx, dy = px - rw / 2, py - rh / 2
    sx = w / 2 + dx * cos - dy * sin  # o giro ao contrário (anti-horário na tela, y para baixo)
    sy = h / 2 + dx * sin + dy * cos
    grid = torch.stack(((sx + col(16)) / side * 2 - 1, (sy + col(17)) / side * 2 - 1), dim=-1)
    sampled = nnf.grid_sample(x, grid, mode="bilinear", padding_mode="border", align_corners=False)
    in_box = ((u >= left) & (u < left + nw) & (v >= top) & (v < top + nh)).unsqueeze(1)
    in_image = ((sx >= 0) & (sx < w) & (sy >= 0) & (sy < h)).unsqueeze(1)
    corner = g[:, 13:16].view(n, 3, 1, 1)
    gray = torch.full_like(sampled, fill / 255)
    out = torch.where(in_image & in_box, sampled, torch.where(in_box, corner.expand_as(sampled), gray))
    out = nnf.avg_pool2d(out, 2)
    inside = nnf.avg_pool2d(in_box.float(), 2) > 0.5  # [n, 1, size, size]

    # 3. As cores sorteadas (só dentro da imagem), as faixas de volta ao cinza.
    if augment:
        area = inside.sum(dim=(2, 3), keepdim=True).clamp(min=1)
        factors = 1 + (torch.rand(n, 3, 1, 1, 1, device=dev) * 2 - 1) * JITTER
        for op in torch.randperm(3).tolist():
            f = factors[:, op]
            if op == 0:  # brilho: mistura com o preto
                out = (out * f).clamp(0, 1)
            elif op == 1:  # contraste: mistura com a média do cinza da imagem (sem as faixas)
                mean_gray = (_gray(out) * inside).sum(dim=(2, 3), keepdim=True) / area
                out = (f * out + (1 - f) * mean_gray).clamp(0, 1)
            else:  # saturação: mistura com o cinza de cada ponto
                out = (f * out + (1 - f) * _gray(out)).clamp(0, 1)
        out = torch.where(inside, out, torch.full_like(out, fill / 255))
    return normalize(out, mean, std)


def normalize(batch: torch.Tensor, mean, std) -> torch.Tensor:
    """O lote [n, 3, s, s] de 0 a 1 com a média e o desvio do modelo."""
    m = to_device(torch.tensor(mean, dtype=batch.dtype).view(1, 3, 1, 1), batch.device)
    s = to_device(torch.tensor(std, dtype=batch.dtype).view(1, 3, 1, 1), batch.device)
    return (batch - m) / s
