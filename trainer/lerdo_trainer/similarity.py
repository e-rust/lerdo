"""Semelhança: uma pasta por identidade → um modelo que transforma a imagem num vetor (embedding).

Imagens da mesma identidade ficam perto (o produto escalar dos vetores, que são normalizados, é o
cosseno), e as de identidades diferentes, longe. Serve para "essa imagem parece com quais?" e para
reconhecer itens novos sem treinar de novo: basta pôr as imagens deles no índice.

Os dados são lidos como na classificação (`classify.py`: `job["data"]`, `job["copies"]`, as
imagens na GPU e os lotes montados lá). O treino é o de reconhecimento de rostos: o backbone do
timm sem a cabeça (o vetor do pooling), uma projeção para `embedding_dim` e a normalização L2,
com a perda de margem angular (ArcFace ou CosFace) sobre as identidades do treino. A cabeça da
perda (um vetor por identidade) só existe no treino: o ONNX entrega o vetor.

O job (`job["train"]`), além das opções da classificação: `embedding_dim` (o tamanho do vetor),
`loss` (`arcface` ou `cosface`), `margin` e `scale` (a margem e a escala da perda).

A validação mede a busca: cada imagem de validação procura as mais parecidas entre as outras de
validação e as de treino (`val_recall1`, `val_recall5` e `val_map_r`, o mAP@R). O `best.pt` é o
da melhor recall@1.

No fim, ao lado do ONNX: o `.json` (como o da classificação) e o `<nome>.index.npz`, com o vetor
de todas as imagens do projeto (sem as cópias), para o teste achar os vizinhos sem recalcular.
"""

import json
import math
import time
from pathlib import Path

import numpy as np
from PIL import Image

from .events import Throttle, emit
from .letterbox import PAD_GRAY, letterbox

#: As perdas aceitas em `loss`.
LOSSES = ("arcface", "cosface")
#: Quantas categorias o `top` do teste mostra.
TOP_LABELS = 3


def _options(cfg: dict) -> dict:
    """As opções da semelhança, conferidas: um valor fora da faixa vira erro com o motivo."""
    dim = int(cfg.get("embedding_dim") or 256)
    loss = str(cfg.get("metric_loss") or cfg.get("loss") or "arcface").lower()
    margin = float(cfg.get("margin", 0.3))
    scale = float(cfg.get("scale") or 30.0)
    if not 16 <= dim <= 2048:
        raise ValueError(f"O tamanho do vetor (embedding_dim) vai de 16 a 2048 (veio {dim}).")
    if loss not in LOSSES:
        raise ValueError(f"A perda (loss) é {' ou '.join(LOSSES)} (veio {loss!r}).")
    if not 0 <= margin <= 1:
        raise ValueError(f"A margem (margin) vai de 0 a 1 (veio {margin}).")
    if not 1 <= scale <= 128:
        raise ValueError(f"A escala (scale) vai de 1 a 128 (veio {scale}).")
    return {"embedding_dim": dim, "loss": loss, "margin": margin, "scale": scale}


def _modules():
    """As classes do PyTorch, criadas na primeira chamada: o teste do ONNX (`predict_one`) não
    precisa importar o PyTorch."""
    import torch
    import torch.nn.functional as nnf

    class EmbeddingNet(torch.nn.Module):
        """O backbone, a projeção e a normalização L2: a saída já é o vetor do ONNX."""

        def __init__(self, backbone, dim: int):
            super().__init__()
            self.backbone = backbone
            # O tamanho do vetor do backbone: o `num_features` engana em alguns (o MobileNetV4 tem
            # uma camada depois do pooling, 960 → 1280), então mede com uma imagem em branco.
            was_training = backbone.training
            backbone.eval()
            with torch.no_grad():
                device = next(backbone.parameters()).device
                width = int(backbone(torch.zeros(1, 3, 64, 64, device=device)).shape[-1])
            backbone.train(was_training)
            self.head = torch.nn.Linear(width, dim)

        def forward(self, x):
            return nnf.normalize(self.head(self.backbone(x)), dim=1)

    class MarginLoss(torch.nn.Module):
        """ArcFace (margem no ângulo: cos(θ + m)) ou CosFace (margem no cosseno: cos θ − m).

        Um vetor por identidade (`weight`); o logit é o cosseno entre o embedding e cada um, e a
        margem é tirada só do da identidade certa: para acertar, a imagem precisa ficar mais perto
        do próprio centro que dos outros com folga. A escala deixa o softmax decidido."""

        def __init__(self, dim: int, classes: int, kind: str, margin: float, scale: float):
            super().__init__()
            self.weight = torch.nn.Parameter(torch.empty(classes, dim))
            torch.nn.init.xavier_uniform_(self.weight)
            self.kind, self.margin, self.scale = kind, margin, scale

        def forward(self, embeddings, targets):
            # Em float32: no bf16 o cosseno perto de 1 perde a margem inteira no arredondamento.
            cos = embeddings.float() @ nnf.normalize(self.weight.float(), dim=1).t()
            cos = cos.clamp(-1 + 1e-7, 1 - 1e-7)
            target = cos.gather(1, targets[:, None])
            if self.kind == "arcface":
                m = self.margin
                shifted = target * math.cos(m) - (1 - target.square()).sqrt() * math.sin(m)
                # Depois de π − m o cos(θ + m) voltaria a subir: ali vale a margem do CosFace
                # (o "easy margin" do artigo), para a perda seguir empurrando no sentido certo.
                shifted = torch.where(target > math.cos(math.pi - m), shifted, target - math.sin(math.pi - m) * m)
            else:
                shifted = target - self.margin
            logits = cos.scatter(1, targets[:, None], shifted) * self.scale
            return nnf.cross_entropy(logits, targets)

    return EmbeddingNet, MarginLoss


def _retrieval(queries, query_labels, gallery, gallery_labels, ks=(1, 5)) -> dict:
    """A recall@k e o mAP@R das consultas na galeria (vetores normalizados, na mesma ordem dos
    rótulos). As primeiras `len(queries)` da galeria são as próprias consultas: cada uma fica de
    fora da sua busca. Consulta sem nenhuma outra da mesma identidade na galeria não conta."""
    import torch

    n, total = queries.size(0), gallery.size(0)
    same_count = (query_labels[:, None] == gallery_labels[None, :]).sum(1) - 1  # menos ela mesma
    valid = same_count > 0
    if not bool(valid.any()):
        return {**{f"recall{k}": 0.0 for k in ks}, "map_r": 0.0, "queries": 0}
    depth = int(min(total - 1, max(max(ks), int(same_count.max()))))
    hits = {k: 0.0 for k in ks}
    map_sum = 0.0
    # Em pedaços: a matriz das semelhanças inteira de um projeto grande não caberia.
    rows = max(1, (1 << 26) // max(1, total))
    for start in range(0, n, rows):
        end = min(n, start + rows)
        sims = queries[start:end] @ gallery.t()
        own = torch.arange(start, end, device=sims.device)
        sims[torch.arange(end - start, device=sims.device), own] = -math.inf
        order = sims.topk(depth, dim=1).indices
        relevant = gallery_labels[order] == query_labels[start:end, None]
        keep = valid[start:end]
        for k in ks:
            hits[k] += float((relevant[:, :k].any(1) & keep).sum())
        # mAP@R: a precisão em cada acerto dentro das R primeiras (R = quantas da mesma
        # identidade existem), dividida por R. Vale 1 só se as R primeiras forem todas certas.
        r = same_count[start:end].clamp(min=1)
        rank = torch.arange(1, depth + 1, device=sims.device)
        inside = rank[None, :] <= r[:, None]
        rel = (relevant & inside).float()
        precision = rel.cumsum(1) / rank[None, :]
        ap = (precision * rel).sum(1) / r
        map_sum += float(ap[keep].sum())
    count = int(valid.sum())
    return {**{f"recall{k}": hits[k] / count for k in ks}, "map_r": map_sum / count, "queries": count}


def index_path(onnx_path) -> Path:
    """O índice ao lado do ONNX: `modelo.onnx` → `modelo.index.npz`."""
    onnx_path = Path(onnx_path)
    return onnx_path.with_name(onnx_path.stem + ".index.npz")


def load_index(onnx_path) -> dict:
    """O índice do ONNX: `embeddings` (float32 [N, D]), `paths` e `labels` (listas de texto)."""
    with np.load(index_path(onnx_path), allow_pickle=False) as data:
        return {"embeddings": data["embeddings"].astype(np.float32),
                "paths": [str(p) for p in data["paths"]], "labels": [str(l) for l in data["labels"]]}


def embed(session, meta: dict, image: Image.Image) -> np.ndarray:
    """O vetor (float32 [D], normalizado) da imagem pelo ONNX, com o pré-processamento do `.json`."""
    inp = meta["input"]
    h, w = inp["size"]
    square = letterbox(image.convert("RGB"), int(w), int(inp.get("pad", PAD_GRAY)))[0]
    x = np.asarray(square, dtype=np.float32) * float(inp.get("scale", 1 / 255))
    x = (x - np.array(inp["mean"], dtype=np.float32)) / np.array(inp["std"], dtype=np.float32)
    return session.run(None, {inp["name"]: x.transpose(2, 0, 1)[None]})[0][0].astype(np.float32)


def predict_one(session, meta: dict, image: Image.Image, index: dict, k: int = 5) -> dict:
    """As `k` imagens do índice mais parecidas com `image` e o voto delas.

    `neighbors`: `image` (o arquivo), `label` e `score` (o cosseno, de −1 a 1; 1 é igual).
    `top`: até 3 categorias, com o voto dos vizinhos pesado pela semelhança (`score`: a parte do
    voto, de 0 a 1). O vizinho com semelhança negativa não vota."""
    vector = embed(session, meta, image)
    scores = index["embeddings"] @ vector
    k = max(1, min(int(k), scores.size))
    order = np.argpartition(-scores, k - 1)[:k]
    order = order[np.argsort(-scores[order])]
    neighbors = [{"image": index["paths"][i], "label": index["labels"][i], "score": float(scores[i])}
                 for i in order]
    votes: dict[str, float] = {}
    for n in neighbors:
        votes[n["label"]] = votes.get(n["label"], 0.0) + max(0.0, n["score"])
    total = sum(votes.values())
    top = sorted(votes.items(), key=lambda kv: -kv[1])[:TOP_LABELS]
    return {"neighbors": neighbors,
            "top": [{"label": label, "score": score / total if total else 0.0} for label, score in top]}


def benchmark(onnx_path: Path, images, limit: int = 20) -> dict:
    """O tempo médio por imagem (como o `predict.benchmark`, com a busca no índice): `avg_ms`,
    `avg_model_ms`, `images` e `device`; vazio se não deu para medir."""
    from .predict import _session, _Timed, _warm_up

    meta = json.loads(Path(onnx_path).with_suffix(".json").read_text(encoding="utf-8"))
    session = _Timed(_session(Path(onnx_path)))
    _warm_up(session, meta)
    index = load_index(onnx_path)
    total, model, count = 0.0, 0.0, 0
    for path in list(images)[:limit]:
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
        except Exception:  # noqa: BLE001 - uma imagem ruim fica de fora
            continue
        started = time.perf_counter()
        predict_one(session, meta, image, index)
        total += (time.perf_counter() - started) * 1000
        model += session.last_ms
        count += 1
    if not count:
        return {}
    return {"avg_ms": total / count, "avg_model_ms": model / count, "images": count, "device": "CPU"}


def _measure_speed(onnx_path: Path, images) -> dict:
    """O `onnx_utils.measure_speed` com a busca no índice: o `predict.benchmark` só conhece a
    classificação e a detecção."""
    emit("stage", stage="speed", message="Medindo a velocidade do ONNX")
    try:
        speed = benchmark(onnx_path, images)
    except Exception as exc:  # noqa: BLE001 - a medição não derruba o treino que deu certo
        emit("stage", stage="speed", message=f"Velocidade não medida: {exc}")
        return {}
    if speed:
        def ms(value):
            return f"{value:.1f}".replace(".", ",")

        emit("stage", stage="speed",
             message=f"Velocidade: {ms(speed['avg_ms'])} ms por imagem ({ms(speed['avg_model_ms'])} ms no modelo), "
                     f"média de {speed['images']} imagens na {speed['device']}")
    return speed


def run(job: dict) -> None:
    import timm
    import torch
    from huggingface_hub import try_to_load_from_cache
    from timm.data import resolve_model_data_config

    from . import perf, weights
    from .augment import recipes
    from .classify import MIN_STEPS, Prefetch, ResumePoint, _build_samples, _classes, _load_images, _save, _split_dirs
    from .envinfo import device_label, pick_device
    from .gpuaug import make_batch as gpu_batch
    from .gpuaug import normalize, to_device
    from .onnx_utils import check_onnx, export_onnx

    cfg = job["train"]
    opts = _options(cfg)
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))

    emit("stage", stage="prepare", message="Lendo as imagens")
    root = Path(job["data"]["dir"])
    if len(_classes(_split_dirs(root)[0] or root)) < 2:
        raise ValueError("A pasta precisa de pelo menos duas subpastas (uma por identidade).")

    def create(path):
        overlay = {"pretrained_cfg_overlay": {"file": str(path)}} if path else {}
        # num_classes=0: sem a cabeça, a saída é o vetor do pooling.
        return timm.create_model(cfg["model"], pretrained=True, num_classes=0, **overlay)

    repo, file = f"timm/{cfg['model']}", "model.safetensors"
    backbone = weights.load(job, f"{cfg['model']}.safetensors", f"https://huggingface.co/{repo}/resolve/main/{file}",
                            try_to_load_from_cache(repo, file), create)
    data_cfg = resolve_model_data_config(backbone)
    if cfg.get("img_size"):
        data_cfg["input_size"] = (3, int(cfg["img_size"]), int(cfg["img_size"]))
    size = int(data_cfg["input_size"][1])
    EmbeddingNet, MarginLoss = _modules()
    model = EmbeddingNet(backbone, opts["embedding_dim"])

    classes, train_samples, val_samples = _build_samples(job["data"])
    recipe_list = recipes(job.get("copies"))
    copies = len(recipe_list)
    items = [(i, r) for r in range(-1, copies) for i in range(len(train_samples))]
    if copies:
        emit("stage", stage="prepare",
             message=f"Cópias com filtros: {copies} de cada imagem de treino ({len(train_samples)} → {len(items)})")
    emit("dataset", classes=classes, train=len(items), val=len(val_samples))
    if not train_samples or not val_samples:
        raise ValueError("Imagens de menos para treinar e validar.")

    train_bank, pixel_scale, val_bank, workers, place = _load_images(train_samples, val_samples, size, cfg,
                                                                     device, out_dir)
    train_targets = torch.tensor([t for _, t in train_samples])
    val_labels = torch.tensor([t for _, t in val_samples], device=device)
    train_labels = to_device(train_targets, device)
    mean, std = data_cfg["mean"], data_cfg["std"]

    use_amp = device.type == "cuda"
    memory_format = torch.channels_last if use_amp else torch.contiguous_format
    model.to(device, memory_format=memory_format)
    criterion = MarginLoss(opts["embedding_dim"], len(classes), opts["loss"], opts["margin"], opts["scale"]).to(device)
    amp_dtype = perf.precision() if use_amp and cfg.get("precision") != 32 else torch.float32
    asked = int(cfg.get("batch_size") or 0)
    batch, graph = asked or perf.first_batch(len(items)), False
    epochs = int(cfg.get("epochs", 30))
    last_path, saved = out_dir / "last.pt", None
    if job.get("resume") and last_path.is_file():
        saved = torch.load(last_path, map_location="cpu")
        model.load_state_dict(saved["model"])
        criterion.load_state_dict(saved["criterion"])
        batch, graph = saved["batch"], saved["graph"]
        emit("resume", epoch=saved["epoch"])
    if not saved and use_amp and epochs * len(items) // batch > 1000:
        emit("stage", stage="prepare", message="Medindo a placa para escolher o lote")
        batch, graph = perf.tune(model, size, batch, memory_format, amp_dtype, len(items), grow=not asked)
    lr = float(cfg.get("lr", 5e-4)) * (1 if asked else math.sqrt(max(1, batch / perf.BASE_BATCH)))
    emit("stage", stage="prepare",
         message=f"Desempenho: lote {batch}, {str(amp_dtype)[6:]}"
                 f"{', rede gravada na GPU' if graph else ''}")
    (out_dir / "perf.json").write_text(json.dumps({
        "batch_size": batch, "workers": workers, "cache": place, "graph": graph, "lr": lr}), encoding="utf-8")
    # Poucas imagens: a época sorteia itens até ter MIN_STEPS lotes (veja o classify.py).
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

    torch.backends.cudnn.benchmark = use_amp and not perf.is_rocm()
    # A projeção e os centros das identidades partem do zero: aprendem com a taxa 10 vezes maior
    # que a do backbone, que já sabe ver e só precisa de ajuste.
    groups = [{"params": list(model.backbone.parameters()), "lr": lr},
              {"params": list(model.head.parameters()) + list(criterion.parameters()), "lr": lr * 10}]
    optimizer = torch.optim.AdamW(groups, lr=lr, weight_decay=0.05, fused=device.type == "cuda")
    steps_total = epochs * steps
    warmup = min(steps_total // 10, steps)

    def lr_factor(step: int) -> float:
        if step < warmup:
            return (step + 1) / warmup
        progress = (step - warmup) / max(1, steps_total - warmup)
        return 0.5 * (1 + math.cos(math.pi * progress))

    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lr_factor)
    scaler = torch.amp.GradScaler("cuda", enabled=use_amp and amp_dtype == torch.float16)
    net = model
    if graph:
        sample, _ = make_batch(list(range(batch)) if len(items) >= batch else [0] * batch)
        try:
            net = perf.graphed(model.train(), sample, amp_dtype)
        except Exception as exc:  # noqa: BLE001 - sem a gravação o treino só fica mais lento
            emit("stage", stage="prepare", message=f"A rede não pôde ser gravada na GPU: {exc}")
            graph = False
    best_r1, best_map, best_path = -1.0, -1.0, out_dir / "best.pt"
    done_epochs, best_epoch = 0, 0
    if saved:
        optimizer.load_state_dict(saved["optimizer"])
        scheduler.load_state_dict(saved["scheduler"])
        scaler.load_state_dict(saved["scaler"])
        done_epochs, best_epoch, best_r1, best_map = (saved[k] for k in ("epoch", "best_epoch", "best_r1", "best_map"))
        saved = None
    point = ResumePoint(last_path)

    def save_point(epoch: int) -> None:
        point.save({"epoch": epoch, "model": model.state_dict(), "criterion": criterion.state_dict(),
                    "optimizer": optimizer.state_dict(), "scheduler": scheduler.state_dict(),
                    "scaler": scaler.state_dict(), "batch": batch, "graph": graph,
                    "best_epoch": best_epoch, "best_r1": best_r1, "best_map": best_map})

    def embed_all(fp32: bool = False):
        """Os vetores da validação e do treino (sem cópias), na ordem das listas. `fp32`: sem o
        autocast, para o índice sair igual ao do ONNX."""
        model.eval()
        dtype = torch.float32 if fp32 else amp_dtype
        out_val, out_train = [], []
        with torch.no_grad(), perf.autocast(device.type, dtype):
            for start in range(0, len(val_samples), batch):
                chunk = val_bank.data[start:start + batch].to(device).float() / 255
                out_val.append(model(normalize(chunk, mean, std).contiguous(memory_format=memory_format)).float())
            for start in range(0, len(train_samples), batch):
                # A receita -1: a imagem como ela é, só no letterbox.
                pairs = [(i, -1) for i in range(start, min(len(train_samples), start + batch))]
                ready = gpu_batch(train_bank.data, train_bank.sizes, pairs, recipe_list, pixel_scale, size,
                                  mean, std, device=device)
                out_train.append(model(ready.contiguous(memory_format=memory_format)).float())
        return torch.cat(out_val), torch.cat(out_train)

    throttle = Throttle()
    patience, every = int(cfg.get("patience") or 0), max(1, int(cfg.get("validate_every") or 1))
    gallery_labels = torch.cat([val_labels, train_labels])

    emit("stage", stage="train", message=f"Treinando na {device_label(device)}")
    for epoch in range(done_epochs + 1, epochs + 1):
        model.train()
        criterion.train()
        started, seen = time.monotonic(), 0
        total_loss = torch.zeros((), device=device)
        order = epoch_order()
        chunks = [order[(s - 1) * batch:s * batch].tolist() for s in range(1, steps + 1)]
        for step, (images_b, targets) in enumerate(Prefetch(make_batch, chunks, device), 1):
            with perf.autocast(device.type, amp_dtype, cache_enabled=not graph):
                embeddings = net(images_b)
            loss = criterion(embeddings, targets)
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
            emit("metric", epoch=epoch, epochs=epochs, train_loss=train_loss,
                 seconds=round(time.monotonic() - started, 1))
            save_point(epoch)
            continue

        val_vectors, train_vectors = embed_all()
        found = _retrieval(val_vectors, val_labels, torch.cat([val_vectors, train_vectors]), gallery_labels)
        r1, map_r = found["recall1"], found["map_r"]
        # Com poucas imagens de validação a recall@1 empata muito: no empate, o maior mAP@R.
        best = r1 > best_r1 or (r1 == best_r1 and map_r > best_map)
        if best:
            best_r1, best_map, best_epoch = r1, map_r, epoch
            _save(model.state_dict(), best_path)
        emit("metric", epoch=epoch, epochs=epochs, train_loss=train_loss, val_recall1=r1,
             val_recall5=found["recall5"], val_map_r=map_r, best=best,
             seconds=round(time.monotonic() - started, 1))
        save_point(epoch)
        if patience and epoch < epochs and epoch - best_epoch >= patience:
            emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {best_epoch}")
            break

    point.finish()
    net = None
    model.load_state_dict(torch.load(best_path, map_location="cpu"))

    # O índice com o modelo final, antes de soltar as imagens: o vetor de todas as do projeto.
    emit("stage", stage="export", message=f"Calculando o índice: {len(train_samples) + len(val_samples)} imagens")
    val_vectors, train_vectors = embed_all(fp32=True)
    vectors = torch.cat([train_vectors, val_vectors]).cpu().numpy().astype(np.float16)
    every_sample = list(train_samples) + list(val_samples)
    onnx_path = Path(job["onnx_path"])
    onnx_path.parent.mkdir(parents=True, exist_ok=True)
    index_file = index_path(onnx_path)
    part = index_file.with_name(index_file.name + ".part.npz")
    np.savez(part, embeddings=vectors, paths=np.array([str(p) for p, _ in every_sample]),
             labels=np.array([classes[t] for _, t in every_sample]))
    part.replace(index_file)
    train_bank.close()
    val_bank.close()

    emit("stage", stage="export", message="Gerando o ONNX")
    model.to("cpu", memory_format=torch.contiguous_format).eval()
    size_hw = data_cfg["input_size"][1:]
    dim = opts["embedding_dim"]
    export_onnx(model, (1, 3, *size_hw), onnx_path, output_names=["embedding"])

    metadata = {
        "lerdo": 1,
        "task": "similarity",
        "model": cfg["model"],
        "labels": classes,
        "input": {
            "name": "input", "layout": "NCHW", "color": "RGB", "size": list(size_hw),
            "scale": 1 / 255, "mean": list(mean), "std": list(std),
            # A imagem inteira no quadrado, como na classificação: sem recorte e sem esticar.
            "resize": "letterbox", "pad": PAD_GRAY, "interpolation": "bicubic",
        },
        "outputs": {"embedding": f"[lote, {dim}], normalizado (L2): a semelhança é o produto escalar"},
        "embedding_dim": dim,
        "loss": opts["loss"], "margin": opts["margin"], "scale": opts["scale"],
        "index": index_file.name,
        "val_recall1": best_r1,
        "val_map_r": best_map,
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(metadata, indent=2, ensure_ascii=False), encoding="utf-8")

    emit("stage", stage="verify", message="Conferindo o ONNX")
    check_onnx(onnx_path, (1, 3, *size_hw), reference=model)
    # O chute: a chance de o vizinho mais perto ser da mesma identidade por sorte (1 em N).
    warning = ""
    if best_r1 <= 1 / len(classes) + 0.1:
        warning = (f"A recall@1 ficou em {best_r1:.0%}, perto do acaso ({1 / len(classes):.0%}): o modelo "
                   "não aprendeu a aproximar as imagens parecidas. Treine mais épocas, use mais imagens ou "
                   "confira se as pastas estão certas.")
    speed = _measure_speed(onnx_path, [p for p, _ in val_samples])
    last_path.unlink(missing_ok=True)  # o treino terminou: não há o que retomar
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), index=str(index_file), val_recall1=best_r1,
         val_map_r=best_map, warning=warning, speed=speed)
