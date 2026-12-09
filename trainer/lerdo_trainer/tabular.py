"""A tarefa Tabela: prever o valor de uma coluna (uma categoria ou um número).

O job (`job["data"]`, de `DataSource::job` no app):

- `source`: o arquivo (`path`) e, conforme o formato, a aba (`sheet`), a tabela (`table`) ou a
  consulta (`query`);
- `target`: a coluna a prever (vazia: a sugerida pelo `tabdata`);
- `kinds`: os tipos trocados pelo usuário; `ignored`: as colunas tiradas do treino.

O job (`job["train"]`): `model` (`lightgbm`, `xgboost`, `mlp` ou `auto`), `epochs` (as rodadas das
árvores ou as épocas da rede), `batch_size` e `lr`, `patience` (rodadas sem melhora na validação
até parar; 0 não para), `device`, e as opções do Avançado: `tab_split` (`random`, `date` ou
`group`), `tab_split_column`, `tab_cv`, `tab_balance` (`auto` ou `none`), `tab_impute`
(`median`, `mean` ou `zero`) e `tab_rare`.

Sai o ONNX com uma entrada por coluna e o preparo dentro (`tabonnx`), conferido contra o Python
em todas as linhas da validação, e o `.json` ao lado com as colunas, as classes, as métricas, a
importância de cada coluna, o valor típico de cada uma (`reference`, o ponto de partida do "por
quê") e, com duas classes, o ponto de corte (`threshold`) e a curva da validação.

`predict(job)` roda o ONNX numa tabela (a aba Testar e o MCP), com o "por quê" de cada linha.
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

VAL_SHARE = 0.2
MIN_ROWS = 10
CV_FOLDS = 5
CHART_POINTS = 200  # no máximo tantos pontos no gráfico das árvores
PERMUTATION_ROWS = 5000
PERMUTATION_REPEATS = 3
MLP_DEFAULT_LR = 1e-3
MLP_MAX_LR = 1e-2
MODELS = ("lightgbm", "xgboost", "mlp")
SEED = 0
VAL_ROWS_FILE = "val_rows.json"
CHART_ROWS = 2000  # os pontos do gráfico previsto × real


# ---------------------------------------------------------------- os dados


@dataclass
class Data:
    """A tabela pronta para treinar: as colunas no formato do preparo e a resposta codificada."""

    problem: str  # "category" ou "number"
    target: str
    columns: list[str]
    kinds: dict[str, str]
    x: pd.DataFrame
    y: np.ndarray  # o índice da classe (categoria) ou o valor (número)
    labels: list[str] = field(default_factory=list)
    frame: pd.DataFrame | None = None  # a tabela original (as linhas que ficaram)
    fingerprint: dict = field(default_factory=dict)
    ignored: list[str] = field(default_factory=list)
    origin: np.ndarray | None = None  # a linha de cada exemplo na tabela lida (a partir de 0)
    all_kinds: dict[str, str] = field(default_factory=dict)  # o tipo de todas as colunas (a data, o grupo)

    @property
    def classes(self) -> int:
        return len(self.labels)


def load(data_job: dict) -> Data:
    df = tabdata.read_table(data_job["source"])
    note = tabdata.filter_note(df)
    if note:
        emit("stage", stage="prepare", message=note)
    kinds = tabdata.detect_kinds(df)
    kinds.update({c: k for c, k in (data_job.get("kinds") or {}).items() if c in kinds and k in tabdata.KINDS})
    target = data_job.get("target") or tabdata._suggest_target(df, kinds)
    if not target:
        raise ValueError("Escolha a coluna a prever (a tabela não tem uma coluna de número ou de categoria).")
    if target not in df.columns:
        raise ValueError(f"A tabela não tem a coluna \"{target}\".")
    ignored = [c for c in data_job.get("ignored") or [] if c in df.columns]
    fingerprint = tabdata.fingerprint(df)
    problem = tabdata.problem_type(df[target], kinds.get(target))

    # As linhas sem a resposta ficam de fora.
    if problem == "number":
        y_all = tabdata.to_number(df[target])
        known = y_all.notna()
    else:
        y_all = tabdata.to_category(df[target])
        known = y_all != tabdata.EMPTY
    dropped = int((~known).sum())
    if dropped:
        emit("stage", stage="prepare", message=f"{_n(dropped)} linhas sem \"{target}\" ficaram de fora")
    origin = np.flatnonzero(known.to_numpy())
    df = df[known].reset_index(drop=True)
    y_all = y_all[known].reset_index(drop=True)

    columns = tabdata.features(kinds, target=target, ignored=ignored, text=True)
    if not columns:
        raise ValueError("Nenhuma coluna de número ou de categoria para prever: confira os tipos e as colunas tiradas do treino.")
    x = tabdata.model_frame(df, columns, kinds)

    if problem == "number":
        y = y_all.to_numpy(dtype=np.float64)
        labels: list[str] = []
    else:
        # Uma classe com uma linha só não tem como ir ao treino e à validação.
        counts = y_all.value_counts()
        single = [str(c) for c, n in counts.items() if n < 2]
        if single:
            keep = ~y_all.isin(single)
            emit("stage", stage="prepare",
                 message=f"{len(single)} categorias com uma linha só ficaram de fora: {', '.join(single[:5])}"
                         + ("..." if len(single) > 5 else ""))
            origin = origin[keep.to_numpy()]
            df, x, y_all = df[keep].reset_index(drop=True), x[keep].reset_index(drop=True), y_all[keep].reset_index(drop=True)
        labels = sorted(str(v) for v in y_all.unique())
        if len(labels) < 2:
            raise ValueError(f"\"{target}\" tem uma só categoria: não há o que prever.")
        index = {label: i for i, label in enumerate(labels)}
        y = np.array([index[str(v)] for v in y_all], dtype=np.int64)
    if len(y) < MIN_ROWS:
        raise ValueError(f"A tabela tem só {len(y)} linhas com \"{target}\": são precisas pelo menos {MIN_ROWS}.")
    return Data(problem=problem, target=target, columns=columns, kinds={c: kinds[c] for c in columns}, x=x, y=y,
                labels=labels, frame=df, fingerprint=fingerprint, ignored=ignored, origin=origin, all_kinds=kinds)


def split(data: Data, cfg: dict) -> tuple[np.ndarray, np.ndarray, str]:
    """Os índices do treino e da validação, e a frase do log."""
    from sklearn.model_selection import GroupShuffleSplit, train_test_split

    mode = cfg.get("tab_split") or "random"
    n = len(data.y)
    rows = np.arange(n)
    if mode == "date":
        column = _split_column(data, cfg, "date")
        when = tabdata.to_date(data.frame[column])
        if when.isna().all():
            raise ValueError(f"A coluna \"{column}\" não tem datas para separar a validação.")
        order = np.argsort(when.fillna(when.min()).to_numpy(), kind="stable")
        cut = n - max(1, round(n * VAL_SHARE))
        return np.sort(order[:cut]), np.sort(order[cut:]), f"a validação são as {_n(n - cut)} linhas mais recentes de \"{column}\""
    if mode == "group":
        column = _split_column(data, cfg, None)
        groups = tabdata.to_category(data.frame[column]).to_numpy()
        if len(set(groups)) < 2:
            raise ValueError(f"A coluna \"{column}\" tem um só grupo: não dá para separar a validação por ela.")
        tr, va = next(GroupShuffleSplit(n_splits=1, test_size=VAL_SHARE, random_state=SEED).split(rows, groups=groups))
        return tr, va, f"a validação tem grupos de \"{column}\" que o treino não vê"
    stratify = data.y if data.problem == "category" and np.bincount(data.y).min() >= 2 else None
    tr, va = train_test_split(rows, test_size=VAL_SHARE, random_state=SEED, stratify=stratify)
    return np.sort(tr), np.sort(va), "a validação são 20% das linhas, sorteadas"


def _split_column(data: Data, cfg: dict, kind: str | None) -> str:
    column = (cfg.get("tab_split_column") or "").strip()
    if not column and kind == "date":
        dates = [c for c in data.frame.columns if data.all_kinds.get(c) == "date"]
        if not dates:
            raise ValueError("Separar pela data pede uma coluna de data: escolha a coluna da separação no Avançado.")
        column = dates[0]
    if not column:
        raise ValueError("Separar por grupo pede a coluna do grupo: escolha a coluna da separação no Avançado.")
    if column not in data.frame.columns:
        raise ValueError(f"A tabela não tem a coluna da separação \"{column}\".")
    return column


def weights(data: Data, y: np.ndarray, cfg: dict) -> np.ndarray | None:
    """O peso de cada linha do treino: no automático, a classe rara pesa mais quando a menor tem
    menos de 20% das linhas da maior."""
    if data.problem != "category" or (cfg.get("tab_balance") or "auto") == "none":
        return None
    counts = np.bincount(y, minlength=data.classes).astype(np.float64)
    present = counts[counts > 0]
    if present.min() >= 0.2 * present.max():
        return None
    per_class = np.where(counts > 0, len(y) / (len(present) * np.maximum(counts, 1)), 0.0)
    return per_class[y]


# ---------------------------------------------------------------- as métricas


def scores(data: Data, y_true: np.ndarray, pred: np.ndarray, proba: np.ndarray | None = None) -> dict:
    from sklearn import metrics

    if data.problem == "number":
        return {
            "val_mae": float(metrics.mean_absolute_error(y_true, pred)),
            "val_rmse": float(np.sqrt(metrics.mean_squared_error(y_true, pred))),
            "val_r2": float(metrics.r2_score(y_true, pred)) if len(y_true) > 1 else 0.0,
        }
    out = {
        "val_acc": float(metrics.accuracy_score(y_true, pred)),
        "val_f1": float(metrics.f1_score(y_true, pred, average="macro", labels=np.unique(y_true), zero_division=0)),
    }
    if proba is not None and data.classes == 2 and len(np.unique(y_true)) == 2:
        out["val_auc"] = float(metrics.roc_auc_score(y_true, proba[:, 1]))
    return out


def main_score(data: Data, s: dict) -> float:
    """A métrica que escolhe o melhor modelo: o F1 nas categorias, o R² nos números."""
    return s["val_f1"] if data.problem == "category" else s["val_r2"]


def per_class(data: Data, y_true: np.ndarray, pred: np.ndarray) -> dict:
    from sklearn import metrics

    k = data.classes
    p, r, f, n = metrics.precision_recall_fscore_support(y_true, pred, labels=list(range(k)), zero_division=0)
    rows = [{"label": data.labels[i], "precision": float(p[i]), "recall": float(r[i]), "f1": float(f[i]),
             "count": int(n[i])} for i in range(k)]
    confusion = metrics.confusion_matrix(y_true, pred, labels=list(range(k)))
    return {"rows": rows, "confusion": confusion.tolist(), "labels": data.labels}


def _as_proba(raw: np.ndarray, classes: int) -> np.ndarray:
    raw = np.asarray(raw, dtype=np.float64)
    if raw.ndim == 1:  # duas classes: a chance da segunda
        return np.column_stack([1 - raw, raw])
    return raw.reshape(len(raw), classes)


# ---------------------------------------------------------------- o treino de cada modelo


@dataclass
class Trained:
    name: str
    pipeline: object | None = None  # árvores: o Pipeline do preparo e do modelo
    prep: object | None = None  # rede: o preparo e a rede à parte
    net: object | None = None
    history: list[dict] = field(default_factory=list)  # um item por ponto do gráfico
    best: int = 0  # as rodadas ou as épocas que ficaram
    epochs: int = 0
    seconds: float = 0.0

    def predict(self, data: Data, x: pd.DataFrame) -> tuple[np.ndarray, np.ndarray | None]:
        """A previsão (a classe ou o valor) e, nas categorias, as chances de cada classe."""
        if self.net is not None:
            return _mlp_predict(self, data, x)
        if data.problem == "category":
            proba = self.pipeline.predict_proba(x)
            return np.asarray(proba).argmax(axis=1), proba
        return np.asarray(self.pipeline.predict(x), dtype=np.float64).ravel(), None


class Reporter:
    """Os pontos do gráfico de um modelo: guardados sempre, emitidos ao vivo quando `live`."""

    def __init__(self, epochs: int, live: bool):
        self.epochs = max(1, epochs)
        self.every = max(1, self.epochs // CHART_POINTS)
        self.live = live
        self.history: list[dict] = []

    def due(self, epoch: int) -> bool:
        return epoch % self.every == 0 or epoch == 1

    def add(self, epoch: int, **values) -> None:
        point = {"epoch": epoch, "epochs": self.epochs, **{k: float(v) for k, v in values.items() if v is not None}}
        self.history.append(point)
        if self.live:
            emit("metric", **point)


def _tree_eval(data: Data, raw, y_val: np.ndarray) -> dict:
    if data.problem == "category":
        proba = _as_proba(raw, data.classes)
        return scores(data, y_val, proba.argmax(axis=1))
    return scores(data, y_val, np.asarray(raw, dtype=np.float64).ravel())


def train_tree(kind: str, data: Data, tr: np.ndarray, va: np.ndarray, cfg: dict, live: bool,
               rounds: int | None = None) -> Trained:
    """O LightGBM ou o XGBoost, com a parada na validação; depois, de novo com as rodadas que
    ficaram (o ONNX leva todas as árvores do modelo, então o modelo final tem só as boas)."""
    from sklearn.pipeline import Pipeline

    started = time.monotonic()
    x_tr, x_va, y_tr, y_va = data.x.iloc[tr], data.x.iloc[va], data.y[tr], data.y[va]
    prep = tabdata.build_preprocessor(x_tr, data.kinds, scale="none", impute=cfg.get("tab_impute") or "median",
                                      rare=float(cfg.get("tab_rare", 0.01)))
    a_tr = prep.fit_transform(x_tr).astype(np.float32)
    a_va = prep.transform(tabonnx.as_float32(x_va, data.kinds)).astype(np.float32)
    w = weights(data, y_tr, cfg)
    total = int(rounds or cfg.get("epochs") or 500)
    patience = int(cfg.get("patience") or 0) if rounds is None else 0
    lr = float(cfg.get("lr") or 0.05)
    report = Reporter(total, live)

    if rounds is None:
        if kind == "lightgbm":
            best = _fit_lightgbm(data, a_tr, y_tr, w, a_va, y_va, total, lr, patience, report)
        else:
            best = _fit_xgboost(data, a_tr, y_tr, w, a_va, y_va, total, lr, patience, report)
    else:
        best = total
    model = _tree_model(kind, data, best, lr)
    model.fit(a_tr, y_tr, sample_weight=w)
    pipeline = Pipeline([("preparo", prep), ("modelo", model)])
    return Trained(name=kind, pipeline=pipeline, history=report.history, best=best, epochs=total,
                   seconds=time.monotonic() - started)


def _tree_model(kind: str, data: Data, rounds: int, lr: float, **extra):
    common = {"n_estimators": max(1, rounds), "learning_rate": lr, "random_state": SEED}
    if kind == "lightgbm":
        import lightgbm

        cls = lightgbm.LGBMClassifier if data.problem == "category" else lightgbm.LGBMRegressor
        return cls(verbose=-1, importance_type="gain", n_jobs=-1, **common, **extra)
    import xgboost

    cls = xgboost.XGBClassifier if data.problem == "category" else xgboost.XGBRegressor
    return cls(importance_type="gain", tree_method="hist", n_jobs=-1, **common, **extra)


def _fit_lightgbm(data, a_tr, y_tr, w, a_va, y_va, total, lr, patience, report) -> int:
    import lightgbm

    def callback(env):
        epoch = env.iteration + 1
        if not (report.due(epoch) or epoch == total):
            return
        losses = {name: value for name, _, value, _ in
                  ((r[0], r[1], r[2], r[3]) for r in env.evaluation_result_list)}
        raw = env.model.predict(a_va, num_iteration=epoch)
        report.add(epoch, train_loss=losses.get("training"), val_loss=losses.get("valid"),
                   **_tree_eval(data, raw, y_va))

    callbacks = [callback]
    if patience > 0:
        callbacks.append(lightgbm.early_stopping(patience, first_metric_only=True, verbose=False))
    model = _tree_model("lightgbm", data, total, lr)
    model.fit(a_tr, y_tr, sample_weight=w, eval_X=(a_tr, a_va), eval_y=(y_tr, y_va),
              eval_names=["training", "valid"], callbacks=callbacks)
    best = int(getattr(model, "best_iteration_", 0) or 0)
    return best if best > 0 else int(model.booster_.current_iteration())


def _fit_xgboost(data, a_tr, y_tr, w, a_va, y_va, total, lr, patience, report) -> int:
    import xgboost

    class Callback(xgboost.callback.TrainingCallback):
        def after_iteration(self, model, epoch, evals_log):
            epoch += 1
            if report.due(epoch) or epoch == total:
                last = {name: next(iter(m.values()))[-1] for name, m in evals_log.items() if m}
                raw = model.inplace_predict(a_va, iteration_range=(0, epoch))
                report.add(epoch, train_loss=last.get("validation_0"), val_loss=last.get("validation_1"),
                           **_tree_eval(data, raw, y_va))
            return False

    extra = {"callbacks": [Callback()]}
    if patience > 0:
        extra["early_stopping_rounds"] = patience
    model = _tree_model("xgboost", data, total, lr, **extra)
    model.fit(a_tr, y_tr, sample_weight=w, eval_set=[(a_tr, y_tr), (a_va, y_va)], verbose=False)
    best = getattr(model, "best_iteration", None)
    return int(best) + 1 if best is not None else total


# ---------------------------------------------------------------- a rede (MLP)


def _mlp_lr(cfg: dict) -> float:
    """A taxa da rede: a do Treino quando cabe numa rede (até 0,01); a padrão das árvores (0,05) é
    alta demais para o Adam, e aí fica 0,001."""
    lr = float(cfg.get("lr") or 0)
    return lr if 0 < lr <= MLP_MAX_LR else MLP_DEFAULT_LR


def _network(inputs: int, outputs: int):
    import torch.nn as nn

    hidden = int(min(256, max(32, 2 * inputs)))
    return nn.Sequential(
        nn.Linear(inputs, hidden), nn.ReLU(), nn.Dropout(0.1),
        nn.Linear(hidden, hidden), nn.ReLU(), nn.Dropout(0.1),
        nn.Linear(hidden, outputs),
    )


def train_mlp(data: Data, tr: np.ndarray, va: np.ndarray, cfg: dict, live: bool, epochs: int | None = None) -> Trained:
    import torch

    from .envinfo import pick_device

    started = time.monotonic()
    torch.manual_seed(SEED)
    rng = np.random.default_rng(SEED)
    x_tr, x_va, y_tr, y_va = data.x.iloc[tr], data.x.iloc[va], data.y[tr], data.y[va]
    prep = tabdata.build_preprocessor(x_tr, data.kinds, scale="standard", impute=cfg.get("tab_impute") or "median",
                                      rare=float(cfg.get("tab_rare", 0.01)))
    prep.fit(x_tr)
    a_tr = prep.transform(tabonnx.as_float32(x_tr, data.kinds)).astype(np.float32)
    a_va = prep.transform(tabonnx.as_float32(x_va, data.kinds)).astype(np.float32)
    device = pick_device(cfg.get("device") or "auto")
    category = data.problem == "category"
    if category:
        mean, std = 0.0, 1.0
        t_tr = torch.from_numpy(y_tr.astype(np.int64))
        w = weights(data, y_tr, cfg)
        class_weight = None
        if w is not None:
            counts = np.bincount(y_tr, minlength=data.classes).astype(np.float64)
            class_weight = torch.tensor(np.where(counts > 0, len(y_tr) / (data.classes * np.maximum(counts, 1)), 0.0),
                                        dtype=torch.float32, device=device)
        loss_fn = torch.nn.CrossEntropyLoss(weight=class_weight)
        val_loss_fn = torch.nn.CrossEntropyLoss()
    else:
        mean, std = float(y_tr.mean()), float(y_tr.std() or 1.0)
        t_tr = torch.from_numpy(((y_tr - mean) / std).astype(np.float32)).unsqueeze(1)
        loss_fn = val_loss_fn = torch.nn.MSELoss()
    net = _network(a_tr.shape[1], data.classes if category else 1).to(device)
    optimizer = torch.optim.AdamW(net.parameters(), lr=_mlp_lr(cfg), weight_decay=1e-4)
    total = int(epochs or cfg.get("epochs") or 200)
    patience = int(cfg.get("patience") or 0) if epochs is None else 0
    # O lote automático cresce com a tabela (uns 50 passos por época): na GPU, lotes pequenos
    # numa tabela grande gastam mais tempo chamando a placa que calculando.
    batch = int(cfg.get("batch_size") or 0) or int(np.clip(len(a_tr) // 50, 256, 4096))
    batch = max(8, min(batch, len(a_tr)))
    x_t = torch.from_numpy(a_tr).to(device)
    t_tr = t_tr.to(device)
    x_v = torch.from_numpy(a_va).to(device)
    if category:
        t_v = torch.from_numpy(y_va.astype(np.int64)).to(device)
    else:
        t_v = torch.from_numpy(((y_va - mean) / std).astype(np.float32)).unsqueeze(1).to(device)
    report = Reporter(total, live)
    best_loss, best_epoch, best_state = float("inf"), 0, None
    for epoch in range(1, total + 1):
        net.train()
        order = torch.from_numpy(rng.permutation(len(a_tr))).to(device)
        running, seen = 0.0, 0
        for start in range(0, len(order), batch):
            idx = order[start:start + batch]
            if len(idx) < 2:
                continue  # a normalização do lote não existe aqui, mas um lote de 1 só faz ruído
            optimizer.zero_grad(set_to_none=True)
            loss = loss_fn(net(x_t[idx]), t_tr[idx])
            loss.backward()
            optimizer.step()
            running += float(loss.detach()) * len(idx)
            seen += len(idx)
        net.eval()
        with torch.no_grad():
            out = net(x_v)
            val_loss = float(val_loss_fn(out, t_v))
        if val_loss < best_loss - 1e-6:
            best_loss, best_epoch = val_loss, epoch
            best_state = {k: v.detach().clone() for k, v in net.state_dict().items()}
        if report.due(epoch) or epoch == total:
            if category:
                s = scores(data, y_va, out.argmax(1).cpu().numpy())
            else:
                s = scores(data, y_va, out.cpu().numpy().ravel() * std + mean)
            report.add(epoch, train_loss=running / max(1, seen), val_loss=val_loss, **s)
        if patience and epoch - best_epoch >= patience:
            if live:
                emit("stage", stage="train", message=f"Parou na época {epoch}: sem melhora desde a {best_epoch}")
            break
    if best_state is not None and epochs is None:
        net.load_state_dict(best_state)
    else:
        best_epoch = total
    net = net.to("cpu").eval()
    trained = Trained(name="mlp", prep=prep, net=net, history=report.history, best=best_epoch, epochs=total,
                      seconds=time.monotonic() - started)
    trained.mean, trained.std = mean, std  # type: ignore[attr-defined]
    return trained


def _mlp_exported(trained: Trained, data: Data):
    """A rede com a saída final: as chances e a classe, ou o valor na escala da coluna."""
    import torch

    class Category(torch.nn.Module):
        def __init__(self, net):
            super().__init__()
            self.net = net

        def forward(self, x):
            probabilities = torch.softmax(self.net(x), dim=1)
            return probabilities, probabilities.argmax(dim=1)

    class Number(torch.nn.Module):
        def __init__(self, net, mean, std):
            super().__init__()
            self.net = net
            self.mean, self.std = float(mean), float(std)

        def forward(self, x):
            return self.net(x) * self.std + self.mean

    if data.problem == "category":
        return Category(trained.net).eval()
    return Number(trained.net, trained.mean, trained.std).eval()  # type: ignore[attr-defined]


def _mlp_predict(trained: Trained, data: Data, x: pd.DataFrame):
    import torch

    a = trained.prep.transform(tabonnx.as_float32(x, data.kinds)).astype(np.float32)
    module = _mlp_exported(trained, data)
    with torch.no_grad():
        out = module(torch.from_numpy(a))
    if data.problem == "category":
        proba = out[0].numpy().astype(np.float64)
        return proba.argmax(axis=1), proba
    return out.numpy().astype(np.float64).ravel(), None


# ---------------------------------------------------------------- a importância das colunas


def importance(trained: Trained, data: Data, va: np.ndarray) -> list[dict]:
    """Quanto cada coluna pesa: a queda da métrica quando a coluna é embaralhada na validação (a
    permutação, para todo modelo) e a parte de cada coluna no ganho das árvores."""
    rng = np.random.default_rng(SEED)
    rows = va if len(va) <= PERMUTATION_ROWS else np.sort(rng.choice(va, PERMUTATION_ROWS, replace=False))
    x = data.x.iloc[rows].reset_index(drop=True)
    y = data.y[rows]

    def score(frame):
        pred, proba = trained.predict(data, frame)
        return main_score(data, scores(data, y, pred, proba))

    base = score(x)
    out = {}
    for col in data.columns:
        drops = []
        for _ in range(PERMUTATION_REPEATS):
            shuffled = x.copy()
            shuffled[col] = x[col].to_numpy()[rng.permutation(len(x))]
            drops.append(base - score(shuffled))
        out[col] = {"column": col, "permutation": float(np.mean(drops))}
    gain = _tree_gain(trained, data)
    for col, share in gain.items():
        out[col]["model"] = share
    return sorted(out.values(), key=lambda r: (-r["permutation"], -r.get("model", 0.0)))


def _tree_gain(trained: Trained, data: Data) -> dict[str, float]:
    """O ganho das árvores somado por coluna da tabela (o one-hot de uma categoria volta a ela)."""
    if trained.pipeline is None:
        return {}
    prep = trained.pipeline.named_steps["preparo"]
    model = trained.pipeline.named_steps["modelo"]
    gains = np.asarray(getattr(model, "feature_importances_", []), dtype=np.float64)
    owners: list[str] = []
    for name, transformer, cols in prep.transformers_:
        if name == "numeros":
            owners.extend(cols)
        elif name == "categorias":
            for col, cats in zip(cols, transformer.categories_):
                owners.extend([col] * len(cats))
        elif name.startswith("texto"):
            owners.extend([cols] * len(transformer.vocabulary_))
    if len(owners) != len(gains) or gains.sum() <= 0:
        return {}
    out: dict[str, float] = {}
    for col, g in zip(owners, gains):
        out[col] = out.get(col, 0.0) + float(g)
    total = sum(out.values())
    return {c: v / total for c, v in out.items()}


# ---------------------------------------------------------------- a validação cruzada


def cross_validate(kind: str, data: Data, cfg: dict, best: int) -> dict:
    """As 5 partes com o mesmo número de rodadas (ou épocas) do modelo final: a média e a variação
    da métrica. A separação segue a do Avançado (pela data: sempre o futuro na validação)."""
    from sklearn.model_selection import GroupKFold, KFold, StratifiedKFold, TimeSeriesSplit

    mode = cfg.get("tab_split") or "random"
    rows = np.arange(len(data.y))
    if mode == "date":
        column = _split_column(data, cfg, "date")
        when = tabdata.to_date(data.frame[column])
        order = np.argsort(when.fillna(when.min()).to_numpy(), kind="stable")
        folds = [(order[a], order[b]) for a, b in TimeSeriesSplit(n_splits=CV_FOLDS).split(order)]
    elif mode == "group":
        groups = tabdata.to_category(data.frame[_split_column(data, cfg, None)]).to_numpy()
        n = min(CV_FOLDS, len(set(groups)))
        folds = list(GroupKFold(n_splits=n).split(rows, groups=groups))
    elif data.problem == "category" and np.bincount(data.y).min() >= CV_FOLDS:
        folds = list(StratifiedKFold(CV_FOLDS, shuffle=True, random_state=SEED).split(rows, data.y))
    else:
        folds = list(KFold(CV_FOLDS, shuffle=True, random_state=SEED).split(rows))
    values = []
    for i, (tr, va) in enumerate(folds, 1):
        emit("stage", stage="train", message=f"Validação cruzada: parte {i} de {len(folds)}")
        if data.problem == "category" and len(np.unique(data.y[tr])) < data.classes:
            continue  # uma parte sem alguma classe no treino não dá para comparar
        model = train_tree(kind, data, tr, va, cfg, live=False, rounds=best) if kind != "mlp" \
            else train_mlp(data, tr, va, cfg, live=False, epochs=best)
        pred, proba = model.predict(data, data.x.iloc[va])
        values.append(main_score(data, scores(data, data.y[va], pred, proba)))
    if not values:
        return {}
    return {"folds": len(values), "mean": float(np.mean(values)), "std": float(np.std(values)),
            "values": [float(v) for v in values], "metric": "val_f1" if data.problem == "category" else "val_r2"}


# ---------------------------------------------------------------- o valor típico e o ponto de corte


def reference(data: Data, tr: np.ndarray) -> dict:
    """O valor típico de cada coluna no treino (a mediana, a categoria mais comum, o texto vazio):
    o "por quê" mede quanto a previsão muda quando a coluna da linha volta a esse valor."""
    out = {}
    x = data.x.iloc[tr]
    for col in data.columns:
        kind = data.kinds[col]
        if kind == "number":
            values = x[col].astype(float)
            out[col] = float(values.median()) if values.notna().any() else 0.0
        elif kind == "category":
            counts = x[col].value_counts()
            out[col] = str(counts.index[0]) if len(counts) else tabdata.EMPTY
        else:
            out[col] = tabdata.EMPTY
    return out


THRESHOLDS = [round(v, 2) for v in np.arange(0.05, 0.951, 0.05)]


def threshold_curve(y: np.ndarray, chance: np.ndarray) -> list[dict]:
    """Para cada ponto de corte: a precisão (dos avisados, quantos eram), a revocação (dos que eram,
    quantos foram avisados), o F1 e a parte das linhas avisadas. `y` diz se a linha é a positiva."""
    out = []
    total = int(y.sum())
    for t in THRESHOLDS:
        said = chance >= t
        tp = int((said & y).sum())
        fp = int((said & ~y).sum())
        precision = tp / (tp + fp) if tp + fp else None
        recall = tp / total if total else None
        f1 = (2 * precision * recall / (precision + recall)) if precision and recall else 0.0
        out.append({"threshold": t, "precision": precision, "recall": recall, "f1": f1,
                    "flagged": float(said.mean()) if len(said) else 0.0, "tp": tp, "fp": fp, "fn": total - tp})
    return out


def threshold_info(data: Data, tr: np.ndarray, va: np.ndarray, proba: np.ndarray, old: dict | None) -> dict | None:
    """O ponto de corte de duas classes: a classe positiva (a mais rara no treino, ou a do treino
    anterior), o valor (0,5, ou o que o usuário escolheu antes) e a curva da validação."""
    if data.problem != "category" or data.classes != 2 or proba is None:
        return None
    old = old or {}
    if old.get("positive") in data.labels:
        positive = old["positive"]
    else:
        counts = np.bincount(data.y[tr], minlength=2)
        positive = data.labels[int(np.argmin(counts)) if counts[0] != counts[1] else 1]
    index = data.labels.index(positive)
    value = float(old.get("value", 0.5)) if old.get("positive") == positive else 0.5
    y = data.y[va] == index
    curve = threshold_curve(y, np.asarray(proba)[:, index])
    # No empate (um modelo muito seguro dá o mesmo F1 em vários cortes), o mais perto de 0,5.
    best = max(curve, key=lambda c: (round(c["f1"], 6), -abs(c["threshold"] - 0.5)))
    return {"positive": positive, "value": value, "best_f1": best["threshold"], "curve": curve}


WEIGHT_GRID = (0.25, 0.35, 0.5, 0.7, 1.0, 1.4, 2.0, 2.8, 4.0)
WEIGHT_MAX_CLASSES = 50


def macro_f1(y: np.ndarray, proba: np.ndarray, weights: np.ndarray) -> float:
    from sklearn.metrics import f1_score

    pred = (proba * weights).argmax(axis=1)
    return float(f1_score(y, pred, labels=np.arange(proba.shape[1]), average="macro", zero_division=0))


def best_weights(y: np.ndarray, proba: np.ndarray) -> np.ndarray:
    """Os pesos das classes que dão o melhor F1 médio na validação: uma classe de cada vez, pelos
    valores de `WEIGHT_GRID`, três voltas. No empate fica o peso mais perto de 1."""
    k = proba.shape[1]
    w = np.ones(k, dtype=np.float32)
    if k > WEIGHT_MAX_CLASSES or len(y) == 0:
        return w
    for _ in range(3):
        changed = False
        for c in range(k):
            scores = []
            for g in WEIGHT_GRID:
                trial = w.copy()
                trial[c] = g
                scores.append((round(macro_f1(y, proba, trial), 6), -abs(np.log(g)), g))
            g = max(scores)[2]
            if g != w[c]:
                w[c] = g
                changed = True
        if not changed:
            break
    return w


def class_weights_info(data: Data, va: np.ndarray, proba: np.ndarray, old: dict | None) -> dict | None:
    """Os pesos das classes (três ou mais): os valores (1, ou os escolhidos antes), os de melhor F1
    médio na validação e o F1 médio de cada um."""
    if data.problem != "category" or data.classes < 3 or proba is None:
        return None
    proba = np.asarray(proba, dtype=np.float32)
    y = data.y[va]
    old = old or {}
    values = np.ones(len(data.labels), dtype=np.float32)
    if old.get("labels") == data.labels and len(old.get("values") or []) == len(data.labels):
        values = np.asarray(old["values"], dtype=np.float32)
    best = best_weights(y, proba)
    ones = np.ones(len(data.labels), dtype=np.float32)
    return {"labels": data.labels, "values": [round(float(v), 3) for v in values], "best": [round(float(v), 3) for v in best],
            "f1": macro_f1(y, proba, values), "best_f1": macro_f1(y, proba, best), "base_f1": macro_f1(y, proba, ones)}


def binary_weights(labels: list, positive, value: float) -> np.ndarray:
    """O ponto de corte como pesos: `p ≥ corte` ⇔ `p × (1 − corte) ≥ (1 − p) × corte`."""
    w = np.empty(2, dtype=np.float32)
    pos = labels.index(positive)
    w[pos], w[1 - pos] = 1.0 - value, value
    return w


def model_weights(meta: dict) -> np.ndarray | None:
    """Os pesos das classes do modelo (do ponto de corte ou dos pesos), ou nada."""
    labels = meta.get("labels") or []
    cut = meta.get("threshold")
    if cut and len(labels) == 2 and cut.get("positive") in labels:
        return binary_weights(labels, cut["positive"], float(cut.get("value", 0.5)))
    cw = meta.get("class_weights")
    if cw and len(cw.get("values") or []) == len(labels):
        return np.asarray(cw["values"], dtype=np.float32)
    return None


def apply_cut(onnx_path: Path, meta: dict, cut: dict) -> dict:
    """Grava o ponto de corte (`threshold`, duas classes) ou os pesos (`weights`, por classe) no
    `.json` e no ONNX. Devolve o `.json` novo."""
    labels = meta.get("labels") or []
    if cut.get("threshold") is not None:
        value = float(cut["threshold"])
        if not 0 < value < 1:
            raise ValueError("O ponto de corte vai de 0,01 a 0,99.")
        if not isinstance(meta.get("threshold"), dict):
            raise ValueError("O ponto de corte vale para prever uma categoria de duas classes (treine de novo um modelo antigo).")
        meta["threshold"]["value"] = round(value, 3)
    elif cut.get("weights") is not None:
        cw = meta.get("class_weights")
        if not isinstance(cw, dict):
            raise ValueError("Os pesos das classes valem para prever uma categoria de três classes ou mais (treine de novo um modelo antigo).")
        raw = cut["weights"]
        if isinstance(raw, dict):
            unknown = [k for k in raw if k not in labels]
            if unknown:
                raise ValueError("Classes que o modelo não tem: " + ", ".join(f"\"{k}\"" for k in unknown))
            values = [float(raw.get(label, cw["values"][i])) for i, label in enumerate(labels)]
        else:
            values = [float(v) for v in raw]
        if len(values) != len(labels):
            raise ValueError(f"São {len(labels)} classes, e vieram {len(values)} pesos.")
        if any(not np.isfinite(v) or v <= 0 for v in values):
            raise ValueError("Cada peso é um número maior que zero (1 = como o modelo aprendeu).")
        cw["values"] = [round(v, 3) for v in values]
        # O F1 médio da validação é conhecido para os pesos de melhor F1 e para os pesos todos 1;
        # o de outros pesos sai do próximo teste na validação.
        ratio = np.asarray(cw["values"]) / max(cw["values"])
        if np.allclose(ratio, np.asarray(cw.get("best", [0])) / max(cw.get("best", [1]))) and "best_f1" in cw:
            cw["f1"] = cw["best_f1"]
        elif np.allclose(ratio, 1.0) and "base_f1" in cw:
            cw["f1"] = cw["base_f1"]
        else:
            cw.pop("f1", None)
    else:
        return meta
    chosen = model_weights(meta)
    if chosen is not None:
        tabonnx.set_class_weights(onnx_path, chosen)
    onnx_path.with_suffix(".json").write_text(json.dumps(_finite(meta), indent=2, ensure_ascii=False), encoding="utf-8")
    return meta


def changed_note(meta: dict, df: pd.DataFrame) -> str:
    """O aviso de que a tabela não é mais a do treino (as linhas, o conteúdo ou os ajustes)."""
    old = meta.get("fingerprint") or {}
    if not old.get("hash"):
        return ""
    new = tabdata.fingerprint(df)
    if new["hash"] == old["hash"]:
        return ""
    if new["rows"] != old.get("rows"):
        what = f"tinha {_n(old.get('rows', 0))} linhas e agora tem {_n(new['rows'])}"
    elif new["columns"] != old.get("columns"):
        what = f"tinha {_n(old.get('columns', 0))} colunas e agora tem {_n(new['columns'])}"
    else:
        what = "tem o mesmo tamanho, mas outro conteúdo"
    return (f"A tabela mudou desde o treino ({what}): as linhas da validação podem não ser mais as "
            "que o modelo não viu. Treine de novo para medir nos dados de agora.")


# ---------------------------------------------------------------- a exportação


def export(trained: Trained, data: Data, path: Path, out_dir: Path) -> tuple[dict, dict]:
    """O ONNX com o preparo dentro e a conferência em todas as linhas da validação. Devolve os nomes
    das entradas e o relatório da conferência."""
    category = data.problem == "category"
    if trained.net is None:
        names = tabonnx.export_pipeline(trained.pipeline, data.columns, data.kinds, path, classifier=category)
        if category:
            tabonnx.add_class_weights(path, len(data.labels))
        return names, {}
    from .onnx_utils import export_onnx

    module = _mlp_exported(trained, data)
    width = len(trained.prep.get_feature_names_out())
    network = out_dir / "rede.onnx"
    export_onnx(module, (1, width), network, ["probabilities", "label"] if category else ["value"])
    prep_onnx, names = tabonnx.export_preprocessor(trained.prep, data.columns, data.kinds)
    tabonnx.merge_network(prep_onnx, network, path)
    network.unlink(missing_ok=True)
    if category:
        tabonnx.add_class_weights(path, len(data.labels))
    return names, {}


def verify(trained: Trained, data: Data, path: Path, names: dict, va: np.ndarray) -> dict:
    x = data.x.iloc[va].reset_index(drop=True)
    x32 = tabonnx.as_float32(x, data.kinds)
    pred, proba = trained.predict(data, x32)
    if data.problem == "category":
        expected = {"label": pred.astype(np.int64), "probabilities": proba}
    else:
        expected = {"value": pred}
    return tabonnx.check_equal(path, x, data.kinds, names, expected)


# ---------------------------------------------------------------- o treino


def run(job: dict) -> None:
    cfg = job.get("train") or {}
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    onnx_path = Path(job["onnx_path"])

    emit("stage", stage="prepare", message="Lendo a tabela")
    data = load(job["data"])
    tr, va, how = split(data, cfg)
    if data.problem == "category":
        missing = sorted(set(range(data.classes)) - set(np.unique(data.y[tr])))
        if missing:
            names = ", ".join(data.labels[i] for i in missing)
            raise ValueError(f"A separação deixou o treino sem a categoria {names}: troque a separação no Avançado.")
    what = "uma categoria" if data.problem == "category" else "um número"
    emit("dataset", classes=data.labels, train=int(len(tr)), val=int(len(va)), columns=data.columns,
         problem=data.problem, target=data.target)
    emit("stage", stage="prepare",
         message=f"Prever \"{data.target}\" ({what}) com {len(data.columns)} colunas: {_n(len(tr))} linhas para treinar "
                 f"e {_n(len(va))} para validar ({how})")
    if data.problem == "category" and weights(data, data.y[tr], cfg) is not None:
        emit("stage", stage="prepare", message="As classes estão desequilibradas: a classe rara pesa mais no treino")

    choice = cfg.get("model") or "lightgbm"
    candidates = list(MODELS) if choice == "auto" else [choice]
    if choice not in MODELS and choice != "auto":
        raise ValueError(f"Modelo desconhecido: {choice!r}")
    if choice == "auto":
        candidates = [m for m in candidates if m != "mlp" or _torch_ok()]
    results = []
    for kind in candidates:
        label = _model_label(kind)
        emit("stage", stage="train", message=f"Treinando: {label}" + (f" ({len(results) + 1} de {len(candidates)})"
                                                                    if len(candidates) > 1 else ""))
        live = len(candidates) == 1
        trained = train_mlp(data, tr, va, cfg, live) if kind == "mlp" else train_tree(kind, data, tr, va, cfg, live)
        pred, proba = trained.predict(data, data.x.iloc[va])
        s = scores(data, data.y[va], pred, proba)
        results.append((trained, s))
        unit = "épocas" if kind == "mlp" else "rodadas"
        emit("stage", stage="train",
             message=f"{label}: {_score_text(data, s)} ({_n(trained.best)} {unit}, {f'{trained.seconds:.1f}'.replace('.', ',')} s)")
    best, best_scores = max(results, key=lambda r: main_score(data, r[1]))
    if len(results) > 1:
        emit("stage", stage="train", message=f"O melhor na validação: {_model_label(best.name)}")
        for point in best.history:  # o gráfico mostra o vencedor
            emit("metric", **point)

    cv = {}
    if cfg.get("tab_cv"):
        cv = cross_validate(best.name, data, cfg, best.best)
        if cv:
            name = "F1" if data.problem == "category" else "R²"
            emit("stage", stage="train",
                 message=f"Validação cruzada ({cv['folds']} partes): {name} {cv['mean']:.3f} ± {cv['std']:.3f}".replace(".", ","))

    emit("stage", stage="export", message="Conferindo o melhor modelo na validação")
    pred, proba = best.predict(data, data.x.iloc[va])
    if data.problem == "category":
        pc = per_class(data, data.y[va], pred)
        emit("per_class", **pc)
    emit("stage", stage="export", message="Medindo a importância das colunas")
    imp = importance(best, data, va)
    emit("importance", columns=imp)

    emit("stage", stage="export", message="Gerando o ONNX")
    names, _ = export(best, data, onnx_path, out_dir)
    emit("stage", stage="verify", message="Conferindo o ONNX em todas as linhas da validação")
    check = verify(best, data, onnx_path, names, va)
    meta_path = onnx_path.with_suffix(".json")
    old_threshold = None
    if meta_path.is_file():  # o ponto de corte escolhido no treino anterior continua
        try:
            old_threshold = json.loads(meta_path.read_text(encoding="utf-8")).get("threshold")
        except (OSError, ValueError):
            old_threshold = None
    threshold = threshold_info(data, tr, va, proba, old_threshold)
    old_weights = None
    if meta_path.is_file():
        try:
            old_weights = json.loads(meta_path.read_text(encoding="utf-8")).get("class_weights")
        except (OSError, ValueError):
            old_weights = None
    class_weights = class_weights_info(data, va, proba, old_weights)

    metadata = {
        "lerdo": 1,
        "task": "tabular",
        "problem": data.problem,
        "model": best.name,
        "target": data.target,
        "labels": data.labels,
        "columns": [{"name": c, "input": names[c], "kind": data.kinds[c]} for c in data.columns],
        "ignored": data.ignored,
        "derived": job["data"]["source"].get("derived") or [],
        "joins": public_joins(job["data"]["source"].get("joins") or []),
        "reference": reference(data, tr),
        "outputs": ({"label": "[batch], o índice da classe em labels: a maior chance depois dos pesos das "
                              "classes (com duas classes, o ponto de corte do threshold; com mais, os "
                              "class_weights), que já vão dentro do ONNX",
                     "probabilities": "[batch, classes]"}
                    if data.problem == "category" else {"value": "[batch, 1]"}),
        "rounds" if best.name != "mlp" else "epochs": best.best,
        "rows": {"train": int(len(tr)), "val": int(len(va))},
        "split": cfg.get("tab_split") or "random",
        "fingerprint": data.fingerprint,
        "importance": imp,
        "check": check,
        "candidates": [{"model": t.name, **s} for t, s in results],
        **best_scores,
    }
    if cv:
        metadata["cv"] = cv
    if data.problem == "category":
        metadata["per_class"] = pc
    if threshold:
        metadata["threshold"] = threshold
    if class_weights:
        metadata["class_weights"] = class_weights
    chosen = model_weights(metadata)
    if chosen is not None and not np.allclose(chosen / chosen.max(), 1.0):
        tabonnx.set_class_weights(onnx_path, chosen)
    meta_path.write_text(json.dumps(_finite(metadata), indent=2, ensure_ascii=False), encoding="utf-8")
    (out_dir / "meta.json").write_text(json.dumps({"task": "tabular", "model": best.name, "target": data.target,
                                                  "problem": data.problem}, ensure_ascii=False), encoding="utf-8")
    # As linhas da validação na tabela: o Testar prevê nelas sem o que o modelo viu no treino.
    (out_dir / VAL_ROWS_FILE).write_text(json.dumps([int(i) for i in data.origin[va]]), encoding="utf-8")
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), warning=_warning(data, {**best_scores, "_pred": pred}, va),
         model=best.name, **best_scores)


def public_joins(joins: list[dict]) -> list[dict]:
    """As junções para o `.json` do modelo, sem a senha do banco."""
    return [{k: v for k, v in j.items() if k != "password"} for j in joins]


def _warning(data: Data, s: dict, va: np.ndarray) -> str:
    if data.problem == "category":
        # O acerto médio por classe (o recall de cada uma): responder sempre a mesma categoria dá
        # 1 em k, por mais desequilibradas que elas estejam (o acerto simples não serve: com a
        # classe rara pesando mais, ele cai abaixo do da categoria mais comum de propósito).
        present = np.unique(data.y[va])
        pred = s.get("_pred")
        if pred is None or len(present) < 2:
            return ""
        balanced = float(np.mean([(pred[data.y[va] == c] == c).mean() for c in present]))
        chance = 1 / len(present)
        if balanced <= chance + 0.05:
            return (f"O acerto médio por categoria ficou em {balanced:.0%}, perto do chute ({chance:.0%}): o "
                    "modelo não aprendeu. Confira a coluna a prever e as colunas do treino.")
        return ""
    if s["val_r2"] < 0.05:
        return (f"O R² ficou em {s['val_r2']:.2f}: o modelo não explica o valor melhor que a média. Confira a "
                "coluna a prever e as colunas do treino.").replace(".", ",", 1)
    return ""


def _score_text(data: Data, s: dict) -> str:
    if data.problem == "category":
        text = f"F1 {s['val_f1']:.3f}, acerto {s['val_acc']:.1%}".replace(".", ",")
        return text + (f", AUC {s['val_auc']:.3f}".replace(".", ",") if "val_auc" in s else "")
    return f"R² {s['val_r2']:.3f}".replace(".", ",") + f", erro médio {_num(s['val_mae'])}"


def _n(value: int) -> str:
    """Um inteiro com ponto nos milhares, como se lê no Brasil (2.400)."""
    return f"{int(value):,}".replace(",", ".")


def _num(value: float) -> str:
    """Um número curto para o log, com vírgula decimal: 25.510 ou 0,123."""
    if abs(value) >= 1000:
        return _n(round(value))
    if abs(value) >= 10:
        return f"{value:.1f}".replace(".", ",")
    return f"{value:.3g}".replace(".", ",")


def _model_label(kind: str) -> str:
    return {"lightgbm": "LightGBM", "xgboost": "XGBoost", "mlp": "rede neural"}.get(kind, kind)


def _torch_ok() -> bool:
    try:
        import torch  # noqa: F401
    except Exception:  # noqa: BLE001
        return False
    return True


def _finite(value):
    if isinstance(value, float) and not np.isfinite(value):
        return None
    if isinstance(value, dict):
        return {k: _finite(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_finite(v) for v in value]
    if isinstance(value, np.generic):
        return _finite(value.item())
    return value


# ---------------------------------------------------------------- a previsão numa tabela


def predict(job: dict) -> dict:
    """Roda o ONNX numa tabela: a previsão de cada linha e, nas categorias, a confiança.

    O job: `onnx` (o modelo; o `.json` ao lado diz as colunas), `source` (a tabela, como no treino),
    `max_rows` (quantas linhas vão no evento; padrão 1000) e `save` (opcional: o CSV gravado com
    as colunas da previsão no fim). Se a tabela tiver a coluna prevista, cada linha diz se acertou
    (ou o erro, num número) e o resumo traz as métricas.
    """
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    if meta.get("task") != "tabular":
        raise ValueError("Este ONNX não é de uma tabela.")
    if job.get("cut"):
        meta = apply_cut(onnx_path, meta, job["cut"])
    df = tabdata.read_for_model(job["source"], meta)
    changed = changed_note(meta, df) if job.get("rows") is not None else ""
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
    target = meta.get("target")
    category = meta["problem"] == "category"
    result = df.copy()
    summary: dict = {"rows": int(len(df)), "problem": meta["problem"], "target": target}
    if changed:
        summary["changed"] = changed
    limit = int(job.get("max_rows", 1000))
    if category:
        labels = meta["labels"]
        proba = np.asarray(out["probabilities"], dtype=np.float64).reshape(len(df), -1)
        cut = meta.get("threshold")
        if job.get("threshold") is not None and cut and len(labels) == 2:  # só nesta previsão
            meta = {**meta, "threshold": {**cut, "value": float(job["threshold"])}}
        chosen = model_weights(meta)
        # O mesmo que o `label` do ONNX: a maior chance depois dos pesos (em float32, como lá).
        index = (proba.astype(np.float32) * chosen).argmax(axis=1) if chosen is not None else proba.argmax(axis=1)
        if meta.get("threshold") and len(labels) == 2:
            summary["threshold"] = meta["threshold"]
        if meta.get("class_weights"):
            summary["class_weights"] = meta["class_weights"]
        result["previsão"] = [labels[i] for i in index]
        result["confiança"] = proba[np.arange(len(df)), index].round(4)
    else:
        index = None
        result["previsão"] = np.asarray(out["value"], dtype=np.float64).ravel()
    if job.get("explain", True) and len(df):
        # O "por quê": nas linhas mostradas (e em todas, ao gravar).
        n = len(df) if job.get("save") else min(len(df), limit)
        base = proba[np.arange(n), index[:n]] if category else result["previsão"].to_numpy()[:n]
        reasons = explain(onnx_path, x.iloc[:n].reset_index(drop=True), kinds, names, meta, base,
                          None if index is None else index[:n])
        result["por quê"] = reasons + [""] * (len(df) - n)
    if target and target in df.columns:
        if category:
            truth = tabdata.to_category(df[target])
            known = truth != tabdata.EMPTY
            right = (truth == result["previsão"]) & known
            result["acertou"] = np.where(known, np.where(right, "sim", "não"), "")
            if known.any():
                summary["accuracy"] = float(right[known].mean())
                summary["wrong"] = int((known & ~right).sum())
                index_of = {label: i for i, label in enumerate(labels)}
                matrix = np.zeros((len(labels), len(labels)), dtype=np.int64)
                for t, p in zip(truth[known], result["previsão"][known]):
                    if t in index_of:
                        matrix[index_of[t], index_of[p]] += 1
                summary["labels"] = labels
                summary["confusion"] = matrix.tolist()
        else:
            truth = tabdata.to_number(df[target])
            known = truth.notna()
            result["erro"] = (result["previsão"] - truth).where(known)
            if known.any():
                err = (result["previsão"] - truth)[known]
                summary["mae"] = float(err.abs().mean())
                total = float(((truth[known] - truth[known].mean()) ** 2).sum())
                summary["r2"] = float(1 - (err ** 2).sum() / total) if total > 0 else 0.0
                pairs = pd.DataFrame({"real": truth[known], "previsto": result["previsão"][known]})
                if len(pairs) > CHART_ROWS:
                    pairs = pairs.sample(CHART_ROWS, random_state=SEED)
                summary["actual"] = [float(v) for v in pairs["real"]]
                summary["predicted"] = [float(v) for v in pairs["previsto"]]
    if "por quê" in result.columns:  # o "por quê" fica no fim, depois do acerto
        result["por quê"] = result.pop("por quê")
    if job.get("save"):
        save = Path(job["save"])
        save.parent.mkdir(parents=True, exist_ok=True)
        result.to_csv(save, index=False, encoding="utf-8-sig")
        summary["saved"] = str(save)
    head = result.head(limit)
    summary["columns"] = [str(c) for c in result.columns]
    summary["importance"] = meta.get("importance", [])
    summary["preview"] = [["" if pd.isna(v) else str(v) for v in row] for row in head.itertuples(index=False)]
    return _finite(summary)


EXPLAIN_BATCH = 60000  # linhas por vez no ONNX do "por quê"
EXPLAIN_TOP = 3


def explain(onnx_path: Path, x: pd.DataFrame, kinds: dict, names: dict, meta: dict, base: np.ndarray,
            index: np.ndarray | None) -> list[str]:
    """O "por quê" de cada linha: para cada coluna, quanto a previsão muda quando ela volta ao valor
    típico do treino (`reference` do `.json`). Saem as 3 que mais mudam, com o sinal: numa
    categoria, os pontos de chance da classe prevista (+12% = a coluna subiu a chance em 12 pontos);
    num número, quanto ela somou ao valor previsto."""
    columns = list(x.columns)
    ref = dict(meta.get("reference") or {})
    for col in columns:  # um modelo antigo, sem o valor típico: o da própria tabela
        if col not in ref:
            if kinds[col] == "number":
                v = x[col].astype(float)
                ref[col] = float(v.median()) if v.notna().any() else 0.0
            elif kinds[col] == "category":
                counts = x[col].value_counts()
                ref[col] = str(counts.index[0]) if len(counts) else tabdata.EMPTY
            else:
                ref[col] = tabdata.EMPTY
    n, k = len(x), len(columns)
    deltas = np.zeros((n, k))
    per = max(1, EXPLAIN_BATCH // max(1, k))
    for start in range(0, n, per):
        part = x.iloc[start:start + per]
        m = len(part)
        frames = []
        for col in columns:
            f = part.copy()
            f[col] = ref[col]
            frames.append(f)
        big = pd.concat(frames, ignore_index=True)
        out = tabonnx.run(onnx_path, big, kinds, names)
        if index is not None:
            proba = np.asarray(out["probabilities"], dtype=np.float64).reshape(k, m, -1)
            moved = proba[:, np.arange(m), index[start:start + m]]
        else:
            moved = np.asarray(out["value"], dtype=np.float64).reshape(k, m)
        deltas[start:start + m] = (base[start:start + m] - moved).T
    small = 0.005 if index is not None else 1e-9 * max(1.0, float(np.nanmax(np.abs(base))) if len(base) else 1.0)
    tops = [[j for j in np.argsort(-np.abs(deltas[i]))[:EXPLAIN_TOP]
             if np.isfinite(deltas[i, j]) and abs(deltas[i, j]) >= small] for i in range(n)]
    words = _explain_words(onnx_path, x, kinds, names, base - deltas.T if n else base, index, tops)

    def amount(d: float) -> str:
        return f"{d * 100:+.0f}%" if index is not None else ("+" if d > 0 else "−") + _num(abs(float(d)))

    reasons = []
    for i in range(n):
        parts = []
        for j in tops[i]:
            col = columns[j]
            v = x.iloc[i, j]
            if kinds[col] == "text" and (i, col) in words:
                word, d = words[(i, col)]
                parts.append(f"{col}: \"{word}\" ({amount(d)})")
                continue
            if kinds[col] == "number":
                shown = "vazio" if pd.isna(v) else (_n(int(v)) if float(v).is_integer() else _num(float(v)))
            else:
                shown = str(v).strip() or "vazio"
                if len(shown) > 24:
                    shown = shown[:23] + "…"
            parts.append(f"{col} = {shown} ({amount(deltas[i, j])})")
        reasons.append("; ".join(parts))
    return reasons


EXPLAIN_WORDS = 12  # as palavras de um texto medidas uma a uma


def _explain_words(onnx_path: Path, x: pd.DataFrame, kinds: dict, names: dict, empty: np.ndarray,
                   index: np.ndarray | None, tops: list[list[int]]) -> dict:
    """Num texto livre que pesou, a palavra que mais pesou: a previsão com o texto só com aquela
    palavra, contra a previsão com o texto vazio (`empty[coluna, linha]`)."""
    import re

    columns = list(x.columns)
    token = re.compile(tabdata.TEXT_TOKENS)
    jobs = []  # (linha, coluna, palavra, o texto sem ela)
    for i, top in enumerate(tops):
        for j in top:
            col = columns[j]
            if kinds[col] != "text":
                continue
            text = str(x.iloc[i, j])
            seen = []
            for w in token.findall(text):
                if w.lower() not in seen:
                    seen.append(w.lower())
            for w in seen[:EXPLAIN_WORDS]:
                jobs.append((i, col, w, w))
    best: dict = {}
    for start in range(0, len(jobs), EXPLAIN_BATCH):
        part = jobs[start:start + EXPLAIN_BATCH]
        rows = x.iloc[[i for i, _, _, _ in part]].reset_index(drop=True).copy()
        for r, (_, col, _, without) in enumerate(part):
            rows.at[r, col] = without
        out = tabonnx.run(onnx_path, rows, kinds, names)
        if index is not None:
            proba = np.asarray(out["probabilities"], dtype=np.float64).reshape(len(part), -1)
            moved = proba[np.arange(len(part)), [index[i] for i, _, _, _ in part]]
        else:
            moved = np.asarray(out["value"], dtype=np.float64).ravel()
        for r, (i, col, w, _) in enumerate(part):
            d = float(moved[r] - empty[columns.index(col), i])
            if (i, col) not in best or abs(d) > abs(best[(i, col)][1]):
                best[(i, col)] = (w, d)
    return best


def run_predict(job: dict) -> None:
    emit("table_predictions", **predict(job))
