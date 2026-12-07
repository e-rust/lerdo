"""Detecção, segmentação e pontos-chave: imagens + anotações → RF-DETR afinado → ONNX sem NMS.

A tarefa vem em `job["task"]`: `detection` (caixas), `segmentation` (a máscara de cada objeto) ou
`keypoints` (os pontos de cada objeto, a pose). Só os modelos com licença Apache 2.0: na detecção
Nano, Small, Medium e Large (os outros têm a licença da Roboflow, que pede plano pago para uso
comercial); na segmentação todos, de Nano a 2XLarge; nos pontos-chave o único que há, o Preview.

O job (`job["train"]`): `size` (`nano`, `small`, `medium`, `large`), `epochs`, `batch_size`,
`grad_accum_steps` (os lotes somados antes de cada ajuste), `img_size` (0: o do modelo; na segmentação
e nos pontos-chave ele é arredondado para o múltiplo que o modelo aceita),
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
#: Os tamanhos da segmentação (a classe do RF-DETR e a entrada); todos Apache 2.0.
SEG_SIZES = {"nano": ("RFDETRSegNano", 312), "small": ("RFDETRSegSmall", 384),
             "medium": ("RFDETRSegMedium", 432), "large": ("RFDETRSegLarge", 504),
             "xlarge": ("RFDETRSegXLarge", 624), "2xlarge": ("RFDETRSeg2XLarge", 768)}
#: Os pontos-chave têm um tamanho só.
KEYPOINT_SIZES = {"preview": ("RFDETRKeypointPreview", 576)}
#: As métricas de validação da tarefa, como o RF-DETR as grava no `metrics.csv` (a do EMA
#: primeiro): a que escolhe o checkpoint e as que vão para o app além das das caixas.
TASK_METRICS = {
    "segmentation": {"mask_map50_95": ("val/ema_segm_mAP_50_95", "val/segm_mAP_50_95"),
                     "mask_map50": ("val/ema_segm_mAP_50", "val/segm_mAP_50")},
    "keypoints": {"kp_map50_95": ("val/ema_keypoint_map_50_95", "val/keypoint_map_50_95"),
                  "kp_map50": ("val/ema_keypoint_map_50", "val/keypoint_map_50")},
}
BOX_MAP = ("val/ema_mAP_50_95", "val/mAP_50_95")
#: Até quantas imagens de validação o AP por classe usa (o ONNX roda na CPU).
PER_CLASS_IMAGES = 500
#: O mínimo de ajustes (passos do otimizador) por época.
MIN_STEPS = 10
#: Abaixo deste mAP50 o fim do treino avisa que o modelo detecta mal.
WEAK_MAP50 = 0.3


def _model_class(size: str, task: str = "detection"):
    import rfdetr

    if task == "segmentation":
        if size not in SEG_SIZES:
            raise ValueError(f"Tamanho não permitido: {size!r} (use {', '.join(SEG_SIZES)}).")
        return getattr(rfdetr, SEG_SIZES[size][0])
    if task == "keypoints":
        return getattr(rfdetr, KEYPOINT_SIZES["preview"][0])
    if size not in SIZES:
        raise ValueError(f"Tamanho não permitido: {size!r} (use {', '.join(SIZES)}).")
    return getattr(rfdetr, "RFDETR" + size.capitalize())


def _default_resolution(size: str, task: str) -> int:
    if task == "segmentation":
        return SEG_SIZES.get(size, SEG_SIZES["medium"])[1]
    if task == "keypoints":
        return KEYPOINT_SIZES["preview"][1]
    return SIZES.get(size, 704)


def _fit_resolution(model_cls, resolution: int) -> int:
    """O lado mais próximo que o modelo aceita: múltiplo de `patch_size * num_windows` (12 ou 24
    na segmentação e nos pontos-chave); fora disso o RF-DETR recusa o tamanho."""
    fields = model_cls._model_config_class.model_fields
    block = int(fields["patch_size"].default) * int(fields["num_windows"].default)
    return max(block, round(resolution / block) * block)


def _weights_name(model_cls, size: str, task: str) -> str:
    """O arquivo do peso base (o nome que o RF-DETR usa no cache e no `ModelWeights`)."""
    if task == "detection":
        return "rf-detr-large-2026.pth" if size == "large" else f"rf-detr-{size}.pth"
    return str(model_cls._model_config_class.model_fields["pretrain_weights"].default)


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

    def __init__(self, path: Path, epochs: int, task: str = "detection"):
        super().__init__(daemon=True)
        self.path, self.epochs, self.task = path, epochs, task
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
            values.update({name: _float(row, *keys) for name, keys in TASK_METRICS.get(self.task, {}).items()})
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
    # Na segmentação e nos pontos-chave vale o mAP da máscara e o dos pontos (o primeiro da tarefa).
    keys = next(iter(TASK_METRICS.get(watcher.task, {}).values()), BOX_MAP)
    maps = {}
    for epoch, row in watcher.rows.items():
        value = _float(row, *keys, *BOX_MAP)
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


def _onnx_outputs(path: Path) -> dict[str, list]:
    """As dimensões de cada saída do ONNX (a do lote é um nome)."""
    import onnx

    graph = onnx.load(str(path), load_external_data=False).graph
    return {o.name: [d.dim_value or d.dim_param for d in o.type.tensor_type.shape.dim] for o in graph.output}


def _outputs_doc(task: str, dims: dict) -> dict:
    """O texto de cada saída do ONNX no `.json`."""
    doc = {
        "dets": "[batch, queries, 4] caixas cx, cy, w, h normalizadas (0..1) no quadrado do letterbox",
        "labels": "[batch, queries, classes] logits: aplique sigmoid; sem NMS",
    }
    if task == "segmentation":
        h, w = (dims.get("masks") or [0, 0, "H", "W"])[2:]
        doc["masks"] = (f"[batch, queries, {h}, {w}] logits da máscara de cada consulta, cobrindo o quadrado do "
                        "letterbox inteiro (1/4 da entrada): amplie com interpolação bilinear e use > 0 como objeto")
    elif task == "keypoints":
        shape = dims.get("keypoints") or []
        cols = shape[3] if len(shape) > 3 else "D"
        doc["keypoints"] = (f"[batch, queries, classes * pontos, {cols}] por ponto, no bloco da classe da consulta "
                            "(a classe c usa as linhas c*pontos até (c+1)*pontos-1): x, y normalizados (0..1) no "
                            "quadrado do letterbox; a coluna 2 é o logit de o ponto estar na imagem (sigmoid = "
                            "confiança); as colunas 4 a 6, quando há, são a incerteza (Cholesky da precisão)")
    return doc


def run(job: dict) -> None:
    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)

    task = job.get("task") or "detection"
    emit("stage", stage="prepare", message="Convertendo as anotações")
    batch = int(cfg.get("batch_size") or 4)
    accum = max(1, int(cfg.get("grad_accum_steps") or 4))
    size = cfg.get("size", "medium")
    if task == "keypoints" and size not in KEYPOINT_SIZES:
        size = "preview"  # um tamanho só: o pedido não muda nada
    model_cls = _model_class(size, task)
    default = _default_resolution(size, task)
    resolution = int(cfg.get("img_size") or default)
    if task != "detection":
        resolution = _fit_resolution(model_cls, resolution)
    # Poucas imagens dariam 1 ou 2 ajustes por época, e o modelo sai do treino sem aprender
    # (as caixas com ~10% de confiança). Então: sem somar lotes (1 ajuste por lote) e, ainda
    # faltando, as imagens de treino repetidas até cada época ter MIN_STEPS ajustes.
    summary = prepare(job["data"], out_dir / "dataset", min_train=batch * MIN_STEPS,
                      copies=job.get("copies"), workers=cfg.get("workers"),
                      limit=resolution, task=task)
    # O esquema dos pontos (nomes, esqueleto) vai para o `.json`, e não para o evento.
    points = summary.pop("keypoints", None)
    if summary["copies"]:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {summary['copies']} imagens a mais no treino")
    if summary["train_images"] < batch * accum * MIN_STEPS:
        accum = 1
    emit("dataset", **summary)
    if summary["train"] > summary["train_images"]:
        emit("stage", stage="prepare",
             message=f"Poucas imagens: as {summary['train_images']} de treino repetidas até {summary['train']} por época")

    epochs = int(cfg.get("epochs", 50))
    train_dir = out_dir / "train"
    watcher = MetricsWatcher(train_dir / "metrics.csv", epochs, task)
    # O ponto de retomada que o Lightning grava no fim de cada época.
    last, done_epochs = train_dir / "last.ckpt", 0
    if job.get("resume") and last.is_file():
        done_epochs = _checkpoint_epoch(last)
        watcher.sent = {e - 1 for e in _known_epochs(out_dir / "metrics.jsonl") if e <= done_epochs}
        emit("resume", epoch=done_epochs)
    watcher.start()

    emit("stage", stage="train", message="Treinando o RF-DETR")
    # O tamanho do modelo fica no padrão da classe, se for ele.
    shape = {"resolution": resolution} if resolution != default else {}
    if points:
        # Os pontos do projeto em todas as classes; o RF-DETR troca a cabeça dos pontos do peso
        # base (as 17 da pessoa no COCO) por uma deste tamanho.
        shape["num_keypoints_per_class"] = [len(points["names"])] * len(summary["classes"])
    options = {**shape, **({"gradient_checkpointing": True} if cfg.get("save_memory") else {})}
    from rfdetr.assets.model_weights import ModelWeights, get_model_cache_dir

    name = _weights_name(model_cls, size, task)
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
    if task == "keypoints":
        # O RF-DETR só começa a escolher o melhor checkpoint dos pontos depois de 10 épocas (o mAP
        # deles oscila no começo); num treino curto isso deixaria o primeiro checkpoint.
        args["skip_best_epochs"] = min(10, epochs // 4)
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
    # Sem o `num_keypoints_per_class`: o RF-DETR o tira do checkpoint. Pedido aqui, um esquema
    # diferente do gravado (o RF-DETR pode ter posto uma classe vazia no fim) faria a cabeça dos
    # pontos ser recriada do zero depois de carregar os pesos treinados.
    trained = model_cls(pretrain_weights=str(checkpoint),
                        **{k: v for k, v in shape.items() if k != "num_keypoints_per_class"})
    trained.export(output_dir=str(export_dir))
    produced = sorted(export_dir.rglob("*.onnx"))
    if not produced:
        raise FileNotFoundError("O RF-DETR não gerou o arquivo ONNX.")
    onnx_path = Path(job["onnx_path"])
    onnx_path.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(produced[0], onnx_path)

    input_name, dims = _onnx_input(onnx_path)
    model_name = {"segmentation": f"rf-detr-seg-{size}", "keypoints": "rf-detr-keypoint-preview"}
    metadata = {
        "lerdo": 1,
        "task": task,
        "model": model_name.get(task, f"rf-detr-{size}"),
        "labels": summary["classes"],
        "input": {
            "name": input_name, "layout": "NCHW", "color": "RGB", "size": dims[2:],
            # A imagem inteira no quadrado: o lado maior vai ao tamanho, centralizada, e o resto
            # em cinza `pad`; as caixas saem em 0..1 desse quadrado (o teste volta à imagem).
            "resize": "letterbox", "pad": PAD_GRAY, "scale": 1 / 255,
            "mean": [0.485, 0.456, 0.406], "std": [0.229, 0.224, 0.225],
        },
        "outputs": _outputs_doc(task, _onnx_outputs(onnx_path)),
        "checkpoint": str(checkpoint),
    }
    if points:
        # O esqueleto: os pares de pontos ligados por uma linha, contados a partir de 0.
        metadata.update(keypoint_names=points["names"], skeleton=points["skeleton"],
                        flip_idx=points.get("flip_idx"))
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")

    emit("stage", stage="verify", message="Conferindo o ONNX")
    shape = [1 if not isinstance(d, int) or d == 0 else d for d in dims]
    check_onnx(onnx_path, shape)
    valid_dir = out_dir / "dataset" / "valid"
    warning = _weak_model_warning(onnx_path, metadata, valid_dir, watcher.best_map50)
    rows = per_class_ap(onnx_path, metadata, valid_dir)
    if rows:
        emit("per_class", rows=rows)
        metadata["per_class"] = rows
        meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")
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


def per_class_ap(onnx_path: Path, metadata: dict, valid_dir: Path) -> list[dict]:
    """O AP de cada classe na validação, pelo próprio ONNX (o arquivo entregue) e o pycocotools:
    `label`, `ap50_95`, `ap50` (`None` sem objeto da classe na validação) e `count` (os objetos
    dela). Na segmentação o AP é o das máscaras, nos pontos-chave o dos pontos (OKS); nas duas,
    `box_ap50_95` e `box_ap50` trazem o das caixas. Vazio se não deu para medir.
    """
    emit("stage", stage="verify", message="Medindo o AP de cada classe na validação")
    started = time.monotonic()
    try:
        rows = _per_class_ap(onnx_path, metadata, valid_dir)
    except Exception as exc:  # noqa: BLE001 - a medida não pode derrubar o treino que deu certo
        emit("stage", stage="verify", message=f"AP por classe não medido: {exc}")
        return []
    emit("stage", stage="verify", message=f"AP por classe em {time.monotonic() - started:.0f} s")
    return rows


def _per_class_ap(onnx_path: Path, metadata: dict, valid_dir: Path) -> list[dict]:
    import contextlib
    import io

    import numpy as np
    from PIL import Image
    from pycocotools import mask as coco_mask
    from pycocotools.coco import COCO
    from pycocotools.cocoeval import COCOeval

    from .predict import _session
    from .predict_shapes import decode

    task, labels = metadata["task"], metadata["labels"]
    quiet = io.StringIO()  # o pycocotools fala muito na saída padrão
    with contextlib.redirect_stdout(quiet):
        gt = COCO(str(valid_dir / "_annotations.coco.json"))
    images = sorted(gt.dataset["images"], key=lambda i: i["id"])[:PER_CLASS_IMAGES]
    gt.dataset["images"] = images
    ids = {i["id"] for i in images}
    session = _session(onnx_path)
    found = []
    for info in images:
        with Image.open(valid_dir / info["file_name"]) as im:
            image = im.convert("RGB")
        for item in decode(session, metadata, image):
            # As classes do modelo (0..N-1) são as categorias 1..N do COCO gravado (detdata.py).
            dt = {"image_id": info["id"], "category_id": item["class"] + 1, "score": item["score"],
                  "bbox": item["box"]}
            if "mask" in item:
                rle = coco_mask.encode(np.asfortranarray(item["mask"].astype(np.uint8)))
                rle["counts"] = rle["counts"].decode("ascii")
                dt["segmentation"] = rle
            if "keypoints" in item:
                points = item["keypoints"]
                dt["keypoints"] = [float(v) for x, y, c in points for v in (x, y, max(c, 1e-6))]
            found.append(dt)
    counts = {}
    for ann in gt.dataset["annotations"]:
        if ann["image_id"] in ids and not ann.get("iscrowd"):
            counts[ann["category_id"]] = counts.get(ann["category_id"], 0) + 1

    def evaluate(kind: str) -> dict[int, tuple]:
        if not found:
            return {}
        with contextlib.redirect_stdout(quiet):
            dt = gt.loadRes([dict(d) for d in found])
            run = COCOeval(gt, dt, kind)
            run.params.imgIds = sorted(ids)
            if kind == "keypoints":
                count = len(metadata.get("keypoint_names") or [])
                # Como a validação do RF-DETR: as do COCO para a pessoa (17 pontos), senão 0,05.
                if count != 17:
                    run.params.kpt_oks_sigmas = np.full(count, 0.05)
            run.evaluate()
            run.accumulate()
        precision = run.eval["precision"]  # [limiar de IoU, revocação, classe, área, máx. detecções]
        result = {}
        for k, cat in enumerate(run.params.catIds):
            all_iou = precision[:, :, k, 0, -1]
            at_50 = precision[0, :, k, 0, -1]
            result[cat] = (float(all_iou[all_iou > -1].mean()) if (all_iou > -1).any() else None,
                           float(at_50[at_50 > -1].mean()) if (at_50 > -1).any() else None)
        return result

    main = evaluate({"segmentation": "segm", "keypoints": "keypoints"}.get(task, "bbox"))
    boxes = evaluate("bbox") if task != "detection" else main
    rows = []
    for index, label in enumerate(labels):
        cat, count = index + 1, counts.get(index + 1, 0)
        ap, ap50 = main.get(cat, (None, None)) if count else (None, None)
        if count and ap is None:
            ap, ap50 = 0.0, 0.0  # nenhuma predição: o modelo não acha a classe
        row = {"label": label, "ap50_95": ap, "ap50": ap50, "count": count}
        if task != "detection":
            box, box50 = boxes.get(cat, (None, None)) if count else (None, None)
            row.update(box_ap50_95=box if box is not None or not count else 0.0,
                       box_ap50=box50 if box50 is not None or not count else 0.0)
        rows.append(row)
    return rows
