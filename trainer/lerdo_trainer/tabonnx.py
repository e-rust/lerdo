"""O ONNX dos modelos de tabela: uma entrada por coluna, com o preparo dentro, e a conferência de
que ele responde igual ao Python.

As entradas têm o nome da coluna sem acentos (`tabdata.input_names`), uma linha por exemplo e uma
coluna (`[N, 1]`): `float` nos números (o vazio é NaN) e `string` nas categorias e no texto livre (o
vazio é ""). O texto livre usa o `Tokenizer` do domínio `com.microsoft` (o onnxruntime tem).

As saídas têm sempre os mesmos nomes, venha o modelo do scikit-learn, das árvores ou do PyTorch:

- prever uma categoria: `label` (a classe) e `probabilities` (`[N, classes]`, na ordem do `.json`);
- prever um número: `value` (`[N, 1]`).
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pandas as pd

from . import tabdata

OPSET = {"": 18, "ai.onnx.ml": 3}
_registered = False


def register_converters() -> None:
    """Ensina o skl2onnx a converter o LightGBM e o XGBoost (os conversores vêm do onnxmltools)."""
    global _registered
    if _registered:
        return
    import lightgbm
    import xgboost
    from onnxmltools.convert.lightgbm.operator_converters.LightGbm import convert_lightgbm
    from onnxmltools.convert.xgboost.operator_converters.XGBoost import convert_xgboost
    from skl2onnx import update_registered_converter
    from skl2onnx.common.shape_calculator import (
        calculate_linear_classifier_output_shapes,
        calculate_linear_regressor_output_shapes,
    )

    options = {"nocl": [True, False], "zipmap": [True, False, "columns"]}
    update_registered_converter(lightgbm.LGBMClassifier, "LerdoLgbmClassifier",
                                calculate_linear_classifier_output_shapes, convert_lightgbm, options=options)
    update_registered_converter(lightgbm.LGBMRegressor, "LerdoLgbmRegressor",
                                calculate_linear_regressor_output_shapes, convert_lightgbm)
    update_registered_converter(xgboost.XGBClassifier, "LerdoXgbClassifier",
                                calculate_linear_classifier_output_shapes, convert_xgboost, options=options)
    update_registered_converter(xgboost.XGBRegressor, "LerdoXgbRegressor",
                                calculate_linear_regressor_output_shapes, convert_xgboost)
    _registered = True


def initial_types(columns: list[str], kinds: dict[str, str], names: dict[str, str]) -> list:
    from skl2onnx.common.data_types import FloatTensorType, StringTensorType

    return [(names[c], FloatTensorType([None, 1]) if kinds[c] == "number" else StringTensorType([None, 1]))
            for c in columns]


def feeds(x: pd.DataFrame, kinds: dict[str, str], names: dict[str, str]) -> dict[str, np.ndarray]:
    """As entradas do ONNX a partir das colunas no formato do preparo (`tabdata.model_frame`)."""
    out = {}
    for col in x.columns:
        if kinds[col] == "number":
            out[names[col]] = x[[col]].to_numpy(dtype=np.float32)
        else:
            out[names[col]] = x[[col]].astype(str).to_numpy(dtype=object)
    return out


def as_float32(x: pd.DataFrame, kinds: dict[str, str]) -> pd.DataFrame:
    """Os números arredondados para float32, como o ONNX recebe: a conferência compara o Python com
    a mesma entrada (senão um valor bem na divisa de um corte de árvore cai do outro lado)."""
    out = x.copy()
    for col in x.columns:
        if kinds[col] == "number":
            out[col] = x[col].astype(np.float32).astype(np.float64)
    return out


def with_input_names(model, names: dict[str, str]):
    """Uma cópia do preparo (ou do `Pipeline` com ele) que chama as colunas pelo nome da entrada do
    ONNX: o skl2onnx liga cada coluna do `ColumnTransformer` à entrada de mesmo nome, e a entrada
    não pode ter "-", espaço ou acento (`education-num` vira `education_num`)."""
    import copy

    from sklearn.compose import ColumnTransformer
    from sklearn.pipeline import Pipeline

    model = copy.deepcopy(model)
    ct = model.steps[0][1] if isinstance(model, Pipeline) else model
    if not isinstance(ct, ColumnTransformer):
        return model
    def rename(cols):
        if isinstance(cols, str):  # o texto livre: a coluna sozinha
            return names.get(cols, cols)
        return [names.get(c, c) for c in cols] if isinstance(cols, (list, tuple)) else cols

    ct.transformers_ = [(n, t, rename(cols)) for n, t, cols in ct.transformers_]
    ct.transformers = [(n, t, rename(cols)) for n, t, cols in ct.transformers]
    if hasattr(ct, "feature_names_in_"):
        ct.feature_names_in_ = np.array([names.get(c, c) for c in ct.feature_names_in_], dtype=object)
    return model


def text_options(model) -> dict:
    """As opções do skl2onnx para o TF-IDF do texto livre: o mesmo padrão de palavra do Python."""
    from sklearn.compose import ColumnTransformer
    from sklearn.feature_extraction.text import TfidfVectorizer
    from sklearn.pipeline import Pipeline

    ct = model.steps[0][1] if isinstance(model, Pipeline) else model
    if not isinstance(ct, ColumnTransformer):
        return {}
    return {id(t): {"tokenexp": tabdata.TEXT_TOKENS} for _, t, _ in ct.transformers_ if isinstance(t, TfidfVectorizer)}


def export_pipeline(pipeline, columns: list[str], kinds: dict[str, str], path: Path, classifier: bool) -> dict:
    """Um `Pipeline` do scikit-learn (o preparo e o modelo) num ONNX só. Devolve os nomes das entradas."""
    from skl2onnx import convert_sklearn

    register_converters()
    names = tabdata.input_names(columns)
    pipeline = with_input_names(pipeline, names)
    model = pipeline.steps[-1][1]
    options = text_options(pipeline)
    if classifier:
        options[id(model)] = {"zipmap": False}
    options = options or None
    onx = convert_sklearn(pipeline, initial_types=initial_types(columns, kinds, names),
                          options=options, target_opset=OPSET)
    if not classifier:
        rename_output(onx, onx.graph.output[0].name, "value")
    _save(onx, path)
    return names


def export_preprocessor(preprocessor, columns: list[str], kinds: dict[str, str]):
    """Só o preparo, com a saída `features` (`[N, colunas do preparo]`), para juntar a uma rede."""
    from skl2onnx import convert_sklearn

    names = tabdata.input_names(columns)
    renamed = with_input_names(preprocessor, names)
    onx = convert_sklearn(renamed, initial_types=initial_types(columns, kinds, names),
                          options=text_options(renamed) or None, target_opset=OPSET)
    rename_output(onx, onx.graph.output[0].name, "features")
    return onx, names


def merge_network(preprocessor_onnx, network_path: Path, path: Path, network_input: str = "input"):
    """O preparo seguido da rede do PyTorch (exportada pelo `onnx_utils.export_onnx`) num ONNX só."""
    import onnx
    from onnx import compose

    network = onnx.load(str(network_path))
    prep = preprocessor_onnx
    # O merge pede a mesma versão do formato e os mesmos domínios nos dois.
    ir = max(prep.ir_version, network.ir_version)
    prep.ir_version = network.ir_version = ir
    domains = {op.domain: op.version for op in prep.opset_import}
    for op in network.opset_import:
        domains[op.domain] = max(op.version, domains.get(op.domain, 0))
    for model in (prep, network):
        del model.opset_import[:]
        model.opset_import.extend(onnx.helper.make_opsetid(d, v) for d, v in domains.items())
    # As saídas do preparo são float32; a rede recebe float32: nada a converter.
    merged = compose.merge_models(prep, network, io_map=[("features", network_input)], prefix2="rede_")
    for out in merged.graph.output:
        if out.name.startswith("rede_"):
            rename_output(merged, out.name, out.name[len("rede_"):])
    onnx.checker.check_model(merged)
    _save(merged, path)
    return merged


def rename_output(model, old: str, new: str) -> None:
    if old == new:
        return
    for node in model.graph.node:
        for i, name in enumerate(node.output):
            if name == old:
                node.output[i] = new
        for i, name in enumerate(node.input):
            if name == old:
                node.input[i] = new
    for out in model.graph.output:
        if out.name == old:
            out.name = new


WEIGHTS = "class_weights"


def add_class_weights(path: Path, classes: int) -> None:
    """Troca a saída `label` por `argmax(probabilities × class_weights)`: o peso de cada classe (e,
    com duas, o ponto de corte) vale dentro do ONNX. Os pesos começam em 1 (a maior chance);
    `set_class_weights` os muda sem treinar de novo."""
    import onnx
    from onnx import TensorProto, helper, numpy_helper

    model = onnx.load(str(path))
    graph = model.graph
    if any(i.name == WEIGHTS for i in graph.initializer):
        return
    if not any(o.name == "label" for o in graph.output) or not any(o.name == "probabilities" for o in graph.output):
        return
    rename_output(model, "label", "label_sem_pesos")
    for i, out in enumerate(graph.output):
        if out.name == "label_sem_pesos":
            del graph.output[i]
            break
    graph.initializer.append(numpy_helper.from_array(np.ones(classes, dtype=np.float32), WEIGHTS))
    graph.node.append(helper.make_node("Mul", ["probabilities", WEIGHTS], ["probabilities_pesadas"], name="lerdo_pesos"))
    graph.node.append(helper.make_node("ArgMax", ["probabilities_pesadas"], ["label"], name="lerdo_classe", axis=1, keepdims=0))
    graph.output.insert(0, helper.make_tensor_value_info("label", TensorProto.INT64, [None]))
    onnx.checker.check_model(model)
    _save(model, path)


def set_class_weights(path: Path, weights) -> bool:
    """Grava os pesos das classes no ONNX (o `class_weights`). Falso num ONNX antigo, sem eles."""
    import onnx
    from onnx import numpy_helper

    model = onnx.load(str(path))
    for i, init in enumerate(model.graph.initializer):
        if init.name == WEIGHTS:
            w = np.asarray(weights, dtype=np.float32).ravel()
            if w.size != int(np.prod(init.dims)):
                raise ValueError(f"São {int(np.prod(init.dims))} classes, e vieram {w.size} pesos.")
            model.graph.initializer[i].CopyFrom(numpy_helper.from_array(w, WEIGHTS))
            _save(model, path)
            return True
    return False


def _save(onx, path: Path) -> None:
    import onnx

    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    onnx.save(onx, str(path))


def run(path: Path, x: pd.DataFrame, kinds: dict[str, str], names: dict[str, str]) -> dict[str, np.ndarray]:
    """Roda o ONNX nas linhas de `x` (o formato do preparo) e devolve as saídas pelo nome."""
    import onnxruntime as ort

    session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    outputs = session.run(None, feeds(x, kinds, names))
    return {o.name: v for o, v in zip(session.get_outputs(), outputs)}


def check_equal(path: Path, x: pd.DataFrame, kinds: dict[str, str], names: dict[str, str],
                expected: dict[str, np.ndarray], atol: float = 1e-4) -> dict:
    """Confere que o ONNX dá a mesma resposta que o Python em todas as linhas de `x`.

    `expected` tem as saídas do Python com a entrada de `as_float32(x)`: `label` e
    `probabilities`, ou `value`. Devolve as diferenças; uma diferença acima da tolerância é erro.
    """
    got = run(path, x, kinds, names)
    report = {}
    for name, want in expected.items():
        if name not in got:
            raise RuntimeError(f"O ONNX não tem a saída \"{name}\".")
        have = got[name]
        if name == "label":
            have = np.asarray(have).ravel().astype(str)
            want = np.asarray(want).ravel().astype(str)
            wrong = int((have != want).sum())
            report["label_mismatches"] = wrong
            if wrong:
                raise RuntimeError(f"O ONNX deu outra classe em {wrong} de {len(want)} linhas.")
            continue
        have = np.asarray(have, dtype=np.float64).reshape(len(x), -1)
        want = np.asarray(want, dtype=np.float64).reshape(len(x), -1)
        scale = max(1.0, float(np.nanmax(np.abs(want))) if want.size else 1.0)
        diff = float(np.nanmax(np.abs(have - want))) if want.size else 0.0
        report[f"{name}_max_diff"] = diff
        if diff > atol * scale:
            raise RuntimeError(f"O ONNX difere do Python em \"{name}\" (diferença máxima {diff:.6g}).")
    return report
