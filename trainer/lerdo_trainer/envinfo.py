"""O comando `env`: o que está instalado e se a GPU aparece para o PyTorch."""

import importlib.metadata as md
import platform

from .events import emit


def _version(package: str) -> str | None:
    try:
        return md.version(package)
    except md.PackageNotFoundError:
        return None


def pick_device(requested: str = "auto"):
    """A GPU quando houver (CUDA ou ROCm, que no PyTorch também se chama `cuda`), senão a CPU."""
    import torch

    if requested == "cpu":
        return torch.device("cpu")
    if torch.cuda.is_available():
        return torch.device("cuda")
    if requested == "gpu":
        raise RuntimeError("O PyTorch não encontrou a GPU (nem CUDA nem ROCm).")
    return torch.device("cpu")


def device_label(device) -> str:
    """"GPU AMD Radeon RX 9070 XT" ou "CPU", para o log (o ROCm também se chama `cuda`)."""
    import torch

    if device.type == "cuda":
        return f"GPU {torch.cuda.get_device_name(device)}"
    return "CPU"


def report() -> None:
    info = {
        "python": platform.python_version(),
        "torch": _version("torch"),
        "torchvision": _version("torchvision"),
        "timm": _version("timm"),
        "rfdetr": _version("rfdetr"),
        "onnx": _version("onnx"),
        "onnxruntime": _version("onnxruntime") or _version("onnxruntime-directml"),
        # As tabelas (o Preparar da 0.8 em diante): sem elas, as tarefas de tabela pedem o Preparar.
        "sklearn": _version("scikit-learn"),
        "lightgbm": _version("lightgbm"),
        "xgboost": _version("xgboost"),
        "pandas": _version("pandas"),
        "skl2onnx": _version("skl2onnx"),
        "onnxmltools": _version("onnxmltools"),
        "openpyxl": _version("openpyxl"),
        "chronos": _version("chronos-forecasting"),
        "device": "cpu",
        "gpu": None,
        "backend": None,
    }
    try:
        import torch

        if torch.cuda.is_available():
            info["device"] = "gpu"
            info["gpu"] = torch.cuda.get_device_name(0)
            info["backend"] = "rocm" if getattr(torch.version, "hip", None) else "cuda"
            # Uma conta de verdade na GPU: o driver pode listar a placa e falhar ao usar.
            x = torch.randn(256, 256, device="cuda")
            float((x @ x).sum())
    except Exception as exc:  # noqa: BLE001
        info["device"] = "cpu"
        info["gpu_error"] = str(exc)
    emit("env", **info)
