"""As colunas calculadas e os filtros (`tabdata.add_derived`, `apply_filters`) no treino e na previsão.

Rodar na pasta do Lerdo, com o Python do ambiente de treino:

    runtime\\python\\runtime\\python.exe -m pytest trainer\\tests -q
"""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

TRAINER = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TRAINER))

from lerdo_trainer import tabdata, tabular  # noqa: E402


def tabela() -> pd.DataFrame:
    return pd.DataFrame({
        "data": ["31/12/2023", "01/01/2024", "06/01/2024", "15/03/2024 14:30", "texto"],
        "preco": ["10,5", "20", "30", "", "40"],
        "valor total": [100, 200, 300, 400, 500],
        "loja": ["A", "B", "A", "teste", "B"],
        "fim": ["2024-01-10", "2024-01-11", "2024-01-16", "2024-03-20", "2024-01-01"],
    })


def test_partes_da_data():
    df = tabela()
    parts = ["year", "quarter", "month", "week", "day", "weekday", "weekend", "hour"]
    erros = tabdata.add_derived(df, [{"column": "data", "part": p} for p in parts])
    assert not erros
    assert list(df["data_ano"][:3]) == [2023, 2024, 2024]
    assert list(df["data_mes"][:3]) == [12, 1, 1]
    assert list(df["data_dia"][:3]) == [31, 1, 6]
    assert list(df["data_trimestre"][:4]) == [4, 1, 1, 1]
    # 31/12/2023 é domingo; 01/01/2024, segunda; 06/01/2024, sábado.
    assert list(df["data_dia_semana"][:3]) == ["domingo", "segunda", "sábado"]
    assert list(df["data_fim_de_semana"][:3]) == ["sim", "não", "sim"]
    assert df["data_hora"][3] == 14
    # O valor que não é data fica vazio.
    assert pd.isna(df["data_ano"][4]) and df["data_dia_semana"][4] == ""
    assert str(df["data_mes"][0]) == "12"  # inteiro: a prévia não mostra "12.0"


def test_conta_com_as_colunas():
    df = tabela()
    tabdata.add_derived(df, [
        {"name": "por_mil", "formula": "[valor total] / preco"},
        {"name": "log", "formula": "round(log(`x`), 2)".replace("`x`", "[valor total]")},
        {"name": "dias", "formula": "fim - data"},
        {"name": "dobro", "formula": "por_mil * 2"},  # usa a anterior
    ])
    assert df["por_mil"][0] == pytest.approx(100 / 10.5)
    assert np.isnan(df["por_mil"][3])  # o preço vazio
    assert df["log"][0] == pytest.approx(4.61)
    assert df["dias"][0] == pytest.approx(10)
    assert df["dobro"][1] == pytest.approx(20)


@pytest.mark.parametrize("formula, erro", [
    ("preco +", "bem escrita"),
    ("nao_existe * 2", "não tem a coluna"),
    ("__import__('os')", "não conheço a função"),
    ("preco.real", "só aceita"),
    ("loja * 2", "com texto, a conta só junta"),
    ("2 + 3", "não usa nenhuma coluna"),
    ("data + 1", "subtrai"),
])
def test_conta_recusa(formula, erro):
    df = tabela()
    with pytest.raises(ValueError, match=erro):
        tabdata.add_derived(df, [{"name": "x", "formula": formula}])
    # Na aba Dados, o erro volta sem parar a leitura.
    df = tabela()
    erros = tabdata.add_derived(df, [{"name": "x", "formula": formula}], strict=False)
    assert erro in erros["x"] and "x" not in df.columns


def test_filtros():
    df = tabela()
    filtros = [
        {"column": "loja", "op": "=", "value": "teste"},
        {"column": "preco", "op": "empty"},
        {"column": "valor total", "op": ">", "value": "450"},
        {"column": "data", "op": "<", "value": "01/01/2024"},
    ]
    out, info = tabdata.apply_filters(df, filtros)
    assert info["before"] == 5 and info["after"] == 2
    assert info["removed"] == [1, 1, 1, 1]
    assert list(out["valor total"]) == [200, 300]
    # ≠ deixa só um valor; contém ignora maiúsculas.
    out, _ = tabdata.apply_filters(df, [{"column": "loja", "op": "!=", "value": "A"}])
    assert list(out["loja"]) == ["A", "A"]
    out, _ = tabdata.apply_filters(df, [{"column": "loja", "op": "contains", "value": "TES"}])
    assert len(out) == 4
    # Número com vírgula.
    out, _ = tabdata.apply_filters(df, [{"column": "preco", "op": ">=", "value": "20,0"}])
    assert list(out["preco"]) == ["10,5", ""]
    with pytest.raises(ValueError, match="não é número nem data"):
        tabdata.apply_filters(df, [{"column": "loja", "op": ">", "value": "B"}])


def test_read_table_aplica_e_inspect_mostra(tmp_path):
    csv = tmp_path / "t.csv"
    tabela().to_csv(csv, index=False)
    source = {
        "path": str(csv),
        "derived": [{"column": "data", "part": "month"}, {"name": "ruim", "formula": "preco +"}],
        "filters": [{"column": "loja", "op": "=", "value": "teste"}, {"column": "nada", "op": "empty"}],
    }
    with pytest.raises(ValueError):
        tabdata.read_table(source)
    info = tabdata.inspect({"source": source})
    assert "data_mes" in info["columns"] and info["derived"] == ["data_mes"]
    assert "ruim" in info["derived_errors"]
    assert info["filtered"]["before"] == 5 and info["filtered"]["after"] == 4
    assert "0" not in info["filtered"]["errors"] and "1" in info["filtered"]["errors"]


def test_treino_e_previsao_com_coluna_calculada(tmp_path):
    # A classe depende só do dia da semana; as linhas de teste (loja "x") saem pelo filtro.
    n = 500
    datas = pd.date_range("2024-01-01", periods=n, freq="D")
    df = pd.DataFrame({"quando": datas.strftime("%d/%m/%Y"), "loja": np.where(np.arange(n) % 50 == 0, "x", "a")})
    df["cheio"] = np.where(datas.day_of_week >= 5, "sim", "não")
    df.loc[df["loja"] == "x", "cheio"] = "sim"
    csv = tmp_path / "dados.csv"
    df.to_csv(csv, index=False)
    source = {"path": str(csv), "date_formats": {"quando": "dd/mm/aaaa"},
              "derived": [{"column": "quando", "part": "weekday"}],
              "filters": [{"column": "loja", "op": "=", "value": "x"}]}
    job = {
        "out_dir": str(tmp_path / "out"),
        "onnx_path": str(tmp_path / "modelo.onnx"),
        "data": {"source": source, "target": "cheio", "kinds": {}, "ignored": ["loja"]},
        "train": {"model": "lightgbm", "epochs": 100, "lr": 0.1, "patience": 20, "batch_size": 128,
                  "device": "cpu", "tab_split": "random", "tab_cv": False, "tab_balance": "auto",
                  "tab_impute": "median", "tab_rare": 0.01},
    }
    eventos = []
    original = tabular.emit
    tabular.emit = lambda kind, **data: eventos.append({"type": kind, **data})
    try:
        tabular.run(job)
    finally:
        tabular.emit = original
    assert any("Os filtros tiraram 10 de 500 linhas" in str(e.get("message")) for e in eventos)
    meta = json.loads((tmp_path / "modelo.json").read_text(encoding="utf-8"))
    assert [c["name"] for c in meta["columns"]] == ["quando_dia_semana"]
    assert meta["derived"] == source["derived"]
    assert meta["rows"]["train"] + meta["rows"]["val"] == 490
    # Outra tabela, sem a coluna calculada: a previsão a calcula pelo .json.
    nova = tmp_path / "nova.csv"
    pd.DataFrame({"quando": ["06/07/2024", "08/07/2024"]}).to_csv(nova, index=False)
    res = tabular.predict({"onnx": str(tmp_path / "modelo.onnx"),
                           "source": {"path": str(nova), "date_formats": {"quando": "dd/mm/aaaa"}}})
    previsao = res["columns"].index("previsão")
    assert [row[previsao] for row in res["preview"]] == ["sim", "não"]


def test_conta_com_a_resposta_avisa(tmp_path):
    csv = tmp_path / "t.csv"
    tabela().to_csv(csv, index=False)
    source = {"path": str(csv), "derived": [{"name": "por_mil", "formula": "[valor total] / preco"}]}
    info = tabdata.inspect({"source": source, "target": "valor total"})
    assert info["warnings"][0]["code"] == "derived_leak"
    info = tabdata.inspect({"source": source, "target": "preco"})
    assert info["warnings"][0]["code"] == "derived_leak"
    info = tabdata.inspect({"source": source, "target": "loja"})
    assert all(w["code"] != "derived_leak" for w in info["warnings"])
