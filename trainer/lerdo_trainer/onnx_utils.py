"""Exportar para ONNX e conferir o arquivo gerado contra o modelo do PyTorch."""

from pathlib import Path

from .events import emit

OPSET = 18


def export_onnx(model, shape, path: Path, output_names: list[str]) -> None:
    import torch

    path.parent.mkdir(parents=True, exist_ok=True)
    # O lote é dinâmico: o mesmo arquivo serve para uma imagem ou várias. O exemplo tem lote 2
    # porque o torch.export fixa as dimensões de tamanho 1.
    dummy = torch.randn(2, *shape[1:])
    batch = torch.export.Dim("batch", min=1, max=4096)
    # external_data=False: os pesos dentro do próprio .onnx (um arquivo só para entregar; o
    # padrão do torch.onnx põe os pesos num .onnx.data ao lado). Cabe até 2 GB, bem acima
    # dos modelos de classificação daqui.
    stale = path.with_name(path.name + ".data")
    if stale.exists():
        stale.unlink()
    torch.onnx.export(model, (dummy,), str(path), input_names=["input"], output_names=output_names,
                      dynamic_shapes=({0: batch},), opset_version=OPSET, external_data=False)


def check_onnx(path: Path, shape, reference=None) -> None:
    """Roda o ONNX numa entrada aleatória e compara com o PyTorch, quando o ONNX Runtime existe."""
    try:
        import numpy as np
        import onnxruntime as ort
    except ImportError:
        emit("stage", stage="verify", message="ONNX Runtime ausente: conferência pulada")
        return
    session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    # Com o lote dinâmico, um lote de 3 confere também que ele ficou dinâmico.
    declared = session.get_inputs()[0].shape[0]
    batch = declared if isinstance(declared, int) and declared > 0 else 3
    x = np.random.rand(batch, *shape[1:]).astype("float32")
    outputs = session.run(None, {session.get_inputs()[0].name: x})
    if reference is not None:
        import torch

        with torch.no_grad():
            expected = reference(torch.from_numpy(x))
        if isinstance(expected, (tuple, list)):
            expected = expected[0]
        diff = float(np.abs(outputs[0] - expected.numpy()).max())
        if diff > 1e-3:
            raise RuntimeError(f"O ONNX difere do PyTorch (diferença máxima {diff:.5f}).")


#: Quantas imagens a medição de velocidade do fim do treino usa.
SPEED_IMAGES = 20
IMAGE_SUFFIXES = {".jpg", ".jpeg", ".png", ".bmp", ".webp", ".tif", ".tiff"}


def measure_speed(path: Path, images) -> dict:
    """O tempo médio por imagem do ONNX pronto (veja `predict.benchmark`), com o log; vazio se
    não deu para medir (a medição não derruba o treino que deu certo)."""
    emit("stage", stage="speed", message="Medindo a velocidade do ONNX")
    try:
        from .predict import benchmark

        files = [str(p) for p in images if Path(p).suffix.lower() in IMAGE_SUFFIXES]
        speed = benchmark(path, files, SPEED_IMAGES)
    except Exception as exc:  # noqa: BLE001
        emit("stage", stage="speed", message=f"Velocidade não medida: {exc}")
        return {}
    if speed:
        def ms(value):
            return f"{value:.1f}".replace(".", ",")

        emit("stage", stage="speed",
             message=f"Velocidade: {ms(speed['avg_ms'])} ms por imagem ({ms(speed['avg_model_ms'])} ms no modelo), "
                     f"média de {speed['images']} imagens na {speed['device']}")
    return speed
