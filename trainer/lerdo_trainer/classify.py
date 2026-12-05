"""Classificação: uma pasta por categoria → modelo do timm afinado → ONNX com as probabilidades.

O job (`job["data"]`):
- `dir`: a pasta base. Com `train/` e `val/` (ou `valid/`, `validation/`) dentro, usa essa
  divisão; senão, cada subpasta é uma categoria e a validação sai por sorteio
  (`val_fraction`, semente fixa).
- `job["copies"]` (opcional): as receitas de filtros, uma cópia a mais de cada imagem de
  treino por receita (veja `augment.py`).

O job (`job["train"]`): `model` (nome do timm), `epochs`, `batch_size`, `lr`, `img_size`
(0: o do modelo), `device` (`auto`, `gpu`, `cpu`), `patience` (para depois de tantas épocas sem
melhora; 0: não para), `validate_every` (valida a cada tantas épocas), `precision` (16 ou 32) e, com 0 ou `auto` para a escolha automática
de `perf.py`: `batch_size`, `workers` (os processos que leem as imagens) e `cache` (onde elas
ficam: `gpu`, `ram` ou `disk`).

Cada arquivo é lido uma vez só, no começo (`imgcache.py`, com todos os núcleos), e fica na
memória da GPU quando cabe; as cópias e o letterbox de cada época são feitos
lá (`gpuaug.py`), numa thread que monta os próximos lotes enquanto o modelo treina (`Prefetch`).
Assim o processador não segura a GPU: antes, cada época abria e girava os arquivos inteiros de
novo, uma vez por cópia, com 4 processos.
"""

import json
import math
import os
import queue
import threading
import time
from pathlib import Path

from torchvision.datasets import ImageFolder

from .events import Throttle, emit
from .envinfo import device_label, pick_device
from .letterbox import PAD_GRAY
from .onnx_utils import check_onnx, export_onnx, measure_speed
from .augment import PREVIEW_PX, recipes
from . import imgcache, perf, weights

VAL_NAMES = ("val", "valid", "validation")
#: O mínimo de lotes por época (veja o laço do treino).
MIN_STEPS = 10


def _save(data, path: Path) -> None:
    """Grava por um arquivo temporário e troca: parar no meio não estraga o de antes."""
    import torch

    temp = path.with_suffix(".part")
    torch.save(data, temp)
    os.replace(temp, path)


def _snapshot(value):
    """Uma cópia na memória do computador: o treino segue mudando os tensores de antes."""
    import torch

    if isinstance(value, torch.Tensor):
        return value.detach().to("cpu", copy=True)
    if isinstance(value, dict):
        return {k: _snapshot(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return type(value)(_snapshot(v) for v in value)
    return value


class ResumePoint:
    """Grava o ponto de retomada noutra thread, para o disco não segurar o treino.

    Se uma época acaba antes de a anterior ser gravada, só a mais nova interessa."""

    def __init__(self, path: Path):
        self.path = path
        self.next = queue.Queue(maxsize=1)
        self.thread = threading.Thread(target=self._run, daemon=True)
        self.thread.start()

    def _run(self) -> None:
        while (data := self.next.get()) is not None:
            try:
                _save(data, self.path)
            except (OSError, RuntimeError) as exc:  # sem espaço no disco: o treino continua
                print(f"O ponto de retomada não foi gravado: {exc}", flush=True)

    def save(self, data) -> None:
        self._put(_snapshot(data))

    def _put(self, data) -> None:
        try:
            self.next.get_nowait()
        except queue.Empty:
            pass
        self.next.put(data)

    def finish(self) -> None:
        """Espera gravar o último."""
        self.next.put(None)
        self.thread.join()


def _split_dirs(root: Path):
    train = root / "train"
    if train.is_dir():
        for name in VAL_NAMES:
            if (root / name).is_dir():
                return train, root / name
    return None, None


def _classes(folder: Path) -> list[str]:
    return sorted(p.name for p in folder.iterdir() if p.is_dir() and not p.name.startswith("."))


class FixedClasses(ImageFolder):
    """ImageFolder com a lista de categorias dada: a validação pode não ter todas."""

    def __init__(self, root, classes):
        self._fixed = classes
        super().__init__(root)

    def find_classes(self, directory):
        present = [c for c in self._fixed if (Path(directory) / c).is_dir()]
        return present, {c: self._fixed.index(c) for c in present}


def _build_samples(data: dict):
    """As categorias e as listas (arquivo, categoria) do treino e da validação."""
    import random

    root = Path(data["dir"])
    train_dir, val_dir = _split_dirs(root)
    if train_dir is not None:
        classes = _classes(train_dir)
        return classes, FixedClasses(train_dir, classes).samples, FixedClasses(val_dir, classes).samples

    classes = _classes(root)
    samples = FixedClasses(root, classes).samples
    fraction = float(data.get("val_fraction", 0.2))

    # Sorteio por categoria: toda categoria com 2+ imagens tem pelo menos uma na validação.
    by_class: dict[int, list[int]] = {}
    for index, (_, target) in enumerate(samples):
        by_class.setdefault(target, []).append(index)
    rng = random.Random(42)
    train_idx, val_idx = [], []
    for indices in by_class.values():
        rng.shuffle(indices)
        n_val = max(1, round(len(indices) * fraction)) if len(indices) > 1 else 0
        val_idx += indices[:n_val]
        train_idx += indices[n_val:]
    return classes, [samples[i] for i in train_idx], [samples[i] for i in val_idx]


def _load_images(train_samples, val_samples, size: int, cfg: dict, device, folder: Path):
    """As imagens num lugar só (`gpuaug.Bank`): as de treino reduzidas, as de validação no
    letterbox, e quanto 1 px da prévia vale em cada uma das de treino."""
    import torch

    from .gpuaug import Bank

    # O arquivo temporário de um treino derrubado no meio ficaria ocupando o disco.
    for old in folder.parent.glob("*/imagens*.tmp"):
        try:
            old.unlink()
        except OSError:
            pass
    work = size * imgcache.WORK_SCALE
    tasks = [("train", p, work) for p, _ in train_samples] + [("val", p, size) for p, _ in val_samples]
    total = 3 * (len(train_samples) * work * work + len(val_samples) * size * size)
    place = perf.place(total, device, cfg.get("cache") or "auto")
    workers = perf.readers(cfg.get("workers"), len(tasks))
    where = {"gpu": "na memória da GPU", "ram": "na memória do computador", "disk": "num arquivo temporário"}[place]
    emit("stage", stage="prepare",
         message=f"Lendo as imagens uma vez só: {len(tasks)} arquivos, {workers} processos, "
                 f"{total / 1024 ** 3:.1f} GB {where}".replace(".", ","))
    train = Bank(len(train_samples), work, place, folder / "imagens.tmp", device)
    val = Bank(len(val_samples), size, place, folder / "imagens_val.tmp", device)
    pixel_scale, throttle = [], Throttle()
    for k, result in enumerate(imgcache.stream(imgcache.load, tasks, workers)):
        if k < len(train_samples):
            image, full = result
            train.put(k, image)
            pixel_scale.append(max(image.shape[:2]) / max(1, min(PREVIEW_PX, full)))
        else:
            val.put(k - len(train_samples), result)
        if throttle.ready():
            emit("stage", stage="prepare", message=f"Lendo as imagens: {k + 1} de {len(tasks)}")
    if device.type == "cuda":
        torch.cuda.synchronize()  # a thread dos lotes lê numa outra fila da GPU
    return train, pixel_scale, val, workers, place


class Prefetch:
    """Monta os próximos lotes numa thread, numa fila de trabalho (stream) da GPU à parte,
    enquanto o modelo treina o lote atual: a GPU não espera a montagem.

    `make(chunk)` devolve (imagens, categorias); `chunks`: os índices de cada lote da época.
    """

    def __init__(self, make, chunks, device, depth: int = 4):
        import queue
        import threading

        import torch

        self.device, self.torch = device, torch
        self.queue = queue.Queue(maxsize=depth)
        self.stream = torch.cuda.Stream(device) if perf.side_queue(device) else None
        self.thread = threading.Thread(target=self._work, args=(make, chunks), daemon=True)
        self.thread.start()

    def _work(self, make, chunks):
        torch = self.torch
        try:
            for chunk in chunks:
                if self.stream is None:
                    self.queue.put((make(chunk), None))
                    continue
                with torch.cuda.stream(self.stream):
                    ready = make(chunk)
                    done = torch.cuda.Event()
                    done.record(self.stream)
                self.queue.put((ready, done))
            self.queue.put((None, None))
        except BaseException as exc:  # noqa: BLE001 - o erro sobe no laço do treino
            self.queue.put((exc, None))

    def __iter__(self):
        while True:
            item, done = self.queue.get()
            if isinstance(item, BaseException):
                raise item
            if item is None:
                return
            if done is not None:
                current = self.torch.cuda.current_stream(self.device)
                current.wait_event(done)
                for tensor in item:  # a memória foi tomada na outra fila: avisa quem usa
                    tensor.record_stream(current)
            yield item


def run(job: dict) -> None:
    import timm
    import torch
    from huggingface_hub import try_to_load_from_cache
    from timm.data import resolve_model_data_config

    from .gpuaug import make_batch as gpu_batch
    from .gpuaug import normalize, to_device

    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))

    emit("stage", stage="prepare", message="Lendo as imagens")
    classes = _classes(_split_dirs(Path(job["data"]["dir"]))[0] or Path(job["data"]["dir"]))
    if len(classes) < 2:
        raise ValueError("A pasta precisa de pelo menos duas subpastas (uma por categoria).")

    def create(path):
        overlay = {"pretrained_cfg_overlay": {"file": str(path)}} if path else {}
        return timm.create_model(cfg["model"], pretrained=True, num_classes=len(classes), **overlay)

    repo, file = f"timm/{cfg['model']}", "model.safetensors"
    model = weights.load(job, f"{cfg['model']}.safetensors", f"https://huggingface.co/{repo}/resolve/main/{file}",
                         try_to_load_from_cache(repo, file), create)
    data_cfg = resolve_model_data_config(model)
    if cfg.get("img_size"):
        data_cfg["input_size"] = (3, int(cfg["img_size"]), int(cfg["img_size"]))
    size = int(data_cfg["input_size"][1])

    classes, train_samples, val_samples = _build_samples(job["data"])
    recipe_list = recipes(job.get("copies"))
    copies = len(recipe_list)
    # Cada item do treino é (imagem, receita); a receita -1 é a imagem como ela é.
    items = [(i, r) for r in range(-1, copies) for i in range(len(train_samples))]
    if copies:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {copies} de cada imagem de treino ({len(train_samples)} → {len(items)})")
    emit("dataset", classes=classes, train=len(items), val=len(val_samples))
    if not train_samples or not val_samples:
        raise ValueError("Imagens de menos para treinar e validar.")

    train_bank, pixel_scale, val_bank, workers, place = _load_images(train_samples, val_samples, size, cfg,
                                                                     device, out_dir)
    val_images = val_bank.data
    train_targets = torch.tensor([t for _, t in train_samples])
    val_targets = torch.tensor([t for _, t in val_samples], device=device)
    mean, std = data_cfg["mean"], data_cfg["std"]

    # O modelo na GPU usa a memória no formato dos Tensor Cores (channels_last).
    use_amp = device.type == "cuda"
    memory_format = torch.channels_last if use_amp else torch.contiguous_format
    model.to(device, memory_format=memory_format)
    amp_dtype = perf.precision() if use_amp and cfg.get("precision") != 32 else torch.float32
    asked = int(cfg.get("batch_size") or 0)
    batch, graph = asked or perf.first_batch(len(items)), False
    epochs = int(cfg.get("epochs", 30))
    # O ponto de retomada: tudo o que o treino precisa para seguir da última época gravada.
    last_path, saved = out_dir / "last.pt", None
    if job.get("resume") and last_path.is_file():
        saved = torch.load(last_path, map_location="cpu")
        model.load_state_dict(saved["model"])
        batch, graph = saved["batch"], saved["graph"]
        emit("resume", epoch=saved["epoch"])
    # Medir a placa custa alguns segundos: num treino curto não compensa.
    if not saved and use_amp and epochs * len(items) // batch > 1000:
        emit("stage", stage="prepare", message="Medindo a placa para escolher o lote")
        batch, graph = perf.tune(model, size, batch, memory_format, amp_dtype, len(items), grow=not asked)
    # O lote escolhido maior que o de partida pede uma taxa maior (a raiz da proporção, no AdamW).
    lr = float(cfg.get("lr", 5e-4)) * (1 if asked else math.sqrt(max(1, batch / perf.BASE_BATCH)))
    emit("stage", stage="prepare",
         message=f"Desempenho: lote {batch}, {str(amp_dtype)[6:]}"
                 f"{', rede gravada na GPU' if graph else ''}")
    (out_dir / "perf.json").write_text(json.dumps({
        "batch_size": batch, "workers": workers, "cache": place, "graph": graph, "lr": lr}), encoding="utf-8")
    # Poucas imagens dariam 1 ou 2 passos por época: o modelo quase não sai do lugar e aprende a
    # responder sempre a mesma classe. Com menos de MIN_STEPS lotes, a época sorteia itens (com
    # reposição) até ter MIN_STEPS lotes.
    few = len(items) < MIN_STEPS * batch
    steps = MIN_STEPS if few else len(items) // batch

    def epoch_order():
        if few:
            return torch.randint(len(items), (MIN_STEPS * batch,))
        return torch.randperm(len(items))

    def make_batch(chosen):
        pairs = [items[k] for k in chosen]
        ready = gpu_batch(train_bank.data, train_bank.sizes, pairs, recipe_list, pixel_scale, size, mean, std,
                          device=device)
        targets = to_device(train_targets[[i for i, _ in pairs]], device)
        return ready.contiguous(memory_format=memory_format), targets

    # O cuDNN escolhe o algoritmo mais rápido para a entrada (sempre do mesmo tamanho). No ROCm a
    # procura dobra o tempo do começo e não acelera nada depois.
    torch.backends.cudnn.benchmark = use_amp and not perf.is_rocm()
    # fused: o AdamW numa conta só na GPU (sem ele, o passo de lote 32 levava quase o dobro).
    optimizer = torch.optim.AdamW(model.parameters(), lr=lr, weight_decay=0.05,
                                  fused=device.type == "cuda")
    steps_total = epochs * steps
    warmup = min(steps_total // 10, steps)

    def lr_factor(step: int) -> float:
        if step < warmup:
            return (step + 1) / warmup
        progress = (step - warmup) / max(1, steps_total - warmup)
        return 0.5 * (1 + math.cos(math.pi * progress))

    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lr_factor)
    smoothing, k = 0.1, len(classes)
    criterion = torch.nn.CrossEntropyLoss(label_smoothing=smoothing)
    # A régua da perda: a de quem chuta (a mesma chance para todas) e a menor possível.
    right, wrong = 1 - smoothing + smoothing / k, smoothing / k
    ruler = {"loss_guess": math.log(k), "loss_floor": -right * math.log(right) - (k - 1) * wrong * math.log(wrong)}
    scaler = torch.amp.GradScaler("cuda", enabled=use_amp and amp_dtype == torch.float16)
    net = model
    if graph:
        sample, _ = make_batch(list(range(batch)) if len(items) >= batch else [0] * batch)
        try:
            net = perf.graphed(model.train(), sample, amp_dtype)
        except Exception as exc:  # noqa: BLE001 - sem a gravação o treino só fica mais lento
            emit("stage", stage="prepare", message=f"A rede não pôde ser gravada na GPU: {exc}")
            graph = False
    best_acc, best_loss, best_path = -1.0, math.inf, out_dir / "best.pt"
    done_epochs, best_epoch = 0, 0
    if saved:
        optimizer.load_state_dict(saved["optimizer"])
        scheduler.load_state_dict(saved["scheduler"])
        scaler.load_state_dict(saved["scaler"])
        done_epochs, best_epoch, best_acc, best_loss = (saved[k] for k in ("epoch", "best_epoch", "best_acc", "best_loss"))
        saved = None
    point = ResumePoint(last_path)

    def save_point(epoch: int) -> None:
        point.save({"epoch": epoch, "model": model.state_dict(), "optimizer": optimizer.state_dict(),
                    "scheduler": scheduler.state_dict(), "scaler": scaler.state_dict(), "batch": batch, "graph": graph,
                    "best_epoch": best_epoch, "best_acc": best_acc, "best_loss": best_loss})

    throttle = Throttle()
    patience, every = int(cfg.get("patience") or 0), max(1, int(cfg.get("validate_every") or 1))

    emit("stage", stage="train", message=f"Treinando na {device_label(device)}")
    for epoch in range(done_epochs + 1, epochs + 1):
        model.train()
        started, seen = time.monotonic(), 0
        # A soma fica na GPU: ler a perda a cada passo faria o processador esperar a GPU.
        total_loss = torch.zeros((), device=device)
        order = epoch_order()
        chunks = [order[(s - 1) * batch:s * batch].tolist() for s in range(1, steps + 1)]
        for step, (images_b, targets) in enumerate(Prefetch(make_batch, chunks, device), 1):
            with perf.autocast(device.type, amp_dtype, cache_enabled=not graph):
                loss = criterion(net(images_b), targets)
            optimizer.zero_grad(set_to_none=True)
            scaler.scale(loss).backward()
            scaler.step(optimizer)
            scaler.update()
            scheduler.step()
            total_loss += loss.detach().float() * images_b.size(0)
            seen += images_b.size(0)
            if throttle.ready():
                emit("progress", epoch=epoch, epochs=epochs, step=step, steps=steps, loss=float(total_loss) / seen)

        train_loss = float(total_loss) / max(1, seen)
        if epoch % every and epoch < epochs:  # a última sempre valida
            emit("metric", epoch=epoch, epochs=epochs, train_loss=train_loss, **ruler,
                 seconds=round(time.monotonic() - started, 1))
            save_point(epoch)
            continue

        val_loss, correct, count = 0.0, 0, 0
        model.eval()
        with torch.no_grad(), perf.autocast(device.type, amp_dtype):
            for start in range(0, len(val_images), batch):
                chunk = val_images[start:start + batch].to(device).float() / 255
                targets = val_targets[start:start + batch]
                logits = model(normalize(chunk, mean, std).contiguous(memory_format=memory_format))
                val_loss += float(criterion(logits, targets)) * chunk.size(0)
                correct += int((logits.argmax(1) == targets).sum())
                count += chunk.size(0)
        acc = correct / max(1, count)
        mean_val_loss = val_loss / max(1, count)
        # Com poucas imagens de validação a acurácia empata muito: no empate, a menor perda.
        best = acc > best_acc or (acc == best_acc and mean_val_loss < best_loss)
        if best:
            best_acc, best_loss, best_epoch = acc, mean_val_loss, epoch
            _save(model.state_dict(), best_path)
        emit("metric", epoch=epoch, epochs=epochs, train_loss=train_loss,
             val_loss=mean_val_loss, val_acc=acc, best=best, **ruler,
             seconds=round(time.monotonic() - started, 1))
        save_point(epoch)
        if patience and epoch < epochs and epoch - best_epoch >= patience:
            emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {best_epoch}")
            break

    point.finish()
    net = val_images = None
    train_bank.close()
    val_bank.close()
    emit("stage", stage="export", message="Gerando o ONNX")
    model.load_state_dict(torch.load(best_path, map_location="cpu"))
    model.to("cpu", memory_format=torch.contiguous_format).eval()
    wrapped = torch.nn.Sequential(model, torch.nn.Softmax(dim=1))
    size_hw = data_cfg["input_size"][1:]
    onnx_path = Path(job["onnx_path"])
    export_onnx(wrapped, (1, 3, *size_hw), onnx_path, output_names=["probabilities"])

    metadata = {
        "lerdo": 1,
        "task": "classification",
        "model": cfg["model"],
        "labels": classes,
        "input": {
            "name": "input", "layout": "NCHW", "color": "RGB", "size": list(size_hw),
            "scale": 1 / 255, "mean": list(mean), "std": list(std),
            # A imagem inteira no quadrado: o lado maior vai ao tamanho (bicúbica), centralizada,
            # e o resto em cinza `pad`. Sem recorte e sem mudar a proporção.
            "resize": "letterbox", "pad": PAD_GRAY, "interpolation": "bicubic",
        },
        "outputs": {"probabilities": "[batch, classes], softmax"},
        "val_acc": best_acc,
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")

    emit("stage", stage="verify", message="Conferindo o ONNX")
    check_onnx(onnx_path, (1, 3, *size_hw), reference=wrapped)
    # Acertar só o que o chute acertaria (1 em N classes): o ONNX sai, mas com o aviso.
    warning = ""
    if best_acc <= 1 / len(classes) + 0.1:
        warning = (f"A acurácia ficou em {best_acc:.0%}, perto do chute ({1 / len(classes):.0%}): o modelo "
                   "não aprendeu a separar as categorias. Treine mais épocas, use mais imagens ou "
                   "confira se as pastas estão certas.")
    speed = measure_speed(onnx_path, [p for p, _ in val_samples])
    last_path.unlink(missing_ok=True)  # o treino terminou: não há o que retomar
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), val_acc=best_acc, warning=warning, speed=speed)
