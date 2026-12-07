"""Os pontos do corpo de cada pessoa, quadro a quadro: a base do Movimento.

Duas fontes:
- `vitpose`: o ViTPose (os 17 pontos do COCO, Apache 2.0) sobre as pessoas achadas pelo RT-DETR
  (Apache 2.0), pelo transformers. Os pesos vêm do Hugging Face na primeira vez;
- `project`: o ONNX de um projeto de pontos-chave treinado no Lerdo (os pontos dele, na ordem
  dele).

`track_video` lê o vídeo a `fps` quadros por segundo, acha as pessoas e os pontos, segue cada
pessoa entre os quadros (o rastreamento de `watch.Tracker`) e devolve as trilhas: para cada
pessoa, a lista de (segundos, caixa, pontos), tudo de 0 a 1. O resultado fica em cache por vídeo
(a mesma fonte e a mesma taxa não rodam de novo).
"""

from __future__ import annotations

import hashlib
import pickle
from pathlib import Path

from .events import emit

#: Os 17 pontos do COCO (a saída do ViTPose), na ordem.
COCO_NAMES = [
    "nose", "left_eye", "right_eye", "left_ear", "right_ear", "left_shoulder", "right_shoulder",
    "left_elbow", "right_elbow", "left_wrist", "right_wrist", "left_hip", "right_hip",
    "left_knee", "right_knee", "left_ankle", "right_ankle",
]
#: O espelho do COCO: cada ponto troca com o do outro lado.
COCO_FLIP = [0, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16, 15]
#: O esqueleto do COCO (os pares ligados), de 0.
COCO_SKELETON = [
    (15, 13), (13, 11), (16, 14), (14, 12), (11, 12), (5, 11), (6, 12), (5, 6), (5, 7), (6, 8),
    (7, 9), (8, 10), (1, 2), (0, 1), (0, 2), (1, 3), (2, 4), (3, 5), (4, 6),
]

VITPOSE = {
    "vitpose-base": "usyd-community/vitpose-base-simple",
    "vitpose-plus-small": "usyd-community/vitpose-plus-small",
    "vitpose-plus-large": "usyd-community/vitpose-plus-large",
}
PERSON_DETECTOR = "PekingU/rtdetr_r50vd_coco_o365"
#: A confiança mínima de uma pessoa achada.
PERSON_SCORE = 0.5
#: Pessoas por quadro, no máximo (as maiores).
MAX_PEOPLE = 10
#: A versão do cache (muda quando o formato muda).
CACHE_VERSION = 2


def flip_of(spec: dict) -> list[int] | None:
    """O espelho dos pontos da fonte (`None`: não sabe; o treino não espelha)."""
    if spec.get("source", "vitpose-base").startswith("vitpose"):
        return COCO_FLIP
    flip = spec.get("flip_idx")
    return list(flip) if flip else None


class Source:
    """A fonte dos pontos, aberta uma vez (os modelos ficam na memória)."""

    def __init__(self, spec: dict, device: str = "auto"):
        self.spec = spec
        self.kind = spec.get("source") or "vitpose-base"
        if self.kind == "project":
            self._open_project(spec)
        else:
            self._open_vitpose(device)

    # ---- ViTPose ----

    def _open_vitpose(self, device: str):
        import torch
        from transformers import AutoProcessor, RTDetrForObjectDetection, VitPoseForPoseEstimation

        self.torch = torch
        self.device = torch.device("cuda" if device != "cpu" and torch.cuda.is_available() else "cpu")
        repo = VITPOSE.get(self.kind, VITPOSE["vitpose-base"])
        emit("stage", stage="pose", message=f"Carregando o detector de pessoas e o {repo} (na primeira vez, baixando)...")
        self.det_proc = AutoProcessor.from_pretrained(PERSON_DETECTOR)
        self.det = RTDetrForObjectDetection.from_pretrained(PERSON_DETECTOR).to(self.device).eval()
        self.pose_proc = AutoProcessor.from_pretrained(repo)
        self.pose = VitPoseForPoseEstimation.from_pretrained(repo).to(self.device).eval()
        self.names = list(COCO_NAMES)
        self.label = "ViTPose"

    def _vitpose(self, image) -> list[tuple[list[float], list[list[float]]]]:
        torch = self.torch
        w, h = image.size
        inputs = self.det_proc(images=image, return_tensors="pt").to(self.device)
        with torch.no_grad():
            out = self.det(**inputs)
        found = self.det_proc.post_process_object_detection(
            out, target_sizes=torch.tensor([(h, w)]), threshold=PERSON_SCORE
        )[0]
        boxes = [b for b, label in zip(found["boxes"].cpu().numpy(), found["labels"].cpu().numpy()) if int(label) == 0]
        if not boxes:
            return []
        boxes = sorted(boxes, key=lambda b: -(b[2] - b[0]) * (b[3] - b[1]))[:MAX_PEOPLE]
        xywh = [[float(b[0]), float(b[1]), float(b[2] - b[0]), float(b[3] - b[1])] for b in boxes]
        inputs = self.pose_proc(image, boxes=[xywh], return_tensors="pt").to(self.device)
        extra = {}
        if "plus" in self.kind:
            # O ViTPose++ tem uma cabeça por base de treino: a 0 é a do COCO (os 17 pontos).
            extra["dataset_index"] = torch.zeros(len(xywh) or 1, dtype=torch.long, device=self.device)
        with torch.no_grad():
            out = self.pose(**inputs, **extra)
        people = self.pose_proc.post_process_pose_estimation(out, boxes=[xywh])[0]
        result = []
        for box, person in zip(xywh, people):
            points = person["keypoints"].cpu().numpy()
            scores = person["scores"].cpu().numpy()
            kps = [[float(x) / w, float(y) / h, float(s)] for (x, y), s in zip(points, scores)]
            result.append(([box[0] / w, box[1] / h, box[2] / w, box[3] / h], kps))
        return result

    # ---- O ONNX de um projeto de pontos-chave ----

    def _open_project(self, spec: dict):
        import json

        from .predict import Predictor, _session, _Timed

        onnx = Path(spec["onnx"])
        meta = json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))
        if meta.get("task") != "keypoints":
            raise RuntimeError("O projeto escolhido para os pontos não é de pontos-chave.")
        self.predictor = Predictor(_Timed(_session(onnx)), meta, onnx, float(spec.get("threshold", 0.5)))
        self.names = list(meta.get("keypoint_names") or [])
        if spec.get("flip_idx") is None and meta.get("flip_idx"):
            spec["flip_idx"] = meta["flip_idx"]
        self.label = onnx.stem

    def _project(self, image) -> list[tuple[list[float], list[list[float]]]]:
        result = self.predictor.predict(image)
        people = []
        for b in sorted(result.get("boxes") or [], key=lambda b: -float(b.get("score", 0)))[:MAX_PEOPLE]:
            kps = b.get("keypoints") or []
            if kps:
                people.append((list(b["box"]), [list(map(float, k[:3])) for k in kps]))
        return people

    def __call__(self, image) -> list[tuple[list[float], list[list[float]]]]:
        """As pessoas do quadro: (caixa x, y, w, h de 0 a 1, pontos [x, y, confiança] de 0 a 1)."""
        return self._project(image) if self.kind == "project" else self._vitpose(image)


def _cache_key(video: Path, spec: dict, fps: float) -> str:
    st = video.stat()
    text = f"{CACHE_VERSION}|{video.resolve()}|{st.st_size}|{int(st.st_mtime)}|{spec.get('source')}|{spec.get('onnx', '')}|{fps}"
    return hashlib.sha1(text.encode("utf-8")).hexdigest()[:20]


def read_frames(video: Path, fps: float, start: float = 0.0, end: float | None = None):
    """Os quadros do vídeo a `fps` por segundo (segundos, imagem PIL), de `start` a `end`."""
    import cv2
    from PIL import Image

    capture = cv2.VideoCapture(str(video))
    if not capture.isOpened():
        raise RuntimeError(f"Não abriu o vídeo {video}.")
    try:
        native = capture.get(cv2.CAP_PROP_FPS) or 30.0
        step = 1.0 / max(0.5, fps)
        if start > 0:
            capture.set(cv2.CAP_PROP_POS_MSEC, start * 1000.0)
        next_at = start
        last = start - 1.0 / native
        while True:
            if not capture.grab():
                break
            pos = capture.get(cv2.CAP_PROP_POS_MSEC) / 1000.0
            t = pos if pos > 0 else last + 1.0 / native
            last = t
            if end is not None and t > end + 1e-6:
                break
            if t + 1e-6 < next_at:
                continue
            next_at = t + step
            ok, bgr = capture.retrieve()
            if ok and bgr is not None:
                yield t, Image.fromarray(cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB))
    finally:
        capture.release()


def video_poses(video: Path, source: Source, fps: float, cache_dir: Path | None, label: str = "") -> list:
    """Os quadros com as pessoas: [(segundos, [(caixa, pontos), ...]), ...], do cache se houver."""
    cache = None
    if cache_dir is not None:
        cache_dir.mkdir(parents=True, exist_ok=True)
        cache = cache_dir / f"{_cache_key(video, source.spec, fps)}.pkl"
        if cache.is_file():
            try:
                with open(cache, "rb") as f:
                    return pickle.load(f)
            except Exception:  # noqa: BLE001 - o cache estragado é refeito
                pass
    frames = []
    for i, (t, image) in enumerate(read_frames(video, fps)):
        frames.append((t, source(image)))
        if i % 20 == 0:
            emit("stage", stage="pose", message=f"{label}Pontos do corpo: {t:.1f} s de {video.name}")
    if cache is not None:
        with open(cache, "wb") as f:
            pickle.dump(frames, f)
    return frames


def tracks_of(frames: list) -> list[list[tuple[float, list[float], list[list[float]]]]]:
    """Segue cada pessoa entre os quadros: as trilhas [(segundos, caixa, pontos), ...]."""
    from .watch import Tracker

    tracker = Tracker()
    by_number: dict[int, list] = {}
    for t, people in frames:
        boxes = [{"box": box, "label": "pessoa", "keypoints": kps} for box, kps in people]
        for track in tracker.update(boxes, t):
            by_number.setdefault(track.number, []).append((t, track.box["box"], track.box["keypoints"]))
    return [by_number[k] for k in sorted(by_number)]
