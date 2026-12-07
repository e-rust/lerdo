"""Detecção de anomalia (PatchCore, Roth et al. 2022): treina só com peças boas e aponta o que
foge do normal.

Não há treino por épocas: uma rede pré-treinada (timm) descreve cada pedaço (patch) das imagens
normais, os descritores viram um banco de memória e, numa imagem nova, cada pedaço recebe a
distância até o vizinho mais próximo no banco. Longe de tudo o que já se viu = anomalia.

O job (`job["data"]`):
- `dir`: a pasta base. Subpastas com nome good/normal/ok/bom/boa (sem diferença de maiúsculas)
  são as normais; as outras são defeitos (cada uma, um tipo). Imagens soltas na pasta contam como
  normais. Com `train/` e `test/` dentro (como o MVTec AD), as normais de `train/` treinam e
  `test/*` valida; senão, 80% das normais treinam (semente fixa) e a validação fica com as outras
  20% e todos os defeitos.

O job (`job["train"]`): `model` (uma chave de `MODELS`), `img_size` (0: `DEFAULT_SIZE`), `device`
(`auto`, `gpu`, `cpu`), `batch_size` (0: automático) e as opções do PatchCore (veja `OPTIONS`).

O ONNX recebe `input` [lote, 3, H, W] (letterbox, como na classificação) e devolve `score` [lote]
(o máximo do mapa) e `map` [lote, H, W]. O banco vai dentro do grafo, em float16 (metade do
tamanho; a diferença nas distâncias é desprezível).
"""

import json
import math
import random
import time
from pathlib import Path

import numpy as np
from PIL import Image

from .events import Throttle, emit
from .envinfo import device_label, pick_device
from .letterbox import PAD_GRAY, letterbox
from .onnx_utils import IMAGE_SUFFIXES, SPEED_IMAGES, export_onnx
from . import groups, imgcache, perf, weights

#: Os modelos oferecidos: (nome no timm, rótulo). As licenças dos pesos: Wide ResNet-50, BSD-3
#: (os do torchvision); EfficientNet-B0 e MobileNetV4, Apache-2.0 (os do timm).
MODELS = [
    ("wide_resnet50_2.tv_in1k", "Wide ResNet-50 (o do artigo: mais preciso, mais pesado)"),
    ("efficientnet_b0.ra_in1k", "EfficientNet-B0 (leve e rápido)"),
    ("mobilenetv4_conv_small.e2400_r224_in1k", "MobileNetV4 pequeno (o mais leve)"),
]
DEFAULT_MODEL = "wide_resnet50_2.tv_in1k"
#: O lado da entrada quando `img_size` é 0: o do artigo (lá 256 com recorte a 224; aqui sem recorte).
DEFAULT_SIZE = 256
#: Os nomes das pastas de peças boas (comparados sem maiúsculas).
NORMAL_NAMES = {"good", "normal", "ok", "bom", "boa"}
#: Pastas que não são imagens de peças (as máscaras do MVTec).
SKIP_NAMES = {"ground_truth", "masks", "mask"}
#: As opções do PatchCore em `job["train"]`: chave → (padrão, mínimo, máximo).
OPTIONS = {
    "coreset_ratio": (0.1, 0.001, 1.0),
    "layers": ([2, 3], 0, 4),
    "feature_dim": (1024, 0, 4096),
    "reduction": ("average", None, None),
    "max_bank": (0, 0, 200_000),
    "neighbors": (1, 1, 9),
    "threshold_percentile": (99.0, 50.0, 100.0),
    "blur_sigma": (4.0, 0.0, 16.0),
}
#: O teto do banco no ONNX quando `max_bank` é 0, em bytes (float16): com o Wide ResNet (100 MB
#: até a camada 3) o arquivo fica perto de 170 MB.
BANK_BYTES = 64 * 1024 ** 2
#: O aviso de arquivo grande.
BIG_ONNX = 200 * 1024 ** 2
#: A dimensão da projeção aleatória do coreset (como no artigo): a escolha fica bem mais rápida
#: e quase igual à feita nos descritores inteiros.
CORESET_DIM = 128
#: Quantos itens do banco cada conta de distância cobre: o lote dinâmico multiplica a memória
#: (patches × bloco × 4 bytes por imagem), e o bloco a mantém em ~16 MB por imagem.
BANK_CHUNK = 4096
SEED = 42


def _option(cfg: dict, key: str):
    default, low, high = OPTIONS[key]
    value = cfg.get(key)
    if value is None or value == "":
        return default
    if key == "layers":
        layers = sorted({int(v) for v in (value if isinstance(value, (list, tuple)) else str(value).split(","))})
        if not layers or layers[0] < low or layers[-1] > high:
            raise ValueError(f"`layers` deve ter índices de {low} a {high} (ex.: [2, 3]).")
        return layers
    if key == "reduction":
        if value not in ("average", "random"):
            raise ValueError("`reduction` deve ser `average` ou `random`.")
        return value
    value = type(default)(value)
    if not low <= value <= high:
        raise ValueError(f"`{key}` deve ficar entre {low} e {high} (veio {value}).")
    return value


# ---------------------------------------------------------------------------------------------
# Os dados


def _images(folder: Path, recursive: bool = True) -> list[str]:
    found = folder.rglob("*") if recursive else folder.iterdir()
    return sorted(str(p) for p in found if p.is_file() and p.suffix.lower() in IMAGE_SUFFIXES)


def _groups(folder: Path) -> tuple[list[str], dict[str, list[str]]]:
    """As normais (as subpastas boas e as imagens soltas) e os defeitos por tipo."""
    normal, defects = _images(folder, recursive=False), {}
    for sub in sorted(p for p in folder.iterdir() if p.is_dir() and not p.name.startswith(".")):
        if sub.name.lower() in SKIP_NAMES:
            continue
        files = _images(sub)
        if sub.name.lower() in NORMAL_NAMES:
            normal += files
        elif files:
            defects[sub.name] = files
    return normal, defects


def _build_samples(data: dict):
    """Os tipos de defeito, as normais do treino e a validação como (arquivo, 0 normal | 1 defeito)."""
    root = Path(data["dir"])
    if not root.is_dir():
        raise ValueError(f"A pasta {root} não existe.")
    if (root / "train").is_dir() and (root / "test").is_dir():
        train, ignored = _groups(root / "train")
        if ignored:
            emit("stage", stage="prepare",
                 message=f"Defeitos em train/ ficaram de fora do treino: {', '.join(ignored)}")
        val_normal, defects = _groups(root / "test")
    else:
        normal, defects = _groups(root)
        # Os quadros de um vídeo ficam juntos, no treino ou na validação (`groups.py`).
        train, val_normal = groups.split(normal, 0.2, rng=random.Random(SEED), at_least_one=False)
        val_normal, train = sorted(val_normal), sorted(train)
    val = [(p, 0) for p in val_normal] + [(p, 1) for files in defects.values() for p in files]
    return list(defects), train, val


def _read(paths: list[str], size: int, cfg: dict, label: str) -> "np.ndarray":
    """As imagens no letterbox da entrada (uint8, n × lado × lado × 3), lidas com vários processos."""
    tasks = [("val", p, size) for p in paths]
    workers = perf.readers(cfg.get("workers"), len(tasks))
    out = np.empty((len(paths), size, size, 3), dtype=np.uint8)
    throttle = Throttle()
    for k, image in enumerate(imgcache.stream(imgcache.load, tasks, workers)):
        out[k] = image
        if throttle.ready():
            emit("stage", stage="prepare", message=f"Lendo as imagens de {label}: {k + 1} de {len(paths)}")
    return out


# ---------------------------------------------------------------------------------------------
# O modelo


def _reduction_matrix(channels: int, dim: int, kind: str):
    """A matriz canais → `dim`: a média de canais vizinhos (a média adaptativa do artigo) ou uma
    projeção aleatória. Como matriz, o ONNX a faz com um MatMul só."""
    import torch
    import torch.nn.functional as F

    if kind == "random":
        g = torch.Generator().manual_seed(SEED)
        return torch.randn(channels, dim, generator=g) / math.sqrt(dim)
    eye = torch.eye(channels)
    return F.adaptive_avg_pool1d(eye[:, None, :], dim)[:, 0, :]  # [canais, dim]


def _net(backbone, size: int, projection, sigma: float, neighbors: int):
    import torch
    import torch.nn.functional as F
    from torch import nn

    class Net(nn.Module):
        """A rede inteira do ONNX: descritores → distância ao banco → mapa → escore."""

        def __init__(self):
            super().__init__()
            self.backbone = backbone
            self.size = size
            self.neighbors = neighbors
            if projection is not None:
                self.register_buffer("projection", projection.float())
            else:
                self.projection = None
            radius = int(math.ceil(3 * sigma)) if sigma > 0 else 0
            if radius:
                x = torch.arange(-radius, radius + 1, dtype=torch.float32)
                kernel = torch.exp(-x ** 2 / (2 * sigma ** 2))
                self.register_buffer("kernel", (kernel / kernel.sum()).view(1, 1, 1, -1))
            else:
                self.kernel = None
            self.radius = radius
            self.register_buffer("bank", torch.zeros(0, 1, dtype=torch.float16))

        def embed(self, x):
            """[lote, 3, H, W] → [lote, h, w, D]: a média 3×3 de cada camada (cada patch vê os
            vizinhos), as camadas mais fundas ampliadas à grade da primeira e juntadas."""
            feats = self.backbone(x)
            grid = feats[0].shape[-2:]
            parts = []
            for f in feats:
                f = F.avg_pool2d(f, 3, stride=1, padding=1, count_include_pad=False)
                if f.shape[-2:] != grid:
                    f = F.interpolate(f, size=grid, mode="bilinear", align_corners=False)
                parts.append(f)
            f = torch.cat(parts, 1).permute(0, 2, 3, 1)
            if self.projection is not None:
                f = f @ self.projection
            return f

        def nearest(self, q):
            """A distância de cada patch (n × D) aos `neighbors` vizinhos mais próximos do banco
            (a média deles), em blocos do banco para não pedir n × banco de memória de uma vez."""
            q2 = (q * q).sum(1, keepdim=True)
            best = None
            for start in range(0, self.bank.shape[0], BANK_CHUNK):
                b = self.bank[start:start + BANK_CHUNK].float()
                d2 = q2 - 2 * (q @ b.t()) + (b * b).sum(1)[None]
                if self.neighbors == 1:
                    part = d2.amin(1, keepdim=True)
                    best = part if best is None else torch.minimum(best, part)
                else:
                    k = min(self.neighbors, b.shape[0])
                    part = torch.topk(d2, k, dim=1, largest=False).values
                    best = part if best is None else torch.cat([best, part], 1)
                    if best.shape[1] > self.neighbors:
                        best = torch.topk(best, self.neighbors, dim=1, largest=False).values
            return best.clamp_min(0).sqrt().mean(1)

        def blur(self, m):
            if self.kernel is None:
                return m
            r = self.radius
            m = F.conv2d(F.pad(m, (r, r, 0, 0), mode="replicate"), self.kernel)
            return F.conv2d(F.pad(m, (0, 0, r, r), mode="replicate"), self.kernel.transpose(2, 3))

        def forward(self, x):
            e = self.embed(x)
            n, h, w, d = e.shape
            dist = self.nearest(e.reshape(-1, d)).reshape(n, 1, h, w)
            m = F.interpolate(dist, size=(self.size, self.size), mode="bilinear", align_corners=False)
            m = self.blur(m)[:, 0]
            return m.flatten(1).amax(1), m

    return Net()


def _coreset(features, count: int, device, report) -> "torch.Tensor":
    """Os índices de `count` patches que cobrem o banco todo (k-center guloso): a cada passo, o
    patch mais longe dos já escolhidos. As distâncias numa projeção aleatória de `CORESET_DIM`."""
    import torch

    total = features.shape[0]
    if count >= total:
        return torch.arange(total)
    g = torch.Generator().manual_seed(SEED)
    dim = min(CORESET_DIM, features.shape[1])
    proj = (torch.randn(features.shape[1], dim, generator=g) / math.sqrt(dim)).to(device)
    small = torch.empty(total, dim, device=device)
    for start in range(0, total, 65536):
        small[start:start + 65536] = features[start:start + 65536].to(device).float() @ proj
    chosen = torch.empty(count, dtype=torch.long, device=device)
    first = int(torch.randint(total, (1,), generator=g))
    chosen[0] = first
    nearest = ((small - small[first]) ** 2).sum(1)
    for i in range(1, count):
        # O argmax fica na GPU: sem levar o índice ao processador, a GPU não espera o Python.
        index = nearest.argmax()
        chosen[i] = index
        nearest = torch.minimum(nearest, ((small - small[index]) ** 2).sum(1))
        report(i + 1, count)
    return chosen.cpu()


# ---------------------------------------------------------------------------------------------
# As métricas


def _auroc(scores: np.ndarray, labels: np.ndarray) -> float | None:
    """A área sob a curva ROC pela soma dos postos (Mann-Whitney), com empates pela média."""
    from scipy.stats import rankdata

    pos, neg = int(labels.sum()), int((1 - labels).sum())
    if not pos or not neg:
        return None
    ranks = rankdata(scores)
    return float((ranks[labels == 1].sum() - pos * (pos + 1) / 2) / (pos * neg))


def _best_f1(scores: np.ndarray, labels: np.ndarray) -> dict:
    """O limiar de maior F1 (anomalia: escore >= limiar). Ele vai ao meio do caminho entre o
    escolhido e o escore logo abaixo: uma peça um pouco diferente das da validação não cai do
    outro lado por um triz."""
    order = np.sort(np.unique(scores))
    best = {"f1": -1.0}
    for k, t in enumerate(order):
        pred = scores >= t
        tp = int((pred & (labels == 1)).sum())
        fp = int((pred & (labels == 0)).sum())
        fn = int((~pred & (labels == 1)).sum())
        precision = tp / max(1, tp + fp)
        recall = tp / max(1, tp + fn)
        f1 = 2 * precision * recall / max(1e-12, precision + recall)
        if f1 > best["f1"]:
            below = order[k - 1] if k else t
            best = {"f1": f1, "precision": precision, "recall": recall, "threshold": float((t + below) / 2)}
    return best


# ---------------------------------------------------------------------------------------------
# O treino


def run(job: dict) -> None:
    import timm
    import torch
    from huggingface_hub import try_to_load_from_cache
    from timm.data import resolve_model_data_config

    started = time.monotonic()
    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))
    name = cfg.get("model") or DEFAULT_MODEL
    opts = {key: _option(cfg, key) for key in OPTIONS}
    layers = opts["layers"]

    emit("stage", stage="prepare", message="Procurando as imagens")
    defect_names, train_files, val_samples = _build_samples(job["data"])
    n_val_normal = sum(1 for _, t in val_samples if t == 0)
    emit("dataset", classes=["normal", *defect_names], train=len(train_files), val=len(val_samples))
    if not train_files:
        raise ValueError("Nenhuma imagem normal para treinar: ponha as peças boas numa subpasta "
                         "chamada good, normal, ok, bom ou boa.")
    if not n_val_normal:
        raise ValueError("Imagens normais de menos: a validação precisa de pelo menos uma peça boa "
                         "(com train/ e test/, ponha algumas em test/good).")

    def create(path):
        overlay = {"pretrained_cfg_overlay": {"file": str(path)}} if path else {}
        return timm.create_model(name, pretrained=True, features_only=True, out_indices=tuple(layers), **overlay)

    repo, file = f"timm/{name}", "model.safetensors"
    backbone = weights.load(job, f"{name}.safetensors", f"https://huggingface.co/{repo}/resolve/main/{file}",
                            try_to_load_from_cache(repo, file), create)
    data_cfg = resolve_model_data_config(backbone)
    size = int(cfg.get("img_size") or DEFAULT_SIZE)
    mean, std = data_cfg["mean"], data_cfg["std"]
    channels = sum(backbone.feature_info.channels())
    dim = opts["feature_dim"]
    projection = None
    if dim and channels > dim:
        projection = _reduction_matrix(channels, dim, opts["reduction"])
    else:
        dim = channels
    net = _net(backbone, size, projection, opts["blur_sigma"], opts["neighbors"]).eval().to(device)

    emit("stage", stage="prepare", message=f"Lendo {len(train_files) + len(val_samples)} imagens")
    train_images = _read(train_files, size, cfg, "treino")
    val_images = _read([p for p, _ in val_samples], size, cfg, "validação")
    mean_t = torch.tensor(mean, device=device).view(1, 3, 1, 1)
    std_t = torch.tensor(std, device=device).view(1, 3, 1, 1)
    batch = int(cfg.get("batch_size") or (16 if device.type == "cuda" else 4))

    def tensor(chunk):
        x = torch.from_numpy(chunk).to(device).permute(0, 3, 1, 2).float() / 255
        return (x - mean_t) / std_t

    # Os descritores de todos os patches normais, na memória do computador em float16 (o banco
    # inteiro de muitas imagens não caberia na GPU); o coreset escolhe numa projeção pequena.
    emit("stage", stage="train", message=f"Extraindo os descritores na {device_label(device)}")
    steps = math.ceil(len(train_images) / batch)
    pieces, throttle = [], Throttle()
    with torch.no_grad():
        for step in range(1, steps + 1):
            chunk = train_images[(step - 1) * batch:step * batch]
            e = net.embed(tensor(chunk))
            grid = tuple(e.shape[1:3])
            pieces.append(e.reshape(-1, dim).half().cpu())
            if throttle.ready() or step == steps:
                emit("progress", epoch=1, epochs=1, step=step, steps=steps)
    features = torch.cat(pieces)
    pieces = None
    patches = features.shape[0]

    count = max(1, round(patches * opts["coreset_ratio"]))
    limit = opts["max_bank"] or BANK_BYTES // (2 * dim)
    if count > limit:
        emit("stage", stage="train", message=f"O banco ficaria com {count} patches: limitado a {limit} "
                                             f"(o ONNX ficaria grande e lento)")
        count = limit
    emit("stage", stage="train", message=f"Escolhendo o banco de memória: {count} de {patches} patches "
                                         f"({grid[0]}×{grid[1]} por imagem, {dim} valores cada)")
    coreset_throttle = Throttle(1.0)

    def report(done, total):
        if coreset_throttle.ready():
            emit("stage", stage="train", message=f"Escolhendo o banco de memória: {done} de {total}")

    with torch.no_grad():
        chosen = _coreset(features, count, device, report)
    bank = features[chosen].contiguous()
    features = None
    net.bank = bank.to(device)

    # A validação passa pela mesma rede do ONNX: o limiar vale para o arquivo entregue.
    emit("stage", stage="validate", message=f"Validando em {len(val_images)} imagens")
    scores = []
    with torch.no_grad():
        for start in range(0, len(val_images), batch):
            scores.append(net(tensor(val_images[start:start + batch]))[0].float().cpu())
    scores = torch.cat(scores).numpy().astype(np.float64)
    labels = np.array([t for _, t in val_samples])
    normal_scores, anomaly_scores = scores[labels == 0], scores[labels == 1]

    metrics = {"auroc": None, "f1": None, "precision": None, "recall": None}
    if len(anomaly_scores):
        best = _best_f1(scores, labels)
        threshold = best.pop("threshold")
        metrics.update(best, auroc=_auroc(scores, labels), threshold_source="f1")
    else:
        threshold = float(np.percentile(normal_scores, opts["threshold_percentile"]))
        metrics["threshold_source"] = "percentile"
    metrics.update(threshold=threshold, val_normal_score_mean=float(normal_scores.mean()),
                   val_anomaly_score_mean=float(anomaly_scores.mean()) if len(anomaly_scores) else None)
    emit("metric", epoch=1, epochs=1, seconds=round(time.monotonic() - started, 1),
         **{k: v for k, v in metrics.items() if k != "threshold_source"})

    settings = {"layers": layers, "feature_dim": dim, "reduction": opts["reduction"] if projection is not None else None,
                "bank": int(bank.shape[0]), "patches": int(patches), "coreset_ratio": opts["coreset_ratio"],
                "neighbors": opts["neighbors"], "blur_sigma": opts["blur_sigma"]}
    torch.save({"model": name, "size": size, "mean": list(mean), "std": list(std), "settings": settings,
                "projection": projection, "bank": bank, "threshold": threshold, "metrics": metrics},
               out_dir / "best.pt")
    (out_dir / "perf.json").write_text(json.dumps({"batch_size": batch, "device": device.type,
                                                   "bank": int(bank.shape[0]), "feature_dim": dim}),
                                       encoding="utf-8")

    emit("stage", stage="export", message="Gerando o ONNX")
    net.to("cpu").eval()
    onnx_path = Path(job["onnx_path"])
    export_onnx(net, (1, 3, size, size), onnx_path, output_names=["score", "map"])

    metadata = {
        "lerdo": 1,
        "task": "anomaly",
        "model": name,
        "labels": ["normal", "anomalia"],
        "input": {
            "name": "input", "layout": "NCHW", "color": "RGB", "size": [size, size],
            "scale": 1 / 255, "mean": list(mean), "std": list(std),
            # A imagem inteira no quadrado, como na classificação: sem recorte e sem esticar.
            "resize": "letterbox", "pad": PAD_GRAY, "interpolation": "bicubic",
        },
        "outputs": {
            "score": "[batch], o escore de anomalia da imagem (o máximo de map); >= threshold é anomalia",
            "map": "[batch, H, W], o escore de cada pixel da entrada (no letterbox), suavizado; "
                   "a mesma escala do score",
        },
        "threshold": threshold,
        "threshold_source": metrics["threshold_source"],
        "threshold_percentile": opts["threshold_percentile"] if metrics["threshold_source"] == "percentile" else None,
        "auroc": metrics["auroc"], "f1": metrics["f1"], "precision": metrics["precision"], "recall": metrics["recall"],
        "val_normal_score_mean": metrics["val_normal_score_mean"],
        "val_anomaly_score_mean": metrics["val_anomaly_score_mean"],
        "defects": defect_names,
        "patchcore": settings,
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")

    emit("stage", stage="verify", message="Conferindo o ONNX")
    _check(onnx_path, net, val_images[:4], mean, std, threshold)

    warnings = []
    megabytes = onnx_path.stat().st_size / 1024 ** 2
    if onnx_path.stat().st_size > BIG_ONNX:
        warnings.append(f"O ONNX ficou com {megabytes:.0f} MB: diminua `coreset_ratio`, `max_bank` ou "
                        f"`feature_dim`, ou use um modelo mais leve.")
    if metrics["auroc"] is None:
        warnings.append("Sem imagens com defeito na validação: o limiar saiu só das peças boas "
                        f"(percentil {opts['threshold_percentile']:g}). Ponha algumas com defeito para conferir.")
    elif metrics["auroc"] < 0.8:
        warnings.append(f"O AUROC ficou em {metrics['auroc']:.0%}: o modelo separa mal as peças boas dos "
                        "defeitos. Use mais imagens normais, uma resolução maior ou outro modelo.")
    for text in warnings:
        emit("stage", stage="verify", message=text)
    speed = _measure_speed(onnx_path, [p for p, _ in val_samples])
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), auroc=metrics["auroc"], threshold=threshold,
         size_mb=round(megabytes, 1), warning=" ".join(warnings), speed=speed)


def _check(path: Path, net, images: "np.ndarray", mean, std, threshold: float) -> None:
    """O ONNX no ONNX Runtime (CPU) contra o PyTorch: num lote aleatório de 3 (confere também o
    lote dinâmico) e em imagens da validação. A tolerância é relativa ao limiar: o que importa é
    a mesma resposta, e o escore é uma distância (a escala depende do modelo)."""
    import onnxruntime as ort
    import torch

    session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    size = images.shape[1] if len(images) else net.size
    inputs = [np.random.rand(3, 3, size, size).astype(np.float32)]
    if len(images):
        x = images.astype(np.float32).transpose(0, 3, 1, 2) / 255
        x = (x - np.array(mean, np.float32)[None, :, None, None]) / np.array(std, np.float32)[None, :, None, None]
        inputs.append(x.astype(np.float32))
    scale = max(abs(threshold), 1e-6)
    for x in inputs:
        score, amap = session.run(["score", "map"], {"input": x})
        with torch.no_grad():
            ref_score, ref_map = (t.numpy() for t in net(torch.from_numpy(x)))
        diff = max(float(np.abs(score - ref_score).max()), float(np.abs(amap - ref_map).max())) / scale
        if diff > 2e-3:
            raise RuntimeError(f"O ONNX difere do PyTorch ({diff:.2%} do limiar).")


def _measure_speed(path: Path, images) -> dict:
    """O tempo médio por imagem do ONNX pronto na CPU (o letterbox, o modelo e o mapa de volta à
    imagem), como o `measure_speed` da classificação; vazio se não deu para medir."""
    emit("stage", stage="speed", message="Medindo a velocidade do ONNX")
    try:
        import onnxruntime as ort

        meta = json.loads(path.with_suffix(".json").read_text(encoding="utf-8"))
        session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
        h, w = meta["input"]["size"]
        session.run(None, {"input": np.zeros((1, 3, h, w), np.float32)})  # o aquecimento
        total = model = 0.0
        count = 0
        for p in list(images)[:SPEED_IMAGES]:
            with Image.open(p) as im:
                image = im.convert("RGB")
            begin = time.perf_counter()
            result = predict_one(session, meta, image)
            total += (time.perf_counter() - begin) * 1000
            model += result["model_ms"]
            count += 1
    except Exception as exc:  # noqa: BLE001 - a medição não derruba o treino que deu certo
        emit("stage", stage="speed", message=f"Velocidade não medida: {exc}")
        return {}
    if not count:
        return {}
    speed = {"avg_ms": total / count, "avg_model_ms": model / count, "images": count, "device": "CPU"}

    def ms(value):
        return f"{value:.1f}".replace(".", ",")

    emit("stage", stage="speed",
         message=f"Velocidade: {ms(speed['avg_ms'])} ms por imagem ({ms(speed['avg_model_ms'])} ms no modelo), "
                 f"média de {count} imagens na CPU")
    return speed


# ---------------------------------------------------------------------------------------------
# O uso do ONNX (o `predict.py`)


def predict_one(session, meta: dict, image: Image.Image) -> dict:
    """Roda o ONNX numa imagem: `score`, `anomalous` (score >= limiar), `threshold`, `map` (o
    escore de cada pixel na imagem ORIGINAL, float32 altura × largura: as faixas do letterbox
    saem e o resto volta ao tamanho dela) e `model_ms` (só o `session.run`)."""
    import cv2

    inp = meta["input"]
    h, w = inp["size"]
    image = image.convert("RGB")
    iw, ih = image.size
    square, scale, left, top = letterbox(image, int(w), int(inp.get("pad", PAD_GRAY)))
    x = np.asarray(square, dtype=np.float32) * float(inp.get("scale", 1 / 255))
    x = (x - np.array(inp["mean"], np.float32)) / np.array(inp["std"], np.float32)
    begin = time.perf_counter()
    score, amap = session.run(["score", "map"], {inp.get("name", "input"): x.transpose(2, 0, 1)[None]})
    model_ms = (time.perf_counter() - begin) * 1000
    nw, nh = max(1, round(iw * scale)), max(1, round(ih * scale))
    inside = np.ascontiguousarray(amap[0, top:top + nh, left:left + nw], dtype=np.float32)
    full = cv2.resize(inside, (iw, ih), interpolation=cv2.INTER_LINEAR)
    threshold = float(meta["threshold"])
    return {"score": float(score[0]), "anomalous": bool(score[0] >= threshold), "threshold": threshold,
            "map": full, "model_ms": model_ms}


def heatmap_image(image: Image.Image, amap: "np.ndarray", threshold: float) -> Image.Image:
    """A imagem com o mapa colorido por cima (do azul ao vermelho), do mesmo tamanho dela.

    A escala é fixa em volta do limiar (metade dele = azul, o limiar = amarelo-esverdeado, 1,5 vez
    = vermelho), e não de cada imagem: uma peça boa sai quase sem cor, em vez de ter o seu ponto
    "menos normal" pintado de vermelho. Quanto mais alto o escore, mais opaca a cor (o normal
    quase não muda)."""
    import cv2

    base = np.asarray(image.convert("RGB"), dtype=np.float32)
    amap = np.asarray(amap, dtype=np.float32)
    if amap.shape != base.shape[:2]:
        amap = cv2.resize(amap, (base.shape[1], base.shape[0]), interpolation=cv2.INTER_LINEAR)
    t = max(float(threshold), 1e-6)
    level = np.clip((amap - 0.5 * t) / t, 0, 1)
    colors = cv2.applyColorMap((level * 255).astype(np.uint8), cv2.COLORMAP_JET)[..., ::-1].astype(np.float32)
    alpha = (0.6 * level)[..., None]
    mixed = base * (1 - alpha) + colors * alpha
    return Image.fromarray(np.clip(mixed, 0, 255).astype(np.uint8))
