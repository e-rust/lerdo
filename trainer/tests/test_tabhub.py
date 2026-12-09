"""O download das tabelas (`tabhub`), sem rede: um `url:` com `file://`."""

import json
import zipfile

from lerdo_trainer import tabhub


def _events(capsys):
    out = capsys.readouterr().out
    return [json.loads(line.removeprefix("@@lerdo ")) for line in out.splitlines() if line.startswith("@@lerdo ")]


def test_nomes_e_partes():
    assert tabhub._openml_id("openml:adult/1590") == "1590"
    assert tabhub._openml_id("openml:61") == "61"
    info = tabhub._url("url:https://x.org/ETT-small/ETTh1.csv#OT")
    assert (info["file"], info["target"]) == ("ETTh1.csv", "OT")
    files = [("a/leia.txt", 10), ("a/dados.csv", 500), ("a/pequena.csv", 20), ("a/foto.png", 9000)]
    assert tabhub._table_in(files) == "a/dados.csv"
    assert tabhub._table_in([("x.png", 1)]) is None


def test_baixa_um_csv_e_um_zip(tmp_path, capsys):
    csv = tmp_path / "origem" / "clientes.csv"
    csv.parent.mkdir()
    csv.write_text("renda,idade,grupo\n" + "\n".join(f"{i},{20 + i % 40},{i % 3}" for i in range(50)), encoding="utf-8")
    zipped = tmp_path / "origem" / "pacote.zip"
    with zipfile.ZipFile(zipped, "w") as z:
        z.write(csv, "pasta/clientes.csv")
        z.writestr("pasta/LEIA.txt", "nada")

    for source, target in ((csv.as_uri() + "#grupo", "grupo"), (zipped.as_uri(), "")):
        dest = tmp_path / ("csv" if target else "zip")
        tabhub.run({"repo": f"url:{source}", "dest": str(dest), "task": "patterns", "plan": True})
        plan = [e for e in _events(capsys) if e["type"] == "plan"][0]
        assert plan["source"] == "table" and plan["task"] == "patterns"
        tabhub.run({"repo": f"url:{source}", "dest": str(dest), "task": "patterns", "source_text": "fonte"})
        done = [e for e in _events(capsys) if e["type"] == "done"][0]
        assert done["data"]["target"] == target
        assert done["rows"] == 50 and done["columns"] == 3
        assert (dest / "FONTE.txt").read_text(encoding="utf-8") == "fonte"
        assert not (dest / ".extract").exists()
