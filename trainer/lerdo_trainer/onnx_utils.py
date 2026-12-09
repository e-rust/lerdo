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
                      dynamic_shapes=({0: batch},), opset_version=OPSET, external_data=False,
                      verbose=False)  # sem as linhas "[torch.onnx] ..." em inglês no log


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


#: Quantas imagens (as de validação primeiro, depois as de treino) calibram o 8 bits e conferem
#: o resultado.
PRECISION_IMAGES = 64
PRECISION_NAMES = {"fp16": "16 bits (FP16)", "int8": "8 bits (INT8)"}


def lower_precision(path: Path, precision: str, images, metadata: dict, out_dir: Path) -> dict:
    """Troca o ONNX de `path` pela versão em 16 bits (`fp16`) ou em 8 bits (`int8`), e confere.

    O de 32 bits fica na pasta do treino (`model_fp32.onnx`). O 8 bits é calibrado nas imagens
    de validação (`images`, com o pré-processamento do `.json`). A conferência roda os dois nas
    mesmas imagens: a parte das respostas iguais (a categoria mais provável, ou os rótulos acima
    do limiar) e a maior diferença nas saídas. Devolve o que vai para o `.json`."""
    import shutil

    import numpy as np
    import onnx
    import onnxruntime as ort
    from PIL import Image

    from .predict import prepare_input

    full = out_dir / "model_fp32.onnx"
    shutil.copyfile(path, full)
    inputs = []
    for file in list(images)[:PRECISION_IMAGES]:
        try:
            with Image.open(file) as im:
                inputs.append(prepare_input(metadata, im.convert("RGB")))
        except Exception:  # noqa: BLE001 - uma imagem ruim fica de fora
            continue
    name = metadata["input"]["name"]
    label = PRECISION_NAMES[precision]
    emit("stage", stage="export", message=f"Convertendo o ONNX para {label}")
    if precision == "fp16":
        from onnxruntime.transformers.float16 import convert_float_to_float16

        # keep_io_types: a entrada e as saídas continuam em float32, quem usa o modelo não muda nada.
        onnx.save(convert_float_to_float16(onnx.load(str(full)), keep_io_types=True), str(path))
    elif precision == "int8":
        from onnxruntime.quantization import CalibrationDataReader, QuantFormat, QuantType, quantize_static
        from onnxruntime.quantization.shape_inference import quant_pre_process

        if not inputs:
            raise ValueError("O 8 bits precisa de imagens de validação para calibrar.")

        class Reader(CalibrationDataReader):
            def __init__(self):
                self.items = iter(inputs)

            def get_next(self):
                x = next(self.items, None)
                return None if x is None else {name: x}

        prepared = out_dir / "model_pre.onnx"
        try:
            quant_pre_process(str(full), str(prepared), skip_symbolic_shape=True)
        except Exception as exc:  # noqa: BLE001 - sem o preparo a quantização ainda roda
            print(f"O preparo da quantização falhou: {exc}", flush=True)
            prepared = full
        # Só as convoluções e as multiplicações de matrizes: o softmax, a temperatura e as somas
        # em 8 bits estragavam a resposta (nos testes, metade das respostas mudava).
        quantize_static(str(prepared), str(path), Reader(), quant_format=QuantFormat.QDQ, per_channel=True,
                        activation_type=QuantType.QUInt8, weight_type=QuantType.QInt8,
                        op_types_to_quantize=["Conv", "MatMul", "Gemm"])
        if prepared != full:
            prepared.unlink(missing_ok=True)
    else:
        raise ValueError(f"Precisão desconhecida: {precision}")

    before, after = full.stat().st_size, path.stat().st_size
    check = {"precision": precision, "bytes_fp32": before, "bytes": after}
    if inputs:
        a = ort.InferenceSession(str(full), providers=["CPUExecutionProvider"])
        b = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
        same, total, diff = 0, 0, 0.0
        multi = metadata.get("task") == "multilabel"
        thresholds = np.asarray(metadata.get("thresholds") or [0.5])
        for x in inputs:
            ya, yb = a.run(None, {name: x})[0], b.run(None, {name: x})[0]
            diff = max(diff, float(np.abs(ya.astype(np.float32) - yb.astype(np.float32)).max()))
            if metadata.get("task") in ("classification", "multilabel", "similarity", "anomaly"):
                if multi:
                    same += int(((ya >= thresholds) == (yb >= thresholds)).all())
                elif metadata.get("task") == "classification":
                    same += int(ya.argmax(-1).item() == yb.argmax(-1).item())
                else:
                    same += int(diff < 0.05)
                total += 1
        check["max_difference"] = diff
        if total:
            check["agreement"] = same / total
    kb = lambda n: f"{n / 1024 ** 2:.1f} MB".replace(".", ",")
    text = f"ONNX em {label}: {kb(before)} → {kb(after)}"
    if "agreement" in check:
        text += f"; a mesma resposta do de 32 bits em {check['agreement']:.0%} de {len(inputs)} imagens de validação"
    emit("stage", stage="verify", message=text)
    return {"precision_check": check, "onnx_fp32": str(full)}
