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
    torch.onnx.export(model, (dummy,), str(path), input_names=["input"], output_names=output_names,
                      dynamic_shapes=({0: batch},), opset_version=OPSET)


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
