"""A tarefa Padrões: os grupos, as linhas estranhas, o mapa e o ONNX igual ao Python."""

import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd
import pytest

from lerdo_trainer import patterns


def nuvens(n: int = 1500, seed: int = 0) -> pd.DataFrame:
    """Três nuvens de clientes (a renda, a idade e o canal) e 1% de compras muito fora do normal,
    marcadas na coluna "fraude" (só para medir)."""
    rng = np.random.RandomState(seed)
    centers = [(2_000, 25, "app"), (8_000, 45, "loja"), (20_000, 60, "site")]
    rows = []
    for i in range(n):
        g = i % 3
        renda, idade, canal = centers[g]
        rows.append({"cliente": f"C{i:05d}", "renda": renda * rng.uniform(0.85, 1.15),
                     "idade": idade + rng.normal(0, 3), "canal": canal if rng.rand() > 0.05 else centers[(g + 1) % 3][2],
                     "compra": renda * 0.1 * rng.uniform(0.8, 1.2), "fraude": "não"})
    for i in range(n // 100):
        rows.append({"cliente": f"X{i:05d}", "renda": rng.uniform(1_000, 20_000), "idade": rng.uniform(20, 60),
                     "canal": "app", "compra": rng.uniform(15_000, 40_000), "fraude": "sim"})
    df = pd.DataFrame(rows)
    return df.sample(frac=1.0, random_state=seed).reset_index(drop=True)


def treinar(tmp_path, df, medir="", **train):
    tmp_path.mkdir(parents=True, exist_ok=True)
    csv = tmp_path / "clientes.csv"
    df.to_csv(csv, index=False)
    job = {
        "task": "patterns",
        "out_dir": str(tmp_path / "run"),
        "onnx_path": str(tmp_path / "padroes.onnx"),
        "data": {"source": {"path": str(csv)}, "target": medir},
        "train": {"model": "kmeans", "epochs": 60, "lr": 0.001, "patience": 10, "device": "cpu", **train},
    }
    eventos = []
    original = patterns.emit
    patterns.emit = lambda kind, **d: eventos.append({"type": kind, **d})
    try:
        patterns.run(job)
    finally:
        patterns.emit = original
    fim = [e for e in eventos if e["type"] == "done"]
    assert fim, eventos
    meta = json.loads((tmp_path / "padroes.json").read_text(encoding="utf-8"))
    return fim[-1], meta, eventos, csv


def test_tres_grupos_e_as_estranhas(tmp_path):
    fim, meta, eventos, csv = treinar(tmp_path, nuvens(), medir="fraude")
    # O número de grupos escolhido sozinho, pela silhueta (cada tentativa vai ao gráfico).
    assert fim["groups"] == 3, meta["silhouette_by_k"]
    assert fim["silhouette"] > 0.5
    assert [e["epoch"] for e in eventos if e["type"] == "metric"] == list(range(2, 11))
    # O identificador e a coluna só para medir ficam fora do treino.
    assert [c["name"] for c in meta["columns"]] == ["renda", "idade", "canal", "compra"]
    # As estranhas conhecidas ficam no topo da nota.
    assert fim["auc"] > 0.95
    assert fim["precision_at_k"] > 0.8
    # O que cada grupo tem de diferente: o canal de cada nuvem aparece.
    textos = " ".join(g["text"] for g in meta["profiles"])
    assert "canal = app" in textos and "canal = site" in textos, textos
    assert meta["check"]["group_mismatches"] <= 1
    assert meta["check"]["score_max_diff"] < 1e-3

    res = patterns.predict({"onnx": str(tmp_path / "padroes.onnx"), "source": {"path": str(csv)},
                            "save": str(tmp_path / "notas.csv")})
    assert res["rows"] == len(nuvens())
    assert sorted(g["size"] for g in res["groups"])[0] >= 450
    # Na tela, das mais estranhas para as menos; o "por quê" aponta a compra fora do normal.
    nota = res["columns"].index("nota")
    porque = res["columns"].index("por quê")
    primeiras = res["preview"][:10]
    assert float(primeiras[0][nota]) >= float(primeiras[-1][nota])
    assert sum("compra" in r[porque] for r in primeiras) >= 8, [r[porque] for r in primeiras]
    assert res["auc"] > 0.95
    assert len(res["map"]["x"]) == res["rows"]
    salvo = pd.read_csv(tmp_path / "notas.csv")
    assert list(salvo.columns[-4:]) == ["grupo", "nota", "estranha", "por quê"]
    assert salvo["cliente"].tolist() == nuvens()["cliente"].tolist()


def test_mistura_gaussiana_com_grupos_fixos(tmp_path):
    fim, meta, _, _ = treinar(tmp_path, nuvens(600), model="gmm", pt_groups=3, pt_mode="groups")
    assert fim["groups"] == 3
    assert "score" not in meta["outputs"] and "group_scores" in meta["outputs"]
    assert fim["silhouette"] > 0.5


@pytest.mark.skipif(not patterns.__dict__.get("AutoEncoder"), reason="sem o autoencoder")
def test_autoencoder_so_as_estranhas(tmp_path):
    pytest.importorskip("torch")
    fim, meta, eventos, _ = treinar(tmp_path, nuvens(900), medir="fraude", pt_mode="outliers",
                                    pt_outliers="autoencoder")
    assert "group" not in meta["outputs"]
    assert fim["auc"] > 0.9
    assert meta["check"]["score_max_diff"] < 1e-3
    # Sem os grupos, o gráfico do Treino mostra a perda do autoencoder por época.
    assert any("val_loss" in e for e in eventos if e["type"] == "metric")


def test_tabela_curta_demais(tmp_path):
    with pytest.raises(ValueError, match="pelo menos"):
        treinar(tmp_path, nuvens(9).head(10))


def test_comando_train_e_predict(tmp_path):
    df = nuvens(300)
    csv = tmp_path / "t.csv"
    df.to_csv(csv, index=False)
    job = {"task": "patterns", "out_dir": str(tmp_path / "run"), "onnx_path": str(tmp_path / "m.onnx"),
           "data": {"source": {"path": str(csv)}, "target": ""}, "train": {"model": "kmeans", "pt_groups": 3}}
    (tmp_path / "job.json").write_text(json.dumps(job), encoding="utf-8")

    def eventos(*args):
        out = subprocess.run([sys.executable, "-m", "lerdo_trainer", *args], capture_output=True, text=True,
                             encoding="utf-8", cwd=Path(__file__).parents[1])
        assert out.returncode == 0, out.stderr[-2000:]
        return [json.loads(line[len("@@lerdo "):]) for line in out.stdout.splitlines() if line.startswith("@@lerdo ")]

    fim = eventos("train", "--job", str(tmp_path / "job.json"))[-1]
    assert fim["type"] == "done" and fim["groups"] == 3
    (tmp_path / "pred.json").write_text(json.dumps({"onnx": str(tmp_path / "m.onnx"), "source": {"path": str(csv)}}),
                                        encoding="utf-8")
    res = eventos("predict", "--job", str(tmp_path / "pred.json"))[-1]
    assert res["type"] == "table_predictions" and res["task"] == "patterns"
