"""A base das tabelas (`tabdata` e `tabonnx`), com tabelas geradas aqui mesmo, sem rede.

Rodar na pasta do Lerdo, com o Python do ambiente de treino:

    runtime\\python\\runtime\\python.exe -m pytest trainer\\tests -q
"""

import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

TRAINER = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TRAINER))

from lerdo_trainer import tabdata, tabonnx  # noqa: E402


def tabela(n: int = 400, seed: int = 0) -> pd.DataFrame:
    """A classe depende de `a` e da cor; `preco` = 3a − 2b + ruído. Tem vazios, um ID e uma data."""
    rng = np.random.default_rng(seed)
    a = rng.normal(size=n)
    b = rng.normal(size=n)
    cor = rng.choice(["azul", "verde", "rosa"], n, p=[0.45, 0.45, 0.10])
    df = pd.DataFrame({
        "pedido_id": np.arange(1000, 1000 + n),
        "a": a.round(4),
        "b": b.round(4),
        "cor": cor,
        "data": pd.date_range("2024-01-01", periods=n, freq="D").strftime("%Y-%m-%d"),
        "preco": (3 * a - 2 * b + rng.normal(scale=0.1, size=n)).round(4),
    })
    df["classe"] = np.where(a + (cor == "azul") > 0.5, "sim", "não")
    df.loc[::23, "a"] = np.nan
    df.loc[::31, "cor"] = None
    return df


def gravar(df: pd.DataFrame, pasta: Path) -> dict[str, dict]:
    """A mesma tabela em CSV, CSV brasileiro, Excel, Parquet e SQLite."""
    fontes = {}
    df.to_csv(pasta / "t.csv", index=False)
    fontes["csv"] = {"path": str(pasta / "t.csv")}
    df.to_csv(pasta / "t_br.csv", index=False, sep=";", decimal=",", encoding="cp1252")
    fontes["csv_br"] = {"path": str(pasta / "t_br.csv")}
    df.to_excel(pasta / "t.xlsx", index=False, sheet_name="Pedidos")
    fontes["excel"] = {"path": str(pasta / "t.xlsx")}
    df.to_parquet(pasta / "t.parquet", index=False)
    fontes["parquet"] = {"path": str(pasta / "t.parquet")}
    con = sqlite3.connect(pasta / "t.sqlite")
    df.to_sql("pedidos", con, index=False)
    con.close()
    fontes["sqlite"] = {"path": str(pasta / "t.sqlite"), "table": "pedidos"}
    return fontes


@pytest.fixture
def fontes(tmp_path):
    return gravar(tabela(), tmp_path)


# ---------------------------------------------------------------- ler


def test_os_quatro_formatos_dao_a_mesma_tabela(fontes):
    base = tabela()
    for nome, fonte in fontes.items():
        df = tabdata.read_table(fonte)
        assert list(df.columns) == list(base.columns), nome
        assert len(df) == len(base), nome
        kinds = tabdata.detect_kinds(df)
        assert kinds == {"pedido_id": "id", "a": "number", "b": "number", "cor": "category",
                         "data": "date", "preco": "number", "classe": "category"}, (nome, kinds)
        a = tabdata.to_number(df["a"]).to_numpy()
        assert np.allclose(a, base["a"].to_numpy(), equal_nan=True), nome
        assert tabdata.to_category(df["classe"]).tolist() == base["classe"].tolist(), nome


def test_csv_brasileiro_com_virgula_e_acentos(tmp_path):
    caminho = tmp_path / "br.csv"
    caminho.write_bytes("Preço;Situação\n1.234,5;não\n2,25;sim\n".encode("cp1252"))
    df = tabdata.read_table({"path": str(caminho)})
    assert list(df.columns) == ["Preço", "Situação"]
    assert tabdata.to_number(df["Preço"]).tolist() == [1234.5, 2.25]
    assert df["Situação"].tolist() == ["não", "sim"]


def test_excel_lista_as_abas(fontes):
    assert tabdata.sheets(fontes["excel"]["path"]) == ["Pedidos"]
    df = tabdata.read_table({**fontes["excel"], "sheet": "Pedidos"}, max_rows=10)
    assert len(df) == 10


def test_formato_desconhecido(tmp_path):
    (tmp_path / "x.json").write_text("{}")
    with pytest.raises(ValueError, match="não lê arquivos .json"):
        tabdata.read_table({"path": str(tmp_path / "x.json")})


# ---------------------------------------------------------------- SQLite


def test_sqlite_tabelas_visoes_e_consulta(tmp_path):
    banco = tmp_path / "loja.db"
    con = sqlite3.connect(banco)
    con.executescript("""
        CREATE TABLE clientes (id INTEGER PRIMARY KEY, nome TEXT, cidade TEXT);
        CREATE TABLE compras (id INTEGER PRIMARY KEY, cliente INTEGER, valor REAL);
        INSERT INTO clientes VALUES (1, 'Ana', 'Recife'), (2, 'Bia', 'Natal');
        INSERT INTO compras VALUES (1, 1, 10.5), (2, 1, 20), (3, 2, 7);
        CREATE VIEW total AS SELECT cliente, SUM(valor) AS total FROM compras GROUP BY cliente;
    """)
    con.commit()
    con.close()

    tabelas = tabdata.sqlite_tables(banco)
    assert tabelas == [
        {"name": "clientes", "kind": "table", "rows": 2},
        {"name": "compras", "kind": "table", "rows": 3},
        {"name": "total", "kind": "view", "rows": None},
    ]
    visao = tabdata.read_table({"path": str(banco), "table": "total"})
    assert visao["total"].tolist() == [30.5, 7.0]
    juntas = tabdata.read_table({"path": str(banco), "query": """
        SELECT c.cidade, p.valor FROM compras p JOIN clientes c ON c.id = p.cliente ORDER BY p.id;
    """})
    assert juntas.values.tolist() == [["Recife", 10.5], ["Recife", 20.0], ["Natal", 7.0]]
    with pytest.raises(ValueError, match="Escolha a tabela"):
        tabdata.read_table({"path": str(banco)})


def test_sqlite_so_le(tmp_path):
    banco = tmp_path / "b.sqlite"
    con = sqlite3.connect(banco)
    con.executescript("CREATE TABLE t (x INTEGER); INSERT INTO t VALUES (1), (2);")
    con.commit()
    con.close()
    antes = banco.read_bytes()
    for sql in ("DELETE FROM t", "DROP TABLE t", "UPDATE t SET x = 9", "INSERT INTO t VALUES (3)"):
        with pytest.raises(ValueError):
            tabdata.read_table({"path": str(banco), "query": sql})
    assert banco.read_bytes() == antes
    assert tabdata.read_table({"path": str(banco), "table": "t"})["x"].tolist() == [1, 2]


# ---------------------------------------------------------------- tipos, resumo e avisos


def test_tipos_e_o_que_prever():
    df = pd.DataFrame({
        "texto": [f"comentário longo número {i} sobre o produto, com detalhes e opiniões" for i in range(60)],
        "nota": [1, 2, 3, 4, 5] * 12,
        "renda": np.linspace(1000, 9000, 60),
        "ok": [True, False] * 30,
    })
    kinds = tabdata.detect_kinds(df)
    assert kinds == {"texto": "text", "nota": "number", "renda": "number", "ok": "category"}
    assert tabdata.problem_type(df["nota"]) == "category"
    assert tabdata.problem_type(df["renda"]) == "number"
    assert tabdata.problem_type(df["ok"]) == "category"


def test_resumo_e_avisos():
    df = tabela()
    df["copia"] = df["classe"]  # entrega a resposta
    df["fixa"] = 7
    df["rara"] = np.where(np.arange(len(df)) < 8, "x", "y")
    kinds = tabdata.detect_kinds(df)
    resumo = {c["name"]: c for c in tabdata.summary(df, kinds)}
    assert resumo["a"]["missing"] == len(df[::23])
    assert resumo["cor"]["top"][0]["value"] in ("azul", "verde")
    assert resumo["data"]["min"].startswith("2024-01-01")

    avisos = {(w["code"], w["column"]) for w in tabdata.warnings(df, kinds, target="classe")}
    assert ("leak", "copia") in avisos
    assert ("id", "pedido_id") in avisos
    assert ("constant", "fixa") in avisos
    assert ("leak", "a") not in avisos
    raros = {(w["code"], w["column"]) for w in tabdata.warnings(df, kinds, target="rara")}
    assert ("imbalance", "rara") in raros


def test_marca_dos_dados():
    a = tabdata.fingerprint(tabela())
    assert a == tabdata.fingerprint(tabela())
    outra = tabela()
    outra.loc[5, "b"] = 99
    assert tabdata.fingerprint(outra)["hash"] != a["hash"]
    assert a["rows"] == 400


def test_nomes_das_entradas():
    nomes = tabdata.input_names(["Preço (R$)", "Preço", "preco", "2º lugar", "ação"])
    assert nomes == {"Preço (R$)": "Preco_R", "Preço": "Preco", "preco": "preco_2", "2º lugar": "c_2o_lugar",
                     "ação": "acao"}


# ---------------------------------------------------------------- preparo e ONNX


def preparar(df, alvo):
    kinds = tabdata.detect_kinds(df)
    colunas = tabdata.features(kinds, target=alvo)
    x = tabdata.model_frame(df, colunas, kinds)
    return x, kinds, colunas


@pytest.mark.parametrize("modelo", ["lightgbm", "xgboost"])
def test_classificador_no_onnx_responde_igual(tmp_path, modelo):
    from sklearn.pipeline import Pipeline

    df = tabela()
    x, kinds, colunas = preparar(df, "classe")
    assert colunas == ["a", "b", "cor", "preco"]
    y = df["classe"].to_numpy()
    if modelo == "lightgbm":
        import lightgbm
        m = lightgbm.LGBMClassifier(n_estimators=40, verbose=-1)
    else:
        import xgboost
        m = xgboost.XGBClassifier(n_estimators=40)
        y = (y == "sim").astype(int)
    pipe = Pipeline([("preparo", tabdata.build_preprocessor(x, kinds, scale="none")), ("modelo", m)]).fit(x, y)
    nomes = tabonnx.export_pipeline(pipe, colunas, kinds, tmp_path / "m.onnx", classifier=True)

    # Linhas novas: uma cor que o treino não viu, vazios em tudo.
    novas = pd.concat([x, pd.DataFrame({"a": [np.nan], "b": [np.nan], "cor": ["roxo"], "preco": [np.nan]})],
                      ignore_index=True)
    x32 = tabonnx.as_float32(novas, kinds)
    rel = tabonnx.check_equal(tmp_path / "m.onnx", novas, kinds, nomes,
                              {"label": pipe.predict(x32), "probabilities": pipe.predict_proba(x32)})
    assert rel["label_mismatches"] == 0
    acerto = (pipe.predict(x) == y).mean()
    assert acerto > 0.95


def test_regressor_no_onnx_responde_igual(tmp_path):
    import lightgbm
    from sklearn.pipeline import Pipeline

    df = tabela()
    x, kinds, colunas = preparar(df.drop(columns=["classe"]), "preco")
    y = df["preco"].to_numpy()
    pipe = Pipeline([("preparo", tabdata.build_preprocessor(x, kinds, scale="none")),
                     ("modelo", lightgbm.LGBMRegressor(n_estimators=60, verbose=-1))]).fit(x, y)
    nomes = tabonnx.export_pipeline(pipe, colunas, kinds, tmp_path / "r.onnx", classifier=False)
    x32 = tabonnx.as_float32(x, kinds)
    rel = tabonnx.check_equal(tmp_path / "r.onnx", x, kinds, nomes, {"value": pipe.predict(x32)})
    assert rel["value_max_diff"] < 1e-3


def test_categorias_raras_viram_outras():
    x = pd.DataFrame({"cor": ["azul"] * 98 + ["roxo", "ouro"]})
    kinds = {"cor": "category"}
    prep = tabdata.build_preprocessor(x, kinds, rare=0.05).fit(x)
    assert list(prep.get_feature_names_out()) == ["cor_azul"]
    saida = prep.transform(pd.DataFrame({"cor": ["azul", "roxo", "nunca vi"]}))
    assert saida.tolist() == [[1.0], [0.0], [0.0]]


def test_rede_do_pytorch_junta_ao_preparo(tmp_path):
    import torch

    from lerdo_trainer.onnx_utils import export_onnx

    df = tabela()
    x, kinds, colunas = preparar(df.drop(columns=["preco"]), "classe")
    prep = tabdata.build_preprocessor(x, kinds).fit(x)
    entrada = prep.transform(tabonnx.as_float32(x, kinds)).astype(np.float32)
    torch.manual_seed(0)
    rede = torch.nn.Sequential(torch.nn.Linear(entrada.shape[1], 16), torch.nn.ReLU(), torch.nn.Linear(16, 2),
                               torch.nn.Softmax(dim=1)).eval()
    export_onnx(rede, (1, entrada.shape[1]), tmp_path / "rede.onnx", ["probabilities"])
    preparo, nomes = tabonnx.export_preprocessor(prep, colunas, kinds)
    tabonnx.merge_network(preparo, tmp_path / "rede.onnx", tmp_path / "junto.onnx")
    with torch.no_grad():
        esperado = rede(torch.from_numpy(entrada)).numpy()
    rel = tabonnx.check_equal(tmp_path / "junto.onnx", x, kinds, nomes, {"probabilities": esperado})
    assert rel["probabilities_max_diff"] < 1e-5


# ---------------------------------------------------------------- o comando inspect


def test_comando_inspect(fontes, tmp_path):
    job = tmp_path / "job.json"
    job.write_text(json.dumps({"source": fontes["sqlite"], "target": "classe", "preview": 3}), encoding="utf-8")
    saida = subprocess.run([sys.executable, "-m", "lerdo_trainer", "inspect", "--job", str(job)],
                           cwd=TRAINER, capture_output=True, text=True, encoding="utf-8", timeout=120)
    eventos = [json.loads(linha[len("@@lerdo "):]) for linha in saida.stdout.splitlines()
               if linha.startswith("@@lerdo ")]
    assert eventos, saida.stderr
    info = eventos[-1]
    assert info["type"] == "table", info
    assert info["format"] == "sqlite"
    assert info["tables"] == [{"name": "pedidos", "kind": "table", "rows": 400}]
    assert info["problem"] == "category"
    assert info["suggested_target"] == "classe"
    assert len(info["preview"]) == 3
    assert info["fingerprint"]["rows"] == 400


def test_inspect_pede_a_tabela_do_banco(tmp_path):
    banco = tmp_path / "dois.db"
    con = sqlite3.connect(banco)
    con.executescript("CREATE TABLE a (x); CREATE TABLE b (y);")
    con.close()
    info = tabdata.inspect({"source": {"path": str(banco)}})
    assert [t["name"] for t in info["tables"]] == ["a", "b"]
    assert "columns" not in info


def test_inspect_sem_coluna_usa_a_sugerida(fontes):
    info = tabdata.inspect({"source": fontes["csv"]})
    assert info["suggested_target"] == "classe"
    assert info["problem"] == "category"
    # Os avisos da resposta também saem da sugerida (a coluna da resposta fica sem aviso de ID).
    assert not any(w["code"] == "id" and w["column"] == "classe" for w in info["warnings"])


def test_resumo_tem_o_histograma_e_os_mais_comuns():
    df = tabela()
    kinds = tabdata.detect_kinds(df)
    resumo = {c["name"]: c for c in tabdata.summary(df, kinds)}
    hist = resumo["b"]["hist"]
    assert len(hist["edges"]) == len(hist["counts"]) + 1
    assert sum(hist["counts"]) == df["b"].notna().sum()
    assert [t["value"] for t in resumo["cor"]["top"]][:2] in (["azul", "verde"], ["verde", "azul"])
    assert tabdata.histogram(pd.Series([5.0, 5.0])) == {"edges": [5.0, 5.0], "counts": [2]}


@pytest.mark.parametrize("formato,codigo", [
    ("dd/mm/aaaa", "%d/%m/%Y"),
    ("aaaammdd", "%Y%m%d"),
    ("dd/mm/aaaa hh:mm", "%d/%m/%Y %H:%M"),
    ("mm/dd/yy", "%m/%d/%y"),
    ("dd-mmm-aaaa", "%d-%b-%Y"),
    ("yyyy-mm-dd hh:nn:ss", "%Y-%m-%d %H:%M:%S"),
    ("%d.%m.%Y", "%d.%m.%Y"),
])
def test_formato_da_data_da_tela(formato, codigo):
    assert tabdata.strftime_format(formato) == codigo


def test_data_num_formato_que_nao_se_adivinha(tmp_path):
    # 20240131 parece um número, e 03/04/2024 seria lido como 3 de abril: o formato decide.
    csv = tmp_path / "vendas.csv"
    csv.write_text("quando;mes;valor\n20240131;04/03/2024;10\n20231201;12/25/2023;20\nxx;01/02/2024;30\n", encoding="utf-8")
    fonte = {"path": str(csv), "date_formats": {"quando": "aaaammdd", "mes": "mm/dd/aaaa"}}
    df = tabdata.read_table(fonte)
    assert df["quando"].dt.strftime("%Y-%m-%d").tolist()[:2] == ["2024-01-31", "2023-12-01"]
    assert df["mes"].dt.strftime("%Y-%m-%d").tolist() == ["2024-04-03", "2023-12-25", "2024-01-02"]
    info = tabdata.inspect({"source": fonte})
    assert info["kinds"]["quando"] == "date" and info["kinds"]["mes"] == "date"
    assert info["preview"][0][:2] == ["2024-01-31", "2024-04-03"]
    aviso = [w for w in info["warnings"] if w["code"] == "date_format"]
    assert aviso and aviso[0]["column"] == "quando" and "1 valores" in aviso[0]["message"]
    resumo = {i["name"]: i for i in info["summary"]}
    assert sum(resumo["mes"]["periods"]["counts"]) == 3 and "12/2023" in resumo["mes"]["periods"]["labels"]


def test_mes_por_extenso_em_portugues(tmp_path):
    csv = tmp_path / "d.csv"
    csv.write_text("dia\n31/jan/2024\n05/mar/2024\n10/dez/2023\n", encoding="utf-8")
    df = tabdata.read_table({"path": str(csv), "date_formats": {"dia": "dd/mmm/aaaa"}})
    assert df["dia"].dt.month.tolist() == [1, 3, 12]
