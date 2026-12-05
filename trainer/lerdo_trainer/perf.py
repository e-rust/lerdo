"""O desempenho automático: quanto da máquina o treino usa, conforme o que ela tem livre.

No job, `workers`, `batch_size` e `cache` em 0 (ou `"auto"`) deixam a escolha daqui; um valor
pedido vale como veio. O que foi escolhido sai no log e no `perf.json` da pasta do treino.

O lote e o modo da rede são medidos na placa no começo do treino (`tune`), e não adivinhados: numa
placa rápida quem limita é o Python, que manda a rede camada por camada (aí o passo gravado na
GPU e o lote maior ajudam); numa mais lenta é a própria placa, e nada disso ajuda.
"""

import copy
import os
import time

#: O máximo de processos de um Pool no Windows (o WaitForMultipleObjects aceita 63 alças).
MAX_PROCESSES = 61
#: A memória que um processo de leitura ocupa.
READER_BYTES = 400 * 1024 ** 2
#: A memória virtual que um processo do DataLoader do RF-DETR reserva (usa 0,5 GB, mas o PyTorch
#: do ROCm reserva 3,2 GB); os do treino e os da validação ficam abertos juntos.
LOADER_BYTES = 2 * 3500 * 1024 ** 2
#: O teto do DataLoader do RF-DETR: as imagens já chegam reduzidas (`detdata.py`).
MAX_LOADERS = 4
#: O lote de partida da classificação e o maior que o automático escolhe.
BASE_BATCH, MAX_BATCH = 32, 128
#: Os passos por época que o lote automático preserva: poucos passos, o modelo quase não aprende.
MIN_AUTO_STEPS = 20


def free_ram() -> int:
    try:
        import psutil

        return int(psutil.virtual_memory().available)
    except ImportError:
        return 4 * 1024 ** 3


def free_commit() -> int:
    """A memória virtual que ainda dá para reservar: no Windows, a RAM mais o arquivo de paginação.
    Sem ela um processo nem abre (WinError 1455), mesmo com RAM livre."""
    if os.name != "nt":
        return free_ram()
    import ctypes

    class Status(ctypes.Structure):
        _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
            (name, ctypes.c_ulonglong) for name in ("ram", "ram_free", "commit", "commit_free", "virtual",
                                                    "virtual_free", "extended")]

    status = Status()
    status.length = ctypes.sizeof(status)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
        return free_ram()
    return int(status.commit_free)


def readers(requested=None, tasks: int = 10 ** 9) -> int:
    """Os processos que leem (ou gravam) `tasks` imagens. No automático: todos os núcleos, até
    onde a memória livre deixa, e menos para poucas imagens (abrir um processo custa tempo)."""
    if requested:
        return max(1, min(MAX_PROCESSES, int(requested)))
    return max(1, min(MAX_PROCESSES, os.cpu_count() or 1, free_ram() // 2 // READER_BYTES, tasks // 16))


def loaders(requested=None, images: int = 10 ** 9) -> int:
    """Os processos do DataLoader do RF-DETR (o padrão dele é 2)."""
    if requested:
        return max(1, min(MAX_PROCESSES, int(requested)))
    return max(1, min(MAX_LOADERS, (os.cpu_count() or 2) // 2, free_commit() // 2 // LOADER_BYTES,
                      max(2, images // 100)))


def place(total: int, device, requested="auto") -> str:
    """Onde ficam as imagens do treino: `"gpu"`, `"ram"` ou `"disk"` (um arquivo temporário)."""
    if requested in ("gpu", "ram", "disk"):
        return requested if requested != "gpu" or device.type == "cuda" else "ram"
    if device.type == "cuda":
        import torch

        free, whole = torch.cuda.mem_get_info(device)
        if total < free - min(6 * 1024 ** 3, whole // 2):  # a sobra é do modelo
            return "gpu"
    return "ram" if total < free_ram() * 0.6 else "disk"


def precision():
    """O tipo do autocast: o bf16 quando a GPU tem. O fp16 no ROCm é mais rápido, mas dá resultado
    errado (NaN na validação, medido na RX 9070 XT com a EfficientNet-B0)."""
    import torch

    return torch.bfloat16 if torch.cuda.is_bf16_supported() else torch.float16


def autocast(device_type: str, dtype, cache_enabled=True):
    """O autocast do `dtype`; em float32 não há o que converter."""
    import torch

    if dtype is torch.float32:
        return torch.autocast(device_type, enabled=False)
    return torch.autocast(device_type, dtype=dtype, cache_enabled=cache_enabled)


def is_rocm() -> bool:
    import torch

    return bool(getattr(torch.version, "hip", None))


def side_queue(device) -> bool:
    """A segunda fila de trabalho da GPU e a memória fixa ("pinned"): só no CUDA. No ROCm do
    Windows o processo que usou qualquer uma das duas não termina mais (trava ao fechar)."""
    return device.type == "cuda" and not is_rocm()


def first_batch(items: int) -> int:
    """O lote de partida: o de sempre, menor quando há poucas imagens."""
    batch = BASE_BATCH
    while batch > 8 and items // batch < MIN_AUTO_STEPS:
        batch //= 2
    return batch


def graphed(model, sample, dtype):
    """A rede com a ida e a volta gravadas na GPU (CUDA Graphs): um comando só por passo, no lugar
    de um por camada. Fica numa casca: o `model` continua comum para a validação e o ONNX."""
    import torch

    class Shell(torch.nn.Module):
        def __init__(self):
            super().__init__()
            self.net = model

        def forward(self, x):
            return self.net(x)

    buffers = [(b, b.clone()) for b in model.buffers()]  # a gravação roda a rede e mexe nas médias
    with autocast("cuda", dtype, cache_enabled=False):
        shell = torch.cuda.make_graphed_callables(Shell().train(), (sample,))
    with torch.no_grad():
        for buffer, saved in buffers:
            buffer.copy_(saved)
    model.zero_grad(set_to_none=True)
    return shell


def _rate(model, size, batch, memory_format, dtype, graph) -> tuple[float, float]:
    """Imagens por segundo e a parte do tempo em que o processador está mandando o trabalho."""
    import torch

    net = copy.deepcopy(model).train()
    x = torch.randn(batch, 3, size, size, device="cuda").contiguous(memory_format=memory_format)
    optimizer = torch.optim.AdamW(net.parameters(), lr=1e-6, fused=True)
    call = graphed(net, x, dtype) if graph else net

    def step():
        with autocast("cuda", dtype, cache_enabled=not graph):
            loss = call(x).float().square().mean()
        optimizer.zero_grad(set_to_none=True)
        loss.backward()
        optimizer.step()

    for _ in range(4):
        step()
    torch.cuda.synchronize()
    start, count = time.perf_counter(), 12
    for _ in range(count):
        step()
    sent = time.perf_counter() - start
    torch.cuda.synchronize()
    total = time.perf_counter() - start
    return batch * count / total, sent / total


def tune(model, size: int, batch: int, memory_format, dtype, items: int, grow: bool) -> tuple[int, bool]:
    """O lote e se a rede vai gravada na GPU. Só procura mais quando o Python é quem limita (a
    placa termina junto com o último comando); `grow`: o lote pode aumentar."""
    import torch

    graph = False
    try:
        best, sending = _rate(model, size, batch, memory_format, dtype, False)
        if sending > 0.85:
            try:
                rate, _ = _rate(model, size, batch, memory_format, dtype, True)
                if rate > best * 1.1:
                    best, graph = rate, True
            except Exception:  # noqa: BLE001 - a placa ou a rede não aceitam: fica a comum
                pass
            while grow and batch * 2 <= MAX_BATCH and items // (batch * 2) >= 2 * MIN_AUTO_STEPS:
                rate, _ = _rate(model, size, batch * 2, memory_format, dtype, graph)
                if rate < best * 1.15:
                    break
                best, batch = rate, batch * 2
    except torch.cuda.OutOfMemoryError:
        pass
    torch.cuda.empty_cache()
    return batch, graph
