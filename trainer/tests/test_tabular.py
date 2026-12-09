"""O treino da Tabela (`tabular`): a regra achada, a importância, o ONNX igual e a previsão.

Rodar na pasta do Lerdo, com o Python do ambiente de treino:

    runtime\\python\\runtime\\python.exe -m pytest trainer\\tests -q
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

from lerdo_trainer import tabular  # noqa: E402


def categorias(n: int = 600, seed: int = 0) -> pd.DataFrame:
    """A classe depende só de `a` e da `cor`; `ruido` não ajuda. Tem um ID, vazios e uma data."""
    rng = np.random.default_rng(seed)
    a = rng.normal(size=n)
    cor = rng.choice(["azul", "verde", "rosa"], n)
    df = pd.DataFrame({
        "cliente_id": np.arange(n),
        "a": a.round(4),
        "ruido": rng.normal(size=n).round(4),
        "cor": cor,
        "quando": pd.date_range("2023-01-01", periods=n, freq="D").strftime("%Y-%m-%d"),
    })
    df["cancelou"] = np.where(a + 1.5 * (cor == "azul") > 0.6, "sim", "não")
    df.loc[::29, "a"] = np.nan
    return df


def numeros(n: int = 600, seed: int = 1) -> pd.DataFrame:
    """`preco` = 3a − 2b + ruído; `c` não ajuda."""
    rng = np.random.default_rng(seed)
    a, b, c = rng.normal(size=(3, n))
    return pd.DataFrame({"a": a.round(4), "b": b.round(4), "c": c.round(4),
                         "preco": (3 * a - 2 * b + rng.normal(scale=0.1, size=n)).round(4)})


def treinar(tmp_path, df, alvo, **train):
    tmp_path.mkdir(parents=True, exist_ok=True)
    csv = tmp_path / "dados.csv"
    df.to_csv(csv, index=False)
    job = {
        "task": "tabular",
        "out_dir": str(tmp_path / "run"),
        "onnx_path": str(tmp_path / "modelo.onnx"),
        "data": {"source": {"path": str(csv)}, "target": alvo, "kinds": {}, "ignored": []},
        "train": {"model": "lightgbm", "epochs": 200, "lr": 0.05, "patience": 30, "batch_size": 128,
                  "device": "cpu", "tab_split": "random", "tab_cv": False, "tab_balance": "auto",
                  "tab_impute": "median", "tab_rare": 0.01, **train},
    }
    eventos = []
    original = tabular.emit
    tabular.emit = lambda kind, **data: eventos.append({"type": kind, **data})
    try:
        tabular.run(job)
    finally:
        tabular.emit = original
    fim = [e for e in eventos if e["type"] == "done"]
    assert fim, eventos
    meta = json.loads((tmp_path / "modelo.json").read_text(encoding="utf-8"))
    return fim[-1], meta, eventos, csv


@pytest.mark.parametrize("modelo", ["lightgbm", "xgboost", "mlp"])
def test_categoria_acha_a_regra(tmp_path, modelo):
    fim, meta, eventos, _ = treinar(tmp_path, categorias(), "cancelou", model=modelo)
    assert meta["problem"] == "category"
    assert meta["labels"] == ["não", "sim"]
    assert fim["val_f1"] > 0.85, fim
    assert "val_auc" in fim
    assert not fim["warning"]
    # O ID e a data ficam fora; a importância aponta `a` e `cor`.
    assert [c["name"] for c in meta["columns"]] == ["a", "ruido", "cor"]
    primeiras = {r["column"] for r in meta["importance"][:2]}
    assert primeiras == {"a", "cor"}, meta["importance"]
    assert meta["check"]["label_mismatches"] == 0
    assert any(e["type"] == "metric" for e in eventos)
    assert any(e["type"] == "per_class" for e in eventos)


@pytest.mark.parametrize("modelo", ["lightgbm", "xgboost", "mlp"])
def test_numero_acha_a_regra(tmp_path, modelo):
    fim, meta, _, _ = treinar(tmp_path, numeros(), "preco", model=modelo, epochs=400)
    assert meta["problem"] == "number"
    assert fim["val_r2"] > 0.9, fim
    assert meta["check"]["value_max_diff"] < 1e-3
    assert {r["column"] for r in meta["importance"][:2]} == {"a", "b"}


def test_automatico_fica_com_o_melhor(tmp_path):
    fim, meta, eventos, _ = treinar(tmp_path, categorias(300), "cancelou", model="auto", epochs=100)
    modelos = [c["model"] for c in meta["candidates"]]
    assert modelos == ["lightgbm", "xgboost", "mlp"]
    melhor = max(meta["candidates"], key=lambda c: c["val_f1"])
    assert meta["model"] == melhor["model"] == fim["model"]


def test_separar_pela_data_e_validacao_cruzada(tmp_path):
    fim, meta, eventos, _ = treinar(tmp_path, categorias(), "cancelou", tab_split="date", tab_cv=True, epochs=80)
    assert meta["split"] == "date"
    assert meta["cv"]["folds"] >= 3
    assert 0.7 < meta["cv"]["mean"] <= 1
    textos = " ".join(e.get("message", "") for e in eventos if e["type"] == "stage")
    assert "mais recentes de \"quando\"" in textos


def test_classe_rara_pesa_mais(tmp_path):
    df = categorias(800)
    df["fraude"] = np.where(df["a"].fillna(0) > 1.8, "sim", "não")  # uns 4%
    df = df.drop(columns=["cancelou"])
    fim, meta, eventos, _ = treinar(tmp_path, df, "fraude")
    textos = " ".join(e.get("message", "") for e in eventos if e["type"] == "stage")
    assert "a classe rara pesa mais" in textos
    linha = {r["label"]: r for r in meta["per_class"]["rows"]}["sim"]
    assert linha["recall"] > 0.6
    # A classe rara pesando mais baixa o acerto simples, mas o modelo aprendeu: sem aviso.
    assert not fim["warning"]


def test_modelo_que_nao_aprende_avisa(tmp_path):
    rng = np.random.default_rng(3)
    df = pd.DataFrame({"x": rng.normal(size=300), "y": rng.normal(size=300)})
    fim, _, _, _ = treinar(tmp_path / "n", df, "y", epochs=50)
    assert "não explica" in fim["warning"]
    df["c"] = rng.choice(["a", "b"], 300)
    fim, _, _, _ = treinar(tmp_path / "c", df.drop(columns=["y"]), "c", epochs=50)
    assert "não aprendeu" in fim["warning"]


def test_previsao_numa_tabela(tmp_path):
    df = categorias()
    _, meta, _, csv = treinar(tmp_path, df, "cancelou", epochs=100)
    saida = tmp_path / "previsto.csv"
    res = tabular.predict({"onnx": str(tmp_path / "modelo.onnx"), "source": {"path": str(csv)},
                           "max_rows": 5, "save": str(saida)})
    assert res["rows"] == len(df)
    assert res["columns"][-4:] == ["previsão", "confiança", "acertou", "por quê"]
    assert len(res["preview"]) == 5
    assert res["accuracy"] > 0.9
    assert sum(map(sum, res["confusion"])) == len(df)
    assert res["importance"][0]["column"] in ("a", "cor")
    # Só as linhas da validação (gravadas no treino).
    validacao = json.loads((tmp_path / "run" / "val_rows.json").read_text())
    assert len(validacao) == 120
    res = tabular.predict({"onnx": str(tmp_path / "modelo.onnx"), "source": {"path": str(csv)}, "rows": validacao})
    assert res["rows"] == 120
    gravado = pd.read_csv(saida, encoding="utf-8-sig")
    assert set(gravado["previsão"]) <= {"sim", "não"}
    # Sem a coluna da resposta: só a previsão.
    sem = tmp_path / "novas.csv"
    df.drop(columns=["cancelou"]).head(10).to_csv(sem, index=False)
    res = tabular.predict({"onnx": str(tmp_path / "modelo.onnx"), "source": {"path": str(sem)}})
    assert "accuracy" not in res and res["columns"][-2:] == ["confiança", "por quê"]
    # Faltando uma coluna do modelo: a mensagem diz qual.
    df.drop(columns=["cor"]).to_csv(sem, index=False)
    with pytest.raises(ValueError, match="\"cor\""):
        tabular.predict({"onnx": str(tmp_path / "modelo.onnx"), "source": {"path": str(sem)}})


def test_comando_train_e_predict(tmp_path):
    df = numeros(200)
    csv = tmp_path / "n.csv"
    df.to_csv(csv, index=False)
    job = {"task": "tabular", "out_dir": str(tmp_path / "run"), "onnx_path": str(tmp_path / "m.onnx"),
           "data": {"source": {"path": str(csv)}, "target": "", "kinds": {}, "ignored": ["c"]},
           "train": {"model": "lightgbm", "epochs": 60, "lr": 0.1, "patience": 0}}
    (tmp_path / "job.json").write_text(json.dumps(job), encoding="utf-8")

    def eventos(*args):
        saida = subprocess.run([sys.executable, "-m", "lerdo_trainer", *args], cwd=TRAINER, capture_output=True,
                               text=True, encoding="utf-8", timeout=300)
        lidos = [json.loads(l[len("@@lerdo "):]) for l in saida.stdout.splitlines() if l.startswith("@@lerdo ")]
        assert lidos, saida.stderr
        return lidos

    fim = eventos("train", "--job", str(tmp_path / "job.json"))[-1]
    assert fim["type"] == "done", fim
    meta = json.loads((tmp_path / "m.json").read_text(encoding="utf-8"))
    assert meta["target"] == "preco"  # a sugerida: a última coluna
    assert [c["name"] for c in meta["columns"]] == ["a", "b"]
    (tmp_path / "p.json").write_text(json.dumps({"onnx": str(tmp_path / "m.onnx"), "source": {"path": str(csv)}}),
                                     encoding="utf-8")
    res = eventos("predict", "--job", str(tmp_path / "p.json"))[-1]
    assert res["type"] == "table_predictions", res
    assert res["r2"] > 0.8
    assert len(res["actual"]) == len(res["predicted"]) == 200


@pytest.mark.parametrize("modelo", ["lightgbm", "mlp"])
def test_colunas_com_traco_espaco_e_acento(tmp_path, modelo):
    # O Adult tem "education-num" e "capital-gain": a entrada do ONNX não aceita o traço.
    rng = np.random.default_rng(5)
    n = 400
    df = pd.DataFrame({"education-num": rng.integers(1, 16, n), "ganho de capital": rng.normal(size=n),
                       "região": rng.choice(["norte", "sul"], n)})
    df["renda alta"] = np.where(df["education-num"] + 3 * df["ganho de capital"] > 9, "sim", "não")
    fim, meta, _, _ = treinar(tmp_path, df, "renda alta", model=modelo, epochs=60)
    assert {c["input"] for c in meta["columns"]} == {"education_num", "ganho_de_capital", "regiao"}
    assert meta["check"]  # o ONNX respondeu igual ao Python (senão o treino falha)
