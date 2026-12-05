"""Detecção: imagens + retângulos → RF-DETR afinado → ONNX sem NMS.

Só os tamanhos com licença Apache 2.0 (Nano, Small, Medium, Large); os outros do RF-DETR
têm a licença da Roboflow, que pede plano pago para uso comercial.

O job (`job["train"]`): `size` (`nano`, `small`, `medium`, `large`), `epochs`, `batch_size`,
`grad_accum_steps` (os lotes somados antes de cada ajuste), `img_size` (0: o do modelo),
`patience` (para depois de tantas épocas sem melhora; 0: não para), `validate_every` (valida a cada
tantas épocas), `precision` (16 ou 32), `save_memory` (menos memória da GPU, mais lento), `lr`, `workers` (os processos que preparam e carregam as imagens; 0: o
automático, veja `perf.py`). Os dados: veja `detdata.py`.
"""

import csv
import json
import shutil
import threading
import time
from pathlib import Path

from .detdata import prepare
from .events import Throttle, emit
from .letterbox import PAD_GRAY
from .onnx_utils import check_onnx, measure_speed
from .perf import loaders
from . import weights

#: A entrada de cada tamanho do modelo.
SIZES = {"nano": 384, "small": 512, "medium": 576, "large": 704}
#: O mínimo de ajustes (passos do otimizador) por época.
MIN_STEPS = 10
#: Abaixo deste mAP50 o fim do treino avisa que o modelo detecta mal.
WEAK_MAP50 = 0.3


def _model_class(size: str):
    import rfdetr

    if size not in SIZES:
        raise ValueError(f"Tamanho não permitido: {size!r} (use {', '.join(SIZES)}).")
    return getattr(rfdetr, "RFDETR" + size.capitalize())


def _float(row: dict, *keys: str):
    """O primeiro valor numérico entre as colunas (vazia: a linha é da outra fase)."""
    for key in keys:
        try:
            return float(row[key])
        except (KeyError, TypeError, ValueError):
            continue
    return None


class MetricsWatcher(threading.Thread):
    """Lê o `metrics.csv` que o RF-DETR (Lightning) grava e manda uma métrica por época.

    O CSV tem, por época, uma linha da validação (mAP) e outra do treino (perda), em qualquer
    ordem: a época só sai quando aparece uma linha da seguinte, ou no fim do treino.
    """

    def __init__(self, path: Path, epochs: int):
        super().__init__(daemon=True)
        self.path, self.epochs = path, epochs
        self.stop = threading.Event()
        self.rows: dict[int, dict] = {}
        self.sent: set[int] = set()
        #: O melhor mAP50 visto (para o aviso de modelo fraco no fim).
        self.best_map50 = None

    def poll(self, final: bool = False) -> None:
        if not self.path.is_file():
            return
        try:
            with open(self.path, encoding="utf-8", newline="") as f:
                rows = list(csv.DictReader(f))
        except OSError:  # o Lightning pode estar gravando
            return
        for row in rows:
            try:
                epoch = int(float(row.get("epoch", "")))
            except ValueError:
                continue
            merged = self.rows.setdefault(epoch, {})
            merged.update({k: v for k, v in row.items() if v not in (None, "")})
        newest = max(self.rows, default=-1)
        for epoch in sorted(self.rows):
            if epoch in self.sent or (epoch == newest and not final):
                continue
            row = self.rows[epoch]
            metric = {"epoch": epoch + 1, "epochs": self.epochs}
            values = {
                "train_loss": _float(row, "train/loss"),
                "val_loss": _float(row, "val/loss"),
                "map50_95": _float(row, "val/ema_mAP_50_95", "val/mAP_50_95"),
                "map50": _float(row, "val/ema_mAP_50", "val/mAP_50"),
            }
            metric.update({k: v for k, v in values.items() if v is not None})
            metric.update(_loss_parts(row))
            if values["map50"] is not None:
                self.best_map50 = max(self.best_map50 or 0.0, values["map50"])
            self.sent.add(epoch)
            emit("metric", **metric)

    def run(self) -> None:
        while not self.stop.wait(2.0):
            self.poll()
        self.poll(final=True)


def _loss_parts(row: dict) -> dict:
    """De que é feita a perda do treino: o nome dos objetos, a posição das caixas e o encaixe delas
    (com os pesos do RF-DETR). Nada se a soma não bater com a perda (outra versão, outros pesos)."""
    parts = {}
    for name, key, weight in (("loss_class", "ce", 1), ("loss_position", "bbox", 5), ("loss_overlap", "giou", 2)):
        last, others = _float(row, f"train/loss_{key}"), _float(row, f"train/loss_{key}_aux")
        if last is None:
            return {}
        parts[name] = weight * (last + (others or 0.0))
    total = _float(row, "train/loss")
    return parts if total and abs(sum(parts.values()) - total) < 0.02 * total else {}


def _report_steps() -> None:
    """Faz o RF-DETR avisar cada passo (`progress`): a barra anda e o app estima o tempo restante.

    O `RFDETR.train` não recebe callbacks, mas o `build_trainer` que ele chama recebe. Só o
    andamento depende disto: se uma versão do RF-DETR mudar, o treino segue sem ele.
    """
    try:
        import rfdetr.training as training
        from pytorch_lightning import Callback

        build = training.build_trainer

        class Steps(Callback):
            def __init__(self):
                self.throttle = Throttle()

            def on_train_batch_end(self, trainer, module, outputs, batch, batch_idx):
                if self.throttle.ready():
                    emit("progress", epoch=trainer.current_epoch + 1, epochs=trainer.max_epochs,
                         step=batch_idx + 1, steps=int(trainer.num_training_batches))

        def with_steps(*args, extra_callbacks=(), **kwargs):
            return build(*args, extra_callbacks=[*extra_callbacks, Steps()], **kwargs)

        training.build_trainer = with_steps
    except (ImportError, AttributeError) as exc:
        emit("stage", stage="train", message=f"Sem o andamento por passo: {exc}")


def _checkpoint_epoch(path: Path) -> int:
    """Quantas épocas o ponto de retomada já fez."""
    import torch

    return int(torch.load(path, map_location="cpu", weights_only=False, mmap=True)["epoch"]) + 1


def _known_epochs(path: Path) -> set[int]:
    """As épocas que o app já tem no gráfico."""
    if not path.is_file():
        return set()
    return {int(json.loads(line)["epoch"]) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()}


def _best_checkpoint(folder: Path) -> Path:
    for name in ("checkpoint_best_total.pth", "checkpoint_best_ema.pth", "checkpoint_best_regular.pth",
                 "checkpoint.pth"):
        if (folder / name).is_file():
            return folder / name
    found = sorted(folder.rglob("*best*.pth")) or sorted(folder.rglob("*.pth"))
    if not found:
        raise FileNotFoundError(f"Nenhum checkpoint em {folder}.")
    return found[0]


def _pick_checkpoint(folder: Path, watcher: "MetricsWatcher") -> Path:
    """O checkpoint para o ONNX: o do fim do treino (`last_ema.pth`), a menos que o "melhor"
    seja claramente melhor que ele no mAP 50-95 de validação.

    O "melhor" do RF-DETR fica no primeiro mAP mais alto e não sai dele num empate. Com poucas
    imagens de validação o mAP chega a 1,0 já na época 0, e o "melhor" ficava sendo um modelo
    quase sem treino: no teste, as formas de teste não passavam de 9% de confiança com ele, e
    com o do fim das 20 épocas saíam com 95%.
    """
    best = _best_checkpoint(folder)
    last = folder / "last_ema.pth"
    if not last.is_file():
        return best
    maps = {}
    for epoch, row in watcher.rows.items():
        value = _float(row, "val/ema_mAP_50_95", "val/mAP_50_95")
        if value is not None:
            maps[epoch] = value
    if not maps:
        return last
    last_map = maps[max(maps)]
    return last if last_map >= max(maps.values()) - 0.01 else best


def _onnx_input(path: Path) -> tuple[str, list]:
    import onnx

    graph = onnx.load(str(path)).graph
    initializers = {i.name for i in graph.initializer}
    first = next(i for i in graph.input if i.name not in initializers)
    dims = [d.dim_value or d.dim_param for d in first.type.tensor_type.shape.dim]
    return first.name, dims


def run(job: dict) -> None:
    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)

    emit("stage", stage="prepare", message="Convertendo as anotações")
    batch = int(cfg.get("batch_size") or 4)
    accum = max(1, int(cfg.get("grad_accum_steps") or 4))
    size = cfg.get("size", "medium")
    resolution = int(cfg.get("img_size") or SIZES.get(size, 704))
    # Poucas imagens dariam 1 ou 2 ajustes por época, e o modelo sai do treino sem aprender
    # (as caixas com ~10% de confiança). Então: sem somar lotes (1 ajuste por lote) e, ainda
    # faltando, as imagens de treino repetidas até cada época ter MIN_STEPS ajustes.
    summary = prepare(job["data"], out_dir / "dataset", min_train=batch * MIN_STEPS,
                      copies=job.get("copies"), workers=cfg.get("workers"),
                      limit=resolution)
    if summary["copies"]:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {summary['copies']} imagens a mais no treino")
    if summary["train_images"] < batch * accum * MIN_STEPS:
        accum = 1
    emit("dataset", **summary)
    if summary["train"] > summary["train_images"]:
        emit("stage", stage="prepare",
             message=f"Poucas imagens: as {summary['train_images']} de treino repetidas até {summary['train']} por época")

    model_cls = _model_class(cfg.get("size", "medium"))
    epochs = int(cfg.get("epochs", 50))
    train_dir = out_dir / "train"
    watcher = MetricsWatcher(train_dir / "metrics.csv", epochs)
    # O ponto de retomada que o Lightning grava no fim de cada época.
    last, done_epochs = train_dir / "last.ckpt", 0
    if job.get("resume") and last.is_file():
        done_epochs = _checkpoint_epoch(last)
        watcher.sent = {e - 1 for e in _known_epochs(out_dir / "metrics.jsonl") if e <= done_epochs}
        emit("resume", epoch=done_epochs)
    watcher.start()

    emit("stage", stage="train", message="Treinando o RF-DETR")
    # O tamanho do modelo fica no padrão da classe, se for ele.
    shape = {"resolution": resolution} if resolution != SIZES.get(size) else {}
    options = {**shape, **({"gradient_checkpointing": True} if cfg.get("save_memory") else {})}
    from rfdetr.assets.model_weights import ModelWeights, get_model_cache_dir

    name = "rf-detr-large-2026.pth" if size == "large" else f"rf-detr-{size}.pth"
    model = weights.load(job, name, ModelWeights.from_filename(name).url, Path(get_model_cache_dir()) / name,
                         lambda path: model_cls(**({"pretrain_weights": str(path)} if path else {}), **options))
    # scale_jitter False: sem o recorte aleatório do RF-DETR. aug_config vazio: sem o espelho
    # sorteado dele e sem o multi_scale (o tamanho sorteado), só valem as cópias do projeto. Como
    # as imagens já chegam quadradas (letterbox em detdata.py), nada é recortado nem muda de
    # proporção.
    workers = loaders(cfg.get("workers"), summary["train"])
    emit("stage", stage="train", message=f"Desempenho: lote {batch}, {workers} processos carregando as imagens")
    (out_dir / "perf.json").write_text(json.dumps({"batch_size": batch, "workers": workers}), encoding="utf-8")
    args = dict(dataset_dir=str(out_dir / "dataset"), epochs=epochs, batch_size=batch,
                grad_accum_steps=accum, lr=float(cfg.get("lr", 1e-4)), output_dir=str(train_dir),
                scale_jitter=False, aug_config={}, multi_scale=False,
                num_workers=workers)
    every = max(1, int(cfg.get("validate_every") or 1))
    args["eval_interval"] = every
    if cfg.get("patience"):  # o RF-DETR conta as validações, e não as épocas
        args.update(early_stopping=True, early_stopping_patience=-(-int(cfg["patience"]) // every),
                    early_stopping_use_ema=True)
    if cfg.get("precision") == 32:
        args["amp_dtype"] = None
    if cfg.get("device") == "cpu":
        args["device"] = "cpu"
    if done_epochs:
        args["resume"] = str(last)
    _report_steps()
    started = time.monotonic()
    try:
        if done_epochs < epochs:  # parado depois da última época, só falta o ONNX
            model.train(**args)
    finally:
        watcher.stop.set()
        watcher.join(timeout=5)
    emit("stage", stage="train", message=f"Treino em {time.monotonic() - started:.0f} s")

    emit("stage", stage="export", message="Gerando o ONNX")
    checkpoint = _pick_checkpoint(train_dir, watcher)
    emit("stage", stage="export", message=f"Exportando {checkpoint.name}")
    export_dir = out_dir / "export"
    if export_dir.exists():
        shutil.rmtree(export_dir)
    trained = model_cls(pretrain_weights=str(checkpoint), **shape)
    trained.export(output_dir=str(export_dir))
    produced = sorted(export_dir.rglob("*.onnx"))
    if not produced:
        raise FileNotFoundError("O RF-DETR não gerou o arquivo ONNX.")
    onnx_path = Path(job["onnx_path"])
    onnx_path.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(produced[0], onnx_path)

    input_name, dims = _onnx_input(onnx_path)
    metadata = {
        "lerdo": 1,
        "task": "detection",
        "model": f"rf-detr-{cfg.get('size', 'medium')}",
        "labels": summary["classes"],
        "input": {
            "name": input_name, "layout": "NCHW", "color": "RGB", "size": dims[2:],
            # A imagem inteira no quadrado: o lado maior vai ao tamanho, centralizada, e o resto
            # em cinza `pad`; as caixas saem em 0..1 desse quadrado (o teste volta à imagem).
            "resize": "letterbox", "pad": PAD_GRAY, "scale": 1 / 255,
            "mean": [0.485, 0.456, 0.406], "std": [0.229, 0.224, 0.225],
        },
        "outputs": {
            "dets": "[batch, queries, 4] caixas cx, cy, w, h normalizadas (0..1) no quadrado do letterbox",
            "labels": "[batch, queries, classes] logits: aplique sigmoid; sem NMS",
        },
        "checkpoint": str(checkpoint),
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")

    emit("stage", stage="verify", message="Conferindo o ONNX")
    shape = [1 if not isinstance(d, int) or d == 0 else d for d in dims]
    check_onnx(onnx_path, shape)
    valid_dir = out_dir / "dataset" / "valid"
    warning = _weak_model_warning(onnx_path, metadata, valid_dir, watcher.best_map50)
    speed = measure_speed(onnx_path, sorted(valid_dir.glob("*")))
    last.unlink(missing_ok=True)  # o treino terminou: não há o que retomar
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), warning=warning, speed=speed)


def _weak_model_warning(onnx_path: Path, metadata: dict, valid_dir: Path, best_map50) -> str:
    """O aviso de modelo fraco, ou "" se está bom.

    O mAP sozinho engana: ele mede a ordem das caixas, e um modelo com tudo em 10% de
    confiança pode ter mAP 1,0. Então a confiança também conta: a melhor caixa de cada imagem
    de validação, pelo próprio ONNX (a mediana delas).
    """
    try:
        from PIL import Image

        from .predict import _detection, _session

        session = _session(onnx_path)
        best = []
        for path in sorted(valid_dir.glob("*"))[:10]:
            if path.suffix.lower() not in {".jpg", ".jpeg", ".png", ".bmp", ".webp", ".tif", ".tiff"}:
                continue
            with Image.open(path) as im:
                result = _detection(session, metadata, im.convert("RGB"), threshold=0.0)
            best.append(result["boxes"][0]["score"] if result["boxes"] else 0.0)
        median = sorted(best)[len(best) // 2] if best else None
    except Exception:  # noqa: BLE001 - o aviso não pode derrubar o treino que deu certo
        median = None
    if best_map50 is not None and best_map50 < WEAK_MAP50:
        return (f"O mAP50 ficou em {best_map50:.0%}: o modelo acha poucas caixas certas. Treine mais "
                "épocas, use mais imagens ou confira as anotações.")
    if median is not None and median < 0.3:
        return (f"O modelo acerta o lugar das caixas, mas com pouca confiança (a melhor caixa de cada "
                f"imagem fica em torno de {median:.0%}). No teste, use uma confiança mínima menor, ou "
                "treine mais épocas para o modelo ficar mais seguro.")
    return ""
