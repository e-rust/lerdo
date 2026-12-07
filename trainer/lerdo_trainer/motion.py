"""A tarefa Movimento: a sequência dos pontos do corpo de uma pessoa, ao longo de alguns segundos,
vira uma classe de movimento (pegar, cair, acenar...).

Os dados (`job["data"]`): `dir`, a pasta dos vídeos, e `segments`, o `trechos.json`:

    {"classes": ["pegar", "acenar"],
     "videos": {"loja/cam1.mp4": {"segments": [{"start": 3.2, "end": 5.0, "class": "pegar",
                                                "reference": false}]}}}

Um vídeo que está na lista foi revisto: o tempo fora dos trechos é `nada` (a classe de fundo).
Os trechos marcados como `reference` também servem de referência (a comparação pelo DTW, sem
treino).

O treino:
1. os pontos de cada pessoa, quadro a quadro (`pose.py`: o ViTPose ou um projeto de pontos-chave),
   em cache por vídeo;
2. as janelas de `motion_window` segundos, a cada `motion_stride`, de cada pessoa seguida; a
   classe da janela é a do trecho que cobre a maior parte dela (pelo menos metade), senão `nada`;
3. a rede temporal (convoluções dilatadas sobre a sequência, `TCN`), com a validação separada por
   vídeo (ou, com um vídeo só, pelo fim de cada vídeo);
4. o ONNX: a entrada `input` `[lote, quadros, valores]` (veja `features`) e a saída
   `probabilities`.

Com `motion_clip`, treina também o modelo de clipe: os recortes da pessoa em 8 quadros da janela,
por uma rede de imagem do timm (os pesos base da classificação) e uma convolução no tempo. É mais
pesado e confirma só as janelas que o esqueleto aponta (no teste da aba Câmera). Vai num segundo
ONNX, `<nome>.clip.onnx`.
"""

from __future__ import annotations

import json
import math
import random
import time
from pathlib import Path

import numpy as np

from .events import Throttle, emit

BACKGROUND = "nada"
#: Os quadros e o lado (em pixels) do recorte do modelo de clipe.
CLIP_FRAMES = 8
CLIP_SIZE = 112
CLIP_BACKBONE = "mobilenetv4_conv_small.e2400_r224_in1k"
#: A confiança mínima de um ponto para contar (abaixo, vira zero).
POINT_SCORE = 0.2


# ---- Os valores de cada quadro ----

def frame_features(box, kps) -> np.ndarray:
    """Os valores de um quadro de uma pessoa: os pontos em relação ao centro da caixa, na escala
    da altura dela (a pessoa longe ou perto dá o mesmo), a confiança de cada um, e a caixa."""
    x, y, w, h = (float(v) for v in box)
    cx, cy, scale = x + w / 2, y + h / 2, max(h, 1e-3)
    values = []
    for px, py, c in kps:
        if c < POINT_SCORE:
            values += [0.0, 0.0, 0.0]
        else:
            values += [(px - cx) / scale, (py - cy) / scale, float(c)]
    values += [cx, cy, w, h]
    return np.asarray(values, dtype=np.float32)


def window_features(frames: np.ndarray) -> np.ndarray:
    """A janela pronta para a rede: os valores de cada quadro e a diferença para o anterior (o
    movimento). `frames`: [quadros, valores] → [quadros, 2·valores]."""
    delta = np.zeros_like(frames)
    delta[1:] = frames[1:] - frames[:-1]
    # O deslocamento da caixa (o corpo inteiro andando ou pulando) na escala da altura da pessoa,
    # como os pontos: na escala da imagem ele seria pequeno demais perto do resto.
    scale = np.maximum(frames[:, -1:], 1e-3)
    delta[:, -4:-2] = delta[:, -4:-2] / scale * 4.0
    return np.concatenate([frames, delta], axis=1).astype(np.float32)


def mirror(frames: np.ndarray, flip: list[int]) -> np.ndarray:
    """A janela espelhada (os pontos da esquerda trocam com os da direita)."""
    k = len(flip)
    out = frames.copy()
    pts = out[:, : k * 3].reshape(len(out), k, 3)
    pts = pts[:, flip, :]
    pts[:, :, 0] = np.where(pts[:, :, 2] > 0, -pts[:, :, 0], 0.0)
    out[:, : k * 3] = pts.reshape(len(out), -1)
    out[:, k * 3] = 1.0 - out[:, k * 3]  # o centro da caixa
    return out


def track_windows(track, fps: float, window: float, stride: float):
    """As janelas de uma trilha: (início, fim, [quadros, valores], caixas). A trilha que some
    por pouco tempo tem o buraco preenchido com o quadro anterior."""
    if not track:
        return
    n = max(2, round(window * fps))
    step = 1.0 / fps
    # A trilha num relógio regular (o vídeo é lido a `fps`, mas a pessoa pode sumir um quadro).
    t0, t_end = track[0][0], track[-1][0]
    regular = []
    j = 0
    t = t0
    while t <= t_end + 1e-6:
        while j + 1 < len(track) and track[j + 1][0] <= t + step / 2:
            j += 1
        regular.append((t, track[j][1], track[j][2]))
        t += step
    hop = max(1, round(stride * fps))
    for s in range(0, len(regular) - n + 1, hop):
        part = regular[s : s + n]
        feats = np.stack([frame_features(b, k) for _, b, k in part])
        yield part[0][0], part[-1][0] + step, feats, [b for _, b, _ in part]


def label_of(start: float, end: float, segments: list[dict]) -> str:
    """A classe da janela: a do trecho que cobre a maior parte dela (pelo menos metade)."""
    best, cover = BACKGROUND, 0.0
    span = max(end - start, 1e-6)
    for seg in segments:
        inter = min(end, float(seg["end"])) - max(start, float(seg["start"]))
        if inter / span >= 0.5 and inter > cover:
            best, cover = seg["class"], inter
    return best


# ---- A comparação com uma referência (DTW) ----

def pose_only(frames: np.ndarray, k: int) -> np.ndarray:
    """Só os pontos (sem a caixa nem a confiança), para comparar o jeito do movimento."""
    pts = frames[:, : k * 3].reshape(len(frames), k, 3)
    return pts[:, :, :2].reshape(len(frames), -1)


def dtw(a: np.ndarray, b: np.ndarray) -> float:
    """A distância DTW entre duas sequências [quadros, valores], pela média do caminho (a mesma
    escala para referências de durações diferentes)."""
    n, m = len(a), len(b)
    if n == 0 or m == 0:
        return math.inf
    cost = np.sqrt(((a[:, None, :] - b[None, :, :]) ** 2).mean(axis=2))
    acc = np.full((n + 1, m + 1), np.inf)
    acc[0, 0] = 0.0
    steps = np.zeros((n + 1, m + 1))
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            choices = (acc[i - 1, j], acc[i, j - 1], acc[i - 1, j - 1])
            k = int(np.argmin(choices))
            prev = ((i - 1, j), (i, j - 1), (i - 1, j - 1))[k]
            acc[i, j] = cost[i - 1, j - 1] + choices[k]
            steps[i, j] = steps[prev] + 1
    return float(acc[n, m] / max(steps[n, m], 1))


# ---- As redes ----

def _tcn(features: int, classes: int):
    import torch
    from torch import nn

    class TCN(nn.Module):
        def __init__(self):
            super().__init__()
            layers = []
            width = 96
            inp = features
            for dilation in (1, 2, 4, 8):
                layers += [nn.Conv1d(inp, width, 3, padding=dilation, dilation=dilation), nn.BatchNorm1d(width), nn.ReLU(),
                           nn.Dropout(0.1)]
                inp = width
            self.body = nn.Sequential(*layers)
            self.head = nn.Linear(width * 2, classes)

        def forward(self, x):  # x: [lote, quadros, valores]
            h = self.body(x.transpose(1, 2))
            pooled = torch.cat([h.mean(dim=2), h.amax(dim=2)], dim=1)
            return self.head(pooled)

    return TCN()


class _Softmax:
    @staticmethod
    def wrap(model):
        import torch
        from torch import nn

        class WithSoftmax(nn.Module):
            def __init__(self, inner):
                super().__init__()
                self.inner = inner

            def forward(self, x):
                return torch.softmax(self.inner(x), dim=1)

        return WithSoftmax(model)


def _clip_net(job: dict, classes: int):
    import timm
    import torch
    from torch import nn

    from . import weights

    def create(path):
        overlay = {"pretrained_cfg_overlay": {"file": str(path)}} if path else {}
        return timm.create_model(CLIP_BACKBONE, pretrained=True, num_classes=0, **overlay)

    from huggingface_hub import try_to_load_from_cache

    repo, file = f"timm/{CLIP_BACKBONE}", "model.safetensors"
    backbone = weights.load(job, f"{CLIP_BACKBONE}.safetensors", f"https://huggingface.co/{repo}/resolve/main/{file}",
                            try_to_load_from_cache(repo, file), create)
    # O num_features do timm é antes da cabeça (no MobileNetV4, 960; a saída tem 1280): mede.
    with torch.no_grad():
        dim = int(backbone.eval()(torch.zeros(1, 3, CLIP_SIZE, CLIP_SIZE)).shape[-1])

    class Clip(nn.Module):
        def __init__(self):
            super().__init__()
            self.backbone = backbone
            self.time = nn.Sequential(nn.Conv1d(dim, 256, 3, padding=1), nn.ReLU())
            self.head = nn.Linear(256, classes)
            self.register_buffer("mean", torch.tensor([0.485, 0.456, 0.406]).view(1, 3, 1, 1))
            self.register_buffer("std", torch.tensor([0.229, 0.224, 0.225]).view(1, 3, 1, 1))

        def forward(self, x):  # x: [lote, quadros, 3, lado, lado], de 0 a 1
            b, t = x.shape[0], x.shape[1]
            frames = (x.reshape(b * t, 3, CLIP_SIZE, CLIP_SIZE) - self.mean) / self.std
            feats = self.backbone(frames).reshape(b, t, -1).transpose(1, 2)
            return self.head(self.time(feats).mean(dim=2))

    return Clip()


# ---- Os dados ----

def _load_segments(data: dict) -> tuple[list[str], dict]:
    path = Path(data["segments"])
    if not path.is_file():
        raise RuntimeError("Marque os trechos dos vídeos antes de treinar (aba Trechos).")
    doc = json.loads(path.read_text(encoding="utf-8"))
    videos = doc.get("videos") or {}
    used = sorted({s["class"] for v in videos.values() for s in v.get("segments") or []})
    classes = [c for c in doc.get("classes") or [] if c in used] or used
    if not classes:
        raise RuntimeError("Nenhum trecho marcado: marque o começo e o fim de cada movimento na aba Trechos.")
    return classes, videos


def _split_videos(names: list[str], val_fraction: float = 0.2) -> tuple[set[str], set[str]]:
    rng = random.Random(42)
    names = sorted(names)
    rng.shuffle(names)
    if len(names) < 2:
        return set(names), set()
    n_val = max(1, round(len(names) * val_fraction))
    return set(names[n_val:]), set(names[:n_val])


def _clip_crop(image, boxes, size=CLIP_SIZE):
    """O recorte da pessoa (a caixa que cobre a janela inteira, com folga), sem esticar."""
    from PIL import Image

    from .letterbox import PAD_GRAY

    W, H = image.size
    x0 = min(b[0] for b in boxes)
    y0 = min(b[1] for b in boxes)
    x1 = max(b[0] + b[2] for b in boxes)
    y1 = max(b[1] + b[3] for b in boxes)
    mx, my = (x1 - x0) * 0.15, (y1 - y0) * 0.15
    box = (max(0, (x0 - mx) * W), max(0, (y0 - my) * H), min(W, (x1 + mx) * W), min(H, (y1 + my) * H))
    crop = image.crop(tuple(int(v) for v in box))
    crop.thumbnail((size, size))
    canvas = Image.new("RGB", (size, size), PAD_GRAY)
    canvas.paste(crop, ((size - crop.width) // 2, (size - crop.height) // 2))
    return np.asarray(canvas, dtype=np.uint8)


def clip_frames_of(video: Path, start: float, end: float, boxes: list) -> np.ndarray:
    """Os `CLIP_FRAMES` recortes da janela, espalhados de `start` a `end`: [quadros, lado, lado, 3]."""
    from .pose import read_frames

    span = max(end - start, 1e-3)
    fps = CLIP_FRAMES / span
    frames = []
    for i, (t, image) in enumerate(read_frames(video, fps, start, end)):
        if len(frames) >= CLIP_FRAMES:
            break
        k = min(len(boxes) - 1, int((t - start) / span * len(boxes)))
        frames.append(_clip_crop(image, boxes[max(0, k - 2) : k + 3] or boxes))
    while frames and len(frames) < CLIP_FRAMES:
        frames.append(frames[-1])
    if not frames:
        return np.zeros((CLIP_FRAMES, CLIP_SIZE, CLIP_SIZE, 3), np.uint8)
    return np.stack(frames)


def _windows(job: dict, cfg: dict, classes: list[str], videos: dict, source, cache_dir: Path):
    from .pose import tracks_of, video_poses

    root = Path(job["data"]["dir"])
    fps = float(cfg.get("motion_fps", 10))
    window = float(cfg.get("motion_window", 2.0))
    stride = float(cfg.get("motion_stride", 0.5))
    found = []
    for n, (rel, info) in enumerate(sorted(videos.items())):
        video = root / rel
        if not video.is_file():
            emit("stage", stage="prepare", message=f"Vídeo não encontrado, fica de fora: {rel}")
            continue
        segments = [s for s in info.get("segments") or [] if s.get("class") in classes]
        frames = video_poses(video, source, fps, cache_dir, label=f"[{n + 1}/{len(videos)}] ")
        for track in tracks_of(frames):
            for start, end, feats, boxes in track_windows(track, fps, window, stride):
                found.append({"video": rel, "start": start, "end": end, "feats": feats, "boxes": boxes,
                              "label": label_of(start, end, segments)})
    return found


def _metrics(pred: np.ndarray, true: np.ndarray, classes: list[str]) -> dict:
    acc = float((pred == true).mean()) if len(true) else 0.0
    f1s = []
    per_class = {}
    for i, name in enumerate(classes):
        tp = int(((pred == i) & (true == i)).sum())
        fp = int(((pred == i) & (true != i)).sum())
        fn = int(((pred != i) & (true == i)).sum())
        p = tp / (tp + fp) if tp + fp else 0.0
        r = tp / (tp + fn) if tp + fn else 0.0
        f1 = 2 * p * r / (p + r) if p + r else 0.0
        per_class[name] = {"precision": p, "recall": r, "f1": f1, "support": int((true == i).sum())}
        if name != BACKGROUND and (true == i).any():
            f1s.append(f1)
    return {"val_acc": acc, "val_f1": float(np.mean(f1s)) if f1s else 0.0, "per_class": per_class}


def run(job: dict) -> None:
    import torch
    from torch import nn

    from .envinfo import device_label, pick_device
    from .onnx_utils import check_onnx, export_onnx
    from .pose import Source, flip_of

    cfg = job["train"]
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    device = pick_device(cfg.get("device", "auto"))
    emit("stage", stage="prepare", message="Lendo os trechos")
    classes, videos = _load_segments(job["data"])
    all_classes = [BACKGROUND] + [c for c in classes if c != BACKGROUND]
    spec = dict(job.get("pose") or {"source": cfg.get("motion_pose", "vitpose-base")})
    source = Source(spec, "cpu" if device.type == "cpu" else "auto")
    cache_dir = Path(job.get("pose_cache") or out_dir / "pose_cache")
    samples = _windows(job, cfg, all_classes, videos, source, cache_dir)
    if not samples:
        raise RuntimeError("Nenhuma pessoa achada nos vídeos marcados: confira os vídeos e a fonte dos pontos.")
    index = {c: i for i, c in enumerate(all_classes)}
    train_v, val_v = _split_videos(list(videos))
    if val_v:
        train = [s for s in samples if s["video"] in train_v]
        val = [s for s in samples if s["video"] in val_v]
    else:
        # Um vídeo só: a validação fica com o último quinto do tempo.
        cut = max(s["end"] for s in samples) * 0.8
        train = [s for s in samples if s["end"] <= cut]
        val = [s for s in samples if s["start"] >= cut]
    if not train or not val:
        train, val = samples, samples
        emit("stage", stage="prepare", message="Poucos dados para separar a validação: ela repete o treino (o número sai otimista).")
    counts = {c: sum(1 for s in train if s["label"] == c) for c in all_classes}
    emit("dataset", classes=all_classes, train=len(train), val=len(val), counts=counts)
    if sum(counts[c] for c in classes) == 0:
        raise RuntimeError("Nenhuma janela de treino caiu dentro dos trechos: marque trechos com pessoas visíveis, de pelo menos metade da janela.")

    flip = flip_of(spec)
    mirror_on = bool(cfg.get("motion_mirror", True)) and flip is not None and len(flip) * 3 < train[0]["feats"].shape[1]

    def tensor(batch, augment):
        xs = []
        for s in batch:
            f = s["feats"]
            if augment and mirror_on and random.random() < 0.5:
                f = mirror(f, flip)
            if augment:
                f = f + np.random.normal(0, 0.01, f.shape).astype(np.float32)
            xs.append(window_features(f))
        return torch.from_numpy(np.stack(xs))

    feat_dim = window_features(train[0]["feats"]).shape[1]
    frames_n = train[0]["feats"].shape[0]
    model = _tcn(feat_dim, len(all_classes)).to(device)
    weight = torch.tensor([1.0 / max(1, counts[c]) for c in all_classes], dtype=torch.float32)
    weight = (weight / weight.sum() * len(all_classes)).to(device)
    loss_fn = nn.CrossEntropyLoss(weight=weight, label_smoothing=0.05)
    epochs = int(cfg.get("epochs") or 40)
    batch = int(cfg.get("batch_size") or 0) or 64
    opt = torch.optim.AdamW(model.parameters(), lr=float(cfg.get("lr") or 1e-3), weight_decay=1e-3)
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=float(cfg.get("lr") or 1e-3), total_steps=epochs * math.ceil(len(train) / batch))
    patience = int(cfg.get("patience") or 0)
    emit("stage", stage="train", message=f"Treinando na {device_label(device)}: {len(train)} janelas de {frames_n} quadros")
    best, best_state, best_epoch = -1.0, None, 0
    throttle = Throttle(0.5)
    y_val = np.array([index[s["label"]] for s in val])
    for epoch in range(1, epochs + 1):
        model.train()
        random.shuffle(train)
        total, seen = 0.0, 0
        steps = math.ceil(len(train) / batch)
        for step in range(steps):
            part = train[step * batch : (step + 1) * batch]
            x = tensor(part, True).to(device)
            y = torch.tensor([index[s["label"]] for s in part], device=device)
            opt.zero_grad()
            loss = loss_fn(model(x), y)
            loss.backward()
            opt.step()
            sched.step()
            total += float(loss) * len(part)
            seen += len(part)
            if throttle.ready():
                emit("progress", epoch=epoch, epochs=epochs, step=step + 1, steps=steps, loss=total / seen)
        model.eval()
        with torch.no_grad():
            preds = []
            for i in range(0, len(val), 256):
                preds.append(model(tensor(val[i : i + 256], False).to(device)).argmax(1).cpu().numpy())
        m = _metrics(np.concatenate(preds), y_val, all_classes)
        emit("metric", epoch=epoch, epochs=epochs, train_loss=total / max(seen, 1), val_acc=m["val_acc"], val_f1=m["val_f1"])
        score = m["val_f1"] if any(c != BACKGROUND for c in all_classes) else m["val_acc"]
        if score > best:
            best, best_epoch = score, epoch
            best_state = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}
            best_metrics = m
        elif patience and epoch - best_epoch >= patience:
            emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {best_epoch}")
            break
    model.load_state_dict(best_state)
    (out_dir / "per_class.json").write_text(json.dumps(best_metrics["per_class"], ensure_ascii=False, indent=1), encoding="utf-8")
    lines = [f"{c}: precisão {v['precision']:.2f}, recall {v['recall']:.2f}, F1 {v['f1']:.2f} ({v['support']} janelas)"
             for c, v in best_metrics["per_class"].items()]
    emit("stage", stage="train", message="Resultado por classe:\n" + "\n".join(lines))

    onnx_path = Path(job["onnx_path"])
    emit("stage", stage="export", message="Gerando o ONNX")
    final = _Softmax.wrap(model.cpu().eval())
    export_onnx(final, (2, frames_n, feat_dim), onnx_path, ["probabilities"])
    check_onnx(onnx_path, (2, frames_n, feat_dim), final)
    meta = {
        "task": "motion",
        "classes": all_classes,
        "background": BACKGROUND,
        "fps": float(cfg.get("motion_fps", 10)),
        "window": float(cfg.get("motion_window", 2.0)),
        "stride": float(cfg.get("motion_stride", 0.5)),
        "frames": frames_n,
        "features": feat_dim,
        "keypoints": len(source.names),
        "keypoint_names": source.names,
        "pose": spec,
        "input": {"name": "input", "layout": "[lote, quadros, valores]: os pontos em relação ao centro da caixa "
                  "(na escala da altura), a confiança, a caixa, e a diferença de cada valor para o quadro anterior"},
    }

    if cfg.get("motion_clip"):
        clip_path = onnx_path.with_suffix(".clip.onnx")
        meta["clip"] = _train_clip(job, cfg, train, val, all_classes, index, device, clip_path)

    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(meta, ensure_ascii=False, indent=1), encoding="utf-8")
    speed = _speed(onnx_path, frames_n, feat_dim)
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), val_acc=best_metrics["val_acc"],
         val_f1=best_metrics["val_f1"], best_epoch=best_epoch, **speed)


def _speed(onnx_path: Path, frames: int, features: int) -> dict:
    try:
        import onnxruntime as ort

        session = ort.InferenceSession(str(onnx_path), providers=["CPUExecutionProvider"])
        x = np.random.randn(1, frames, features).astype(np.float32)
        for _ in range(3):
            session.run(None, {"input": x})
        start = time.perf_counter()
        for _ in range(20):
            session.run(None, {"input": x})
        ms = (time.perf_counter() - start) / 20 * 1000
        emit("stage", stage="speed", message=f"ONNX: {ms:.2f} ms por janela (CPU)")
        return {"ms_per_image": ms}
    except Exception as exc:  # noqa: BLE001
        emit("stage", stage="speed", message=f"Velocidade não medida: {exc}")
        return {}


def _train_clip(job, cfg, train, val, classes, index, device, clip_path: Path) -> dict:
    """O modelo de clipe: os recortes da pessoa na janela, por uma rede de imagem e uma convolução
    no tempo. Só as janelas de movimento e uma parte das de `nada` (o clipe confirma o que o
    esqueleto aponta)."""
    import torch
    from torch import nn

    from .onnx_utils import check_onnx, export_onnx

    root = Path(job["data"]["dir"])
    rng = random.Random(7)

    def pick(items, limit):
        moves = [s for s in items if s["label"] != BACKGROUND]
        rest = [s for s in items if s["label"] == BACKGROUND]
        rng.shuffle(rest)
        return (moves + rest[: max(len(moves), 8)])[:limit]

    train_c, val_c = pick(train, 1500), pick(val, 400)
    emit("stage", stage="clip", message=f"Modelo de clipe: recortando {len(train_c) + len(val_c)} janelas dos vídeos")
    for i, s in enumerate(train_c + val_c):
        if "clip" not in s:
            s["clip"] = clip_frames_of(root / s["video"], s["start"], s["end"], s["boxes"])
        if i % 25 == 0:
            emit("stage", stage="clip", message=f"Recortes: {i + 1} de {len(train_c) + len(val_c)}")

    def tensor(items, augment):
        xs = []
        for s in items:
            c = s["clip"].astype(np.float32) / 255.0
            if augment and random.random() < 0.5:
                c = c[:, :, ::-1, :]
            xs.append(np.ascontiguousarray(c.transpose(0, 3, 1, 2)))
        return torch.from_numpy(np.stack(xs))

    net = _clip_net(job, len(classes)).to(device)
    epochs = max(3, int(cfg.get("motion_clip_epochs", 8)))
    opt = torch.optim.AdamW(net.parameters(), lr=3e-4, weight_decay=1e-4)
    loss_fn = nn.CrossEntropyLoss()
    batch = 8
    best, best_state = -1.0, None
    y_val = np.array([index[s["label"]] for s in val_c])
    for epoch in range(1, epochs + 1):
        net.train()
        rng.shuffle(train_c)
        total = 0.0
        for i in range(0, len(train_c), batch):
            part = train_c[i : i + batch]
            x = tensor(part, True).to(device)
            y = torch.tensor([index[s["label"]] for s in part], device=device)
            opt.zero_grad()
            loss = loss_fn(net(x), y)
            loss.backward()
            opt.step()
            total += float(loss) * len(part)
        net.eval()
        with torch.no_grad():
            pred = np.concatenate([net(tensor(val_c[i : i + batch], False).to(device)).argmax(1).cpu().numpy()
                                   for i in range(0, len(val_c), batch)]) if val_c else np.array([])
        m = _metrics(pred, y_val, classes) if len(val_c) else {"val_acc": 0.0, "val_f1": 0.0}
        emit("stage", stage="clip", message=f"Clipe, época {epoch}/{epochs}: perda {total / max(1, len(train_c)):.3f}, "
                                            f"acerto {m['val_acc']:.2f}, F1 {m['val_f1']:.2f}")
        if m["val_f1"] >= best:
            best = m["val_f1"]
            best_state = {k: v.detach().cpu().clone() for k, v in net.state_dict().items()}
    net.load_state_dict(best_state)
    final = _Softmax.wrap(net.cpu().eval())
    shape = (2, CLIP_FRAMES, 3, CLIP_SIZE, CLIP_SIZE)
    export_onnx(final, shape, clip_path, ["probabilities"])
    check_onnx(clip_path, shape, final)
    return {"onnx": clip_path.name, "frames": CLIP_FRAMES, "size": CLIP_SIZE, "val_f1": best}


# ---- O teste: a janela de cada pessoa seguida ----

class MotionModel:
    """O modelo pronto: guarda os últimos quadros de cada pessoa e responde a janela dela."""

    def __init__(self, onnx_path: Path, threshold: float = 0.5, clip: bool = True):
        import onnxruntime as ort

        self.meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
        providers = ["CPUExecutionProvider"]
        self.session = ort.InferenceSession(str(onnx_path), providers=providers)
        self.classes = self.meta["classes"]
        self.frames = int(self.meta["frames"])
        self.threshold = threshold
        self.clip = None
        info = self.meta.get("clip")
        if clip and info and (onnx_path.parent / info["onnx"]).is_file():
            self.clip = ort.InferenceSession(str(onnx_path.parent / info["onnx"]), providers=providers)

    def classify(self, feats: np.ndarray) -> list[tuple[str, float]]:
        x = window_features(feats)[None]
        probs = self.session.run(None, {"input": x})[0][0]
        order = np.argsort(-probs)
        return [(self.classes[i], float(probs[i])) for i in order]

    def confirm(self, crops: np.ndarray) -> list[tuple[str, float]] | None:
        if self.clip is None:
            return None
        x = (crops.astype(np.float32) / 255.0).transpose(0, 3, 1, 2)[None]
        probs = self.clip.run(None, {"input": np.ascontiguousarray(x)})[0][0]
        order = np.argsort(-probs)
        return [(self.classes[i], float(probs[i])) for i in order]


def reference_sequences(job_refs: list[dict], root: Path, source, fps: float, cache_dir: Path) -> list[dict]:
    """As referências (os trechos marcados como referência): a sequência dos pontos da pessoa
    que mais aparece no trecho."""
    from .pose import tracks_of, video_poses

    refs = []
    for ref in job_refs:
        video = root / ref["video"]
        if not video.is_file():
            continue
        frames = [f for f in video_poses(video, source, fps, cache_dir) if ref["start"] <= f[0] <= ref["end"]]
        tracks = tracks_of(frames)
        if not tracks:
            continue
        longest = max(tracks, key=len)
        if len(longest) < 3:
            continue
        feats = np.stack([frame_features(b, k) for _, b, k in longest])
        refs.append({"class": ref["class"], "seq": pose_only(feats, len(longest[0][2])), "seconds": ref["end"] - ref["start"]})
    return refs


# ---- O teste num vídeo ou numa câmera (a aba Câmera) ----

def watch(job: dict) -> None:
    """A aba Câmera num projeto de movimento: os pontos de cada pessoa quadro a quadro, a janela
    dos últimos segundos de cada uma classificada pelo modelo (e confirmada pelo de clipe, se
    houver) e comparada com as referências (DTW). Um movimento vira alerta com a foto.

    `job["motion"]`: `onnx` (o modelo treinado; vazio: só as referências), `threshold`, `dtw`,
    `references` ([{video, start, end, class}]), `root` (a pasta dos vídeos), `pose` e
    `pose_cache` (para ler as referências), `fps`, `window` e `stride` (sem modelo)."""
    import collections
    import datetime
    import time

    import cv2
    from PIL import Image

    from .pose import Source
    from .watch import Tracker, _open, _snapshot

    cfg = job["motion"]
    model = None
    if cfg.get("onnx"):
        model = MotionModel(Path(cfg["onnx"]), float(cfg.get("threshold", 0.6)), clip=True)
        spec = model.meta.get("pose") or cfg.get("pose") or {}
        fps = float(model.meta.get("fps", 10))
        window = float(model.meta.get("window", 2.0))
        stride = float(model.meta.get("stride", 0.5))
    else:
        spec = cfg.get("pose") or {}
        fps = float(cfg.get("fps", 10))
        window = float(cfg.get("window", 2.0))
        stride = float(cfg.get("stride", 0.5))
    source = Source(spec, "auto")
    refs = []
    if cfg.get("references"):
        emit("stage", stage="pose", message="Lendo as referências...")
        refs = reference_sequences(cfg["references"], Path(cfg.get("root") or "."), source, fps,
                                   Path(cfg["pose_cache"]) if cfg.get("pose_cache") else None)
    if model is None and not refs:
        raise RuntimeError("Treine o modelo ou marque pelo menos um trecho como referência (aba Trechos).")
    dtw_limit = float(cfg.get("dtw", 0.25))
    rule = job.get("alert") or {}
    wanted = {c.strip().lower() for c in rule.get("classes") or [] if c.strip()}
    cooldown = float(rule.get("cooldown", 30.0))
    n = max(2, round(window * fps))
    hop = max(1, round(stride * fps))

    events_dir = Path(job["events_dir"])
    events_dir.mkdir(parents=True, exist_ok=True)
    src = str(job["source"]).strip()
    live = "://" in src or src.isdigit()
    capture = _open(src)
    native = capture.get(cv2.CAP_PROP_FPS) or 0.0
    count = capture.get(cv2.CAP_PROP_FRAME_COUNT) or 0.0
    duration = count / native if native > 0 and count > 0 and not live else 0.0
    emit("opened", width=int(capture.get(cv2.CAP_PROP_FRAME_WIDTH)), height=int(capture.get(cv2.CAP_PROP_FRAME_HEIGHT)),
         fps=native, seconds=duration, live=live)

    tracker = Tracker()
    history: dict[int, collections.deque] = {}
    since: dict[int, int] = {}
    last_alert: dict[tuple[int, str], float] = {}
    alerts = analyzed = failures = 0
    times: list[float] = []
    started = time.monotonic()
    last_report = 0.0
    video_time = 0.0
    next_at = 0.0
    every = 1.0 / fps
    while True:
        if not capture.grab():
            if not live:
                break
            failures += 1
            emit("stage", stage="camera", message=f"A câmera parou de mandar imagens: reabrindo ({failures})...")
            capture.release()
            time.sleep(min(30.0, 2.0 * failures))
            try:
                capture = _open(src)
            except RuntimeError as exc:
                emit("stage", stage="camera", message=str(exc))
            continue
        failures = 0
        if live:
            video_time = time.monotonic() - started
        else:
            pos = capture.get(cv2.CAP_PROP_POS_MSEC)
            video_time = pos / 1000.0 if pos and pos > 0 else video_time + (1.0 / native if native > 0 else every)
        if video_time + 1e-6 < next_at:
            continue
        next_at = video_time + every
        ok, bgr = capture.retrieve()
        if not ok or bgr is None:
            continue
        frame = Image.fromarray(cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB))
        t0 = time.perf_counter()
        people = source(frame)
        analyzed += 1
        boxes = [{"box": box, "label": "pessoa", "score": 1.0, "keypoints": kps} for box, kps in people]
        for track in tracker.update(boxes, video_time):
            buf = history.setdefault(track.number, collections.deque(maxlen=n))
            crop = _clip_crop(frame, [track.box["box"]]) if model is not None and model.clip is not None else None
            buf.append((frame_features(track.box["box"], track.box["keypoints"]), crop, track.box["box"]))
            since[track.number] = since.get(track.number, 0) + 1
            if len(buf) < n or since[track.number] < hop:
                continue
            since[track.number] = 0
            feats = np.stack([f for f, _, _ in buf])
            found = None
            if model is not None:
                label, score = model.classify(feats)[0]
                if label != BACKGROUND and score >= model.threshold:
                    found = (label, score, "")
                    if model.clip is not None:
                        idx = np.linspace(0, len(buf) - 1, CLIP_FRAMES).round().astype(int)
                        crops = np.stack([buf[i][1] for i in idx])
                        clip_label, clip_score = (model.confirm(crops) or [(label, 1.0)])[0]
                        found = (label, score, f"clipe {clip_score:.0%}") if clip_label == label else None
            if found is None and refs:
                seq = pose_only(feats, len(track.box["keypoints"]))
                best = min(((dtw(seq, r["seq"]), r["class"]) for r in refs), default=(math.inf, ""))
                if best[0] <= dtw_limit:
                    found = (best[1], max(0.0, 1.0 - best[0] / max(dtw_limit, 1e-6) / 2), f"referência (DTW {best[0]:.3f})")
            if found is None:
                continue
            label, score, how = found
            if wanted and label.lower() not in wanted:
                continue
            key = (track.number, label)
            if key in last_alert and video_time - last_alert[key] < cooldown:
                continue
            last_alert[key] = video_time
            alerts += 1
            area = _union([b for _, _, b in buf])
            snapshot = events_dir / f"alerta_{alerts:05d}.jpg"
            try:
                _snapshot(frame, {"box": area}, snapshot, f"#{track.number} {label}")
            except Exception:  # noqa: BLE001 - sem a foto, o alerta ainda vale
                snapshot = None
            emit("alert", id=alerts, time=round(video_time, 2), clock=datetime.datetime.now().isoformat(timespec="seconds"),
                 track=track.number, label=label, score=round(float(score), 4), chain=how, box=area,
                 snapshot=str(snapshot) if snapshot else None, source=src)
        times.append((time.perf_counter() - t0) * 1000)
        alive = {t.number for t in tracker.tracks}
        for number in [k for k in history if k not in alive]:
            history.pop(number, None)
            since.pop(number, None)
        now = time.monotonic()
        if now - last_report >= 1.0:
            last_report = now
            emit("progress", fraction=min(1.0, video_time / duration) if duration else 0.0, time=round(video_time, 1),
                 tracks=len(tracker.tracks), objects=tracker.total, alerts=alerts,
                 avg_ms=sum(times[-50:]) / len(times[-50:]) if times else 0.0)
    capture.release()
    hours = video_time / 3600.0
    emit("done", seconds=round(video_time, 1), frames=analyzed, alerts=alerts,
         alerts_per_hour=round(alerts / hours, 2) if hours > 0 else 0.0, objects=tracker.total,
         avg_ms=sum(times) / len(times) if times else 0.0)


def _union(boxes: list) -> list[float]:
    """A caixa que cobre todas (a pessoa durante a janela)."""
    x0 = min(b[0] for b in boxes)
    y0 = min(b[1] for b in boxes)
    x1 = max(b[0] + b[2] for b in boxes)
    y1 = max(b[1] + b[3] for b in boxes)
    return [max(0.0, x0), max(0.0, y0), min(1.0, x1) - max(0.0, x0), min(1.0, y1) - max(0.0, y0)]
