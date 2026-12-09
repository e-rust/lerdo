"""A Série no tempo (`forecast`): ganhar da régua, a faixa, o ONNX igual e o prever.

Rodar na pasta do Lerdo, com o Python do ambiente de treino:

    runtime\\python\\runtime\\python.exe -m pytest trainer\\tests -q

O teste do Chronos-Bolt precisa do modelo no cache do Hugging Face (o Lerdo baixa no primeiro
treino); sem ele, o teste é pulado.
"""

import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

TRAINER = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TRAINER))

from lerdo_trainer import forecast  # noqa: E402


def lojas(dias: int = 400, seed: int = 0) -> pd.DataFrame:
    """Três lojas por dia, com tendência, ciclo da semana (o domingo fraco) e ruído; níveis bem
    diferentes, para o modelo único precisar da escala. Vem com buracos e uma data repetida."""
    rng = np.random.default_rng(seed)
    datas = pd.date_range("2023-01-01", periods=dias, freq="D")
    semana = np.array([1.0, 1.1, 1.15, 1.2, 1.4, 1.6, 0.5])[datas.day_of_week]
    linhas = []
    for loja, nivel in (("centro", 1000.0), ("bairro", 120.0), ("shopping", 5000.0)):
        tendencia = nivel * (1 + np.arange(dias) / dias)
        valor = tendencia * semana * (1 + rng.normal(scale=0.01, size=dias))
        for d, v in zip(datas, valor):
            linhas.append({"data": d.strftime("%d/%m/%Y"), "loja": loja, "vendas": round(float(v), 2)})
    df = pd.DataFrame(linhas)
    df = df.drop(index=[10, 11, 500]).reset_index(drop=True)  # buracos
    extra = df.iloc[[20]].copy()
    extra["vendas"] = 1.0
    return pd.concat([df, extra], ignore_index=True)  # uma data repetida (soma)


def mensal(meses: int = 144, seed: int = 1) -> pd.DataFrame:
    """Uma série mensal com ciclo de 12, a data em "aaaamm"."""
    rng = np.random.default_rng(seed)
    datas = pd.date_range("2010-01-01", periods=meses, freq="MS")
    valor = 100 + np.arange(meses) * 2 + 30 * np.sin(2 * np.pi * datas.month / 12) + rng.normal(scale=3, size=meses)
    return pd.DataFrame({"mes": datas.strftime("%Y%m"), "passageiros": valor.round(1)})


def treinar(tmp_path, df, data, valor, serie="", formatos=None, **train):
    tmp_path.mkdir(parents=True, exist_ok=True)
    csv = tmp_path / "serie.csv"
    df.to_csv(csv, index=False)
    source = {"path": str(csv)}
    if formatos:
        source["date_formats"] = formatos
    job = {
        "task": "forecast",
        "out_dir": str(tmp_path / "run"),
        "onnx_path": str(tmp_path / "modelo.onnx"),
        "data": {"source": source, "date_column": data, "value_column": valor, "series_column": serie},
        "train": {"model": "lightgbm", "epochs": 300, "lr": 0.05, "patience": 30, "device": "cpu",
                  "fc_horizon": 14, "fc_backtests": 2, **train},
    }
    eventos = []
    original = forecast.emit
    forecast.emit = lambda kind, **d: eventos.append({"type": kind, **d})
    try:
        forecast.run(job)
    finally:
        forecast.emit = original
    fim = [e for e in eventos if e["type"] == "done"]
    assert fim, eventos
    meta = json.loads((tmp_path / "modelo.json").read_text(encoding="utf-8"))
    return fim[-1], meta, eventos, csv


def test_intervalo_e_calendario():
    dias = [pd.DatetimeIndex(pd.date_range("2024-01-01", periods=30, freq="D"))]
    assert forecast.infer_frequency(dias).season == 7
    horas = [pd.DatetimeIndex(pd.date_range("2024-01-01", periods=30, freq="h"))]
    assert forecast.infer_frequency(horas).kind == "hour"
    meses = [pd.DatetimeIndex(pd.date_range("2024-01-01", periods=30, freq="MS"))]
    assert forecast.infer_frequency(meses).season == 12
    quinze = [pd.DatetimeIndex(pd.date_range("2024-01-01", periods=30, freq="15min"))]
    assert forecast.infer_frequency(quinze).season == 96
    assert forecast.easter(2024) == pd.Timestamp(2024, 3, 31)
    feriados = forecast.holidays_br([2024])
    assert pd.Timestamp(2024, 2, 13) in feriados  # o Carnaval
    assert pd.Timestamp(2024, 11, 20) in feriados
    dia = forecast.infer_frequency(dias)
    cal = forecast.calendar(pd.DatetimeIndex(["2024-12-25", "2024-12-26"]), dia, True)
    assert forecast.calendar_names(dia, True) == ["dia_da_semana", "dia_do_mes", "mes", "feriado"]
    assert cal[:, 3].tolist() == [1.0, 0.0]


@pytest.mark.parametrize("modelo", ["lightgbm", "naive"])
def test_varias_lojas(tmp_path, modelo):
    fim, meta, eventos, _ = treinar(tmp_path, lojas(), "data", "vendas", "loja", model=modelo)
    assert meta["model"] == modelo and meta["horizon"] == 14
    assert meta["frequency"]["label"] == "dia" and meta["season"] == 7
    assert len(meta["series"]) == 3
    notas = " ".join(e.get("message", "") for e in eventos if e["type"] == "stage")
    assert "preenchidos" in notas and "mesmo dia" in notas
    assert meta["check"]["max_relative_diff"] < 1e-4
    assert 0.5 <= fim["coverage"] <= 1.0
    if modelo == "lightgbm":
        assert fim["mase"] < 1.0, fim  # ganha do ingênuo de um ciclo no treino
        regua, *_ = treinar(tmp_path / "regua", lojas(), "data", "vendas", "loja", model="naive")
        assert fim["mase"] < regua["mase"]  # e do ingênuo na mesma validação
        assert any(e["type"] == "metric" for e in eventos)
        assert meta["calendar"] == ["dia_da_semana", "dia_do_mes", "mes", "feriado"]
    grafico = json.loads((tmp_path / "run" / forecast.FORECAST_FILE).read_text(encoding="utf-8"))
    assert grafico["series"][0]["key"] == "shopping"  # a maior primeiro
    assert len(grafico["series"][0]["future"]["mid"]) == 14
    assert len(grafico["series"][0]["validation"]["mid"]) == 14


def test_automatico_e_mensal_com_formato(tmp_path):
    fim, meta, eventos, csv = treinar(tmp_path, mensal(), "mes", "passageiros", formatos={"mes": "aaaamm"},
                                      model="auto", fc_horizon=12, fc_backtests=3, fc_holidays="none")
    assert meta["frequency"]["kind"] == "month" and meta["season"] == 12
    assert fim["mase"] < 1.0, fim
    modelos = {c["model"] for c in meta["candidates"]}
    assert {"lightgbm", "naive"} <= modelos
    assert meta["model"] == min(meta["candidates"], key=lambda c: c["mase"])["model"]

    res = forecast.predict({"onnx": str(tmp_path / "modelo.onnx"),
                            "source": {"path": str(csv), "date_formats": {"mes": "aaaamm"}},
                            "save": str(tmp_path / "previsto.csv")})
    futuro = res["series"][0]["future"]
    assert futuro["dates"][0].startswith("2022-01-01")  # o mês depois do último (dez/2021)
    assert len(futuro["mid"]) == 12
    salvo = pd.read_csv(tmp_path / "previsto.csv")
    assert len(salvo) == 12 and "previsão" in salvo.columns


def test_serie_curta_demais(tmp_path):
    df = mensal(20)
    with pytest.raises(ValueError, match="Diminua o horizonte"):
        treinar(tmp_path, df, "mes", "passageiros", formatos={"mes": "aaaamm"}, fc_horizon=12, fc_backtests=1)


def _chronos_no_cache() -> bool:
    try:
        from huggingface_hub import try_to_load_from_cache

        return isinstance(try_to_load_from_cache(forecast.CHRONOS_ID, "config.json"), str)
    except Exception:  # noqa: BLE001
        return False


@pytest.mark.skipif(not (forecast.chronos_ok() and _chronos_no_cache()), reason="sem o Chronos-Bolt no cache")
def test_chronos_sem_treinar(tmp_path):
    fim, meta, _, csv = treinar(tmp_path, lojas(200), "data", "vendas", "loja", model="chronos", fc_backtests=1)
    assert meta["model"] == "chronos" and meta["window"] == forecast.CHRONOS_CONTEXT
    # Sem treinar, ele segue o ciclo da semana (erro de uns 5%), mas numa série tão regular o
    # ingênuo ganha dele: é por isso que o Automático compara os três.
    assert fim["smape"] < 0.1 and fim["coverage"] >= 0.5, fim
    assert meta["check"]["max_relative_diff"] < 1e-2
    res = forecast.predict({"onnx": str(tmp_path / "modelo.onnx"), "source": {"path": str(csv)}})
    assert len(res["series"]) == 3 and len(res["series"][0]["future"]["mid"]) == 14


def test_comando_train_e_predict(tmp_path):
    df = mensal(120)
    csv = tmp_path / "m.csv"
    df.to_csv(csv, index=False)
    job = {"task": "forecast", "out_dir": str(tmp_path / "run"), "onnx_path": str(tmp_path / "m.onnx"),
           "data": {"source": {"path": str(csv), "date_formats": {"mes": "aaaamm"}}, "date_column": "mes",
                    "value_column": "passageiros"},
           "train": {"model": "naive", "fc_horizon": 6}}
    (tmp_path / "job.json").write_text(json.dumps(job), encoding="utf-8")

    def eventos(*args):
        saida = subprocess.run([sys.executable, "-m", "lerdo_trainer", *args], cwd=TRAINER, capture_output=True,
                               text=True, encoding="utf-8", timeout=300)
        lidos = [json.loads(l[len("@@lerdo "):]) for l in saida.stdout.splitlines() if l.startswith("@@lerdo ")]
        assert lidos, saida.stderr
        return lidos

    fim = eventos("train", "--job", str(tmp_path / "job.json"))[-1]
    assert fim["type"] == "done", fim
    (tmp_path / "p.json").write_text(json.dumps({"onnx": str(tmp_path / "m.onnx"),
                                                 "source": job["data"]["source"]}), encoding="utf-8")
    res = eventos("predict", "--job", str(tmp_path / "p.json"))[-1]
    assert res["type"] == "forecast_predictions", res
    assert len(res["series"][0]["future"]["mid"]) == 6
