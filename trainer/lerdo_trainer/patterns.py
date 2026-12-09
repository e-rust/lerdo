"""A tarefa Padrões: os grupos que existem numa tabela e as linhas fora do normal, sem resposta certa.

O job (`job["data"]`, de `DataSource::job` no app):

- `source`: a tabela, como na Tabela;
- `target`: a coluna **só para medir** (opcional): as linhas estranhas conhecidas (uma fraude já
  achada). Ela nunca entra no treino: serve para a AUC e a precisão nas mais estranhas;
- `kinds`: os tipos trocados pelo usuário; `ignored`: as colunas tiradas do treino.

O job (`job["train"]`): `model` (`kmeans` ou `gmm`, os grupos), `epochs`, `lr` e `patience` (o
autoencoder), `device`, e as opções do Avançado: `pt_mode` (`both`, `groups` ou `outliers`),
`pt_groups` (0: de 2 a 10, pela silhueta), `pt_scale` (`standard`, `minmax` ou `none`),
`pt_outliers` (`iforest` ou `autoencoder`), `pt_contamination` (a % de linhas estranhas esperada)
e `tab_impute`.

Sai um ONNX só, com uma entrada por coluna e o preparo dentro (como na Tabela), e as saídas:

- `group` [N] (o grupo, a partir de 0) e `group_scores` [N, grupos] (a distância a cada centro no
  k-means; a chance de cada grupo na mistura gaussiana);
- `map` [N, 2]: o ponto da linha no mapa (o PCA);
- `score` [N]: a nota de estranheza (maior é mais estranha); acima do `threshold` do `.json`, a
  linha é estranha.

O `.json` ao lado traz o que cada grupo tem de diferente e o normal de cada coluna (para dizer o
que puxou a nota de uma linha). `predict(job)` roda o ONNX numa tabela (o Testar e o MCP).
"""

from __future__ import annotations

import json
import time
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import pandas as pd

from . import tabdata, tabonnx
from .events import emit

MODES = ("both", "groups", "outliers")
GROUP_MODELS = ("kmeans", "gmm")
OUTLIER_MODELS = ("iforest", "autoencoder")
MIN_ROWS = 20
MAX_ROWS = 200_000  # mais que isso, uma amostra (os grupos e a nota não mudam com mais linhas)
CHOOSE_ROWS = 50_000  # as linhas da escolha do número de grupos
SILHOUETTE_ROWS = 4_000
MAX_GROUPS = 10
MAP_ROWS = 2_000  # os pontos do mapa no Testar
CHECK_ROWS = 2_000  # as linhas da conferência do ONNX
TRAITS = 3  # o que cada grupo tem de diferente: no máximo tantas coisas
REASONS = 2  # o que puxou a nota de uma linha: no máximo tantas colunas
SEED = 0


# ---------------------------------------------------------------- os dados


@dataclass
class Data:
    columns: list[str]
    kinds: dict[str, str]
    x: pd.DataFrame  # as colunas no formato do preparo
    fingerprint: dict
    ignored: list[str] = field(default_factory=list)
    measure: str = ""  # a coluna só para medir
    truth: np.ndarray | None = None  # 1 nas linhas estranhas conhecidas
    positive: str = ""  # o valor da coluna que marca a estranha
    sampled: int = 0  # quantas linhas a tabela tinha, quando o treino usou uma amostra


def load(data_job: dict) -> Data:
    df = tabdata.read_table(data_job["source"])
    note = tabdata.filter_note(df)
    if note:
        emit("stage", stage="prepare", message=note)
    kinds = tabdata.detect_kinds(df)
    kinds.update({c: k for c, k in (data_job.get("kinds") or {}).items() if c in kinds and k in tabdata.KINDS})
    measure = data_job.get("target") or ""
    if measure and measure not in df.columns:
        raise ValueError(f"A tabela não tem a coluna \"{measure}\".")
    ignored = [c for c in data_job.get("ignored") or [] if c in df.columns]
    fingerprint = tabdata.fingerprint(df)
    sampled = 0
    if len(df) > MAX_ROWS:
        sampled = len(df)
        df = df.sample(MAX_ROWS, random_state=SEED).reset_index(drop=True)
        emit("stage", stage="prepare",
             message=f"A tabela tem {_n(sampled)} linhas: o treino usa uma amostra de {_n(MAX_ROWS)}")
    columns = tabdata.features(kinds, target=measure or None, ignored=ignored)
    if not columns:
        raise ValueError("Nenhuma coluna de número ou de categoria: confira os tipos e as colunas tiradas do treino.")
    if len(df) < MIN_ROWS:
        raise ValueError(f"A tabela tem só {len(df)} linhas: são precisas pelo menos {MIN_ROWS}.")
    x = tabdata.model_frame(df, columns, kinds)
    data = Data(columns=columns, kinds={c: kinds[c] for c in columns}, x=x, fingerprint=fingerprint,
                ignored=ignored, measure=measure, sampled=sampled)
    if measure:
        data.truth, data.positive = truth_of(df[measure])
    return data


def truth_of(column: pd.Series) -> tuple[np.ndarray, str]:
    """A coluna só para medir em 0 e 1: o valor mais raro (a fraude, o defeito) é a estranha.
    Num número, o 1 (ou o maior) é a estranha; o vazio conta como normal."""
    text = tabdata.to_category(column)
    known = text[text != tabdata.EMPTY]
    if known.empty:
        raise ValueError(f"A coluna \"{column.name}\" está vazia: não dá para medir com ela.")
    counts = known.value_counts()
    if len(counts) < 2:
        raise ValueError(f"A coluna \"{column.name}\" tem um valor só: não dá para medir com ela.")
    numbers = tabdata.to_number(known)
    if numbers.notna().all() and len(counts) == 2:
        positive = str(known[numbers == numbers.max()].iloc[0])
    else:
        positive = str(counts.index[-1])
    return (text == positive).to_numpy(dtype=np.int64), positive


def stats_of(x: pd.DataFrame, kinds: dict[str, str]) -> dict:
    """O normal de cada coluna (no `.json`): a média, o desvio, a faixa de 1% a 99% dos números e
    a frequência das categorias. Serve para dizer o que cada grupo e cada linha têm de diferente."""
    out = {}
    for col in x.columns:
        if kinds[col] == "number":
            v = x[col].dropna().astype(np.float64)
            if v.empty:
                continue
            out[col] = {"kind": "number", "mean": float(v.mean()), "std": float(v.std(ddof=0)),
                        "median": float(v.median()), "low": float(v.quantile(0.01)), "high": float(v.quantile(0.99))}
        else:
            share = x[col].value_counts(normalize=True)
            out[col] = {"kind": "category", "share": {str(k): float(f) for k, f in share.head(50).items()}}
    return out


# ---------------------------------------------------------------- os grupos


def _group_model(kind: str, k: int):
    if kind == "gmm":
        from sklearn.mixture import GaussianMixture

        return GaussianMixture(k, covariance_type="full", reg_covar=1e-3, random_state=SEED, n_init=2)
    from sklearn.cluster import KMeans

    return KMeans(k, n_init=4, random_state=SEED)


def silhouette(a: np.ndarray, labels: np.ndarray) -> float:
    from sklearn.metrics import silhouette_score

    if len(np.unique(labels)) < 2:
        return -1.0
    n = min(SILHOUETTE_ROWS, len(a))
    return float(silhouette_score(a, labels, sample_size=n, random_state=SEED))


def choose_groups(kind: str, a: np.ndarray, fixed: int) -> tuple[int, dict[int, float]]:
    """O número de grupos: o fixo do Avançado ou o de maior silhueta de 2 a 10 (numa amostra).
    Cada tentativa vai ao gráfico do Treino (a silhueta por número de grupos)."""
    top = min(MAX_GROUPS, len(a) - 1)
    if fixed:
        return min(int(fixed), top), {}
    rng = np.random.RandomState(SEED)
    sample = a if len(a) <= CHOOSE_ROWS else a[rng.choice(len(a), CHOOSE_ROWS, replace=False)]
    tried: dict[int, float] = {}
    for k in range(2, top + 1):
        labels = _group_model(kind, k).fit(sample).predict(sample)
        tried[k] = silhouette(sample, labels)
        emit("metric", epoch=k, epochs=top, silhouette=tried[k])
    best = max(tried, key=lambda k: (round(tried[k], 3), -k))
    return best, tried


def describe_groups(x: pd.DataFrame, kinds: dict[str, str], labels: np.ndarray, stats: dict) -> list[dict]:
    """O que cada grupo tem de diferente do todo: "renda 3,0× a média", "idade abaixo da média
    (28 contra 41)", "estado = SP (80% contra 30%)"."""
    out = []
    total = len(labels)
    for g in range(int(labels.max()) + 1 if len(labels) else 0):
        mask = labels == g
        rows = x[mask]
        traits: list[tuple[float, str]] = []
        for col in x.columns:
            st = stats.get(col)
            if not st or rows.empty:
                continue
            if st["kind"] == "number":
                v = rows[col].dropna()
                if v.empty or st["std"] <= 0:
                    continue
                mean = float(v.mean())
                effect = (mean - st["mean"]) / st["std"]
                if abs(effect) < 0.5:
                    continue
                if st["mean"] > 0 and mean > 0 and mean / st["mean"] >= 1.5:
                    text = f"{col} {_num(mean / st['mean'], 1)}× a média"
                else:
                    side = "acima" if effect > 0 else "abaixo"
                    text = f"{col} {side} da média ({_num(mean)} contra {_num(st['mean'])})"
                traits.append((abs(effect), text))
            else:
                share = rows[col].value_counts(normalize=True)
                if share.empty:
                    continue
                value, f = str(share.index[0]), float(share.iloc[0])
                overall = st["share"].get(value, 0.0)
                if f < 0.5 or f - overall < 0.15:
                    continue
                label = value if value != tabdata.EMPTY else "(vazio)"
                traits.append(((f - overall) * 4, f"{col} = {label} ({_pct(f)} contra {_pct(overall)})"))
        traits.sort(key=lambda t: -t[0])
        words = [t for _, t in traits[:TRAITS]]
        size = int(mask.sum())
        out.append({"group": g, "size": size, "share": size / total if total else 0.0, "traits": words,
                    "text": "; ".join(words) if words else "parecido com a tabela inteira"})
    return out


# ---------------------------------------------------------------- as linhas estranhas


def reasons(x: pd.DataFrame, stats: dict, top: int = REASONS) -> list[str]:
    """O que puxou a nota de cada linha: o número longe do normal (fora da faixa de 1% a 99%) e a
    categoria rara (menos de 1% das linhas). "valor = 9.800 (o normal vai de 120 a 2.300)"."""
    texts: list[list[str]] = []
    cols = [c for c in x.columns if c in stats]
    scores = np.zeros((len(x), len(cols)))
    for j, col in enumerate(cols):
        st = stats[col]
        if st["kind"] == "number":
            v = x[col].to_numpy(dtype=np.float64)
            span = max(st["high"] - st["low"], st["std"], 1e-12)
            over = np.where(v > st["high"], v - st["high"], np.where(v < st["low"], st["low"] - v, 0.0)) / span
            scores[:, j] = np.nan_to_num(over, nan=0.0)
        else:
            share = x[col].astype(str).map(lambda s: st["share"].get(s, 0.0)).to_numpy(dtype=np.float64)
            scores[:, j] = np.where(share < 0.01, (0.01 - share) * 100, 0.0)
    order = np.argsort(-scores, axis=1)[:, :top]
    for i in range(len(x)):
        words = []
        for j in order[i]:
            if scores[i, j] <= 0:
                continue
            col, st = cols[j], stats[cols[j]]
            value = x.iloc[i][col]
            if st["kind"] == "number":
                words.append(f"{col} = {_num(float(value))} (o normal vai de {_num(st['low'])} a {_num(st['high'])})")
            else:
                label = value if value != tabdata.EMPTY else "(vazio)"
                words.append(f"{col} = {label} (rara)")
        texts.append(words)
    return ["; ".join(w) for w in texts]


class AutoEncoder:
    """A rede que aprende a refazer as linhas normais: a nota é o erro do refazer (o mesmo jeito
    da anomalia de imagem)."""

    def __init__(self, width: int):
        import torch.nn as nn

        hidden = max(4, width // 2)
        code = max(2, width // 4)
        self.net = nn.Sequential(nn.Linear(width, hidden), nn.ReLU(), nn.Linear(hidden, code), nn.ReLU(),
                                 nn.Linear(code, hidden), nn.ReLU(), nn.Linear(hidden, width))
        self.best = 0
        self.history: list[dict] = []

    def fit(self, a: np.ndarray, cfg: dict, live: bool) -> "AutoEncoder":
        import torch

        from .envinfo import pick_device

        torch.manual_seed(SEED)
        device = pick_device(cfg.get("device") or "auto")
        rng = np.random.RandomState(SEED)
        order = rng.permutation(len(a))
        cut = max(1, int(len(a) * 0.1))
        va, tr = a[order[:cut]], a[order[cut:]]
        net = self.net.to(device)
        lr = float(cfg.get("lr") or 1e-3)
        lr = lr if 0 < lr <= 1e-2 else 1e-3
        opt = torch.optim.Adam(net.parameters(), lr=lr)
        epochs = int(cfg.get("epochs") or 100)
        patience = int(cfg.get("patience") or 0)
        batch = int(np.clip(len(tr) // 50, 64, 2048))
        t_tr = torch.tensor(tr, dtype=torch.float32, device=device)
        t_va = torch.tensor(va, dtype=torch.float32, device=device)
        best, best_state, since = float("inf"), None, 0
        for epoch in range(1, epochs + 1):
            net.train()
            perm = torch.randperm(len(t_tr), device=device)
            total = 0.0
            for i in range(0, len(t_tr), batch):
                xb = t_tr[perm[i:i + batch]]
                loss = ((net(xb) - xb) ** 2).mean()
                opt.zero_grad()
                loss.backward()
                opt.step()
                total += float(loss.detach()) * len(xb)
            net.eval()
            with torch.no_grad():
                val = float(((net(t_va) - t_va) ** 2).mean())
            point = {"epoch": epoch, "epochs": epochs, "train_loss": total / len(t_tr), "val_loss": val}
            self.history.append(point)
            if live:
                emit("metric", **point)
            if val < best - 1e-7:
                best, since, self.best = val, 0, epoch
                best_state = {k: v.detach().clone() for k, v in net.state_dict().items()}
            else:
                since += 1
                if patience and since >= patience:
                    emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {self.best}")
                    break
        if best_state is not None:
            net.load_state_dict(best_state)
        self.net = net.cpu().eval()
        return self

    def score(self, a: np.ndarray) -> np.ndarray:
        import torch

        with torch.no_grad():
            t = torch.tensor(np.asarray(a, dtype=np.float32))
            return ((self.net(t) - t) ** 2).mean(dim=1).numpy().astype(np.float64)

    def exported(self):
        import torch.nn as nn

        net = self.net

        class Score(nn.Module):
            def __init__(self):
                super().__init__()
                self.net = net

            def forward(self, x):
                return ((self.net(x) - x) ** 2).mean(dim=1)

        return Score().eval()


# ---------------------------------------------------------------- as métricas


def measured(score: np.ndarray, truth: np.ndarray | None) -> dict:
    """Com a coluna só para medir: a AUC da nota e quantas das mais estranhas são as conhecidas
    (a precisão nas tantas primeiras, tantas quanto as conhecidas)."""
    if truth is None or truth.sum() == 0 or truth.sum() == len(truth):
        return {}
    from sklearn.metrics import roc_auc_score

    k = int(truth.sum())
    top = np.argsort(-score, kind="stable")[:k]
    return {"auc": float(roc_auc_score(truth, score)), "precision_at_k": float(truth[top].mean()), "known": k}


# ---------------------------------------------------------------- o ONNX


def combine(parts: list[tuple[str, object, dict[str, str]]]):
    """Junta vários ONNX com as mesmas entradas (as colunas da tabela) num grafo só: cada parte
    ganha um prefixo nos nomes de dentro, e as saídas escolhidas viram `Identity` com o nome final.
    `parts`: (prefixo, o ONNX, {saída da parte: nome final})."""
    import onnx
    from onnx import helper

    first = parts[0][1]
    inputs = [i.name for i in first.graph.input]
    nodes, inits, outputs = [], [], []
    opsets: dict[str, int] = {}
    ir = 0
    for prefix, model, outs in parts:
        g = model.graph
        if [i.name for i in g.input] != inputs:
            raise RuntimeError("As partes do ONNX não têm as mesmas entradas.")
        ir = max(ir, model.ir_version)
        for op in model.opset_import:
            opsets[op.domain] = max(opsets.get(op.domain, 0), op.version)
        rename = {}
        for init in g.initializer:
            rename[init.name] = prefix + init.name
        for node in g.node:
            for o in node.output:
                rename.setdefault(o, prefix + o)
        for node in g.node:
            new = helper.make_node(node.op_type, [rename.get(x, x) for x in node.input],
                                   [rename[x] for x in node.output], name=prefix + (node.name or node.op_type),
                                   domain=node.domain)
            new.attribute.extend(node.attribute)
            nodes.append(new)
        for init in g.initializer:
            copy = onnx.TensorProto()
            copy.CopyFrom(init)
            copy.name = rename[init.name]
            inits.append(copy)
        types = {o.name: o.type.tensor_type.elem_type for o in g.output}
        for old, new in outs.items():
            nodes.append(helper.make_node("Identity", [rename[old]], [new], name=f"{prefix}saida_{new}"))
            outputs.append((new, types[old]))
    return nodes, inits, list(first.graph.input), outputs, opsets, ir


def export(path: Path, data: Data, pipes: dict, out_dir: Path, ae: AutoEncoder | None, prep_ae, threshold_ref: dict):
    """O ONNX com os grupos, o mapa e a nota. `pipes`: os `Pipeline` do scikit-learn (o preparo e o
    modelo) por nome (`group`, `map`, `outlier`)."""
    import onnx
    from onnx import TensorProto, helper, numpy_helper
    from skl2onnx import convert_sklearn

    names = tabdata.input_names(data.columns)
    types = tabonnx.initial_types(data.columns, data.kinds, names)
    parts = []
    extra_nodes, extra_inits = [], []
    final_outputs: list[tuple[str, int]] = []

    def convert(pipe):
        return convert_sklearn(tabonnx.with_input_names(pipe, names), initial_types=types, target_opset=tabonnx.OPSET)

    if "group" in pipes:
        onx = convert(pipes["group"])
        out = [o.name for o in onx.graph.output]
        parts.append(("g_", onx, {out[0]: "group_raw", out[1]: "group_scores"}))
    if "map" in pipes:
        onx = convert(pipes["map"])
        parts.append(("m_", onx, {onx.graph.output[0].name: "map"}))
    if "outlier" in pipes:
        onx = convert(pipes["outlier"])
        out = [o.name for o in onx.graph.output]
        parts.append(("o_", onx, {out[1]: "decision"}))
        # A nota = −score_samples = −(decision_function + offset_): maior é mais estranha.
        extra_inits.append(numpy_helper.from_array(np.array([threshold_ref["offset"]], dtype=np.float32), "if_offset"))
        extra_nodes += [helper.make_node("Add", ["decision", "if_offset"], ["samples"]),
                        helper.make_node("Neg", ["samples"], ["score_col"])]
    if ae is not None:
        from .onnx_utils import export_onnx

        width = len(prep_ae.get_feature_names_out())
        network = out_dir / "autoencoder.onnx"
        export_onnx(ae.exported(), (1, width), network, ["score"])
        prep_onnx, _ = tabonnx.export_preprocessor(prep_ae, data.columns, data.kinds)
        merged_path = out_dir / "autoencoder_merged.onnx"
        merged = tabonnx.merge_network(prep_onnx, network, merged_path)
        network.unlink(missing_ok=True)
        merged_path.unlink(missing_ok=True)
        parts.append(("a_", merged, {"score": "score_col"}))
    nodes, inits, inputs, outputs, opsets, ir = combine(parts)
    nodes += extra_nodes
    inits += extra_inits
    flat = numpy_helper.from_array(np.array([-1], dtype=np.int64), "flat")
    inits.append(flat)
    graph_outputs = []
    for name, elem in outputs:
        if name == "group_raw":
            nodes.append(helper.make_node("Reshape", ["group_raw", "flat"], ["group"]))
            graph_outputs.append(helper.make_tensor_value_info("group", TensorProto.INT64, [None]))
        elif name in ("decision", "score_col"):
            continue
        else:
            graph_outputs.append(helper.make_tensor_value_info(name, elem, [None, None]))
    if "outlier" in pipes or ae is not None:
        nodes.append(helper.make_node("Reshape", ["score_col", "flat"], ["score"]))
        graph_outputs.append(helper.make_tensor_value_info("score", TensorProto.FLOAT, [None]))
    graph = helper.make_graph(nodes, "lerdo_padroes", inputs, graph_outputs, inits)
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid(d, v) for d, v in opsets.items()])
    model.ir_version = ir
    onnx.checker.check_model(model)
    path.parent.mkdir(parents=True, exist_ok=True)
    onnx.save(model, str(path))
    return names


def check(path: Path, data: Data, names: dict, expected: dict, rows: np.ndarray) -> dict:
    """O ONNX contra o Python nas linhas `rows`: o mapa e a nota com tolerância; o grupo pode trocar
    numa linha bem na divisa de dois grupos (a conta em float32), mas em no máximo 0,5% delas."""
    x = data.x.iloc[rows].reset_index(drop=True)
    got = tabonnx.run(path, x, data.kinds, names)
    report: dict = {"rows": int(len(rows))}
    if "group" in expected:
        have = np.asarray(got["group"]).ravel()
        wrong = int((have != expected["group"]).sum())
        report["group_mismatches"] = wrong
        if wrong > max(1, 0.005 * len(rows)):
            raise RuntimeError(f"O ONNX deu outro grupo em {wrong} de {len(rows)} linhas.")
    for name in ("map", "score"):
        if name not in expected:
            continue
        have = np.asarray(got[name], dtype=np.float64).reshape(len(rows), -1)
        want = np.asarray(expected[name], dtype=np.float64).reshape(len(rows), -1)
        scale = max(1.0, float(np.nanmax(np.abs(want))))
        diff = float(np.nanmax(np.abs(have - want)))
        report[f"{name}_max_diff"] = diff
        if diff > 1e-3 * scale:
            raise RuntimeError(f"O ONNX difere do Python em \"{name}\" (diferença máxima {diff:.6g}).")
    return report


# ---------------------------------------------------------------- o treino


def run(job: dict) -> None:
    from sklearn.decomposition import PCA
    from sklearn.ensemble import IsolationForest
    from sklearn.pipeline import Pipeline

    cfg = job.get("train") or {}
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    onnx_path = Path(job["onnx_path"])
    mode = cfg.get("pt_mode") or "both"
    if mode not in MODES:
        raise ValueError(f"Modo desconhecido: {mode!r}")
    group_kind = cfg.get("model") or "kmeans"
    if group_kind == "auto":
        group_kind = "kmeans"
    if group_kind not in GROUP_MODELS:
        raise ValueError(f"Modelo desconhecido: {group_kind!r}")
    outlier_kind = cfg.get("pt_outliers") or "iforest"
    if outlier_kind not in OUTLIER_MODELS:
        raise ValueError(f"Modelo de linhas estranhas desconhecido: {outlier_kind!r}")
    scale = cfg.get("pt_scale") or "standard"
    impute = cfg.get("tab_impute") or "median"
    rare = float(cfg.get("tab_rare") if cfg.get("tab_rare") is not None else 0.01)
    contamination = float(cfg.get("pt_contamination") if cfg.get("pt_contamination") is not None else 1.0) / 100
    contamination = float(np.clip(contamination, 0.001, 0.5))
    groups_on, outliers_on = mode in ("both", "groups"), mode in ("both", "outliers")

    emit("stage", stage="prepare", message="Lendo a tabela")
    data = load(job["data"])
    n = len(data.x)
    emit("dataset", rows=n, columns=data.columns, measure=data.measure, mode=mode)
    what = {"both": "os grupos e as linhas estranhas", "groups": "os grupos", "outliers": "as linhas estranhas"}[mode]
    emit("stage", stage="prepare", message=f"Procurar {what} em {_n(n)} linhas com {len(data.columns)} colunas")
    if data.measure:
        emit("stage", stage="prepare",
             message=f"\"{data.measure}\" fica fora do treino: só mede ({_n(int(data.truth.sum()))} linhas com "
                     f"\"{data.positive}\")")
    stats = stats_of(data.x, data.kinds)
    x32 = tabonnx.as_float32(data.x, data.kinds)
    pipes: dict = {}
    scores: dict = {}
    result: dict = {"mode": mode}
    t0 = time.time()

    # O preparo dos grupos e do mapa (as distâncias pedem a escala).
    prep = tabdata.build_preprocessor(data.x, data.kinds, scale=scale, impute=impute, rare=rare).fit(data.x)
    a = np.asarray(prep.transform(x32), dtype=np.float64)
    score = None
    ae = prep_ae = None
    if outliers_on:
        if outlier_kind == "iforest":
            emit("stage", stage="train", message="Treinando o Isolation Forest")
            # As árvores sem a escala (a regra da Tabela: a conta em float32 muda o corte).
            prep_if = tabdata.build_preprocessor(data.x, data.kinds, scale="none", impute=impute, rare=rare).fit(data.x)
            forest = IsolationForest(n_estimators=200, random_state=SEED, n_jobs=-1)
            pipe = Pipeline([("preparo", prep_if), ("estranhas", forest)]).fit(data.x)
            pipes["outlier"] = pipe
            score = -pipe.score_samples(x32)
            result["offset"] = float(forest.offset_)
        else:
            emit("stage", stage="train", message="Treinando o autoencoder")
            prep_ae = tabdata.build_preprocessor(data.x, data.kinds, scale="standard", impute=impute, rare=rare).fit(data.x)
            a_ae = np.asarray(prep_ae.transform(x32), dtype=np.float32)
            ae = AutoEncoder(a_ae.shape[1]).fit(a_ae, cfg, live=not groups_on)
            score = ae.score(a_ae)
            result["epochs"] = ae.best
        threshold = float(np.quantile(score, 1 - contamination))
        strange = int((score > threshold).sum())
        result.update(threshold=threshold, contamination=contamination)
        scores.update(outliers=strange, outlier_share=strange / n)
        scores.update(measured(score, data.truth))
        msg = f"{_n(strange)} linhas acima da nota {_num(threshold, 3)} ({_pct(strange / n)})"
        if "auc" in scores:
            msg += (f"; com \"{data.measure}\": AUC {_num(scores['auc'], 3)}, "
                    f"{_pct(scores['precision_at_k'])} das {_n(scores['known'])} mais estranhas são conhecidas")
        emit("stage", stage="train", message=msg)

    else:
        threshold = None
    labels = None
    if groups_on:
        label = "k-means" if group_kind == "kmeans" else "mistura gaussiana"
        fixed = int(cfg.get("pt_groups") or 0)
        emit("stage", stage="train", message=f"Procurando o número de grupos ({label}, de 2 a {min(MAX_GROUPS, n - 1)})"
             if not fixed else f"Separando em {fixed} grupos ({label})")
        # Os grupos sem as linhas estranhas (senão elas viram um grupo só delas); depois, cada
        # estranha fica no grupo mais perto.
        normal = a if score is None else a[score <= threshold]
        k, tried = choose_groups(group_kind, normal, fixed)
        if tried:
            emit("stage", stage="train", message=f"{k} grupos: a maior silhueta ({_num(tried[k], 2)})")
        model = _group_model(group_kind, k).fit(normal)
        labels = np.asarray(model.predict(a)).ravel()
        # Os grupos do maior para o menor (o grupo 1 é o maior).
        order = np.argsort(-np.bincount(labels, minlength=k), kind="stable")
        relabel = np.empty(k, dtype=np.int64)
        relabel[order] = np.arange(k)
        labels = relabel[labels]
        pipes["group"] = Pipeline([("preparo", prep), ("grupos", model)])
        s = silhouette(normal, labels if score is None else labels[score <= threshold])
        sizes = np.bincount(labels, minlength=k)
        scores.update(silhouette=s, groups=int(k), largest=float(sizes.max() / n))
        result.update(k=int(k), relabel=relabel.tolist(), tried={str(t): v for t, v in tried.items()},
                      groups=describe_groups(data.x, data.kinds, labels, stats))
        emit("stage", stage="train", message=f"Silhueta {_num(s, 2)}; os grupos: "
             + ", ".join(f"{g['group'] + 1}: {_pct(g['share'])}" for g in result["groups"]))
        if sizes.max() > 0.9 * n:
            emit("stage", stage="train", message="Aviso: um grupo ficou com mais de 90% das linhas")

    # O mapa: o PCA das mesmas colunas preparadas.
    width = a.shape[1]
    if width >= 2:
        pca = PCA(2, random_state=SEED).fit(a)
        pipes["map"] = Pipeline([("preparo", prep), ("mapa", pca)])
        result["map_variance"] = float(pca.explained_variance_ratio_.sum())

    seconds = time.time() - t0
    emit("stage", stage="export", message="Gerando o ONNX")
    names = export(onnx_path, data, pipes, out_dir, ae, prep_ae, result)
    emit("stage", stage="verify", message="Conferindo o ONNX nas linhas da tabela")
    rng = np.random.RandomState(SEED)
    rows = np.sort(rng.choice(n, min(CHECK_ROWS, n), replace=False))
    x_rows = x32.iloc[rows]
    expected: dict = {}
    if "group" in pipes:
        # O ONNX devolve o grupo do modelo; a troca para "do maior ao menor" vai no `.json`.
        expected["group"] = np.asarray(pipes["group"].predict(x_rows)).ravel()
    if "map" in pipes:
        expected["map"] = pipes["map"].transform(x_rows)
    if score is not None:
        expected["score"] = score[rows]
    report = check(onnx_path, data, names, expected, rows)

    metadata = {
        "lerdo": 1,
        "task": "patterns",
        "mode": mode,
        "model": group_kind if groups_on else outlier_kind,
        "group_model": group_kind if groups_on else None,
        "outlier_model": outlier_kind if outliers_on else None,
        "measure": data.measure,
        "positive": data.positive,
        "columns": [{"name": c, "input": names[c], "kind": data.kinds[c]} for c in data.columns],
        "ignored": data.ignored,
        "derived": job["data"]["source"].get("derived") or [],
        "joins": [{k: v for k, v in j.items() if k != "password"} for j in job["data"]["source"].get("joins") or []],
        "outputs": {
            **({"group": "[batch], o grupo do modelo (group_order diz a ordem do maior ao menor)",
                "group_scores": "[batch, grupos]"} if groups_on else {}),
            **({"map": "[batch, 2], o ponto no mapa (PCA)"} if "map" in pipes else {}),
            **({"score": "[batch], a nota (acima de threshold: estranha)"} if outliers_on else {}),
        },
        "group_order": result.get("relabel"),
        "profiles": result.get("groups", []),
        "threshold": result.get("threshold"),
        "contamination": result.get("contamination"),
        "silhouette_by_k": result.get("tried", {}),
        "map_variance": result.get("map_variance"),
        "stats": stats,
        "rows": n,
        "sampled_from": data.sampled or None,
        "fingerprint": data.fingerprint,
        "check": report,
        "seconds": seconds,
        **scores,
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(_finite(metadata), indent=2, ensure_ascii=False), encoding="utf-8")
    (out_dir / "meta.json").write_text(json.dumps(_finite({"task": "patterns", "model": metadata["model"],
                                                           "mode": mode, "scores": scores}), ensure_ascii=False),
                                       encoding="utf-8")
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), warning=_warning(scores, mode),
         model=metadata["model"], mode=mode, **scores)


def _warning(scores: dict, mode: str) -> str:
    if mode != "outliers" and scores.get("largest", 0) > 0.9:
        return "Um grupo ficou com mais de 90% das linhas: a tabela talvez não tenha grupos."
    if mode != "outliers" and scores.get("silhouette", 1) < 0.15:
        return "A silhueta ficou baixa: os grupos se misturam (tente outro número de grupos ou tirar colunas)."
    if "auc" in scores and scores["auc"] < 0.6:
        return "A nota quase não separa as linhas conhecidas: tente o outro modelo ou tirar colunas."
    return ""


# ---------------------------------------------------------------- numa tabela


def predict(job: dict) -> dict:
    """Roda o ONNX numa tabela: o grupo e a nota de cada linha e o que puxou a nota.

    O job: `onnx`, `source`, `rows` (opcional: só essas linhas), `max_rows` (quantas vão no evento,
    das mais estranhas para as menos) e `save` (o CSV com as colunas novas no fim, na ordem da
    tabela). O resumo traz o tamanho de cada grupo nesta tabela, o que cada um tem de diferente, os
    pontos do mapa e, se a tabela tiver a coluna só para medir, a AUC.
    """
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    if meta.get("task") != "patterns":
        raise ValueError("Este ONNX não é de padrões.")
    df = tabdata.read_for_model(job["source"], meta)
    if job.get("rows") is not None:
        rows = [int(i) for i in job["rows"] if 0 <= int(i) < len(df)]
        df = df.iloc[rows].reset_index(drop=True)
    columns = [c["name"] for c in meta["columns"]]
    kinds = {c["name"]: c["kind"] for c in meta["columns"]}
    names = {c["name"]: c["input"] for c in meta["columns"]}
    missing = [c for c in columns if c not in df.columns]
    if missing:
        raise ValueError("A tabela não tem as colunas do modelo: " + ", ".join(f"\"{c}\"" for c in missing))
    x = tabdata.model_frame(df, columns, kinds)
    out = tabonnx.run(onnx_path, x, kinds, names)
    result = df.copy()
    summary: dict = {"rows": int(len(df)), "mode": meta["mode"], "task": "patterns"}
    group = None
    if "group" in out:
        order = np.asarray(meta["group_order"])
        group = order[np.asarray(out["group"]).ravel()]
        result["grupo"] = group + 1
        k = len(order)
        sizes = np.bincount(group, minlength=k)
        descr = {g["group"]: g for g in meta.get("profiles", [])}
        summary["groups"] = [{"group": g, "size": int(sizes[g]), "share": float(sizes[g] / max(1, len(df))),
                              "text": descr.get(g, {}).get("text", ""), "traits": descr.get(g, {}).get("traits", [])}
                             for g in range(k)]
    score = None
    if "score" in out:
        score = np.asarray(out["score"], dtype=np.float64).ravel()
        threshold = float(meta["threshold"])
        strange = score > threshold
        result["nota"] = score.round(4)
        result["estranha"] = np.where(strange, "sim", "")
        why = np.array([""] * len(df), dtype=object)
        if strange.any():
            why[strange] = reasons(x[strange].reset_index(drop=True), meta.get("stats", {}))
        result["por quê"] = why
        summary.update(threshold=threshold, outliers=int(strange.sum()))
        measure = meta.get("measure")
        if measure and measure in df.columns:
            truth = (tabdata.to_category(df[measure]) == meta.get("positive", "")).to_numpy(dtype=np.int64)
            summary.update(measured(score, truth))
    if "map" in out:
        points = np.asarray(out["map"], dtype=np.float64).reshape(len(df), -1)
        pick = np.arange(len(df))
        if len(pick) > MAP_ROWS:
            # As estranhas sempre entram no mapa; o resto é amostrado.
            rng = np.random.RandomState(SEED)
            pick = rng.choice(len(df), MAP_ROWS, replace=False)
            if score is not None:
                top = np.argsort(-score)[: MAP_ROWS // 10]
                pick = np.unique(np.concatenate([pick, top]))
        summary["map"] = {"x": points[pick, 0].round(4).tolist(), "y": points[pick, 1].round(4).tolist(),
                          "group": (group[pick].tolist() if group is not None else []),
                          "strange": ([bool(s) for s in (score[pick] > summary["threshold"])] if score is not None else []),
                          "variance": meta.get("map_variance")}
    if job.get("save"):
        save = Path(job["save"])
        save.parent.mkdir(parents=True, exist_ok=True)
        result.to_csv(save, index=False, encoding="utf-8-sig")
        summary["saved"] = str(save)
    # Na tela, das mais estranhas para as menos (sem nota, na ordem da tabela).
    shown = result.sort_values("nota", ascending=False, kind="stable") if score is not None else result
    limit = int(job.get("max_rows", 1000))
    head = shown.head(limit)
    summary["columns"] = [str(c) for c in result.columns]
    summary["preview"] = [["" if pd.isna(v) else str(v) for v in row] for row in head.itertuples(index=False)]
    return _finite(summary)


def run_predict(job: dict) -> None:
    emit("table_predictions", **predict(job))


# ---------------------------------------------------------------- os textos


def _n(value: int) -> str:
    return f"{int(value):,}".replace(",", ".")


def _num(value: float, digits: int | None = None) -> str:
    if value is None or not np.isfinite(value):
        return "—"
    if digits is None:
        a = abs(value)
        digits = 0 if a >= 100 else 1 if a >= 10 else 2 if a >= 1 else 3
    text = f"{value:,.{digits}f}"
    return text.replace(",", "\x00").replace(".", ",").replace("\x00", ".")


def _pct(value: float) -> str:
    return f"{_num(value * 100, 0 if value >= 0.1 else 1)}%"


def _finite(value):
    if isinstance(value, float) and not np.isfinite(value):
        return None
    if isinstance(value, dict):
        return {k: _finite(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_finite(v) for v in value]
    if isinstance(value, np.ndarray):
        return _finite(value.tolist())
    if isinstance(value, np.generic):
        return _finite(value.item())
    return value
