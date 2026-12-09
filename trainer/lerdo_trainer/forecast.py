"""A tarefa Série no tempo: prever os próximos valores de uma ou de várias séries.

O job (`job["data"]`, de `DataSource::job` no app): `source` (a tabela, como na Tabela, com o
`date_formats`), `date_column`, `value_column` e, quando a tabela tem várias séries (uma por
loja, por máquina), `series_column`.

O job (`job["train"]`): `model` (`lightgbm`, `chronos`, `naive` ou `auto`), `epochs`, `lr` e
`patience` (as rodadas do LightGBM), e as opções do Avançado: `fc_horizon` (quantos passos à
frente), `fc_window` (quantos valores do passado o modelo olha; 0: 4 × o horizonte, no mínimo
dois ciclos), `fc_season` (o ciclo; 0: o do intervalo), `fc_fill` (`ffill`, `interpolate` ou
`zero`), `fc_aggregate` (`sum` ou `mean`, para as datas repetidas), `fc_backtests` (quantas
vezes o fim da série vira validação) e `fc_holidays` (`br` ou `none`).

Os modelos:

- **LightGBM**: a janela dividida pela média dela (para as séries de tamanhos diferentes caberem
  num modelo só), o calendário do dia previsto e o passo; três modelos, um por quantil (10%, 50%
  e 90%), dão a previsão e a faixa;
- **Chronos-Bolt** (Amazon, Apache 2.0): já vem treinado em milhares de séries e prevê sem
  treinar; o ONNX sai do próprio modelo (com a atenção "eager" do T5);
- **ingênuo sazonal**: repete o último ciclo; a faixa vem dos erros dele no passado. É a régua.

A validação é sempre o fim: em cada uma das `fc_backtests` vezes, o modelo vê a série até um
ponto e prevê o horizonte seguinte. O melhor é o de menor MASE (o erro dividido pelo do
ingênuo de um ciclo no treino: abaixo de 1 ganhou da régua).

Sai o ONNX com a saída `forecast` [lote, horizonte, 3] (os quantis 10%, 50% e 90%), conferido
contra o Python, o `.json` ao lado (as entradas, o intervalo, o horizonte, o calendário) e o
`forecast.json` na pasta do treino com o fim de cada série, a última validação e o futuro, para a
aba Testar.
"""

from __future__ import annotations

import json
import math
import time
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import pandas as pd

from . import tabdata
from .events import emit

MODELS = ("lightgbm", "chronos", "naive")
QUANTILES = (0.1, 0.5, 0.9)
CHRONOS_ID = "amazon/chronos-bolt-small"
CHRONOS_CONTEXT = 512  # a janela fixa do ONNX do Chronos (completada com NaN à esquerda)
CHRONOS_MAX_HORIZON = 64
CHRONOS_QUANTILES = (0, 4, 8)  # 10%, 50% e 90% entre os 9 quantis do Chronos-Bolt
MAX_ROWS = 300_000  # as linhas do LightGBM (as janelas × os passos); acima, pula origens
MAX_WINDOW = 512
CHART_SERIES = 30
EPS = 1e-6
SEED = 0
OPSET = 17
FORECAST_FILE = "forecast.json"


# ---------------------------------------------------------------- o intervalo


@dataclass
class Frequency:
    alias: str  # o do pandas (`D`, `h`, `15min`, `W-MON`, `MS`, `QS`, `YS`)
    label: str  # "dia", "hora", "15 minutos"...
    plural: str
    season: int  # o ciclo natural: 7 nos dias, 24 nas horas, 12 nos meses
    kind: str  # `minute`, `hour`, `day`, `week`, `month`, `quarter`, `year`

    def offset(self):
        return pd.tseries.frequencies.to_offset(self.alias)


def infer_frequency(dates: list[pd.DatetimeIndex]) -> Frequency:
    """O intervalo mais comum entre duas datas seguidas, em todas as séries."""
    diffs = np.concatenate([np.diff(d.as_unit("ns").asi8) for d in dates if len(d) > 1] or [np.array([], dtype=np.int64)])
    diffs = diffs[diffs > 0]
    if len(diffs) == 0:
        raise ValueError("Não dá para descobrir o intervalo da série: ela precisa de duas datas diferentes, pelo menos.")
    seconds = float(np.median(diffs)) / 1e9
    day = 86400.0
    if seconds < 3600 * 0.9:
        n = max(1, round(seconds / 60))
        return Frequency(f"{n}min", f"{n} minutos" if n > 1 else "minuto", f"{n} minutos" if n > 1 else "minutos",
                         max(1, 1440 // n) if n < 60 else 24, "minute")
    if seconds < day * 0.9:
        n = max(1, round(seconds / 3600))
        return Frequency(f"{n}h", f"{n} horas" if n > 1 else "hora", f"{n} horas" if n > 1 else "horas",
                         max(1, 24 // n), "hour")
    if seconds < day * 5:
        n = max(1, round(seconds / day))
        if n == 1:
            return Frequency("D", "dia", "dias", 7, "day")
        return Frequency(f"{n}D", f"{n} dias", f"{n} dias", 1, "day")
    if seconds < day * 20:
        first = min(d[0] for d in dates if len(d))
        anchor = ("MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN")[first.dayofweek]
        return Frequency(f"W-{anchor}", "semana", "semanas", 52, "week")
    if seconds < day * 80:
        return Frequency("MS", "mês", "meses", 12, "month")
    if seconds < day * 200:
        return Frequency("QS", "trimestre", "trimestres", 4, "quarter")
    return Frequency("YS", "ano", "anos", 1, "year")


def normalize(dates: pd.Series, freq: Frequency) -> pd.Series:
    """Cada data no começo do seu período (o mês 15/03 vira 01/03; a hora 10:17 vira 10:00)."""
    if freq.kind == "minute":
        return dates.dt.floor(freq.alias)
    if freq.kind == "hour":
        return dates.dt.floor(freq.alias)
    if freq.kind == "day":
        return dates.dt.normalize()
    if freq.kind == "week":
        return dates.dt.to_period(freq.alias).dt.end_time.dt.normalize()
    period = {"month": "M", "quarter": "Q", "year": "Y"}[freq.kind]
    return dates.dt.to_period(period).dt.to_timestamp()


def future_dates(last: pd.Timestamp, freq: Frequency, n: int) -> pd.DatetimeIndex:
    return pd.date_range(last, periods=n + 1, freq=freq.alias)[1:]


# ---------------------------------------------------------------- o calendário


def easter(year: int) -> pd.Timestamp:
    """A Páscoa (o algoritmo de Meeus/Jones/Butcher)."""
    a, b, c = year % 19, year // 100, year % 100
    d, e = b // 4, b % 4
    f = (b + 8) // 25
    g = (b - f + 1) // 3
    h = (19 * a + b - d - g + 15) % 30
    i, k = c // 4, c % 4
    l = (32 + 2 * e + 2 * i - h - k) % 7  # noqa: E741
    m = (a + 11 * h + 22 * l) // 451
    month = (h + l - 7 * m + 114) // 31
    day = (h + l - 7 * m + 114) % 31 + 1
    return pd.Timestamp(year, month, day)


def holidays_br(years) -> set:
    """Os feriados nacionais do Brasil (com o Carnaval e o Corpus Christi, que param o comércio)."""
    days = set()
    for y in years:
        for m, d in ((1, 1), (4, 21), (5, 1), (9, 7), (10, 12), (11, 2), (11, 15), (12, 25)):
            days.add(pd.Timestamp(y, m, d))
        if y >= 2024:
            days.add(pd.Timestamp(y, 11, 20))
        e = easter(y)
        for delta in (-48, -47, -2, 60):
            days.add(e + pd.Timedelta(days=delta))
    return days


def calendar_names(freq: Frequency, holidays: bool) -> list[str]:
    if freq.kind in ("minute", "hour"):
        names = ["hora", "dia_da_semana"]
    elif freq.kind == "day":
        names = ["dia_da_semana", "dia_do_mes", "mes"]
    elif freq.kind == "week":
        names = ["semana_do_ano", "mes"]
    elif freq.kind == "quarter":
        names = ["trimestre"]
    else:
        names = ["mes"]
    if holidays and freq.kind in ("minute", "hour", "day"):
        names.append("feriado")
    return names


def calendar(dates: pd.DatetimeIndex, freq: Frequency, holidays: bool) -> np.ndarray:
    """As colunas do calendário de cada data, na ordem de `calendar_names` (float32)."""
    dates = pd.DatetimeIndex(dates)
    cols = []
    for name in calendar_names(freq, holidays):
        if name == "hora":
            cols.append(dates.hour + dates.minute / 60.0)
        elif name == "dia_da_semana":
            cols.append(dates.day_of_week)
        elif name == "dia_do_mes":
            cols.append(dates.day)
        elif name == "mes":
            cols.append(dates.month)
        elif name == "semana_do_ano":
            cols.append(dates.isocalendar().week.to_numpy())
        elif name == "trimestre":
            cols.append(dates.quarter)
        elif name == "feriado":
            off = holidays_br(range(dates.year.min(), dates.year.max() + 1)) if len(dates) else set()
            cols.append(np.array([d.normalize() in off for d in dates]))
    return np.column_stack([np.asarray(c, dtype=np.float32) for c in cols]).astype(np.float32)


# ---------------------------------------------------------------- os dados


@dataclass
class Series:
    key: str
    dates: pd.DatetimeIndex
    y: np.ndarray  # float64, sem vazios


@dataclass
class Data:
    series: list[Series]
    freq: Frequency
    date_column: str
    value_column: str
    series_column: str | None
    fingerprint: dict
    notes: list[str] = field(default_factory=list)  # o que foi feito nos dados (para o registro)


def load(data_job: dict, cfg: dict, freq: Frequency | None = None) -> Data:
    """Lê a tabela e monta as séries no intervalo regular, com os buracos preenchidos."""
    df = tabdata.read_table(data_job["source"])
    note = tabdata.filter_note(df)
    if note:
        emit("stage", stage="prepare", message=note)
    if df.empty:
        raise ValueError("A tabela está vazia.")
    kinds = tabdata.detect_kinds(df)
    kinds.update(data_job.get("kinds") or {})
    date_col = data_job.get("date_column") or next((c for c in df.columns if kinds.get(c) == "date"), None)
    if not date_col or date_col not in df.columns:
        raise ValueError("Escolha a coluna da data (a tabela não tem uma coluna que pareça uma data).")
    series_col = data_job.get("series_column") or None
    if series_col and series_col not in df.columns:
        raise ValueError(f"A tabela não tem a coluna da série \"{series_col}\".")
    value_col = data_job.get("value_column") or next(
        (c for c in reversed(df.columns) if kinds.get(c) == "number" and c not in (date_col, series_col)), None)
    if not value_col or value_col not in df.columns:
        raise ValueError("Escolha a coluna do valor (a tabela não tem uma coluna de números).")

    dates = tabdata.to_date(df[date_col])
    values = tabdata.to_number(df[value_col])
    keys = (tabdata.to_category(df[series_col]) if series_col else pd.Series("série", index=df.index)).astype(str)
    frame = pd.DataFrame({"key": keys, "date": dates, "value": values})
    notes = []
    bad = int(frame["date"].isna().sum())
    if bad:
        notes.append(f"{tabdata_n(bad)} linhas sem uma data que dê para ler ficaram de fora "
                     f"(na aba Dados dá para dizer o formato da data)")
        frame = frame[frame["date"].notna()]
    if frame.empty:
        raise ValueError(f"Nenhuma data da coluna \"{date_col}\" deu para ler: diga o formato dela na aba Dados.")
    if freq is None:
        freq = infer_frequency([pd.DatetimeIndex(g.sort_values().unique()) for _, g in frame.groupby("key")["date"]])
    frame["date"] = normalize(frame["date"], freq)

    agg = cfg.get("fc_aggregate") or "sum"
    repeated = int(frame.duplicated(["key", "date"]).sum())
    if repeated:
        frame = frame.groupby(["key", "date"], as_index=False)["value"].agg("mean" if agg == "mean" else "sum")
        how = "a média" if agg == "mean" else "a soma"
        notes.append(f"{tabdata_n(repeated)} linhas caíram no mesmo {freq.label} de outra: ficou {how} delas")

    fill = cfg.get("fc_fill") or "ffill"
    out, gaps = [], 0
    for key, g in frame.groupby("key", sort=True):
        g = g.set_index("date")["value"].sort_index()
        full = pd.date_range(g.index[0], g.index[-1], freq=freq.alias)
        if len(full) == 0:
            full = pd.DatetimeIndex(g.index)
        s = g.reindex(full)
        gaps += int(s.isna().sum())
        if fill == "zero":
            s = s.fillna(0.0)
        elif fill == "interpolate":
            s = s.interpolate(limit_direction="both")
        else:
            s = s.ffill().bfill()
        s = s.dropna()
        if len(s):
            out.append(Series(str(key), pd.DatetimeIndex(s.index), s.to_numpy(dtype=np.float64)))
    if gaps:
        how = {"zero": "com zero", "interpolate": "pela reta entre os vizinhos"}.get(fill, "com o valor anterior")
        notes.append(f"{tabdata_n(gaps)} {freq.plural} sem valor foram preenchidos {how}")
    if not out:
        raise ValueError(f"A coluna \"{value_col}\" não tem números.")
    return Data(out, freq, date_col, value_col, series_col, tabdata.fingerprint(df), notes)


def tabdata_n(value: int) -> str:
    return f"{int(value):,}".replace(",", ".")


# ---------------------------------------------------------------- as janelas


def scale_of(window: np.ndarray) -> np.ndarray:
    """A escala de cada janela: a média do valor absoluto (1 quando a janela é toda zero).
    Em float32, como no ONNX."""
    w = np.asarray(window, dtype=np.float32)
    s = np.abs(w).mean(axis=1, keepdims=True, dtype=np.float32).astype(np.float32)
    return np.where(s < EPS, np.float32(1.0), s).astype(np.float32)


@dataclass
class Windows:
    """As origens de uma previsão: a janela antes de cada uma, as datas previstas e o que veio."""
    window: np.ndarray  # [n, W] float32
    calendar: np.ndarray  # [n, H, C] float32
    truth: np.ndarray | None  # [n, H] (os valores reais, quando já se sabe)
    key: list[str]
    dates: list[pd.DatetimeIndex]  # as H datas previstas de cada origem
    history: list[np.ndarray]  # a série até a origem (para o MASE e o Chronos)


def windows_at(data: Data, cuts: dict[str, int], window: int, horizon: int, holidays: bool,
               with_truth: bool = True) -> Windows:
    """Uma origem por série: prevê a partir do índice `cuts[key]` (o primeiro valor previsto)."""
    rows, cals, truths, keys, dates, hist = [], [], [], [], [], []
    for s in data.series:
        cut = cuts.get(s.key)
        if cut is None or cut < window or (with_truth and cut + horizon > len(s.y)):
            continue
        w = s.y[cut - window:cut]
        if with_truth:
            d = s.dates[cut:cut + horizon]
            truths.append(s.y[cut:cut + horizon])
        else:
            d = future_dates(s.dates[cut - 1], data.freq, horizon)
        rows.append(w)
        cals.append(calendar(d, data.freq, holidays))
        keys.append(s.key)
        dates.append(d)
        hist.append(s.y[:cut])
    if not rows:
        return Windows(np.zeros((0, window), np.float32), np.zeros((0, horizon, len(calendar_names(data.freq, holidays))), np.float32),
                       np.zeros((0, horizon)) if with_truth else None, [], [], [])
    return Windows(np.asarray(rows, np.float32), np.asarray(cals, np.float32),
                   np.asarray(truths, np.float64) if with_truth else None, keys, dates, hist)


def training_rows(data: Data, ends: dict[str, int], window: int, horizon: int, holidays: bool):
    """As linhas do LightGBM: para cada série e cada origem antes de `ends[key]`, a janela
    dividida pela escala, o calendário do passo previsto e o passo; o alvo dividido pela escala.
    Devolve também a origem de cada linha no tempo (para separar a parada do treino)."""
    per_series = []
    total = 0
    for s in data.series:
        end = min(ends.get(s.key, len(s.y)), len(s.y))
        n_origins = end - window - 1 + 1  # origens com a janela inteira e pelo menos um passo
        if n_origins <= 0:
            continue
        per_series.append((s, end))
        total += n_origins * horizon
    stride = max(1, math.ceil(total / MAX_ROWS))
    xs, ys, order = [], [], []
    steps = np.arange(1, horizon + 1, dtype=np.float32)
    for s, end in per_series:
        y32 = s.y.astype(np.float32)
        cal_all = calendar(s.dates, data.freq, holidays)
        origins = np.arange(window, end, stride)  # o índice do primeiro valor previsto
        if len(origins) == 0:
            continue
        win = np.lib.stride_tricks.sliding_window_view(y32, window)[origins - window]  # [n, W]
        sc = scale_of(win)
        xw = (win / sc).astype(np.float32)
        for h in range(horizon):
            t = origins + h
            ok = t < end
            if not ok.any():
                continue
            feats = np.concatenate([xw[ok], cal_all[t[ok]], np.full((ok.sum(), 1), steps[h], np.float32)], axis=1)
            xs.append(feats)
            ys.append((y32[t[ok]] / sc[ok, 0]).astype(np.float32))
            order.append(origins[ok] / max(1, end))
    if not xs:
        raise ValueError(f"A série é curta demais para uma janela de {window} e um horizonte de {horizon}: "
                         "diminua a janela ou o horizonte no Avançado.")
    return np.concatenate(xs), np.concatenate(ys), np.concatenate(order)


def lgb_features(w: Windows) -> tuple[np.ndarray, np.ndarray]:
    """As linhas do LightGBM das origens de `w` ([n·H, F]) e a escala de cada origem ([n, 1])."""
    n, horizon = w.calendar.shape[0], w.calendar.shape[1]
    sc = scale_of(w.window)
    xw = (w.window / sc).astype(np.float32)
    tiled = np.repeat(xw[:, None, :], horizon, axis=1)
    steps = np.broadcast_to(np.arange(1, horizon + 1, dtype=np.float32)[None, :, None], (n, horizon, 1))
    feats = np.concatenate([tiled, w.calendar, steps], axis=2).reshape(n * horizon, -1).astype(np.float32)
    return feats, sc


def ordered(q: np.ndarray) -> np.ndarray:
    """Os quantis sem se cruzar: o de 10% nunca acima da previsão, o de 90% nunca abaixo."""
    q = q.copy()
    q[..., 0] = np.minimum(q[..., 0], q[..., 1])
    q[..., 2] = np.maximum(q[..., 2], q[..., 1])
    return q


# ---------------------------------------------------------------- os modelos


class LightGBMForecaster:
    name = "lightgbm"

    def __init__(self, cfg: dict, window: int, horizon: int, holidays: bool):
        self.cfg, self.window, self.horizon, self.holidays = cfg, window, horizon, holidays
        self.models = []
        self.best = 0
        self.history: list[dict] = []

    def fit(self, data: Data, ends: dict[str, int], live: bool = False, rounds: int | None = None) -> "LightGBMForecaster":
        import lightgbm

        x, y, when = training_rows(data, ends, self.window, self.horizon, self.holidays)
        total = int(rounds or self.cfg.get("epochs") or 500)
        lr = float(self.cfg.get("lr") or 0.05)
        patience = int(self.cfg.get("patience") or 0) if rounds is None else 0
        cut = np.quantile(when, 0.85) if rounds is None else np.inf
        tr, va = when <= cut, when > cut
        if va.sum() < 20 or tr.sum() < 20:
            tr, va = np.ones(len(y), bool), np.zeros(len(y), bool)
        every = max(1, total // 200)
        self.history = []
        self.models = []
        best_rounds = []
        for q in QUANTILES:
            model = lightgbm.LGBMRegressor(objective="quantile", alpha=q, n_estimators=total, learning_rate=lr,
                                           num_leaves=31, min_child_samples=20, random_state=SEED, verbose=-1,
                                           n_jobs=-1)
            callbacks = []
            if q == 0.5 and va.any():
                def report(env, every=every):
                    epoch = env.iteration + 1
                    if epoch % every and epoch not in (1, total):
                        return
                    losses = {r[0]: r[2] for r in env.evaluation_result_list}
                    point = {"epoch": epoch, "epochs": total, "train_loss": float(losses.get("training", 0.0)),
                             "val_loss": float(losses.get("valid", 0.0))}
                    self.history.append(point)
                    if live:
                        emit("metric", **point)
                callbacks.append(report)
            if va.any() and patience > 0:
                callbacks.append(lightgbm.early_stopping(patience, first_metric_only=True, verbose=False))
            if va.any():
                model.fit(x[tr], y[tr], eval_X=(x[tr], x[va]), eval_y=(y[tr], y[va]), eval_names=["training", "valid"],
                          callbacks=callbacks)
                best = int(getattr(model, "best_iteration_", 0) or 0) or total
            else:
                model.fit(x, y)
                best = total
            best_rounds.append(best)
        self.best = int(max(best_rounds))
        # De novo com todas as linhas e as rodadas que ficaram (o ONNX leva todas as árvores).
        for q, best in zip(QUANTILES, best_rounds):
            model = lightgbm.LGBMRegressor(objective="quantile", alpha=q, n_estimators=max(1, best), learning_rate=lr,
                                           num_leaves=31, min_child_samples=20, random_state=SEED, verbose=-1,
                                           n_jobs=-1)
            model.fit(x, y)
            self.models.append(model)
        return self

    def predict(self, w: Windows) -> np.ndarray:
        n = w.window.shape[0]
        if n == 0:
            return np.zeros((0, self.horizon, 3))
        feats, sc = lgb_features(w)
        out = np.stack([np.asarray(m.predict(feats), dtype=np.float32).reshape(n, self.horizon) for m in self.models],
                       axis=2)
        return ordered(out * sc[:, :, None]).astype(np.float64)


class NaiveForecaster:
    """Repete o último ciclo; a faixa vem dos erros relativos dele no passado, por passo."""
    name = "naive"

    def __init__(self, window: int, horizon: int, season: int):
        self.window, self.horizon, self.season = window, horizon, max(1, min(season, window))
        self.low = np.zeros(horizon, np.float32)
        self.high = np.zeros(horizon, np.float32)
        self.best = 0
        self.history: list[dict] = []

    def index(self) -> np.ndarray:
        return (self.window - self.season + (np.arange(self.horizon) % self.season)).astype(np.int64)

    def fit(self, data: Data, ends: dict[str, int], **_) -> "NaiveForecaster":
        errs = [[] for _ in range(self.horizon)]
        idx = self.index()
        for s in data.series:
            end = min(ends.get(s.key, len(s.y)), len(s.y))
            origins = np.arange(self.window, end, max(1, (end - self.window) // 200 or 1))
            for o in origins:
                w = s.y[o - self.window:o].astype(np.float32)
                sc = float(scale_of(w[None, :])[0, 0])
                for h in range(self.horizon):
                    if o + h < end:
                        errs[h].append((s.y[o + h] - w[idx[h]]) / sc)
        for h in range(self.horizon):
            e = np.asarray(errs[h] or errs[0] or [0.0])
            self.low[h], self.high[h] = np.quantile(e, 0.1), np.quantile(e, 0.9)
        return self

    def predict(self, w: Windows) -> np.ndarray:
        if w.window.shape[0] == 0:
            return np.zeros((0, self.horizon, 3))
        mid = w.window[:, self.index()].astype(np.float32)
        sc = scale_of(w.window)
        out = np.stack([mid + self.low[None, :] * sc, mid, mid + self.high[None, :] * sc], axis=2)
        return ordered(out).astype(np.float64)


class ChronosForecaster:
    """O Chronos-Bolt sem treinar: recebe os últimos `CHRONOS_CONTEXT` valores (NaN à esquerda
    quando a série é mais curta)."""
    name = "chronos"

    def __init__(self, horizon: int, device: str = "auto"):
        self.horizon = horizon
        self.device_name = device
        self.model = None
        self.device = None
        self.best = 0
        self.history: list[dict] = []

    def load(self):
        if self.model is None:
            import torch
            from chronos import ChronosBoltPipeline

            from .envinfo import pick_device

            self.device = pick_device(self.device_name)
            pipe = ChronosBoltPipeline.from_pretrained(CHRONOS_ID, device_map="cpu", torch_dtype=torch.float32)
            self.model = pipe.model.eval().to(self.device)
        return self.model

    def fit(self, *_, **__) -> "ChronosForecaster":
        self.load()
        return self

    @staticmethod
    def context(history: list[np.ndarray]) -> np.ndarray:
        out = np.full((len(history), CHRONOS_CONTEXT), np.nan, dtype=np.float32)
        for i, h in enumerate(history):
            tail = np.asarray(h[-CHRONOS_CONTEXT:], dtype=np.float32)
            out[i, CHRONOS_CONTEXT - len(tail):] = tail
        return out

    def predict(self, w: Windows) -> np.ndarray:
        return self.predict_context(self.context(w.history))

    def predict_context(self, ctx: np.ndarray) -> np.ndarray:
        import torch

        model = self.load()
        outs = []
        for start in range(0, len(ctx), 256):
            with torch.no_grad():
                q = model(context=torch.from_numpy(ctx[start:start + 256]).to(self.device)).quantile_preds
            outs.append(q[:, list(CHRONOS_QUANTILES), :self.horizon].transpose(1, 2).float().cpu().numpy())
        if not outs:
            return np.zeros((0, self.horizon, 3))
        return ordered(np.concatenate(outs)).astype(np.float64)


def chronos_ok() -> bool:
    try:
        import chronos  # noqa: F401
        import torch  # noqa: F401
    except Exception:  # noqa: BLE001
        return False
    return True


# ---------------------------------------------------------------- as métricas


def metrics(w: Windows, pred: np.ndarray, season: int) -> dict:
    """MAE, sMAPE, MASE (contra o ingênuo de um ciclo no treino) e a cobertura da faixa."""
    if w.truth is None or len(w.truth) == 0:
        return {}
    truth, mid = w.truth, pred[..., 1]
    err = np.abs(truth - mid)
    denom = np.abs(truth) + np.abs(mid)
    smape = np.where(denom > 0, 2 * err / np.where(denom > 0, denom, 1), 0.0)
    mases = []
    for i, h in enumerate(w.history):
        lag = season if len(h) > season else 1
        if len(h) <= lag:
            continue
        scale = float(np.mean(np.abs(h[lag:] - h[:-lag])))
        if scale > 0:
            mases.append(float(err[i].mean()) / scale)
    inside = (truth >= pred[..., 0]) & (truth <= pred[..., 2])
    return {"mae": float(err.mean()), "smape": float(smape.mean()),
            "mase": float(np.mean(mases)) if mases else float("nan"), "coverage": float(inside.mean())}


def merge(parts: list[dict], counts: list[int]) -> dict:
    total = sum(counts) or 1
    keys = set().union(*parts) if parts else set()
    return {k: float(np.nansum([p.get(k, np.nan) * c for p, c in zip(parts, counts)]) / total) for k in keys}


# ---------------------------------------------------------------- o ONNX


def export_lightgbm(f: LightGBMForecaster, cal_count: int, path: Path) -> None:
    """Junta os três LightGBM num ONNX: entradas `window` [lote, W] e `calendar` [lote, H, C];
    saída `forecast` [lote, H, 3]."""
    import onnx
    import onnxmltools
    from onnx import TensorProto, helper, numpy_helper
    from onnxmltools.convert.common.data_types import FloatTensorType

    W, H, C = f.window, f.horizon, cal_count
    F = W + C + 1
    nodes, inits = [], []
    ml_version = 1

    def const(name, value, dtype=np.float32):
        inits.append(numpy_helper.from_array(np.asarray(value, dtype=dtype), name))
        return name

    const("eps", [EPS])
    const("one", [1.0])
    const("steps", np.arange(1, H + 1, dtype=np.float32).reshape(1, H, 1))
    const("shape_flat", [-1, F], np.int64)
    const("hw", [H, W], np.int64)
    const("h1", [H, 1], np.int64)
    const("shape_nh1", [-1, H, 1], np.int64)
    nodes += [
        helper.make_node("Abs", ["window"], ["abs"]),
        helper.make_node("ReduceMean", ["abs"], ["mean"], axes=[1], keepdims=1),
        helper.make_node("Less", ["mean", "eps"], ["small"]),
        helper.make_node("Where", ["small", "one", "mean"], ["scale"]),
        helper.make_node("Div", ["window", "scale"], ["scaled"]),
        helper.make_node("Unsqueeze", ["scaled", "axis1"], ["scaled3"]),
        helper.make_node("Shape", ["window"], ["wshape"]),
        helper.make_node("Slice", ["wshape", "zero", "one_i"], ["batch"]),
        helper.make_node("Concat", ["batch", "hw"], ["tile_shape"], axis=0),
        helper.make_node("Expand", ["scaled3", "tile_shape"], ["tiled"]),
        helper.make_node("Concat", ["batch", "h1"], ["step_shape"], axis=0),
        helper.make_node("Expand", ["steps", "step_shape"], ["step_col"]),
        helper.make_node("Concat", ["tiled", "calendar", "step_col"], ["feats3"], axis=2),
        helper.make_node("Reshape", ["feats3", "shape_flat"], ["features"]),
        helper.make_node("Unsqueeze", ["scale", "axis1"], ["scale3"]),
    ]
    const("axis1", [1], np.int64)
    const("zero", [0], np.int64)
    const("one_i", [1], np.int64)
    outs = []
    for i, m in enumerate(f.models):
        onx = onnxmltools.convert_lightgbm(m, initial_types=[("features", FloatTensorType([None, F]))], target_opset=15)
        for imp in onx.opset_import:
            if imp.domain == "ai.onnx.ml":
                ml_version = max(ml_version, imp.version)
        prefix = f"q{i}_"
        g = onx.graph
        rename = {v.name: prefix + v.name for v in list(g.output)}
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
        out = rename[g.output[0].name]
        nodes.append(helper.make_node("Reshape", [out, "shape_nh1"], [f"q{i}_nh1"]))
        outs.append(f"q{i}_nh1")
    nodes += [
        helper.make_node("Concat", outs, ["raw"], axis=2),
        helper.make_node("Mul", ["raw", "scale3"], ["scaled_out"]),
    ]
    nodes += _ordered_nodes("scaled_out", "forecast", inits)
    graph = helper.make_graph(
        nodes, "lerdo_forecast",
        [helper.make_tensor_value_info("window", TensorProto.FLOAT, ["batch", W]),
         helper.make_tensor_value_info("calendar", TensorProto.FLOAT, ["batch", H, C])],
        [helper.make_tensor_value_info("forecast", TensorProto.FLOAT, ["batch", H, 3])], inits)
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", OPSET),
                                                    helper.make_opsetid("ai.onnx.ml", ml_version)],
                              producer_name="lerdo")
    model.ir_version = min(model.ir_version, 9)
    onnx.checker.check_model(model)
    path.parent.mkdir(parents=True, exist_ok=True)
    onnx.save(model, str(path))


def _ordered_nodes(src: str, dst: str, inits: list) -> list:
    """Os nós que fazem o `ordered` no ONNX: [lote, H, 3] → o mesmo, sem os quantis se cruzarem."""
    from onnx import helper, numpy_helper

    for name, idx in (("qi0", 0), ("qi1", 1), ("qi2", 2)):
        if not any(i.name == name for i in inits):
            inits.append(numpy_helper.from_array(np.asarray([idx], np.int64), name))
    return [
        helper.make_node("Gather", [src, "qi0"], [dst + "_lo"], axis=2),
        helper.make_node("Gather", [src, "qi1"], [dst + "_mid"], axis=2),
        helper.make_node("Gather", [src, "qi2"], [dst + "_hi"], axis=2),
        helper.make_node("Min", [dst + "_lo", dst + "_mid"], [dst + "_lo2"]),
        helper.make_node("Max", [dst + "_hi", dst + "_mid"], [dst + "_hi2"]),
        helper.make_node("Concat", [dst + "_lo2", dst + "_mid", dst + "_hi2"], [dst], axis=2),
    ]


def export_naive(f: NaiveForecaster, path: Path) -> None:
    import onnx
    from onnx import TensorProto, helper, numpy_helper

    W, H = f.window, f.horizon
    inits = [numpy_helper.from_array(f.index(), "idx"),
             numpy_helper.from_array(f.low.reshape(1, H).astype(np.float32), "low"),
             numpy_helper.from_array(f.high.reshape(1, H).astype(np.float32), "high"),
             numpy_helper.from_array(np.asarray([EPS], np.float32), "eps"),
             numpy_helper.from_array(np.asarray([1.0], np.float32), "one"),
             numpy_helper.from_array(np.asarray([2], np.int64), "axis2")]
    nodes = [
        helper.make_node("Gather", ["window", "idx"], ["mid"], axis=1),
        helper.make_node("Abs", ["window"], ["abs"]),
        helper.make_node("ReduceMean", ["abs"], ["mean"], axes=[1], keepdims=1),
        helper.make_node("Less", ["mean", "eps"], ["small"]),
        helper.make_node("Where", ["small", "one", "mean"], ["scale"]),
        helper.make_node("Mul", ["low", "scale"], ["low_s"]),
        helper.make_node("Mul", ["high", "scale"], ["high_s"]),
        helper.make_node("Add", ["mid", "low_s"], ["lo"]),
        helper.make_node("Add", ["mid", "high_s"], ["hi"]),
        helper.make_node("Unsqueeze", ["lo", "axis2"], ["lo3"]),
        helper.make_node("Unsqueeze", ["mid", "axis2"], ["mid3"]),
        helper.make_node("Unsqueeze", ["hi", "axis2"], ["hi3"]),
        helper.make_node("Concat", ["lo3", "mid3", "hi3"], ["raw"], axis=2),
    ]
    nodes += _ordered_nodes("raw", "forecast", inits)
    graph = helper.make_graph(nodes, "lerdo_naive",
                              [helper.make_tensor_value_info("window", TensorProto.FLOAT, ["batch", W])],
                              [helper.make_tensor_value_info("forecast", TensorProto.FLOAT, ["batch", H, 3])], inits)
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", OPSET)], producer_name="lerdo")
    model.ir_version = min(model.ir_version, 9)
    onnx.checker.check_model(model)
    path.parent.mkdir(parents=True, exist_ok=True)
    onnx.save(model, str(path))


def export_chronos(f: ChronosForecaster, path: Path) -> None:
    """O Chronos-Bolt em ONNX: entrada `context` [lote, 512] (NaN à esquerda), saída `forecast`
    [lote, H, 3]. O T5 precisa da atenção "eager" e o `nanmean` (que o ONNX não tem) vira a soma
    sem os vazios dividida pela contagem, só durante a exportação."""
    import torch

    model = f.load().to("cpu")
    horizon = f.horizon
    configs = {id(c): c for c in (getattr(m, "config", None) for m in model.modules()) if c is not None}
    before = {k: getattr(c, "_attn_implementation", None) for k, c in configs.items()}
    for c in configs.values():
        c._attn_implementation = "eager"

    class Wrap(torch.nn.Module):
        def __init__(self, m):
            super().__init__()
            self.m = m

        def forward(self, context):
            q = self.m(context=context).quantile_preds[:, list(CHRONOS_QUANTILES), :horizon].transpose(1, 2)
            lo = torch.minimum(q[..., 0:1], q[..., 1:2])
            hi = torch.maximum(q[..., 2:3], q[..., 1:2])
            return torch.cat([lo, q[..., 1:2], hi], dim=2)

    def nanmean(x, dim=None, keepdim=False, **_):
        ok = ~torch.isnan(x)
        total = torch.where(ok, x, torch.zeros_like(x)).sum(dim=dim, keepdim=keepdim)
        return total / ok.to(x.dtype).sum(dim=dim, keepdim=keepdim)

    example = torch.full((2, CHRONOS_CONTEXT), float("nan"))
    example[:, -64:] = torch.linspace(1, 2, 64)
    old_fn, old_method = torch.nanmean, torch.Tensor.nanmean
    torch.nanmean = nanmean
    torch.Tensor.nanmean = lambda self, dim=None, keepdim=False, **kw: nanmean(self, dim, keepdim)
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        torch.onnx.export(Wrap(model).eval(), (example,), str(path), input_names=["context"], output_names=["forecast"],
                          dynamic_shapes=({0: torch.export.Dim("batch", min=1, max=4096)},), opset_version=18,
                          external_data=False, verbose=False)
    finally:
        torch.nanmean, torch.Tensor.nanmean = old_fn, old_method
        model.to(f.device)
        for k, c in configs.items():
            c._attn_implementation = before[k]


def onnx_feeds(meta: dict, w: Windows) -> dict[str, np.ndarray]:
    if meta["model"] == "chronos":
        return {"context": ChronosForecaster.context(w.history)}
    feeds = {"window": w.window.astype(np.float32)}
    if meta["model"] == "lightgbm":
        feeds["calendar"] = w.calendar.astype(np.float32)
    return feeds


def run_onnx(path: Path, feeds: dict[str, np.ndarray]) -> np.ndarray:
    import onnxruntime as ort

    session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    n = len(next(iter(feeds.values())))
    outs = []
    for start in range(0, n, 512):
        part = {k: v[start:start + 512] for k, v in feeds.items()}
        outs.append(session.run(["forecast"], part)[0])
    return np.concatenate(outs).astype(np.float64) if outs else np.zeros((0, 0, 3))


def check_equal(path: Path, meta: dict, w: Windows, expected: np.ndarray) -> dict:
    got = run_onnx(path, onnx_feeds(meta, w))
    if got.shape != expected.shape:
        raise RuntimeError(f"O ONNX devolveu {got.shape}, o Python {expected.shape}.")
    scale = np.maximum(np.abs(expected).max(axis=(1, 2), keepdims=True), 1.0)
    diff = float((np.abs(got - expected) / scale).max()) if got.size else 0.0
    # O Chronos roda em float32 noutra ordem de contas (e talvez na GPU): uma folga maior.
    tolerance = 1e-2 if meta["model"] == "chronos" else 1e-4
    if diff > tolerance:
        raise RuntimeError(f"O ONNX não responde igual ao Python (diferença relativa {diff:.2e}).")
    return {"rows": int(len(expected)), "max_relative_diff": diff}


# ---------------------------------------------------------------- o treino


def settings(data: Data, cfg: dict) -> tuple[int, int, int, int]:
    """O horizonte, a janela, o ciclo e as validações, ajustados ao tamanho das séries."""
    horizon = max(1, int(cfg.get("fc_horizon") or 7))
    season = int(cfg.get("fc_season") or 0) or data.freq.season
    longest = max(len(s.y) for s in data.series)
    backtests = max(1, int(cfg.get("fc_backtests") or 3))
    window = int(cfg.get("fc_window") or 0) or max(4 * horizon, 2 * season)
    window = max(2, min(window, MAX_WINDOW))
    need = lambda w, k: w + horizon * (k + 1)  # noqa: E731 - a janela, as validações e um horizonte para treinar
    while backtests > 1 and need(window, backtests) > longest:
        backtests -= 1
    while window > max(2, season) and need(window, backtests) > longest:
        window = max(max(2, season), window // 2)
    if need(window, backtests) > longest:
        raise ValueError(f"A série mais longa tem {tabdata_n(longest)} {data.freq.plural}: é pouco para prever "
                         f"{horizon} à frente. Diminua o horizonte no Avançado.")
    season = max(1, min(season, window))
    return horizon, window, season, backtests


def make(kind: str, cfg: dict, window: int, horizon: int, season: int, holidays: bool):
    if kind == "lightgbm":
        return LightGBMForecaster(cfg, window, horizon, holidays)
    if kind == "naive":
        return NaiveForecaster(window, horizon, season)
    return ChronosForecaster(horizon, cfg.get("device") or "auto")


def backtest(kind: str, data: Data, cfg: dict, window: int, horizon: int, season: int, backtests: int,
             holidays: bool, live: bool) -> tuple[dict, object, Windows, np.ndarray]:
    """Treina e prevê em cada um dos fins; devolve as métricas juntas, o último modelo, as janelas
    e a previsão da última validação (a mais recente)."""
    parts, counts = [], []
    last = None
    for k in range(backtests, 0, -1):
        cuts = {s.key: len(s.y) - k * horizon for s in data.series}
        model = make(kind, cfg, window, horizon, season, holidays)
        model.fit(data, cuts, live=live and k == 1)
        w = windows_at(data, cuts, window, horizon, holidays)
        if len(w.key) == 0:
            continue
        pred = model.predict(w)
        parts.append(metrics(w, pred, season))
        counts.append(len(w.key))
        last = (model, w, pred)
    if last is None:
        raise ValueError("Nenhuma série tem tamanho para a validação no fim: diminua o horizonte ou a janela.")
    return merge(parts, counts), *last


def run(job: dict) -> None:
    cfg = job.get("train") or {}
    out_dir = Path(job["out_dir"])
    out_dir.mkdir(parents=True, exist_ok=True)
    onnx_path = Path(job["onnx_path"])

    emit("stage", stage="prepare", message="Lendo a série")
    data = load(job["data"], cfg)
    for note in data.notes:
        emit("stage", stage="prepare", message=note)
    holidays = (cfg.get("fc_holidays") or "br") == "br"
    horizon, window, season, backtests = settings(data, cfg)
    points = sum(len(s.y) for s in data.series)
    many = f"{len(data.series)} séries" if len(data.series) > 1 else "uma série"
    emit("dataset", classes=[], train=int(points - len(data.series) * horizon * backtests),
         val=int(len(data.series) * horizon * backtests), series=len(data.series), points=int(points),
         frequency=data.freq.label, horizon=horizon, window=window, season=season, columns=[data.value_column],
         problem="forecast", target=data.value_column)
    emit("stage", stage="prepare",
         message=f"Prever \"{data.value_column}\" {horizon} {data.freq.plural if horizon > 1 else data.freq.label} à frente: "
                 f"{many}, {tabdata_n(points)} valores, um por {data.freq.label}; o modelo olha os últimos {window} "
                 f"e o ciclo é de {season}. A validação é o fim da série, {backtests} "
                 f"{'vezes' if backtests > 1 else 'vez'}")

    choice = cfg.get("model") or "lightgbm"
    if choice not in MODELS and choice != "auto":
        raise ValueError(f"Modelo desconhecido: {choice!r}")
    candidates = list(MODELS) if choice == "auto" else [choice]
    if "chronos" in candidates:
        problem = ("o Chronos prevê no máximo 64 passos" if horizon > CHRONOS_MAX_HORIZON
                   else "falta o Chronos no Python do Lerdo (Ambiente → Preparar)" if not chronos_ok() else "")
        if problem:
            if choice == "chronos":
                raise ValueError(f"Não dá para usar o Chronos-Bolt: {problem}.")
            candidates.remove("chronos")
            emit("stage", stage="train", message=f"Sem o Chronos-Bolt: {problem}")

    results = []
    for kind in candidates:
        label = model_label(kind)
        emit("stage", stage="train", message=f"Treinando: {label}" + (
            f" ({len(results) + 1} de {len(candidates)})" if len(candidates) > 1 else ""))
        if kind == "chronos":
            emit("stage", stage="train", message="Carregando o Chronos-Bolt (na primeira vez, baixa uns 200 MB)")
        started = time.monotonic()
        s, model, w, pred = backtest(kind, data, cfg, window, horizon, season, backtests, holidays,
                                     live=len(candidates) == 1)
        seconds = time.monotonic() - started
        results.append((kind, s, model, w, pred, seconds))
        emit("stage", stage="train", message=f"{label}: {score_text(s)} ({f'{seconds:.1f}'.replace('.', ',')} s)")
    kind, best_scores, _, w_last, pred_last, _ = min(
        results, key=lambda r: (r[1].get("mase") if np.isfinite(r[1].get("mase", np.nan)) else np.inf))
    if len(results) > 1:
        emit("stage", stage="train", message=f"O melhor no fim da série: {model_label(kind)}")
    if kind != "lightgbm" or len(results) > 1:
        for r in results:
            if r[0] == kind:
                for point in r[2].history:
                    emit("metric", **point)

    emit("stage", stage="export", message="Treinando de novo com a série inteira")
    final = make(kind, cfg, window, horizon, season, holidays)
    rounds = getattr(next(r[2] for r in results if r[0] == kind), "best", 0) or None
    if kind == "lightgbm":
        final.fit(data, {s.key: len(s.y) for s in data.series}, rounds=rounds)
    else:
        final.fit(data, {s.key: len(s.y) for s in data.series})
    ends = {s.key: len(s.y) for s in data.series}
    future_w = windows_at(data, ends, window, horizon, holidays, with_truth=False)
    future = final.predict(future_w)

    emit("stage", stage="export", message="Gerando o ONNX")
    cal_names = calendar_names(data.freq, holidays)
    if kind == "lightgbm":
        export_lightgbm(final, len(cal_names), onnx_path)
    elif kind == "naive":
        export_naive(final, onnx_path)
    else:
        export_chronos(final, onnx_path)
    meta_model = {"model": kind}
    emit("stage", stage="verify", message="Conferindo o ONNX na última validação e no futuro")
    check_w = windows_at(data, ends, window, horizon, holidays, with_truth=False)
    check = check_equal(onnx_path, meta_model, check_w, final.predict(check_w))

    metadata = {
        "lerdo": 1,
        "task": "forecast",
        "model": kind,
        "date_column": data.date_column,
        "value_column": data.value_column,
        "series_column": data.series_column,
        "frequency": {"alias": data.freq.alias, "label": data.freq.label, "kind": data.freq.kind},
        "horizon": horizon,
        "window": CHRONOS_CONTEXT if kind == "chronos" else window,
        "season": season,
        "holidays": "br" if holidays else "none",
        "quantiles": list(QUANTILES),
        "calendar": cal_names if kind == "lightgbm" else [],
        "inputs": inputs_doc(kind, window, horizon, cal_names),
        "outputs": {"forecast": f"[lote, {horizon}, 3]: os quantis 10%, 50% (a previsão) e 90% de cada passo"},
        "series": [{"key": s.key, "last": s.dates[-1].isoformat(), "points": int(len(s.y))} for s in data.series][:1000],
        "backtests": backtests,
        "fill": cfg.get("fc_fill") or "ffill",
        "aggregate": cfg.get("fc_aggregate") or "sum",
        "fingerprint": data.fingerprint,
        "check": check,
        "candidates": [{"model": r[0], "seconds": r[5], **r[1]} for r in results],
        "rounds": int(getattr(final, "best", 0) or 0),
        **best_scores,
    }
    meta_path = onnx_path.with_suffix(".json")
    meta_path.write_text(json.dumps(_finite(metadata), indent=2, ensure_ascii=False), encoding="utf-8")
    # O resultado (o MASE do backtest) vai no meta.json do treino: o Comparar lê dali, já que
    # a régua e o Chronos não têm rodadas.
    (out_dir / "meta.json").write_text(json.dumps(_finite({"task": "forecast", "model": kind, "target": data.value_column,
                                                           "scores": best_scores}), ensure_ascii=False), encoding="utf-8")
    chart = chart_data(data, w_last, pred_last, future_w, future, horizon, season)
    (out_dir / FORECAST_FILE).write_text(json.dumps(_finite(chart), ensure_ascii=False), encoding="utf-8")
    emit("done", onnx=str(onnx_path), metadata=str(meta_path), warning=warning(best_scores), model=kind, **best_scores)


def inputs_doc(kind: str, window: int, horizon: int, cal_names: list[str]) -> dict:
    if kind == "chronos":
        return {"context": f"[lote, {CHRONOS_CONTEXT}]: os últimos valores da série, do mais antigo ao mais recente; "
                           "a série mais curta vem com NaN à esquerda"}
    doc = {"window": f"[lote, {window}]: os últimos {window} valores da série, do mais antigo ao mais recente"}
    if kind == "lightgbm":
        doc["calendar"] = (f"[lote, {horizon}, {len(cal_names)}]: para cada data prevista, " + ", ".join(cal_names)
                           + " (dia da semana: 0 é segunda; feriado: 1 ou 0)")
    return doc


def chart_data(data: Data, w_val: Windows, pred_val: np.ndarray, w_future: Windows, future: np.ndarray,
               horizon: int, season: int) -> dict:
    """O fim de cada série, a última validação e o futuro (as maiores séries primeiro)."""
    order = sorted(data.series, key=lambda s: -float(np.abs(s.y).sum()))[:CHART_SERIES]
    keep = max(5 * horizon, 3 * season, 60)
    val_at = {k: i for i, k in enumerate(w_val.key)}
    fut_at = {k: i for i, k in enumerate(w_future.key)}
    out = []
    for s in order:
        item = {"key": s.key, "dates": [d.isoformat() for d in s.dates[-keep:]], "values": s.y[-keep:].tolist()}
        if s.key in val_at:
            i = val_at[s.key]
            item["validation"] = {"dates": [d.isoformat() for d in w_val.dates[i]], "low": pred_val[i, :, 0].tolist(),
                                  "mid": pred_val[i, :, 1].tolist(), "high": pred_val[i, :, 2].tolist(),
                                  **metrics(Windows(w_val.window[i:i + 1], w_val.calendar[i:i + 1], w_val.truth[i:i + 1],
                                                    [s.key], [w_val.dates[i]], [w_val.history[i]]),
                                            pred_val[i:i + 1], season)}
        if s.key in fut_at:
            i = fut_at[s.key]
            item["future"] = {"dates": [d.isoformat() for d in w_future.dates[i]], "low": future[i, :, 0].tolist(),
                              "mid": future[i, :, 1].tolist(), "high": future[i, :, 2].tolist()}
        out.append(item)
    return {"series": out, "frequency": data.freq.label, "horizon": horizon, "total_series": len(data.series)}


def model_label(kind: str) -> str:
    return {"lightgbm": "LightGBM", "chronos": "Chronos-Bolt", "naive": "ingênuo sazonal"}.get(kind, kind)


def score_text(s: dict) -> str:
    def num(v, d=3):
        return f"{v:.{d}f}".replace(".", ",") if v is not None and np.isfinite(v) else "—"

    return (f"MASE {num(s.get('mase'))}, erro médio {num(s.get('mae'))}, sMAPE {num(100 * s.get('smape', np.nan), 1)}%, "
            f"faixa cobre {num(100 * s.get('coverage', np.nan), 0)}%")


def warning(s: dict) -> str:
    mase = s.get("mase")
    if mase is not None and np.isfinite(mase) and mase >= 1:
        return ("O modelo não ganhou da régua (repetir o último ciclo): o MASE ficou em "
                f"{mase:.2f}".replace(".", ",") + ". A série pode ter pouco padrão, ou o ciclo está errado no Avançado.")
    return ""


def _finite(value):
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, dict):
        return {k: _finite(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_finite(v) for v in value]
    if isinstance(value, np.generic):
        return _finite(value.item())
    return value


# ---------------------------------------------------------------- prever (o Testar e o MCP)


def predict(job: dict) -> dict:
    """Prevê o horizonte depois do fim de cada série de uma tabela, pelo ONNX.

    O job: `onnx`, `source` (a tabela; as colunas são as do treino) e `save` (opcional: o CSV com a
    série, a data, a faixa e a previsão). Devolve o mesmo formato do `forecast.json` (o fim de cada
    série e o futuro)."""
    onnx_path = Path(job["onnx"])
    meta = json.loads(onnx_path.with_suffix(".json").read_text(encoding="utf-8"))
    if meta.get("task") != "forecast":
        raise ValueError("Este ONNX não é de uma série no tempo.")
    f = meta["frequency"]
    freq = Frequency(f["alias"], f["label"], f["label"], int(meta.get("season") or 1), f["kind"])
    data_job = {"source": job["source"], "date_column": meta["date_column"], "value_column": meta["value_column"],
                "series_column": meta.get("series_column")}
    data = load(data_job, {"fc_fill": meta.get("fill"), "fc_aggregate": meta.get("aggregate")}, freq=freq)
    horizon = int(meta["horizon"])
    holidays = meta.get("holidays") == "br"
    window = int(meta["window"])
    ends = {s.key: len(s.y) for s in data.series}
    if meta["model"] == "chronos":
        w = windows_at(data, ends, 1, horizon, holidays, with_truth=False)
    else:
        w = windows_at(data, ends, window, horizon, holidays, with_truth=False)
    skipped = len(data.series) - len(w.key)
    out = run_onnx(onnx_path, onnx_feeds(meta, w)) if w.key else np.zeros((0, horizon, 3))
    chart = chart_data(data, Windows(np.zeros((0, 1)), np.zeros((0, horizon, 0)), np.zeros((0, horizon)), [], [], []),
                       np.zeros((0, horizon, 3)), w, out, horizon, int(meta.get("season") or 1))
    chart["skipped"] = skipped
    chart["window"] = window
    if job.get("save"):
        rows = []
        for i, key in enumerate(w.key):
            for j, d in enumerate(w.dates[i]):
                rows.append({"série": key, "data": d, "previsão": out[i, j, 1], "faixa de baixo (10%)": out[i, j, 0],
                             "faixa de cima (90%)": out[i, j, 2]})
        table = pd.DataFrame(rows)
        if not meta.get("series_column"):
            table = table.drop(columns=["série"], errors="ignore")
        save = Path(job["save"])
        save.parent.mkdir(parents=True, exist_ok=True)
        table.to_csv(save, index=False, encoding="utf-8-sig")
        chart["saved"] = str(save)
    return _finite(chart)


def run_predict(job: dict) -> None:
    emit("forecast_predictions", **predict(job))
