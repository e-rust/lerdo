"""O comando `suggest`: caixas sugeridas para anotar, que a pessoa aceita ou corrige.

Sugestão não é anotação: nada aqui grava os `.txt`. O app mostra as caixas tracejadas e só as
aceitas viram anotação.

As fontes (`source` no job):
- `project`: o ONNX do próprio projeto (o último treino), pelo mesmo caminho do `predict`;
- `owlv2`: o OWLv2 (Google, Apache 2.0), que acha objetos por um texto em inglês por classe;
- `gdino`: o Grounding DINO tiny (IDEA, Apache 2.0), a mesma ideia com outro modelo;
- `sam3`: o SAM 3 (Meta, licença SAM): acha e contorna os objetos pelo texto. Dá a caixa e o
  contorno (serve à segmentação). O repositório é fechado: precisa aceitar os termos no site do
  Hugging Face e do token (o Lerdo grava em `HF_HOME/token`, a página Datasets prontos);
- `qwen3vl`: o Qwen3-VL 2B (Alibaba, Apache 2.0), um modelo de visão e linguagem que responde
  as caixas pelo texto (as coordenadas de 0 a 1000). Pesado (4,3 GB) e lento sem GPU;
- `vitpose`: as pessoas (RT-DETR) e os 17 pontos do corpo do COCO (ViTPose, Apache 2.0), para
  os projetos de pontos-chave com 17 pontos;
- `mediapipe-face` e `mediapipe-hand`: os pontos do rosto (478) e da mão (21) do MediaPipe
  (Google, Apache 2.0), para os projetos de pontos-chave com esse número de pontos. O pacote é
  instalado na primeira vez numa pasta à parte (`extras_dir`), sem mexer no ambiente.

Os dois por texto vêm do Hugging Face na primeira vez (cerca de 600 MB cada) e ficam no cache
do ambiente (`HF_HOME`, que o app aponta para a pasta do ambiente).

O job:
- `images`: os caminhos das imagens;
- `classes`: os nomes das classes do projeto, na ordem dos números do YOLO;
- `prompts`: o texto em inglês de cada classe (na mesma ordem; vazio usa o nome da classe);
- `onnx`: o modelo do projeto (para `project`);
- `threshold`: a confiança mínima (padrão 0,2);
- `max_boxes`: no máximo quantas caixas por imagem (padrão 50);
- `overlap`: acima desta sobreposição (IoU) duas caixas são o mesmo objeto e fica a de maior
  confiança, sem olhar a classe (padrão 0,7): os modelos por texto acham o mesmo objeto uma vez
  por pergunta;
- `max_area`: nos modelos por texto, uma caixa maior que esta fração da imagem fica de fora
  (padrão 0,9): o Grounding DINO costuma devolver a imagem inteira como um objeto;
- `device`: `auto` (a GPU, se houver) ou `cpu` (o app pede a CPU quando há um treino rodando);
- `keypoints`: quantos pontos o projeto tem (as fontes de pontos conferem);
- `extras_dir`: a pasta dos pacotes instalados à parte (o MediaPipe).

Os eventos:
- `stage` (`message`): carregando ou baixando o modelo;
- `suggestion` por imagem: `image`, `index`, `total`, `width`, `height` e `boxes` (cada uma com
  `class` = o número da classe do projeto, `label`, `score` e `box` = x, y, w, h normalizados);
  com `error` se a imagem falhou;
- `done`: `images`, `avg_ms` (por imagem, sem a primeira), `device` e `model`.
"""

import time
from pathlib import Path

from PIL import Image

from .events import emit

OWLV2 = "google/owlv2-base-patch16-ensemble"
GDINO = "IDEA-Research/grounding-dino-tiny"
SAM3 = "facebook/sam3"
QWEN3VL = "Qwen/Qwen3-VL-2B-Instruct"
MEDIAPIPE = "mediapipe==0.10.21"
MEDIAPIPE_TASKS = {
    "mediapipe-face": ("face_landmarker.task", "https://huggingface.co/litert-community/MediaPipe-FaceLandmarker/resolve/main/face_landmarker.task", 478),
    "mediapipe-hand": ("hand_landmarker.task", "https://huggingface.co/litert-community/MediaPipe-HandLandmarker-Full/resolve/main/hand_landmarker.task", 21),
}


def _iou(a, b) -> float:
    ax1, ay1, bx1, by1 = a[0] + a[2], a[1] + a[3], b[0] + b[2], b[1] + b[3]
    x0, y0, x1, y1 = max(a[0], b[0]), max(a[1], b[1]), min(ax1, bx1), min(ay1, by1)
    inter = max(0.0, x1 - x0) * max(0.0, y1 - y0)
    union = a[2] * a[3] + b[2] * b[3] - inter
    return inter / union if union > 0 else 0.0


def _keep(boxes: list, overlap: float, limit: int) -> list:
    """Tira as repetidas (fica a de maior confiança, sem olhar a classe) e corta no limite."""
    kept = []
    for b in sorted(boxes, key=lambda b: -b["score"]):
        if all(_iou(b["box"], k["box"]) < overlap for k in kept):
            kept.append(b)
            if len(kept) >= limit:
                break
    return kept


def _clamp(x0, y0, x1, y1, w, h):
    """Pixels (cantos) → normalizado (x, y, w, h) dentro da imagem; `None` se não sobra nada."""
    x0, y0 = max(0.0, x0 / w), max(0.0, y0 / h)
    x1, y1 = min(1.0, x1 / w), min(1.0, y1 / h)
    return [x0, y0, x1 - x0, y1 - y0] if x1 > x0 and y1 > y0 else None


class _Project:
    """O ONNX do projeto: as classes do modelo viram as do projeto pelo nome."""

    def __init__(self, job: dict):
        import json

        from .predict import _session, _warm_up

        onnx = Path(job["onnx"])
        self.meta = json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))
        if self.meta.get("task") != "detection":
            raise ValueError("O modelo do projeto não é de detecção.")
        self.session = _session(onnx)
        _warm_up(self.session, self.meta)
        classes = job["classes"]
        self.to_project = {i: classes.index(n) for i, n in enumerate(self.meta["labels"]) if n in classes}
        self.name = onnx.name
        self.device = "CPU"

    def __call__(self, image: Image.Image, threshold: float) -> list:
        from .predict import _detection

        found = _detection(self.session, self.meta, image, threshold)["boxes"]
        out = []
        for b in found:
            cls = self.to_project.get(b["class"])
            if cls is not None:
                out.append({"class": cls, "score": b["score"], "box": b["box"]})
        return out


class _Text:
    """OWLv2 ou Grounding DINO: uma pergunta em inglês por classe."""

    def __init__(self, job: dict, kind: str):
        import torch

        wanted = job.get("device", "auto")
        self.torch = torch
        self.device = "cuda" if wanted != "cpu" and torch.cuda.is_available() else "cpu"
        self.kind = kind
        classes = job["classes"]
        prompts = list(job.get("prompts") or [])
        self.prompts = [(prompts[i] if i < len(prompts) and prompts[i].strip() else c).strip() for i, c in enumerate(classes)]
        if not self.prompts:
            raise ValueError("O projeto ainda não tem classes: crie as classes antes de pedir sugestões.")
        self.max_area = float(job.get("max_area", 0.9))
        self.name = OWLV2 if kind == "owlv2" else GDINO
        emit("stage", stage="load", message=f"Carregando o {self.name} (a primeira vez baixa ~600 MB)")
        try:
            if kind == "owlv2":
                from transformers import Owlv2ForObjectDetection, Owlv2Processor

                self.proc = Owlv2Processor.from_pretrained(self.name)
                model = Owlv2ForObjectDetection.from_pretrained(self.name)
            else:
                from transformers import AutoModelForZeroShotObjectDetection, AutoProcessor

                self.proc = AutoProcessor.from_pretrained(self.name)
                model = AutoModelForZeroShotObjectDetection.from_pretrained(self.name)
        except ImportError as exc:
            raise RuntimeError(f"A biblioteca transformers do ambiente não tem o {self.name}: {exc}") from exc
        self.model = model.to(self.device).eval()
        self.device = torch.cuda.get_device_name(0) if self.device == "cuda" else "CPU"

    def _class_of(self, text: str):
        """O texto que o Grounding DINO devolve → o número da classe (pela pergunta que contém)."""
        t = (text or "").lower().strip()
        if not t:
            return None
        for i, p in enumerate(self.prompts):
            p = p.lower()
            if p in t or t in p:
                return i
        return None

    def __call__(self, image: Image.Image, threshold: float) -> list:
        torch = self.torch
        w, h = image.size
        dev = self.model.device
        with torch.inference_mode():
            if self.kind == "owlv2":
                texts = [[f"a photo of a {p}" for p in self.prompts]]
                inputs = self.proc(text=texts, images=image, return_tensors="pt").to(dev)
                out = self.model(**inputs)
                # O OWLv2 completa a imagem até um quadrado: as caixas vêm nesse quadrado.
                side = max(w, h)
                r = self.proc.post_process_grounded_object_detection(
                    out, threshold=threshold, target_sizes=[(side, side)], text_labels=texts)[0]
                rows = [(int(l), float(s), b) for b, s, l in zip(r["boxes"], r["scores"], r["labels"])]
            else:
                text = ". ".join(p.lower() for p in self.prompts) + "."
                inputs = self.proc(images=image, text=text, return_tensors="pt").to(dev)
                out = self.model(**inputs)
                r = self.proc.post_process_grounded_object_detection(
                    out, inputs.input_ids, threshold=threshold, text_threshold=threshold,
                    target_sizes=[(h, w)])[0]
                labels = r.get("text_labels") or r.get("labels")
                rows = [(self._class_of(l), float(s), b) for b, s, l in zip(r["boxes"], r["scores"], labels)]
        found = []
        for cls, score, b in rows:
            if cls is None or score < threshold:
                continue
            box = _clamp(*(float(v) for v in b), w, h)
            if box is not None and box[2] * box[3] <= self.max_area:
                found.append({"class": cls, "score": score, "box": box})
        return found


def _prompts(job: dict) -> list[str]:
    classes = job["classes"]
    prompts = list(job.get("prompts") or [])
    found = [(prompts[i] if i < len(prompts) and prompts[i].strip() else c).strip() for i, c in enumerate(classes)]
    if not found:
        raise ValueError("O projeto ainda não tem classes: crie as classes antes de pedir sugestões.")
    return found


def _device(job: dict):
    import torch

    return "cuda" if job.get("device", "auto") != "cpu" and torch.cuda.is_available() else "cpu"


def _device_name(device: str) -> str:
    import torch

    return torch.cuda.get_device_name(0) if device == "cuda" else "CPU"


class _Sam3:
    """O SAM 3: uma pergunta por classe; cada objeto achado vem com a caixa e o contorno."""

    def __init__(self, job: dict):
        import torch

        self.torch = torch
        self.prompts = _prompts(job)
        dev = _device(job)
        self.name = SAM3
        emit("stage", stage="load", message="Carregando o SAM 3 (a primeira vez baixa ~3,4 GB; pede o token do Hugging Face)")
        try:
            from transformers import Sam3Model, Sam3Processor

            self.proc = Sam3Processor.from_pretrained(SAM3)
            self.model = Sam3Model.from_pretrained(SAM3).to(dev).eval()
        except ImportError as exc:
            raise RuntimeError(f"A biblioteca transformers do ambiente não tem o SAM 3: {exc}") from exc
        except OSError as exc:
            text = str(exc)
            if "gated" in text.lower() or "401" in text or "403" in text or "access" in text.lower():
                raise RuntimeError(
                    "O SAM 3 é um repositório fechado do Hugging Face: aceite os termos em "
                    "huggingface.co/facebook/sam3 com a sua conta e grave o token na página Datasets prontos "
                    "(Token do Hugging Face)."
                ) from exc
            raise
        self.device = _device_name(dev)

    def __call__(self, image: Image.Image, threshold: float) -> list:
        from .segment import _polygon

        w, h = image.size
        found = []
        with self.torch.inference_mode():
            for cls, prompt in enumerate(self.prompts):
                inputs = self.proc(images=image, text=prompt, return_tensors="pt").to(self.model.device)
                out = self.model(**inputs)
                r = self.proc.post_process_instance_segmentation(
                    out, threshold=threshold, mask_threshold=0.5, target_sizes=inputs.get("original_sizes").tolist())[0]
                for mask, box, score in zip(r["masks"], r["boxes"], r["scores"]):
                    b = _clamp(*(float(v) for v in box), w, h)
                    if b is None:
                        continue
                    item = {"class": cls, "score": float(score), "box": b}
                    polygon = _polygon(mask.cpu().numpy(), w, h)
                    if polygon:
                        item["polygon"] = polygon
                    found.append(item)
        return found


def _json_in(text: str):
    """O JSON da resposta do modelo de linguagem (com ou sem a cerca ```json)."""
    import json
    import re

    m = re.search(r"```(?:json)?\s*(.*?)```", text, re.S)
    body = m.group(1) if m else text
    start = min([i for i in (body.find("["), body.find("{")) if i >= 0], default=-1)
    if start < 0:
        return []
    try:
        data = json.loads(body[start:])
    except json.JSONDecodeError:
        end = max(body.rfind("]"), body.rfind("}"))
        try:
            data = json.loads(body[start : end + 1])
        except json.JSONDecodeError:
            return []
    return data if isinstance(data, list) else [data]


class _Qwen:
    """O Qwen3-VL: pergunta as caixas de cada classe e lê o JSON da resposta (0 a 1000)."""

    def __init__(self, job: dict):
        import torch

        self.torch = torch
        self.prompts = _prompts(job)
        dev = _device(job)
        self.name = QWEN3VL
        emit("stage", stage="load", message="Carregando o Qwen3-VL 2B (a primeira vez baixa ~4,3 GB)")
        try:
            from transformers import AutoProcessor, Qwen3VLForConditionalGeneration
        except ImportError as exc:
            raise RuntimeError(f"A biblioteca transformers do ambiente não tem o Qwen3-VL: {exc}") from exc
        self.proc = AutoProcessor.from_pretrained(QWEN3VL)
        dtype = torch.bfloat16 if dev == "cuda" else torch.float32
        self.model = Qwen3VLForConditionalGeneration.from_pretrained(QWEN3VL, dtype=dtype).to(dev).eval()
        self.device = _device_name(dev)

    def __call__(self, image: Image.Image, threshold: float) -> list:
        w, h = image.size
        found = []
        for cls, prompt in enumerate(self.prompts):
            ask = (f'Locate every object that matches the description "{prompt}" in the image. '
                   "Report bbox coordinates in JSON format.")
            messages = [{"role": "user", "content": [{"type": "image", "image": image}, {"type": "text", "text": ask}]}]
            inputs = self.proc.apply_chat_template(messages, tokenize=True, add_generation_prompt=True,
                                                   return_dict=True, return_tensors="pt").to(self.model.device)
            with self.torch.inference_mode():
                out = self.model.generate(**inputs, max_new_tokens=1024, do_sample=False)
            text = self.proc.batch_decode(out[:, inputs["input_ids"].shape[1]:], skip_special_tokens=True)[0]
            for item in _json_in(text):
                bbox = item.get("bbox_2d") if isinstance(item, dict) else None
                if not bbox or len(bbox) != 4:
                    continue
                x0, y0, x1, y1 = (float(v) / 1000.0 for v in bbox)
                b = _clamp(x0 * w, y0 * h, x1 * w, y1 * h, w, h)
                # O modelo de linguagem não dá a confiança: toda caixa respondida vale o mesmo.
                if b is not None:
                    found.append({"class": cls, "score": 0.9, "box": b})
        return found


def _person_class(job: dict) -> int:
    """A classe das pessoas no projeto: a que fala de pessoa; senão a primeira."""
    for i, p in enumerate(_prompts(job)):
        if any(w in p.lower() for w in ("person", "pessoa", "people", "human", "body", "corpo")):
            return i
    return 0


def _check_points(job: dict, have: int, label: str) -> None:
    want = int(job.get("keypoints") or 0)
    if want and want != have:
        raise ValueError(f"O {label} dá {have} pontos e este projeto tem {want}: as sugestões de pontos valem para um projeto com {have}.")


class _VitPose:
    """As pessoas e os 17 pontos do COCO (os mesmos do Movimento)."""

    def __init__(self, job: dict):
        from .pose import Source

        _check_points(job, 17, "ViTPose")
        self.cls = _person_class(job)
        self.source = Source({"source": "vitpose-base"}, job.get("device", "auto"))
        self.name = "ViTPose base"
        self.device = _device_name("cuda" if str(self.source.device) == "cuda" else "cpu")

    def __call__(self, image: Image.Image, threshold: float) -> list:
        found = []
        for box, kps in self.source(image):
            points = [[x, y, 2 if c >= 0.3 else 0] for x, y, c in kps]
            score = sum(c for _, _, c in kps) / max(1, len(kps))
            found.append({"class": self.cls, "score": float(max(score, threshold)), "box": box, "keypoints": points})
        return found


def _mediapipe(job: dict):
    """O MediaPipe, instalado na primeira vez numa pasta à parte (para não trocar as versões das
    bibliotecas do ambiente de treino)."""
    import importlib
    import subprocess
    import sys

    extras = Path(job.get("extras_dir") or Path.home() / ".lerdo_extras") / "mediapipe"
    if str(extras) not in sys.path:
        sys.path.insert(0, str(extras))
    try:
        return importlib.import_module("mediapipe")
    except ImportError:
        pass
    emit("stage", stage="load", message="Instalando o MediaPipe (a primeira vez, ~60 MB)...")
    extras.mkdir(parents=True, exist_ok=True)
    done = subprocess.run([sys.executable, "-m", "pip", "install", "--disable-pip-version-check", "--no-input",
                           "--target", str(extras), MEDIAPIPE], capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError(f"Não foi possível instalar o MediaPipe: {(done.stderr or done.stdout)[-600:]}")
    importlib.invalidate_caches()
    return importlib.import_module("mediapipe")


class _MediaPipe:
    """Os pontos do rosto ou da mão do MediaPipe (um objeto por rosto ou mão)."""

    def __init__(self, job: dict, kind: str):
        import urllib.request

        file, url, count = MEDIAPIPE_TASKS[kind]
        _check_points(job, count, "MediaPipe")
        self.mp = _mediapipe(job)
        model = Path(job.get("extras_dir") or ".") / "mediapipe_models" / file
        if not model.is_file():
            emit("stage", stage="load", message=f"Baixando o {file}...")
            model.parent.mkdir(parents=True, exist_ok=True)
            tmp = model.with_suffix(".part")
            urllib.request.urlretrieve(url, tmp)
            tmp.replace(model)
        vision = self.mp.tasks.vision
        base = self.mp.tasks.BaseOptions(model_asset_path=str(model))
        if kind == "mediapipe-face":
            options = vision.FaceLandmarkerOptions(base_options=base, running_mode=vision.RunningMode.IMAGE, num_faces=10)
            self.detector = vision.FaceLandmarker.create_from_options(options)
            self.field = "face_landmarks"
        else:
            options = vision.HandLandmarkerOptions(base_options=base, running_mode=vision.RunningMode.IMAGE, num_hands=10)
            self.detector = vision.HandLandmarker.create_from_options(options)
            self.field = "hand_landmarks"
        self.cls = 0
        self.name = f"MediaPipe {'rosto' if kind == 'mediapipe-face' else 'mão'}"
        self.device = "CPU"

    def __call__(self, image: Image.Image, threshold: float) -> list:
        import numpy as np

        mp_image = self.mp.Image(image_format=self.mp.ImageFormat.SRGB, data=np.asarray(image.convert("RGB")))
        result = self.detector.detect(mp_image)
        found = []
        for marks in getattr(result, self.field) or []:
            xs = [min(1.0, max(0.0, m.x)) for m in marks]
            ys = [min(1.0, max(0.0, m.y)) for m in marks]
            x0, y0, x1, y1 = min(xs), min(ys), max(xs), max(ys)
            pad_x, pad_y = (x1 - x0) * 0.05, (y1 - y0) * 0.05
            x0, y0 = max(0.0, x0 - pad_x), max(0.0, y0 - pad_y)
            x1, y1 = min(1.0, x1 + pad_x), min(1.0, y1 + pad_y)
            points = [[x, y, 2] for x, y in zip(xs, ys)]
            found.append({"class": self.cls, "score": 1.0, "box": [x0, y0, x1 - x0, y1 - y0], "keypoints": points})
        return found


def run(job: dict) -> None:
    source = job.get("source", "owlv2")
    if source == "project":
        model = _Project(job)
    elif source in ("owlv2", "gdino"):
        model = _Text(job, source)
    elif source == "sam3":
        model = _Sam3(job)
    elif source == "qwen3vl":
        model = _Qwen(job)
    elif source == "vitpose":
        model = _VitPose(job)
    elif source in MEDIAPIPE_TASKS:
        model = _MediaPipe(job, source)
    else:
        raise ValueError(f"fonte de sugestões desconhecida: {source!r}")
    classes = job["classes"]
    threshold = float(job.get("threshold", 0.2))
    limit = int(job.get("max_boxes", 50))
    overlap = float(job.get("overlap", 0.7))
    images = job["images"]
    emit("stage", stage="suggest", message=f"Sugerindo caixas em {len(images)} imagens")
    times = []
    for index, path in enumerate(images, 1):
        try:
            with Image.open(path) as im:
                image = im.convert("RGB")
            started = time.perf_counter()
            boxes = _keep(model(image, threshold), overlap, limit)
            if index > 1 or len(images) == 1:
                times.append((time.perf_counter() - started) * 1000)
            for b in boxes:
                b["label"] = classes[b["class"]]
            emit("suggestion", image=path, index=index, total=len(images), width=image.width,
                 height=image.height, boxes=boxes)
        except Exception as exc:  # noqa: BLE001 - uma imagem ruim não para as outras
            emit("suggestion", image=path, index=index, total=len(images), boxes=[], error=str(exc))
    emit("done", images=len(images), avg_ms=sum(times) / len(times) if times else 0.0,
         device=model.device, model=model.name)
