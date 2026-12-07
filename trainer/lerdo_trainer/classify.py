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

from .events import Throttle, _finite, emit
from .envinfo import device_label, pick_device
from .letterbox import PAD_GRAY
from .onnx_utils import check_onnx, export_onnx, lower_precision, measure_speed
from .augment import PREVIEW_PX, recipes
from . import groups, imgcache, perf, weights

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


def _note_videos(samples, key) -> None:
    """Avisa no log quando a validação sai separada por grupo (vídeo, subpasta ou nome)."""
    message = groups.describe(samples, key)
    if message:
        emit("stage", stage="prepare", message=message)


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

    # Sorteio por categoria: toda categoria com 2+ imagens tem pelo menos uma na validação. Os
    # quadros de um vídeo ficam juntos, no treino ou na validação (`groups.py`).
    by_class: dict[int, list[int]] = {}
    for index, (_, target) in enumerate(samples):
        by_class.setdefault(target, []).append(index)
    rng = random.Random(42)
    train_idx, val_idx = [], []
    for indices in by_class.values():
        train_part, val_part = groups.split(indices, fraction, key=lambda i: samples[i][0], rng=rng)
        val_idx += val_part
        train_idx += train_part
    _note_videos(samples, key=lambda s: s[0])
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




#: As opções avançadas e o padrão de cada uma (o app manda todas; o padrão vale para um job
#: antigo ou feito à mão). As dicas de cada uma ficam no app (`rust/src/options.rs`).
DEFAULTS = {
    "ema": True, "ema_decay": 0.9998,
    "mixup": 0.0, "cutmix": 0.0, "mix_prob": 0.5,
    "balance": "auto",
    "freeze_epochs": 0, "layer_decay": 1.0,
    "weight_decay": 0.05, "label_smoothing": 0.1, "warmup_epochs": 1.0,
    "calibrate": True, "tta": False,
    "distill_run": "", "distill_alpha": 0.5, "distill_temperature": 2.0,
    "unlabeled_dir": "", "pseudo_threshold": 0.9, "pseudo_epochs": 0,
    "tune_thresholds": True, "threshold": 0.5,
    "onnx_precision": "fp32",
}
#: A calibração com menos imagens de validação que isto decora as poucas que tem.
CALIBRATION_MIN = 20
#: A maior categoria com tantas vezes as imagens da menor pede o balanceamento automático.
UNBALANCED = 2.0
CSV_SEPARATORS = (";", "|")


def option(cfg: dict, key: str):
    """A opção do job, ou o padrão (vazio e `None` também viram o padrão nos textos)."""
    value = cfg.get(key)
    default = DEFAULTS[key]
    if value is None or (isinstance(default, str) and value == "" and default != ""):
        return default
    return type(default)(value) if not isinstance(default, bool) else bool(value)


def _image_files(folder: Path) -> list[Path]:
    from .onnx_utils import IMAGE_SUFFIXES

    return sorted(p for p in folder.rglob("*") if p.suffix.lower() in IMAGE_SUFFIXES and p.is_file())


def _build_multilabel(data: dict):
    """Vários rótulos por imagem: a pasta das imagens e um CSV `arquivo,rotulos` (os rótulos
    separados por `;` ou `|`; o caminho relativo à pasta). Cabeçalho opcional; uma imagem sem
    rótulo nenhum entra como "nenhum dos rótulos". A validação sai por sorteio (semente fixa)."""
    import csv
    import random

    images = Path(data["images"])
    table = Path(data["labels_csv"])
    rows = []
    with open(table, encoding="utf-8-sig", newline="") as f:
        sample = f.read(4096)
        f.seek(0)
        dialect = csv.Sniffer().sniff(sample, delimiters=",\t") if sample.strip() else csv.excel
        for row in csv.reader(f, dialect):
            if not row or not row[0].strip():
                continue
            name, labels = row[0].strip(), ",".join(row[1:])
            for sep in CSV_SEPARATORS:
                labels = labels.replace(sep, ",")
            rows.append((name, [t.strip() for t in labels.split(",") if t.strip()]))
    # Um cabeçalho: a primeira linha cujo arquivo não existe e com nome de coluna.
    if rows and not (images / rows[0][0]).is_file() and rows[0][0].lower() in ("arquivo", "file", "filename", "image", "imagem"):
        rows = rows[1:]
    classes = sorted({label for _, labels in rows for label in labels})
    if len(classes) < 1:
        raise ValueError("O CSV não tem nenhum rótulo.")
    index = {c: i for i, c in enumerate(classes)}
    samples, missing = [], 0
    for name, labels in rows:
        path = images / name
        if not path.is_file():
            missing += 1
            continue
        samples.append((str(path), sorted(index[label] for label in set(labels))))
    if missing:
        emit("stage", stage="prepare", message=f"{missing} linhas do CSV sem o arquivo da imagem: ficaram de fora")
    train, val = groups.split(samples, float(data.get("val_fraction", 0.2)), key=lambda s: s[0], rng=random.Random(42))
    _note_videos(samples, key=lambda s: s[0])
    return classes, train, val


def _average_precision(scores, positives) -> float:
    """A AP de uma categoria (a área da curva precisão × revocação, sem interpolar)."""
    import numpy as np

    total = int(positives.sum())
    if total == 0:
        return float("nan")
    order = np.argsort(-scores, kind="stable")
    hits = positives[order].astype(np.float64)
    precision = np.cumsum(hits) / np.arange(1, len(hits) + 1)
    return float((precision * hits).sum() / total)


def _multilabel_scores(probs, targets, thresholds):
    """mAP (a média das APs), o F1 micro e as linhas por categoria."""
    import numpy as np

    aps = [_average_precision(probs[:, k], targets[:, k]) for k in range(targets.shape[1])]
    predicted = probs >= np.asarray(thresholds)[None, :]
    tp = (predicted & (targets > 0)).sum(0)
    fp = (predicted & (targets == 0)).sum(0)
    fn = (~predicted & (targets > 0)).sum(0)
    f1_micro = 2 * tp.sum() / max(1, 2 * tp.sum() + fp.sum() + fn.sum())
    valid = [a for a in aps if a == a]
    return (sum(valid) / len(valid) if valid else 0.0), float(f1_micro), aps, tp, fp, fn


def _tune_thresholds(probs, targets) -> list[float]:
    """O limiar de cada categoria que dá o melhor F1 na validação (de 0,05 a 0,95)."""
    import numpy as np

    best = []
    grid = np.linspace(0.05, 0.95, 19)
    for k in range(targets.shape[1]):
        pos = targets[:, k] > 0
        if not pos.any():
            best.append(0.5)
            continue
        scores = []
        for t in grid:
            pred = probs[:, k] >= t
            tp, fp, fn = (pred & pos).sum(), (pred & ~pos).sum(), (~pred & pos).sum()
            scores.append(2 * tp / max(1, 2 * tp + fp + fn))
        best.append(float(grid[int(np.argmax(scores))]))
    return best


def _fit_temperature(logits, targets, multi: bool) -> float:
    """A temperatura que deixa a confiança honesta na validação (a menor perda): 90% passa a
    querer dizer acertar 9 em 10. Não muda a resposta, só a confiança."""
    import torch
    import torch.nn.functional as F

    log_t = torch.zeros((), requires_grad=True)
    optimizer = torch.optim.LBFGS([log_t], lr=0.1, max_iter=100)

    def loss_of():
        z = logits / log_t.exp()
        return F.binary_cross_entropy_with_logits(z, targets) if multi else F.cross_entropy(z, targets)

    def closure():
        optimizer.zero_grad()
        loss = loss_of()
        loss.backward()
        return loss

    optimizer.step(closure)
    value = float(log_t.exp())
    return min(10.0, max(0.05, value)) if math.isfinite(value) else 1.0


def _calibration_error(probs, targets, bins: int = 10) -> float:
    """O ECE: a diferença média entre a confiança e o acerto, em faixas de confiança."""
    import numpy as np

    confidence = probs.max(1)
    right = probs.argmax(1) == targets
    total = 0.0
    edges = np.linspace(0, 1, bins + 1)
    for low, high in zip(edges[:-1], edges[1:]):
        inside = (confidence > low) & (confidence <= high)
        if inside.any():
            total += inside.mean() * abs(confidence[inside].mean() - right[inside].mean())
    return float(total)


class Exported:
    """O que vai para o ONNX: o modelo, a média com o espelho (TTA), a temperatura e o softmax
    (uma categoria) ou a sigmoide (vários rótulos)."""

    @staticmethod
    def build(model, temperature: float, tta: bool, multi: bool):
        import torch

        class Head(torch.nn.Module):
            def __init__(self):
                super().__init__()
                self.model = model

            def forward(self, x):
                logits = self.model(x)
                if tta:
                    logits = (logits + self.model(torch.flip(x, dims=[3]))) / 2
                logits = logits / temperature
                return torch.sigmoid(logits) if multi else torch.softmax(logits, dim=1)

        return Head()


def _teacher(job: dict, cfg: dict, classes: list[str], device, memory_format):
    """O professor da destilação: o melhor modelo de um treino anterior do projeto, com as mesmas
    categorias. `None` sem destilação."""
    import timm
    import torch

    run = str(cfg.get("distill_run") or "").strip()
    if not run:
        return None
    folder = Path(job.get("runs_dir") or Path(job["out_dir"]).parent) / run
    best = folder / "best.pt"
    if not best.is_file():
        raise ValueError(f"O treino professor ({run}) não tem o modelo salvo (best.pt): escolha um treino concluído.")
    info_path = folder / "meta.json"
    job_path = folder / "job.json"
    old_job = json.loads(job_path.read_text(encoding="utf-8")) if job_path.is_file() else {"train": {}}
    info = json.loads(info_path.read_text(encoding="utf-8")) if info_path.is_file() else {}
    if info.get("task", old_job.get("task")) != job["task"]:
        raise ValueError("O treino professor é de outra tarefa.")
    teacher_classes = info.get("classes")
    if teacher_classes is not None and teacher_classes != classes:
        raise ValueError("O treino professor tem outras categorias: a destilação pede as mesmas.")
    name = info.get("model") or old_job["train"]["model"]
    teacher = timm.create_model(name, pretrained=False, num_classes=len(classes))
    teacher.load_state_dict(torch.load(best, map_location="cpu"))
    size = int(info.get("size") or old_job["train"].get("img_size") or 0)
    if not size:
        from timm.data import resolve_model_data_config

        size = int(resolve_model_data_config(teacher)["input_size"][1])
    teacher.to(device, memory_format=memory_format).eval()
    for p in teacher.parameters():
        p.requires_grad_(False)
    emit("stage", stage="prepare", message=f"Destilação: o professor é o treino {run} ({name}, {size} px)")
    return teacher, size


def _unlabeled(folder: str) -> list[str]:
    path = Path(folder)
    if not path.is_dir():
        raise ValueError(f"A pasta das imagens sem rótulo não existe: {folder}")
    return [str(p) for p in _image_files(path)]


def run(job: dict) -> None:
    import numpy as np
    import timm
    import torch
    import torch.nn.functional as F
    from huggingface_hub import try_to_load_from_cache
    from timm.data import resolve_model_data_config
    from timm.utils import ModelEmaV3

    from .gpuaug import make_batch as gpu_batch
    from .gpuaug import normalize, to_device

    cfg = job["train"]
    multi = job.get("task") == "multilabel"
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))

    emit("stage", stage="prepare", message="Lendo as imagens")
    if multi:
        classes, train_samples, val_samples = _build_multilabel(job["data"])
    else:
        classes = _classes(_split_dirs(Path(job["data"]["dir"]))[0] or Path(job["data"]["dir"]))
        if len(classes) < 2:
            raise ValueError("A pasta precisa de pelo menos duas subpastas (uma por categoria).")
    k = len(classes)

    def create(path):
        overlay = {"pretrained_cfg_overlay": {"file": str(path)}} if path else {}
        return timm.create_model(cfg["model"], pretrained=True, num_classes=k, **overlay)

    repo, file = f"timm/{cfg['model']}", "model.safetensors"
    model = weights.load(job, f"{cfg['model']}.safetensors", f"https://huggingface.co/{repo}/resolve/main/{file}",
                         try_to_load_from_cache(repo, file), create)
    data_cfg = resolve_model_data_config(model)
    if cfg.get("img_size"):
        data_cfg["input_size"] = (3, int(cfg["img_size"]), int(cfg["img_size"]))
    size = int(data_cfg["input_size"][1])

    if not multi:
        classes, train_samples, val_samples = _build_samples(job["data"])
    recipe_list = recipes(job.get("copies"))
    copies = len(recipe_list)
    if not train_samples or not val_samples:
        raise ValueError("Imagens de menos para treinar e validar.")

    def multi_hot(labels) -> list[float]:
        row = [0.0] * k
        for i in labels:
            row[i] = 1.0
        return row

    def targets_of(samples):
        if multi:
            return torch.tensor([multi_hot(t) for _, t in samples], dtype=torch.float32)
        return torch.tensor([t for _, t in samples])

    # O que se repete nos dois turnos (com e sem os pseudo-rótulos).
    epochs = int(cfg.get("epochs", 30))
    last_path, saved = out_dir / "last.pt", None
    if job.get("resume") and last_path.is_file():
        saved = torch.load(last_path, map_location="cpu", weights_only=False)
        emit("resume", epoch=saved["epoch"])
    pseudo = list(saved.get("pseudo", [])) if saved else []
    turn = int(saved.get("turn", 1)) if saved else 1
    unlabeled_dir = option(cfg, "unlabeled_dir")
    pseudo_epochs = option(cfg, "pseudo_epochs") or max(1, epochs // 2)
    total_epochs = epochs + (pseudo_epochs if unlabeled_dir else 0)

    val_targets = targets_of(val_samples).to(device)
    mean, std = data_cfg["mean"], data_cfg["std"]
    use_amp = device.type == "cuda"
    memory_format = torch.channels_last if use_amp else torch.contiguous_format
    model.to(device, memory_format=memory_format)
    if saved:
        model.load_state_dict(saved["model"])
    amp_dtype = perf.precision() if use_amp and cfg.get("precision") != 32 else torch.float32

    # As opções avançadas.
    smoothing = option(cfg, "label_smoothing")
    mixup, cutmix, mix_prob = option(cfg, "mixup"), option(cfg, "cutmix"), option(cfg, "mix_prob")
    freeze_epochs = min(option(cfg, "freeze_epochs"), epochs)
    layer_decay = option(cfg, "layer_decay")
    tta = option(cfg, "tta")
    teacher = _teacher(job, cfg, classes, device, memory_format)
    alpha, kd_t = option(cfg, "distill_alpha"), option(cfg, "distill_temperature")

    state = {"items": None, "train_bank": None, "val_bank": None, "pixel_scale": None, "train_targets": None}

    def load_banks(extra):
        """As imagens do treino (com os pseudo-rótulos `extra`) e da validação, lidas uma vez."""
        for key in ("train_bank", "val_bank"):
            if state[key] is not None:
                state[key].close()
        samples = train_samples + [(p, t) for p, t in extra]
        train_bank, pixel_scale, val_bank, workers, place = _load_images(samples, val_samples, size, cfg, device, out_dir)
        state.update(train_bank=train_bank, val_bank=val_bank, pixel_scale=pixel_scale,
                     train_targets=targets_of(samples), samples=samples, workers=workers, place=place,
                     items=[(i, r) for r in range(-1, copies) for i in range(len(samples))])

    load_banks(pseudo if turn == 2 else [])
    items = state["items"]
    if copies:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {copies} de cada imagem de treino ({len(train_samples)} → {len(items)})")
    emit("dataset", classes=classes, train=len(items), val=len(val_samples))

    # O balanceamento das categorias: o peso de cada uma (na perda) ou o sorteio dos lotes.
    counts = state["train_targets"].float().sum(0) if multi else torch.bincount(state["train_targets"], minlength=k).float()
    balance = option(cfg, "balance")
    if balance == "auto":
        present = counts[counts > 0]
        unbalanced = present.numel() > 1 and float(present.max() / present.min()) >= UNBALANCED
        balance = "loss" if unbalanced else "none"
        if unbalanced:
            emit("stage", stage="prepare",
                 message=f"Categorias desbalanceadas ({int(present.max())} × {int(present.min())} imagens): a perda pesa as menores")
    class_weight = torch.ones(k, device=device)
    pos_weight = None
    n_samples = len(state["train_targets"])
    if balance == "loss":
        if multi:
            pos_weight = ((n_samples - counts) / counts.clamp(min=1)).clamp(1, 10).to(device)
        else:
            class_weight = (n_samples / (k * counts.clamp(min=1))).clamp(0.1, 10).to(device)

    asked = int(cfg.get("batch_size") or 0)
    batch, graph = asked or perf.first_batch(len(items)), False
    if saved:
        batch, graph = saved["batch"], saved["graph"]
    # A gravação da rede na GPU repete sempre o mesmo caminho: com partes congeladas no começo,
    # ela fica de fora.
    graph_allowed = freeze_epochs == 0
    if not saved and use_amp and total_epochs * len(items) // batch > 1000:
        emit("stage", stage="prepare", message="Medindo a placa para escolher o lote")
        batch, graph = perf.tune(model, size, batch, memory_format, amp_dtype, len(items), grow=not asked)
    graph = graph and graph_allowed
    lr = float(cfg.get("lr", 5e-4)) * (1 if asked else math.sqrt(max(1, batch / perf.BASE_BATCH)))
    emit("stage", stage="prepare",
         message=f"Desempenho: lote {batch}, {str(amp_dtype)[6:]}"
                 f"{', rede gravada na GPU' if graph else ''}")
    (out_dir / "perf.json").write_text(json.dumps({
        "batch_size": batch, "workers": state["workers"], "cache": state["place"], "graph": graph, "lr": lr}),
        encoding="utf-8")
    (out_dir / "meta.json").write_text(json.dumps({"task": job.get("task"), "classes": classes, "model": cfg["model"],
                                                   "size": size}), encoding="utf-8")

    def epoch_plan():
        n = len(state["items"])
        few = n < MIN_STEPS * batch
        return few, (MIN_STEPS if few else n // batch)

    def epoch_order():
        n = len(state["items"])
        few, steps = epoch_plan()
        if balance == "sampler":
            targets = state["train_targets"]
            if multi:
                per = (targets / counts.clamp(min=1)).sum(1) / targets.sum(1).clamp(min=1)
                per = torch.where(targets.sum(1) > 0, per, 1 / counts.clamp(min=1).max())
            else:
                per = 1 / counts.clamp(min=1)[targets]
            weights_items = per[[i for i, _ in state["items"]]]
            return torch.multinomial(weights_items, steps * batch, replacement=True)
        if few:
            return torch.randint(n, (MIN_STEPS * batch,))
        return torch.randperm(n)

    def make_batch(chosen):
        pairs = [state["items"][j] for j in chosen]
        ready = gpu_batch(state["train_bank"].data, state["train_bank"].sizes, pairs, recipe_list,
                          state["pixel_scale"], size, mean, std, device=device)
        targets = to_device(state["train_targets"][[i for i, _ in pairs]], device)
        return ready.contiguous(memory_format=memory_format), targets

    torch.backends.cudnn.benchmark = use_amp and not perf.is_rocm()

    def make_optimizer(base_lr: float, steps_total: int, steps_per_epoch: int):
        weight_decay = option(cfg, "weight_decay")
        if layer_decay < 1.0:
            from timm.optim._param_groups import param_groups_layer_decay

            groups = param_groups_layer_decay(model, weight_decay=weight_decay, layer_decay=layer_decay,
                                              no_weight_decay_list=getattr(model, "no_weight_decay", lambda: ())())
            for g in groups:
                g["lr"] = base_lr * g.pop("lr_scale", 1.0)
            optimizer = torch.optim.AdamW(groups, lr=base_lr, fused=device.type == "cuda")
        else:
            # fused: o AdamW numa conta só na GPU (sem ele, o passo de lote 32 levava quase o dobro).
            optimizer = torch.optim.AdamW(model.parameters(), lr=base_lr, weight_decay=weight_decay,
                                          fused=device.type == "cuda")
        warmup = min(steps_total // 10, max(0, round(option(cfg, "warmup_epochs") * steps_per_epoch)))

        def lr_factor(step: int) -> float:
            if step < warmup:
                return (step + 1) / warmup
            progress = (step - warmup) / max(1, steps_total - warmup)
            return 0.5 * (1 + math.cos(math.pi * progress))

        return optimizer, torch.optim.lr_scheduler.LambdaLR(optimizer, lr_factor)

    _, steps = epoch_plan()
    if turn == 2:
        optimizer, scheduler = make_optimizer(lr * 0.5, pseudo_epochs * steps, steps)
    else:
        optimizer, scheduler = make_optimizer(lr, epochs * steps, steps)
    # A régua da perda: a de quem chuta (a mesma chance para todas) e a menor possível.
    ruler = {}
    if not multi:
        right, wrong = 1 - smoothing + smoothing / k, smoothing / k
        floor = -right * math.log(right) - (k - 1) * wrong * math.log(wrong) if wrong > 0 else 0.0
        ruler = {"loss_guess": math.log(k), "loss_floor": floor}
    scaler = torch.amp.GradScaler("cuda", enabled=use_amp and amp_dtype == torch.float16)
    ema = ModelEmaV3(model, decay=option(cfg, "ema_decay"), use_warmup=True) if option(cfg, "ema") else None
    net = model
    if graph:
        sample, _ = make_batch(list(range(batch)) if len(items) >= batch else [0] * batch)
        try:
            net = perf.graphed(model.train(), sample, amp_dtype)
        except Exception as exc:  # noqa: BLE001 - sem a gravação o treino só fica mais lento
            emit("stage", stage="prepare", message=f"A rede não pôde ser gravada na GPU: {exc}")
            graph = False
    best_score, best_loss, best_path = -1.0, math.inf, out_dir / "best.pt"
    done_epochs, best_epoch, global_step = 0, 0, 0
    if saved:
        optimizer.load_state_dict(saved["optimizer"])
        scheduler.load_state_dict(saved["scheduler"])
        scaler.load_state_dict(saved["scaler"])
        if ema is not None and saved.get("ema") is not None:
            ema.module.load_state_dict(saved["ema"])
        done_epochs, best_epoch = saved["epoch"], saved["best_epoch"]
        best_score, best_loss = saved.get("best_score", saved.get("best_acc", -1.0)), saved["best_loss"]
        global_step = int(saved.get("step", done_epochs * steps))
        saved = None
    point = ResumePoint(last_path)

    def save_point(epoch: int) -> None:
        point.save({"epoch": epoch, "model": model.state_dict(), "optimizer": optimizer.state_dict(),
                    "scheduler": scheduler.state_dict(), "scaler": scaler.state_dict(), "batch": batch, "graph": graph,
                    "best_epoch": best_epoch, "best_score": best_score, "best_loss": best_loss,
                    "ema": ema.module.state_dict() if ema is not None else None, "step": global_step,
                    "turn": turn, "pseudo": pseudo})

    def judge():
        """O modelo que vale (a média dos pesos, com a EMA) para validar, salvar e exportar."""
        return ema.module if ema is not None else model

    def soft(targets):
        y = targets.float() if multi else F.one_hot(targets, k).float()
        return y * (1 - smoothing) + smoothing / (2 if multi else k)

    def mix(images, y):
        """Mixup (a média de duas imagens) ou CutMix (um pedaço de uma na outra), com os rótulos
        na mesma proporção."""
        if not (mixup > 0 or cutmix > 0) or torch.rand(()) >= mix_prob:
            return images, y
        use_cut = cutmix > 0 and (mixup <= 0 or torch.rand(()) < 0.5)
        lam = float(np.random.beta(cutmix, cutmix) if use_cut else np.random.beta(mixup, mixup))
        perm = torch.randperm(images.size(0), device=images.device)
        if use_cut:
            h, w = images.shape[-2:]
            cut_h, cut_w = int(h * math.sqrt(1 - lam)), int(w * math.sqrt(1 - lam))
            cy, cx = np.random.randint(h), np.random.randint(w)
            y0, y1 = max(0, cy - cut_h // 2), min(h, cy + cut_h // 2)
            x0, x1 = max(0, cx - cut_w // 2), min(w, cx + cut_w // 2)
            images = images.clone()
            images[..., y0:y1, x0:x1] = images[perm][..., y0:y1, x0:x1]
            lam = 1 - (y1 - y0) * (x1 - x0) / (h * w)
        else:
            images = images * lam + images[perm] * (1 - lam)
        return images, y * lam + y[perm] * (1 - lam)

    def hard_loss(logits, y):
        logits = logits.float()
        if multi:
            return F.binary_cross_entropy_with_logits(logits, y, pos_weight=pos_weight)
        return -(y * F.log_softmax(logits, 1) * class_weight).sum(1).mean()

    def distill_loss(logits, images):
        teacher_model, teacher_size = teacher
        x = images if images.shape[-1] == teacher_size else F.interpolate(
            images, size=(teacher_size, teacher_size), mode="bilinear", align_corners=False)
        with torch.no_grad():
            t = teacher_model(x).float()
        s = logits.float()
        if multi:
            return F.binary_cross_entropy_with_logits(s / kd_t, torch.sigmoid(t / kd_t)) * kd_t ** 2
        return F.kl_div(F.log_softmax(s / kd_t, 1), F.softmax(t / kd_t, 1), reduction="batchmean") * kd_t ** 2

    def set_frozen(frozen: bool):
        head = {id(p) for p in model.get_classifier().parameters()}
        for p in model.parameters():
            p.requires_grad_(not frozen or id(p) in head)

    def evaluate(module):
        """As saídas (logits) de toda a validação, com a média do espelho se o TTA está ligado."""
        module.eval()
        outputs = []
        val_images = state["val_bank"].data
        with torch.no_grad(), perf.autocast(device.type, amp_dtype):
            for start in range(0, len(val_images), batch):
                chunk = val_images[start:start + batch].to(device).float() / 255
                x = normalize(chunk, mean, std).contiguous(memory_format=memory_format)
                logits = module(x).float()
                if tta:
                    logits = (logits + module(torch.flip(x, dims=[3])).float()) / 2
                outputs.append(logits)
        return torch.cat(outputs)

    def val_metrics(logits):
        """A perda e a métrica principal (acurácia; com vários rótulos, o mAP) e o resto."""
        if multi:
            loss = float(F.binary_cross_entropy_with_logits(logits, val_targets))
            probs = torch.sigmoid(logits).cpu().numpy()
            m_ap, f1, *_ = _multilabel_scores(probs, val_targets.cpu().numpy(), [option(cfg, "threshold")] * k)
            return loss, m_ap, {"val_map": m_ap, "val_f1": f1}
        loss = float(F.cross_entropy(logits, val_targets, label_smoothing=smoothing))
        acc = float((logits.argmax(1) == val_targets).float().mean())
        return loss, acc, {"val_acc": acc}

    throttle = Throttle()
    patience, every = int(cfg.get("patience") or 0), max(1, int(cfg.get("validate_every") or 1))

    def fit(first: int, last: int, first_turn: bool):
        """As épocas `first`..`last` (numeração do treino inteiro). Devolve se parou cedo."""
        nonlocal best_score, best_loss, best_epoch, global_step
        for epoch in range(first, last + 1):
            frozen = first_turn and epoch <= freeze_epochs
            set_frozen(frozen)
            if frozen and epoch == 1:
                emit("stage", stage="train", message=f"Só a última camada treina nas primeiras {freeze_epochs} épocas")
            model.train()
            started, seen = time.monotonic(), 0
            total_loss = torch.zeros((), device=device)
            order = epoch_order()
            _, steps_now = epoch_plan()
            chunks = [order[(s - 1) * batch:s * batch].tolist() for s in range(1, steps_now + 1)]
            for step, (images_b, targets) in enumerate(Prefetch(make_batch, chunks, device), 1):
                images_b, y = mix(images_b, soft(targets))
                with perf.autocast(device.type, amp_dtype, cache_enabled=not graph):
                    logits = net(images_b)
                    loss = hard_loss(logits, y)
                    if teacher is not None:
                        loss = (1 - alpha) * loss + alpha * distill_loss(logits, images_b)
                optimizer.zero_grad(set_to_none=True)
                scaler.scale(loss).backward()
                scaler.step(optimizer)
                scaler.update()
                scheduler.step()
                global_step += 1
                if ema is not None:
                    ema.update(model, step=global_step)
                total_loss += loss.detach().float() * images_b.size(0)
                seen += images_b.size(0)
                if throttle.ready():
                    emit("progress", epoch=epoch, epochs=total_epochs, step=step, steps=steps_now,
                         loss=float(total_loss) / seen)

            train_loss = float(total_loss) / max(1, seen)
            if epoch % every and epoch < last:  # a última sempre valida
                emit("metric", epoch=epoch, epochs=total_epochs, train_loss=train_loss, **ruler,
                     seconds=round(time.monotonic() - started, 1))
                save_point(epoch)
                continue
            val_loss, score, extra = val_metrics(evaluate(judge()))
            # Com poucas imagens de validação a acurácia empata muito: no empate, a menor perda.
            best = score > best_score or (score == best_score and val_loss < best_loss)
            if best:
                best_score, best_loss, best_epoch = score, val_loss, epoch
                _save(judge().state_dict(), best_path)
            emit("metric", epoch=epoch, epochs=total_epochs, train_loss=train_loss, val_loss=val_loss, best=best,
                 **extra, **ruler, seconds=round(time.monotonic() - started, 1))
            save_point(epoch)
            if patience and epoch < last and epoch - best_epoch >= patience:
                emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {best_epoch}")
                return True
        return False

    emit("stage", stage="train", message=f"Treinando na {device_label(device)}")
    if turn == 1 and done_epochs < epochs:
        fit(done_epochs + 1, epochs, True)
        done_epochs = epochs
    if unlabeled_dir and turn == 1:
        # Os pseudo-rótulos: o melhor modelo responde nas imagens sem rótulo; as respostas com
        # confiança alta entram no treino, e o treino segue mais `pseudo_epochs` épocas.
        emit("stage", stage="pseudo", message="Rotulando as imagens sem rótulo com o modelo")
        judge().load_state_dict(torch.load(best_path, map_location=device))
        files = _unlabeled(unlabeled_dir)
        threshold = option(cfg, "pseudo_threshold")
        pseudo = _pseudo_labels(judge(), files, size, mean, std, device, memory_format, amp_dtype, threshold,
                                multi, tta)
        emit("stage", stage="pseudo",
             message=f"Pseudo-rótulos: {len(pseudo)} de {len(files)} imagens com confiança de {threshold:.0%} ou mais")
        turn = 1 if not pseudo else 2
        if pseudo:
            load_banks(pseudo)
            emit("dataset", classes=classes, train=len(state["items"]), val=len(val_samples), pseudo=len(pseudo))
            _, steps = epoch_plan()
            optimizer, scheduler = make_optimizer(lr * 0.5, pseudo_epochs * steps, steps)
    if turn == 2 and done_epochs < total_epochs:
        fit(done_epochs + 1, total_epochs, False)

    point.finish()
    net = None
    state["train_bank"].close()

    emit("stage", stage="export", message="Conferindo o melhor modelo na validação")
    final = judge()
    final.load_state_dict(torch.load(best_path, map_location=device))
    logits = evaluate(final)
    state["val_bank"].close()
    logits_cpu, targets_cpu = logits.cpu(), val_targets.cpu()
    temperature = 1.0
    report = {}
    if option(cfg, "calibrate") and len(val_samples) < CALIBRATION_MIN:
        emit("stage", stage="export", message=f"Calibração pulada: só {len(val_samples)} imagens de validação "
                                              f"(precisa de {CALIBRATION_MIN}; com poucas, ela exagera a confiança)")
    elif option(cfg, "calibrate"):
        temperature = _fit_temperature(logits_cpu, targets_cpu.float() if multi else targets_cpu, multi)
        if not multi:
            before = _calibration_error(torch.softmax(logits_cpu, 1).numpy(), targets_cpu.numpy())
            after = _calibration_error(torch.softmax(logits_cpu / temperature, 1).numpy(), targets_cpu.numpy())
            report.update(ece_before=before, ece_after=after)
            emit("stage", stage="export",
                 message=f"Calibração: temperatura {temperature:.2f}; o erro da confiança foi de {before:.1%} para {after:.1%}"
                 .replace(".", ","))
        else:
            emit("stage", stage="export", message=f"Calibração: temperatura {temperature:.2f}".replace(".", ","))
    per_class, thresholds = _per_class(logits_cpu / temperature, targets_cpu, classes, multi, cfg)
    emit("per_class", **per_class)

    emit("stage", stage="export", message="Gerando o ONNX")
    final.to("cpu", memory_format=torch.contiguous_format).eval()
    wrapped = Exported.build(final, temperature, tta, multi)
    size_hw = data_cfg["input_size"][1:]
    onnx_path = Path(job["onnx_path"])
    export_onnx(wrapped, (1, 3, *size_hw), onnx_path, output_names=["probabilities"])

    metadata = {
        "lerdo": 1,
        "task": "multilabel" if multi else "classification",
        "model": cfg["model"],
        "labels": classes,
        "input": {
            "name": "input", "layout": "NCHW", "color": "RGB", "size": list(size_hw),
            "scale": 1 / 255, "mean": list(mean), "std": list(std),
            # A imagem inteira no quadrado: o lado maior vai ao tamanho (bicúbica), centralizada,
            # e o resto em cinza `pad`. Sem recorte e sem mudar a proporção.
            "resize": "letterbox", "pad": PAD_GRAY, "interpolation": "bicubic",
        },
        "outputs": {"probabilities": "[batch, classes], sigmoide: cada rótulo de 0 a 1, passa do limiar dele"
                    if multi else "[batch, classes], softmax"},
        "temperature": temperature,
        "tta": tta,
        "per_class": per_class,
    }
    if multi:
        metadata.update(thresholds=thresholds, val_map=best_score)
    else:
        metadata["val_acc"] = best_score
    metadata.update(report)

    emit("stage", stage="verify", message="Conferindo o ONNX")
    check_onnx(onnx_path, (1, 3, *size_hw), reference=wrapped)
    precision = option(cfg, "onnx_precision")
    if precision != "fp32":
        metadata["onnx_precision"] = precision
        files = [p for p, _ in val_samples] + [p for p, _ in train_samples]
        metadata.update(lower_precision(onnx_path, precision, files, metadata, out_dir))
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(_finite(metadata), indent=2, ensure_ascii=False), encoding="utf-8")
    # Acertar só o que o chute acertaria (1 em N classes): o ONNX sai, mas com o aviso.
    warning = ""
    if not multi and best_score <= 1 / k + 0.1:
        warning = (f"A acurácia ficou em {best_score:.0%}, perto do chute ({1 / k:.0%}): o modelo "
                   "não aprendeu a separar as categorias. Treine mais épocas, use mais imagens ou "
                   "confira se as pastas estão certas.")
    speed = measure_speed(onnx_path, [p for p, _ in val_samples])
    last_path.unlink(missing_ok=True)  # o treino terminou: não há o que retomar
    result = {"val_map": best_score} if multi else {"val_acc": best_score}
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), warning=warning, speed=speed, **result)


def _pseudo_labels(module, files, size, mean, std, device, memory_format, amp_dtype, threshold, multi, tta):
    """(arquivo, rótulo) das imagens em que o modelo tem confiança de `threshold` ou mais. Com
    vários rótulos, a imagem entra quando todo rótulo está claro (acima do limiar ou abaixo de
    1 − limiar)."""
    import numpy as np
    import torch
    from PIL import Image

    from .gpuaug import normalize
    from .letterbox import letterbox

    module.eval()
    chosen = []
    throttle = Throttle()
    for start in range(0, len(files), 32):
        names, arrays = [], []
        for path in files[start:start + 32]:
            try:
                with Image.open(path) as im:
                    square = letterbox(im.convert("RGB"), size)[0]
            except Exception:  # noqa: BLE001 - uma imagem ruim fica de fora
                continue
            names.append(path)
            arrays.append(np.asarray(square).transpose(2, 0, 1))
        if not arrays:
            continue
        x = torch.from_numpy(np.stack(arrays)).to(device).float() / 255
        x = normalize(x, mean, std).contiguous(memory_format=memory_format)
        with torch.no_grad(), perf.autocast(device.type, amp_dtype):
            logits = module(x).float()
            if tta:
                logits = (logits + module(torch.flip(x, dims=[3])).float()) / 2
        if multi:
            probs = torch.sigmoid(logits).cpu()
            clear = ((probs >= threshold) | (probs <= 1 - threshold)).all(1)
            for name, row, ok in zip(names, probs, clear):
                if ok:
                    chosen.append((name, [int(i) for i in torch.nonzero(row >= threshold).flatten()]))
        else:
            probs = torch.softmax(logits, 1).cpu()
            conf, cls = probs.max(1)
            chosen += [(name, int(c)) for name, p, c in zip(names, conf, cls) if float(p) >= threshold]
        if throttle.ready():
            emit("stage", stage="pseudo", message=f"Rotulando: {min(start + 32, len(files))} de {len(files)}")
    return chosen


def _per_class(logits, targets, classes, multi: bool, cfg: dict):
    """O resultado de cada categoria na validação: a matriz de confusão (uma categoria) ou a AP
    e o limiar de cada rótulo (vários). Devolve as linhas e os limiares."""
    import numpy as np
    import torch

    if multi:
        probs = torch.sigmoid(logits).numpy()
        truth = targets.numpy()
        thresholds = _tune_thresholds(probs, truth) if option(cfg, "tune_thresholds") else [option(cfg, "threshold")] * len(classes)
        m_ap, f1, aps, tp, fp, fn = _multilabel_scores(probs, truth, thresholds)
        rows = []
        for i, name in enumerate(classes):
            rows.append({"label": name, "ap": aps[i], "threshold": thresholds[i],
                         "precision": float(tp[i] / max(1, tp[i] + fp[i])), "recall": float(tp[i] / max(1, tp[i] + fn[i])),
                         "f1": float(2 * tp[i] / max(1, 2 * tp[i] + fp[i] + fn[i])), "count": int(truth[:, i].sum())})
        return {"rows": rows, "map": m_ap, "f1": f1}, thresholds
    predicted = logits.argmax(1).numpy()
    truth = targets.numpy()
    k = len(classes)
    confusion = np.zeros((k, k), dtype=int)
    for t, p in zip(truth, predicted):
        confusion[t, p] += 1
    rows = []
    for i, name in enumerate(classes):
        tp = confusion[i, i]
        fp = confusion[:, i].sum() - tp
        fn = confusion[i, :].sum() - tp
        rows.append({"label": name, "precision": float(tp / max(1, tp + fp)), "recall": float(tp / max(1, tp + fn)),
                     "f1": float(2 * tp / max(1, 2 * tp + fp + fn)), "count": int(confusion[i].sum())})
    return {"rows": rows, "confusion": confusion.tolist(), "labels": classes}, None
