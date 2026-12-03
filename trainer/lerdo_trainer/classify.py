"""Classificação: uma pasta por categoria → modelo do timm afinado → ONNX com as probabilidades.

O job (`job["data"]`):
- `dir`: a pasta base. Com `train/` e `val/` (ou `valid/`, `validation/`) dentro, usa essa
  divisão; senão, cada subpasta é uma categoria e a validação sai por sorteio
  (`val_fraction`, semente fixa).
- `job["copies"]` (opcional): as receitas de filtros, uma cópia a mais de cada imagem de
  treino por receita (veja `augment.py`).

O job (`job["train"]`): `model` (nome do timm), `epochs`, `batch_size`, `lr`, `img_size`
(0: o do modelo), `workers`, `device` (`auto`, `gpu`, `cpu`).
"""

import json
import math
import os
import random
import time
from pathlib import Path

from torchvision.datasets import ImageFolder

from .events import Throttle, emit
from .envinfo import device_label, pick_device
from .letterbox import PAD_GRAY, Letterbox
from .onnx_utils import check_onnx, export_onnx, measure_speed
from .augment import Augment, recipes

VAL_NAMES = ("val", "valid", "validation")
#: O mínimo de lotes por época (veja o DataLoader do treino).
MIN_STEPS = 10


def _transforms(data_cfg: dict):
    """O treino e a validação com letterbox: a imagem nunca é recortada nem muda de proporção.

    No treino, só o que não corta nem deforma: brilho, contraste e saturação variando (antes do
    letterbox, para as faixas ficarem sempre no mesmo cinza) e o espelho na metade das vezes.
    """
    from torchvision import transforms as T

    size = int(data_cfg["input_size"][1])
    tail = [Letterbox(size), T.ToTensor(), T.Normalize(data_cfg["mean"], data_cfg["std"])]
    train = T.Compose([T.ColorJitter(0.2, 0.2, 0.2), T.RandomHorizontalFlip(), *tail])
    return train, T.Compose(tail)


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
    """ImageFolder com a lista de categorias dada: a validação pode não ter todas.

    Fica no nível do módulo: no Windows os processos do DataLoader nascem do zero (spawn) e
    recriam o dataset pelo nome dele no módulo, então ele não pode ser uma classe local.
    """

    def __init__(self, root, classes, transform):
        self._fixed = classes
        super().__init__(root, transform=transform)

    def find_classes(self, directory):
        present = [c for c in self._fixed if (Path(directory) / c).is_dir()]
        return present, {c: self._fixed.index(c) for c in present}


def _with_copies(make, train_tf, copies):
    """O treino com as cópias: o dataset original e um por receita de filtros.

    `make(transform)` cria o dataset de treino com aquela transformação; a receita vem antes do
    resto (cores, espelho e letterbox), então as faixas do letterbox continuam cinza.
    """
    from torch.utils.data import ConcatDataset
    from torchvision import transforms as T

    parts = [make(train_tf)]
    for recipe in recipes(copies):
        parts.append(make(T.Compose([Augment(recipe), train_tf])))
    return parts[0] if len(parts) == 1 else ConcatDataset(parts)


def _build_datasets(data: dict, train_tf, val_tf, copies=None):
    root = Path(data["dir"])
    train_dir, val_dir = _split_dirs(root)
    if train_dir is not None:
        classes = _classes(train_dir)
        train = _with_copies(lambda tf: FixedClasses(train_dir, classes, tf), train_tf, copies)
        return classes, train, FixedClasses(val_dir, classes, val_tf)

    import torch.utils.data as tud

    classes = _classes(root)
    full_train = FixedClasses(root, classes, train_tf)
    full_val = FixedClasses(root, classes, val_tf)
    fraction = float(data.get("val_fraction", 0.2))

    # Sorteio por categoria: toda categoria com 2+ imagens tem pelo menos uma na validação.
    by_class: dict[int, list[int]] = {}
    for index, (_, target) in enumerate(full_train.samples):
        by_class.setdefault(target, []).append(index)
    rng = random.Random(42)
    train_idx, val_idx = [], []
    for indices in by_class.values():
        rng.shuffle(indices)
        n_val = max(1, round(len(indices) * fraction)) if len(indices) > 1 else 0
        val_idx += indices[:n_val]
        train_idx += indices[n_val:]
    # As cópias giradas só no treino: a validação mede as imagens como elas são.
    train = _with_copies(lambda tf: tud.Subset(FixedClasses(root, classes, tf), train_idx), train_tf, copies)
    return classes, train, tud.Subset(full_val, val_idx)


def _sample_paths(dataset) -> list[str]:
    """Os arquivos de um dataset (ImageFolder ou um Subset dele)."""
    indices = getattr(dataset, "indices", None)
    base = getattr(dataset, "dataset", dataset)
    samples = getattr(base, "samples", [])
    if indices is not None:
        return [samples[i][0] for i in indices]
    return [path for path, _ in samples]


def run(job: dict) -> None:
    import timm
    import torch
    from timm.data import resolve_model_data_config

    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))

    emit("stage", stage="prepare", message="Lendo as imagens")
    classes = _classes(_split_dirs(Path(job["data"]["dir"]))[0] or Path(job["data"]["dir"]))
    if len(classes) < 2:
        raise ValueError("A pasta precisa de pelo menos duas subpastas (uma por categoria).")

    # O peso base da pasta `models/base` do Lerdo, se ele estiver lá; senão o timm baixa.
    local = Path(job["base_models"]) / f"{cfg['model']}.safetensors" if job.get("base_models") else None
    if local is not None and local.is_file():
        emit("stage", stage="prepare", message=f"Peso base: {local.name} (local)")
        model = timm.create_model(cfg["model"], pretrained=True, num_classes=len(classes),
                                  pretrained_cfg_overlay={"file": str(local)})
    else:
        model = timm.create_model(cfg["model"], pretrained=True, num_classes=len(classes))
    data_cfg = resolve_model_data_config(model)
    if cfg.get("img_size"):
        data_cfg["input_size"] = (3, int(cfg["img_size"]), int(cfg["img_size"]))
    train_tf, val_tf = _transforms(data_cfg)

    classes, train_ds, val_ds = _build_datasets(job["data"], train_tf, val_tf, job.get("copies"))
    copies = len(recipes(job.get("copies")))
    if copies:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {copies} de cada imagem de treino ({len(train_ds) // (copies + 1)} → {len(train_ds)})")
    emit("dataset", classes=classes, train=len(train_ds), val=len(val_ds))
    if len(train_ds) == 0 or len(val_ds) == 0:
        raise ValueError("Imagens de menos para treinar e validar.")

    workers = int(cfg.get("workers", min(4, os.cpu_count() or 1)))
    batch = int(cfg.get("batch_size", 32))
    loader_args = dict(batch_size=batch, num_workers=workers, pin_memory=device.type == "cuda",
                       persistent_workers=workers > 0)
    # Poucas imagens dariam 1 ou 2 passos por época: o modelo quase não sai do lugar e aprende a
    # responder sempre a mesma classe. Com menos de MIN_STEPS lotes, a época sorteia imagens (com
    # reposição) até ter MIN_STEPS lotes.
    if len(train_ds) < MIN_STEPS * batch:
        sampler = torch.utils.data.RandomSampler(train_ds, replacement=True, num_samples=MIN_STEPS * batch)
        train_dl = torch.utils.data.DataLoader(train_ds, sampler=sampler, drop_last=True, **loader_args)
    else:
        train_dl = torch.utils.data.DataLoader(train_ds, shuffle=True, drop_last=True, **loader_args)
    val_dl = torch.utils.data.DataLoader(val_ds, shuffle=False, **loader_args)

    model.to(device)
    epochs = int(cfg.get("epochs", 30))
    optimizer = torch.optim.AdamW(model.parameters(), lr=float(cfg.get("lr", 5e-4)), weight_decay=0.05)
    steps_total = epochs * max(1, len(train_dl))
    warmup = min(steps_total // 10, len(train_dl))

    def lr_factor(step: int) -> float:
        if step < warmup:
            return (step + 1) / warmup
        progress = (step - warmup) / max(1, steps_total - warmup)
        return 0.5 * (1 + math.cos(math.pi * progress))

    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lr_factor)
    criterion = torch.nn.CrossEntropyLoss(label_smoothing=0.1)
    # bf16 quando a GPU tem (RDNA4, Ampere em diante): o fp16 deu perda NaN no ROCm, e o bf16
    # tem a faixa do fp32, sem precisar do GradScaler.
    use_amp = device.type == "cuda"
    amp_dtype = torch.bfloat16 if use_amp and torch.cuda.is_bf16_supported() else torch.float16
    scaler = torch.amp.GradScaler("cuda", enabled=use_amp and amp_dtype == torch.float16)
    best_acc, best_loss, best_path = -1.0, math.inf, out_dir / "best.pt"
    throttle = Throttle()

    emit("stage", stage="train", message=f"Treinando na {device_label(device)}")
    for epoch in range(1, epochs + 1):
        model.train()
        started, total_loss, seen = time.monotonic(), 0.0, 0
        for step, (images, targets) in enumerate(train_dl, 1):
            images, targets = images.to(device, non_blocking=True), targets.to(device, non_blocking=True)
            with torch.autocast(device_type=device.type, dtype=amp_dtype, enabled=use_amp):
                loss = criterion(model(images), targets)
            optimizer.zero_grad(set_to_none=True)
            scaler.scale(loss).backward()
            scaler.step(optimizer)
            scaler.update()
            scheduler.step()
            total_loss += float(loss) * images.size(0)
            seen += images.size(0)
            if throttle.ready():
                emit("progress", epoch=epoch, epochs=epochs, step=step, steps=len(train_dl),
                     loss=total_loss / seen)

        val_loss, correct, count = 0.0, 0, 0
        model.eval()
        with torch.no_grad(), torch.autocast(device_type=device.type, dtype=amp_dtype, enabled=use_amp):
            for images, targets in val_dl:
                images, targets = images.to(device), targets.to(device)
                logits = model(images)
                val_loss += float(criterion(logits, targets)) * images.size(0)
                correct += int((logits.argmax(1) == targets).sum())
                count += images.size(0)
        acc = correct / max(1, count)
        mean_val_loss = val_loss / max(1, count)
        # Com poucas imagens de validação a acurácia empata muito: no empate, a menor perda.
        best = acc > best_acc or (acc == best_acc and mean_val_loss < best_loss)
        if best:
            best_acc, best_loss = acc, mean_val_loss
            torch.save(model.state_dict(), best_path)
        emit("metric", epoch=epoch, epochs=epochs, train_loss=total_loss / max(1, seen),
             val_loss=mean_val_loss, val_acc=acc, best=best,
             seconds=round(time.monotonic() - started, 1))

    emit("stage", stage="export", message="Gerando o ONNX")
    model.load_state_dict(torch.load(best_path, map_location="cpu"))
    model.to("cpu").eval()
    wrapped = torch.nn.Sequential(model, torch.nn.Softmax(dim=1))
    size = data_cfg["input_size"][1:]
    onnx_path = Path(job["onnx_path"])
    export_onnx(wrapped, (1, 3, *size), onnx_path, output_names=["probabilities"])

    metadata = {
        "lerdo": 1,
        "task": "classification",
        "model": cfg["model"],
        "labels": classes,
        "input": {
            "name": "input", "layout": "NCHW", "color": "RGB", "size": list(size),
            "scale": 1 / 255, "mean": list(data_cfg["mean"]), "std": list(data_cfg["std"]),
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
    check_onnx(onnx_path, (1, 3, *size), reference=wrapped)
    # Acertar só o que o chute acertaria (1 em N classes): o ONNX sai, mas com o aviso.
    warning = ""
    if best_acc <= 1 / len(classes) + 0.1:
        warning = (f"A acurácia ficou em {best_acc:.0%}, perto do chute ({1 / len(classes):.0%}): o modelo "
                   "não aprendeu a separar as categorias. Treine mais épocas, use mais imagens ou "
                   "confira se as pastas estão certas.")
    speed = measure_speed(onnx_path, _sample_paths(val_ds))
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), val_acc=best_acc, warning=warning, speed=speed)
