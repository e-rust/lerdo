"""O preparo dos dados depois da 0.8.1: juntar tabelas, tirar as repetidas, os filtros com "e", as
contas com condição, faixa e texto, o texto livre no modelo, o "por quê" de cada previsão, o ponto
de corte e os bancos (DuckDB, PostgreSQL, MySQL).

Os testes do PostgreSQL e do MySQL rodam só com um servidor de teste: `LERDO_TEST_PG` e
`LERDO_TEST_MYSQL` com o endereço (com a senha), por exemplo
`postgresql://postgres:senha@localhost:55432/vendas`.

Rodar na pasta do Lerdo, com o Python do ambiente de treino:

    runtime\\python\\runtime\\python.exe -m pytest trainer\\tests -q
"""

import json
import os
import sys
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

TRAINER = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TRAINER))

from lerdo_trainer import tabdata, tabular  # noqa: E402


def vendas() -> pd.DataFrame:
    return pd.DataFrame({
        "cliente": [1, 2, 3, 1, 9, 2],
        "loja": ["A", "B", "teste", "A", "B", "B"],
        "valor": [10.0, -5.0, 30.0, 10.0, 50.0, 20.0],
        "idade": [17, 25, 40, 17, None, 70],
    })


def clientes() -> pd.DataFrame:
    return pd.DataFrame({
        "codigo": ["1", "2", "3", "3"],  # o 3 repetido: vale a primeira linha
        "cidade": ["Recife", "Natal", "Belém", "outra"],
        "loja": ["x", "y", "z", "w"],  # o mesmo nome de uma coluna da venda
    })


# ---------------------------------------------------------------- juntar


def test_juntar_pela_chave(tmp_path):
    clientes().to_csv(tmp_path / "clientes.csv", index=False)
    df, info = tabdata.apply_joins(vendas(), [{"path": str(tmp_path / "clientes.csv"), "left": "cliente",
                                               "right": "codigo"}])
    # 7 e "7" e 7.0 são a mesma chave; a linha sem par fica vazia.
    assert list(df["cidade"].fillna("")) == ["Recife", "Natal", "Belém", "Recife", "", "Natal"]
    assert "loja (clientes)" in df.columns and list(df["loja"]) == list(vendas()["loja"])
    assert info[0]["matched"] == 5 and info[0]["duplicates"] == 1
    assert info[0]["columns"] == ["cidade", "loja (clientes)"]
    # Só as colunas pedidas.
    df, info = tabdata.apply_joins(vendas(), [{"path": str(tmp_path / "clientes.csv"), "left": "cliente",
                                               "right": "codigo", "columns": ["cidade"]}])
    assert info[0]["columns"] == ["cidade"] and "loja (clientes)" not in df.columns


def test_juntar_erros_e_aviso(tmp_path):
    clientes().to_csv(tmp_path / "clientes.csv", index=False)
    with pytest.raises(ValueError, match="não tem a coluna \"cod\""):
        tabdata.apply_joins(vendas(), [{"path": str(tmp_path / "clientes.csv"), "left": "cliente", "right": "cod"}])
    df, info = tabdata.apply_joins(vendas(), [{"path": str(tmp_path / "nada.csv"), "left": "cliente"}], strict=False)
    assert "error" in info[0] and list(df.columns) == list(vendas().columns)
    # A aba Dados avisa as linhas sem par e as chaves repetidas.
    vendas().to_csv(tmp_path / "vendas.csv", index=False)
    out = tabdata.inspect({"source": {"path": str(tmp_path / "vendas.csv"), "joins": [
        {"path": str(tmp_path / "clientes.csv"), "left": "cliente", "right": "codigo"}]}})
    codes = {w["code"] for w in out["warnings"]}
    assert {"join_missing", "join_duplicates"} <= codes
    assert out["joined"][0]["matched"] == 5 and "cidade" in out["columns"]


# ---------------------------------------------------------------- repetidas e filtros


def test_repetidas_e_conflitos(tmp_path):
    df = pd.DataFrame({"a": [1, 1, 2, 2, 3], "b": ["x", "x", "y", "y", "z"], "alvo": ["s", "s", "s", "n", "s"]})
    df.to_csv(tmp_path / "t.csv", index=False)
    out = tabdata.inspect({"source": {"path": str(tmp_path / "t.csv")}, "target": "alvo"})
    by = {w["code"]: w["message"] for w in out["warnings"]}
    assert by["duplicates"].startswith("1 linhas")
    assert by["conflict"].startswith("2 linhas")  # as duas de a=2, b=y
    lida = tabdata.read_table({"path": str(tmp_path / "t.csv"), "dedupe": True})
    assert len(lida) == 4 and lida.attrs["deduped"] == 1
    assert "1 linhas repetidas saíram" in tabdata.filter_note(lida)
    out = tabdata.inspect({"source": {"path": str(tmp_path / "t.csv"), "dedupe": True}, "target": "alvo"})
    assert "duplicates" not in {w["code"] for w in out["warnings"]} and out["deduped"] == 1


def test_filtros_com_e_nao_contem_e_lista():
    df = vendas()
    # loja = B e valor < 0: só a linha 2 (as outras lojas B ficam).
    out, info = tabdata.apply_filters(df, [{"column": "loja", "op": "=", "value": "B"},
                                           {"column": "valor", "op": "<", "value": "0", "with_previous": True}])
    assert list(out["valor"]) == [10.0, 30.0, 10.0, 50.0, 20.0]
    assert info["removed"] == [3, 1]
    # Dois grupos: (loja = B e valor < 0) ou (loja = teste).
    out, info = tabdata.apply_filters(df, [{"column": "loja", "op": "=", "value": "B"},
                                           {"column": "valor", "op": "<", "value": "0", "with_previous": True},
                                           {"column": "loja", "op": "=", "value": "teste"}])
    assert len(out) == 4 and info["removed"] == [3, 1, 1]
    out, _ = tabdata.apply_filters(df, [{"column": "loja", "op": "not_contains", "value": "a"}])
    assert set(out["loja"]) == {"A"}
    out, _ = tabdata.apply_filters(df, [{"column": "loja", "op": "in", "value": "teste; b"}])
    assert set(out["loja"]) == {"A"}
    out, _ = tabdata.apply_filters(df, [{"column": "cliente", "op": "in", "value": "1; 9"}])
    assert list(out["cliente"]) == [2, 3, 2]


# ---------------------------------------------------------------- as contas novas


@pytest.mark.parametrize("formula, esperado", [
    ('se(idade < 18, "menor", "adulto")', ["menor", "adulto", "adulto", "menor", "", "adulto"]),
    ("idade >= 18 e valor > 0", ["não", "não", "sim", "não", "", "sim"]),
    ("loja = \"B\" ou valor < 0", ["não", "sim", "não", "não", "sim", "sim"]),
    ("não (loja = \"A\")", ["não", "sim", "sim", "não", "sim", "sim"]),
    ("faixa(idade, 18, 30, 50)", ["menos de 18", "18 a 30", "30 a 50", "menos de 18", "", "50 ou mais"]),
    ("minusculas(loja) + \"-\" + texto(cliente)", ["a-1", "b-2", "teste-3", "a-1", "b-9", "b-2"]),
    ("inicio(loja, 2)", ["A", "B", "te", "A", "B", "B"]),
    ("contem(loja, \"ES\")", ["não", "não", "sim", "não", "não", "não"]),
    ("se(valor > 15, valor, 0)", [0.0, 0.0, 30.0, 0.0, 50.0, 20.0]),
    ("tamanho(loja)", [1.0, 1.0, 5.0, 1.0, 1.0, 1.0]),
])
def test_contas_novas(formula, esperado):
    df = vendas()
    out = tabdata.evaluate(df, formula)
    assert list(out) == esperado


def test_conta_de_texto_vira_categoria(tmp_path):
    vendas().to_csv(tmp_path / "t.csv", index=False)
    out = tabdata.inspect({"source": {"path": str(tmp_path / "t.csv"), "derived": [
        {"name": "faixa_idade", "formula": "faixa(idade, 18, 60)"}]}})
    assert out["kinds"]["faixa_idade"] == "category"
    assert out["preview"][0][-1] == "menos de 18"


# ---------------------------------------------------------------- o texto livre, o porquê e o corte


def comentarios(n: int = 600, seed: int = 1) -> pd.DataFrame:
    rng = np.random.default_rng(seed)
    bom = ["ótimo", "excelente", "gostei", "Rápida", "recomendo"]
    ruim = ["péssimo", "atrasou", "quebrado", "NÃO", "ruim"]
    neutro = ["produto", "entrega", "caixa", "loja", "chegou"]
    rows = []
    for i in range(n):
        reclamou = rng.random() < 0.25
        palavras = list(rng.choice(neutro, 5)) + list(rng.choice(ruim if reclamou else bom, 2))
        rng.shuffle(palavras)
        rows.append({"comentario": " ".join(palavras) + ("!" if i % 2 else "."),
                     "preco": float(rng.normal(100, 20)), "reclamou": "sim" if reclamou else "não"})
    return pd.DataFrame(rows)


@pytest.mark.parametrize("modelo", ["lightgbm", "mlp"])
def test_texto_livre_porque_e_corte(tmp_path, modelo):
    comentarios().to_csv(tmp_path / "t.csv", index=False)
    out = tmp_path / modelo
    tabular.run({"out_dir": str(out), "onnx_path": str(out / "m.onnx"),
                 "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "reclamou",
                          "kinds": {"comentario": "text"}},
                 "train": {"model": modelo, "epochs": 60}})
    meta = json.loads((out / "m.json").read_text(encoding="utf-8"))
    assert meta["columns"][0] == {"name": "comentario", "input": "comentario", "kind": "text"}
    assert meta["val_f1"] > 0.9 and meta["check"]["label_mismatches"] == 0
    assert meta["importance"][0]["column"] == "comentario"
    assert meta["reference"] == {"comentario": "", "preco": pytest.approx(meta["reference"]["preco"])}
    corte = meta["threshold"]
    assert corte["positive"] == "sim" and corte["value"] == 0.5 and len(corte["curve"]) == 19
    # Uma linha nova: o texto com acento e maiúsculas, que o ONNX lê igual ao Python.
    nova = pd.DataFrame({"comentario": ["Chegou QUEBRADO e atrasou", "ÓTIMO, recomendo"], "preco": [100.0, 100.0]})
    nova.to_csv(tmp_path / "nova.csv", index=False)
    r = tabular.predict({"onnx": str(out / "m.onnx"), "source": {"path": str(tmp_path / "nova.csv")}})
    linhas = {row[0]: dict(zip(r["columns"], row)) for row in r["preview"]}
    assert linhas["Chegou QUEBRADO e atrasou"]["previsão"] == "sim"
    assert linhas["ÓTIMO, recomendo"]["previsão"] == "não"
    assert r["columns"][-1] == "por quê"
    porque = linhas["Chegou QUEBRADO e atrasou"]["por quê"]
    assert porque.startswith("comentario: \"") and any(w in porque for w in ("quebrado", "atrasou"))
    # O ponto de corte: em 0,99 quase ninguém é "sim"; em 0,01, todos.
    alto = tabular.predict({"onnx": str(out / "m.onnx"), "source": {"path": str(tmp_path / "t.csv")},
                            "threshold": 0.999, "explain": False})
    baixo = tabular.predict({"onnx": str(out / "m.onnx"), "source": {"path": str(tmp_path / "t.csv")},
                             "threshold": 0.001, "explain": False})
    sim = lambda r: sum(1 for row in r["preview"] if row[r["columns"].index("previsão")] == "sim")  # noqa: E731
    assert sim(alto) < sim(baixo) == len(baixo["preview"])
    assert baixo["threshold"]["value"] == 0.001


def test_corte_escolhido_fica_no_retreino(tmp_path):
    comentarios(300).to_csv(tmp_path / "t.csv", index=False)
    job = {"out_dir": str(tmp_path / "m"), "onnx_path": str(tmp_path / "m" / "m.onnx"),
           "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "reclamou"},
           "train": {"model": "lightgbm", "epochs": 30}}
    tabular.run(job)
    meta_path = tmp_path / "m" / "m.json"
    meta = json.loads(meta_path.read_text(encoding="utf-8"))
    meta["threshold"]["value"] = 0.3
    meta_path.write_text(json.dumps(meta), encoding="utf-8")
    tabular.run(job)
    assert json.loads(meta_path.read_text(encoding="utf-8"))["threshold"]["value"] == 0.3


def onnx_label(onnx: Path, csv: Path) -> np.ndarray:
    """O `label` que o próprio ONNX dá (como quem o usa fora do Lerdo)."""
    from lerdo_trainer import tabonnx

    meta = json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))
    kinds = {c["name"]: c["kind"] for c in meta["columns"]}
    names = {c["name"]: c["input"] for c in meta["columns"]}
    df = tabdata.read_for_model({"path": str(csv)}, meta)
    x = tabdata.model_frame(df, list(kinds), kinds)
    return np.asarray(tabonnx.run(onnx, x, kinds, names)["label"]).ravel()


def previsto(r: dict) -> list[str]:
    i = r["columns"].index("previsão")
    return [row[i] for row in r["preview"]]


@pytest.mark.parametrize("modelo", ["lightgbm", "mlp"])
def test_corte_dentro_do_onnx(tmp_path, modelo):
    comentarios(400).to_csv(tmp_path / "t.csv", index=False)
    out = tmp_path / modelo
    onnx = out / "m.onnx"
    tabular.run({"out_dir": str(out), "onnx_path": str(onnx),
                 "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "reclamou"},
                 "train": {"model": modelo, "epochs": 40}})
    meta = json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))
    labels = meta["labels"]
    # Em 0,5, o ONNX dá a mesma classe que o Lerdo.
    r = tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "explain": False})
    assert [labels[i] for i in onnx_label(onnx, tmp_path / "t.csv")][:len(r["preview"])] == previsto(r)
    # O corte gravado pelo Testar muda o .json e o ONNX juntos.
    r = tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "explain": False,
                         "cut": {"threshold": 0.02}})
    assert json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))["threshold"]["value"] == 0.02
    assert r["threshold"]["value"] == 0.02
    onnx_sim = [labels[i] for i in onnx_label(onnx, tmp_path / "t.csv")]
    assert onnx_sim[:len(r["preview"])] == previsto(r)
    assert onnx_sim.count("sim") > (np.asarray(pd.read_csv(tmp_path / "t.csv")["reclamou"]) == "sim").sum()
    with pytest.raises(ValueError, match="0,01 a 0,99"):
        tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "cut": {"threshold": 1.5}})
    with pytest.raises(ValueError, match="três classes ou mais"):
        tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "cut": {"weights": [1, 2]}})


def tres_classes(n: int = 900, seed: int = 4) -> pd.DataFrame:
    rng = np.random.default_rng(seed)
    x = rng.normal(size=(n, 2))
    # A classe rara ("c") se mistura com a "b": sem peso, o modelo quase não a responde.
    y = np.where(x[:, 0] > 1.1, "c", np.where(x[:, 0] > 0, "b", "a"))
    flip = rng.random(n) < 0.25
    y = np.where(flip & (y == "c"), "b", y)
    return pd.DataFrame({"x1": x[:, 0] + rng.normal(0, 0.6, n), "x2": x[:, 1], "classe": y})


@pytest.mark.parametrize("modelo", ["lightgbm", "mlp"])
def test_pesos_das_classes(tmp_path, modelo):
    tres_classes().to_csv(tmp_path / "t.csv", index=False)
    out = tmp_path / modelo
    onnx = out / "m.onnx"
    job = {"out_dir": str(out), "onnx_path": str(onnx),
           "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "classe"},
           "train": {"model": modelo, "epochs": 60}}
    tabular.run(job)
    meta = json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))
    cw = meta["class_weights"]
    assert "threshold" not in meta and cw["labels"] == meta["labels"] == ["a", "b", "c"]
    assert cw["values"] == [1.0, 1.0, 1.0] and len(cw["best"]) == 3
    assert cw["best_f1"] >= cw["base_f1"] == pytest.approx(cw["f1"])
    # Os pesos por nome: a classe "c" pesa mais, e o ONNX responde "c" mais vezes, como o Lerdo.
    antes = list(onnx_label(onnx, tmp_path / "t.csv")).count(2)
    r = tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "explain": False,
                         "max_rows": 5000, "cut": {"weights": {"c": 3}}})
    assert r["class_weights"]["values"] == [1.0, 1.0, 3.0] and "f1" not in r["class_weights"]
    volta = tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "explain": False,
                            "cut": {"weights": [1, 1, 1]}})
    assert volta["class_weights"]["f1"] == cw["base_f1"]
    tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "explain": False,
                     "cut": {"weights": {"c": 3}}})
    depois = onnx_label(onnx, tmp_path / "t.csv")
    assert list(depois).count(2) > antes
    assert [meta["labels"][i] for i in depois] == previsto(r)
    # Os pesos continuam no próximo treino.
    tabular.run(job)
    assert json.loads(onnx.with_suffix(".json").read_text(encoding="utf-8"))["class_weights"]["values"] == [1.0, 1.0, 3.0]
    assert list(onnx_label(onnx, tmp_path / "t.csv")).count(2) > antes
    for errado, msg in (({"x": 2}, "não tem"), ([1, 2], "3 classes"), ({"a": 0}, "maior que zero")):
        with pytest.raises(ValueError, match=msg):
            tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "cut": {"weights": errado}})
    with pytest.raises(ValueError, match="duas classes"):
        tabular.predict({"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "cut": {"threshold": 0.3}})


def test_aviso_da_tabela_mudada(tmp_path):
    df = comentarios(300)
    df.to_csv(tmp_path / "t.csv", index=False)
    onnx = tmp_path / "m" / "m.onnx"
    tabular.run({"out_dir": str(tmp_path / "m"), "onnx_path": str(onnx),
                 "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "reclamou"},
                 "train": {"model": "lightgbm", "epochs": 20}})
    validacao = json.loads((tmp_path / "m" / "val_rows.json").read_text())
    job = {"onnx": str(onnx), "source": {"path": str(tmp_path / "t.csv")}, "rows": validacao, "explain": False}
    assert "changed" not in tabular.predict(job)
    pd.concat([df, df.head(20)]).to_csv(tmp_path / "t.csv", index=False)
    assert "tinha 300 linhas e agora tem 320" in tabular.predict(job)["changed"]
    df.assign(preco=df["preco"] + 1).to_csv(tmp_path / "t.csv", index=False)
    assert "outro conteúdo" in tabular.predict(job)["changed"]
    # Numa tabela nova (sem as linhas da validação) não há o que comparar.
    assert "changed" not in tabular.predict({**job, "rows": None})


def test_porque_num_numero(tmp_path):
    rng = np.random.default_rng(3)
    n = 400
    df = pd.DataFrame({"area": rng.uniform(30, 200, n), "bairro": rng.choice(["Centro", "Praia", "Longe"], n),
                       "ruido": rng.normal(size=n)})
    df["preco"] = df["area"] * 1000 + df["bairro"].map({"Centro": 50000, "Praia": 80000, "Longe": 0})
    df.to_csv(tmp_path / "t.csv", index=False)
    tabular.run({"out_dir": str(tmp_path / "m"), "onnx_path": str(tmp_path / "m" / "m.onnx"),
                 "data": {"source": {"path": str(tmp_path / "t.csv")}, "target": "preco"},
                 "train": {"model": "lightgbm", "epochs": 200}})
    nova = pd.DataFrame({"area": [190.0], "bairro": ["Praia"], "ruido": [0.0]})
    nova.to_csv(tmp_path / "nova.csv", index=False)
    r = tabular.predict({"onnx": str(tmp_path / "m" / "m.onnx"), "source": {"path": str(tmp_path / "nova.csv")}})
    porque = r["preview"][0][-1]
    # A área grande e a praia sobem o preço; o ruído não aparece.
    assert porque.startswith("area = 190 (+") and "bairro = Praia (+" in porque and "ruido" not in porque


def test_previsao_numa_tabela_nova_junta_como_no_treino(tmp_path):
    clientes().to_csv(tmp_path / "clientes.csv", index=False)
    rng = np.random.default_rng(0)
    n = 300
    v = pd.DataFrame({"cliente": rng.choice([1, 2, 3], n), "x": rng.normal(size=n)})
    v["alvo"] = np.where(v["cliente"] == 1, "a", "b")
    v.to_csv(tmp_path / "v.csv", index=False)
    joins = [{"path": str(tmp_path / "clientes.csv"), "left": "cliente", "right": "codigo", "columns": ["cidade"]}]
    tabular.run({"out_dir": str(tmp_path / "m"), "onnx_path": str(tmp_path / "m" / "m.onnx"),
                 "data": {"source": {"path": str(tmp_path / "v.csv"), "joins": joins, "password": "segredo"},
                          "target": "alvo", "ignored": ["cliente"]},
                 "train": {"model": "lightgbm", "epochs": 30}})
    meta = json.loads((tmp_path / "m" / "m.json").read_text(encoding="utf-8"))
    assert meta["joins"] == joins and "segredo" not in json.dumps(meta)
    pd.DataFrame({"cliente": [1, 2], "x": [0.0, 0.0]}).to_csv(tmp_path / "nova.csv", index=False)
    r = tabular.predict({"onnx": str(tmp_path / "m" / "m.onnx"), "source": {"path": str(tmp_path / "nova.csv")}})
    assert [row[r["columns"].index("previsão")] for row in r["preview"]] == ["a", "b"]


# ---------------------------------------------------------------- os bancos


def test_duckdb(tmp_path):
    duckdb = pytest.importorskip("duckdb")
    path = tmp_path / "loja.duckdb"
    con = duckdb.connect(str(path))
    con.execute("CREATE TABLE vendas AS SELECT * FROM (VALUES (1, 'A', 10.5), (2, 'B', 20.0)) t(id, loja, valor)")
    con.execute("CREATE SCHEMA extra")
    con.execute("CREATE TABLE extra.notas (n INTEGER)")
    con.close()
    out = tabdata.inspect({"source": {"path": str(path)}})
    assert out["format"] == "duckdb" and {t["name"] for t in out["tables"]} == {"vendas", "extra.notas"}
    out = tabdata.inspect({"source": {"path": str(path), "table": "vendas"}})
    assert out["columns"] == ["id", "loja", "valor"] and out["preview"][0] == ["1", "A", "10.5"]
    df = tabdata.read_table({"path": str(path), "query": "SELECT loja, SUM(valor) AS total FROM vendas GROUP BY loja ORDER BY loja"})
    assert list(df["total"]) == [10.5, 20.0]
    with pytest.raises(ValueError, match="SELECT"):
        tabdata.read_table({"path": str(path), "query": "DELETE FROM vendas"})


def test_endereco_do_servidor():
    p = tabdata.server_parts({"path": "postgresql://ana@db.local/vendas", "password": "x"})
    assert p == {"kind": "postgres", "host": "db.local", "port": 5432, "database": "vendas", "user": "ana", "password": "x"}
    p = tabdata.server_parts({"path": "mysql://root:abc@localhost:3307/loja"})
    assert (p["kind"], p["port"], p["password"]) == ("mysql", 3307, "abc")
    with pytest.raises(ValueError, match="banco no fim"):
        tabdata.server_parts({"path": "postgresql://ana@db.local"})
    assert tabdata.kind_of_file("mariadb://x@y/z") == "mysql"


@pytest.mark.parametrize("env", ["LERDO_TEST_PG", "LERDO_TEST_MYSQL"])
def test_servidor(env):
    url = os.environ.get(env)
    if not url:
        pytest.skip(f"sem {env}")
    kind = tabdata.kind_of_file(url)
    rows = [(1, "A", 10.5, "Recife"), (2, "B", 20.0, "Natal"), (3, "A", 7.25, None)]
    if kind == "postgres":
        import psycopg

        with psycopg.connect(url) as c:
            c.execute("DROP TABLE IF EXISTS lerdo_teste")
            c.execute("CREATE TABLE lerdo_teste (id INTEGER, loja TEXT, valor NUMERIC(10,2), cidade TEXT)")
            for r in rows:
                c.execute("INSERT INTO lerdo_teste VALUES (%s, %s, %s, %s)", r)
    else:
        import pymysql
        from urllib.parse import urlsplit

        u = urlsplit(url)
        c = pymysql.connect(host=u.hostname, port=u.port, user=u.username, password=u.password, database=u.path[1:])
        with c.cursor() as cur:
            cur.execute("DROP TABLE IF EXISTS lerdo_teste")
            cur.execute("CREATE TABLE lerdo_teste (id INTEGER, loja TEXT, valor DECIMAL(10,2), cidade TEXT)")
            cur.executemany("INSERT INTO lerdo_teste VALUES (%s, %s, %s, %s)", rows)
        c.commit()
        c.close()
    tables = tabdata.database_tables({"path": url})
    assert "lerdo_teste" in {t["name"] for t in tables}
    df = tabdata.read_table({"path": url, "table": "lerdo_teste"})
    assert list(df.columns) == ["id", "loja", "valor", "cidade"] and df["valor"].dtype.kind == "f"
    df = tabdata.read_table({"path": url, "query": "SELECT loja, SUM(valor) AS total FROM lerdo_teste GROUP BY loja ORDER BY loja"})
    assert list(df["total"]) == [17.75, 20.0]
    # Só leitura: nem uma consulta que começa com SELECT muda o banco.
    with pytest.raises(ValueError):
        tabdata.read_table({"path": url, "query": "DELETE FROM lerdo_teste"})
    # A senha errada diz o que houve.
    from urllib.parse import urlsplit, urlunsplit

    u = urlsplit(url)
    errada = urlunsplit(u._replace(netloc=f"{u.username}:errada@{u.hostname}:{u.port}"))
    with pytest.raises(ValueError, match="recusou o usuário ou a senha"):
        tabdata.read_table({"path": errada, "table": "lerdo_teste"})
