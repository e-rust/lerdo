"""As tabelas: ler (CSV, Excel, Parquet, SQLite), descobrir o tipo de cada coluna, o resumo e os
avisos da aba Dados, a marca dos dados e o preparo comum dos modelos de tabela.

A fonte é um dicionário (o `source` do job):

- `path`: o arquivo (`.csv`, `.txt`, `.tsv`, `.xlsx`, `.xlsm`, `.parquet`, `.sqlite`, `.sqlite3`, `.db`);
- `sheet`: no Excel, a aba (vazio: a primeira);
- `table` ou `query`: no SQLite, a tabela (ou visão) ou uma consulta `SELECT`.

Os tipos das colunas:

- `number`: entra como número (float), com os vazios preenchidos;
- `category`: entra como texto; as categorias raras e as novas viram "outras" (todas as colunas do
  one-hot em zero);
- `date`: não entra no preparo (serve para separar a validação e para as séries no tempo);
- `text`: texto livre, fica de fora nesta versão;
- `id`: identificador (um valor por linha), fica de fora.
"""

from __future__ import annotations

import csv
import hashlib
import re
import sqlite3
import unicodedata
from pathlib import Path
from urllib.parse import quote

import numpy as np
import pandas as pd

KINDS = ("number", "category", "date", "text", "id")
CSV_EXT = {".csv", ".txt", ".tsv"}
EXCEL_EXT = {".xlsx", ".xlsm"}
PARQUET_EXT = {".parquet", ".pq"}
SQLITE_EXT = {".sqlite", ".sqlite3", ".db"}
EXTENSIONS = CSV_EXT | EXCEL_EXT | PARQUET_EXT | SQLITE_EXT

# O vazio de uma categoria: o ONNX não tem "vazio" num texto, então ele vira esta categoria.
EMPTY = ""
ID_NAMES = re.compile(r"(^|[_\s])(id|cod|codigo|código|uuid|guid|chave|key)([_\s]|$)", re.IGNORECASE)


# ---------------------------------------------------------------- ler


def kind_of_file(path: str | Path) -> str:
    ext = Path(path).suffix.lower()
    if ext in CSV_EXT:
        return "csv"
    if ext in EXCEL_EXT:
        return "excel"
    if ext in PARQUET_EXT:
        return "parquet"
    if ext in SQLITE_EXT:
        return "sqlite"
    raise ValueError(
        f"O Lerdo não lê arquivos {ext or 'sem extensão'}: use CSV, Excel (.xlsx), Parquet ou SQLite (.sqlite, .db)."
    )


def read_table(source: dict, max_rows: int | None = None) -> pd.DataFrame:
    """A tabela inteira (ou as primeiras `max_rows` linhas)."""
    path = Path(source["path"])
    if not path.is_file():
        raise FileNotFoundError(f"Não achei o arquivo {path}.")
    kind = kind_of_file(path)
    if kind == "csv":
        df = _read_csv(path, max_rows)
    elif kind == "excel":
        sheet = source.get("sheet") or 0
        df = pd.read_excel(path, sheet_name=sheet, nrows=max_rows, engine="openpyxl")
    elif kind == "parquet":
        df = pd.read_parquet(path)
        if max_rows is not None:
            df = df.head(max_rows)
    else:
        df = _read_sqlite(path, source, max_rows)
    df.columns = _unique_names([str(c).strip() or f"coluna {i + 1}" for i, c in enumerate(df.columns)])
    df = df.reset_index(drop=True)
    failed = {}
    for col, fmt in (source.get("date_formats") or {}).items():
        if col in df.columns and str(fmt).strip():
            df[col], failed[col] = parse_date(df[col], str(fmt))
    date_failed = {c: (n, source["date_formats"][c]) for c, n in failed.items() if n}
    # As colunas calculadas e os filtros do projeto (a aba Dados não para num erro: ela o mostra).
    strict = bool(source.get("strict", True))
    derived_errors = add_derived(df, source.get("derived") or [], strict=strict)
    df, filtered = apply_filters(df, source.get("filters") or [], strict=strict)
    # Os valores fora do formato, para o aviso da aba Dados.
    df.attrs["date_failed"] = date_failed
    df.attrs["derived_errors"] = derived_errors
    df.attrs["filtered"] = filtered
    return df


# ---------------------------------------------------------------- colunas calculadas

# As partes de uma data: o nome da parte (o do projeto) e o fim do nome da coluna nova.
DATE_PARTS = {
    "year": "ano", "quarter": "trimestre", "month": "mes", "week": "semana", "day": "dia",
    "weekday": "dia_semana", "weekend": "fim_de_semana", "hour": "hora",
}
WEEKDAYS = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"]


def derived_name(spec: dict) -> str:
    """O nome da coluna calculada: o dado, ou `<coluna>_<parte>` numa parte de data."""
    name = str(spec.get("name") or "").strip()
    if name:
        return name
    if spec.get("part"):
        return f"{spec.get('column', '')}_{DATE_PARTS.get(spec['part'], spec['part'])}"
    return str(spec.get("formula") or "").strip()


def add_derived(df: pd.DataFrame, derived: list[dict], strict: bool = True) -> dict[str, str]:
    """Acrescenta as colunas calculadas no fim de `df` (na ordem: uma pode usar a anterior).

    Devolve o erro de cada uma que não deu (com `strict`, o primeiro erro sobe como ValueError).
    Uma coluna que já existe com o mesmo nome fica como está (a tabela já veio calculada).
    """
    errors: dict[str, str] = {}
    for spec in derived:
        name = derived_name(spec)
        if not name or name in df.columns:
            continue
        try:
            df[name] = _derived_values(df, spec)
        except (ValueError, KeyError, TypeError, ZeroDivisionError, SyntaxError) as e:
            message = str(e) if not isinstance(e, SyntaxError) else f"a conta não está bem escrita ({e.msg})"
            if strict:
                raise ValueError(f"A coluna calculada \"{name}\": {message}") from e
            errors[name] = message
    return errors


def _derived_values(df: pd.DataFrame, spec: dict) -> pd.Series:
    part = spec.get("part")
    if part:
        column = spec.get("column", "")
        if column not in df.columns:
            raise ValueError(f"a tabela não tem a coluna \"{column}\"")
        if part not in DATE_PARTS:
            raise ValueError(f"não conheço a parte \"{part}\" de uma data")
        d = to_date(df[column])
        if d.notna().sum() == 0:
            raise ValueError(f"nenhum valor de \"{column}\" virou data (diga o formato da data no painel da coluna)")
        # Inteiros com vazio (Int64): a prévia mostra "5", e não "5.0".
        if part == "year":
            return d.dt.year.astype("Int64")
        if part == "quarter":
            return d.dt.quarter.astype("Int64")
        if part == "month":
            return d.dt.month.astype("Int64")
        if part == "week":
            return d.dt.isocalendar().week.astype("Int64")
        if part == "day":
            return d.dt.day.astype("Int64")
        if part == "hour":
            return d.dt.hour.astype("Int64")
        day = d.dt.day_of_week
        if part == "weekday":
            return day.map(lambda i: WEEKDAYS[int(i)] if pd.notna(i) else EMPTY).astype(object)
        return day.map(lambda i: ("sim" if int(i) >= 5 else "não") if pd.notna(i) else EMPTY).astype(object)
    formula = str(spec.get("formula") or "").strip()
    if not formula:
        raise ValueError("escreva a conta (ex.: preco / area_m2)")
    return evaluate(df, formula)


# A conta: o `ast` do Python com só o que a tela promete (sem eval).
_FUNCTIONS = {
    "abs": lambda a: np.abs(a), "log": lambda a: np.log(a), "log10": lambda a: np.log10(a),
    "exp": lambda a: np.exp(a), "sqrt": lambda a: np.sqrt(a), "round": lambda a, n=0: np.round(a, int(n)),
    "min": lambda a, b: np.fmin(a, b), "max": lambda a, b: np.fmax(a, b),
}


def evaluate(df: pd.DataFrame, formula: str) -> pd.Series:
    """Uma conta com as colunas: `preco / area_m2`, `[valor total] * 2`, `data_fim - data_inicio` (dias)."""
    import ast

    names: dict[str, str] = {}

    def bracket(m: re.Match) -> str:
        key = f"__c{len(names)}__"
        names[key] = m.group(1).strip()
        return key

    text = re.sub(r"\[([^\]]+)\]", bracket, formula)
    tree = ast.parse(text, mode="eval")
    columns = {ascii_name(c): c for c in df.columns}

    def column(name: str):
        real = names.get(name, name)
        if real not in df.columns:
            real = columns.get(ascii_name(real), real)
        if real not in df.columns:
            raise ValueError(f"a tabela não tem a coluna \"{real}\" (um nome com espaço vai entre colchetes: [valor total])")
        s = df[real]
        if pd.api.types.is_datetime64_any_dtype(s):
            return s
        n = to_number(s)
        if n.notna().sum() == 0 and s.notna().any():
            d = to_date(s)
            if d.notna().mean() >= 0.75:
                return d
            raise ValueError(f"\"{real}\" não é uma coluna de números")
        return n

    def is_date(v) -> bool:
        return isinstance(v, pd.Series) and pd.api.types.is_datetime64_any_dtype(v)

    def walk(node):
        if isinstance(node, ast.Expression):
            return walk(node.body)
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)) and not isinstance(node.value, bool):
            return float(node.value)
        if isinstance(node, ast.Name):
            return column(node.id)
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)):
            v = walk(node.operand)
            return -v if isinstance(node.op, ast.USub) else v
        if isinstance(node, ast.BinOp):
            a, b = walk(node.left), walk(node.right)
            if is_date(a) or is_date(b):
                if isinstance(node.op, ast.Sub) and is_date(a) and is_date(b):
                    return (a - b).dt.total_seconds() / 86400.0
                raise ValueError("com datas, a conta só subtrai uma da outra (dá os dias entre elas)")
            ops = {ast.Add: np.add, ast.Sub: np.subtract, ast.Mult: np.multiply, ast.Div: np.divide,
                   ast.FloorDiv: np.floor_divide, ast.Mod: np.mod, ast.Pow: np.power}
            op = ops.get(type(node.op))
            if op is None:
                raise ValueError("a conta só aceita + - * / // % **")
            with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
                return op(a, b)
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in _FUNCTIONS and not node.keywords:
            args = [walk(a) for a in node.args]
            if any(is_date(a) for a in args):
                raise ValueError(f"{node.func.id}() é para números")
            with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
                return _FUNCTIONS[node.func.id](*args)
        raise ValueError("a conta só aceita colunas, números, + - * / // % **, parênteses e "
                         + ", ".join(f"{f}()" for f in _FUNCTIONS))

    value = walk(tree)
    if not isinstance(value, pd.Series):
        raise ValueError("a conta não usa nenhuma coluna")
    out = pd.Series(np.asarray(value, dtype=float), index=df.index)
    return out.replace([np.inf, -np.inf], np.nan)


def filter_note(df: pd.DataFrame) -> str | None:
    """A frase do registro do treino: quantas linhas os filtros tiraram."""
    f = df.attrs.get("filtered") or {}
    removed = int(f.get("before", 0)) - int(f.get("after", 0))
    if not f.get("removed"):
        return None
    return f"Os filtros tiraram {removed} de {f.get('before', 0)} linhas"


def read_for_model(source: dict, meta: dict) -> pd.DataFrame:
    """Uma tabela para o ONNX: a lida, com as colunas calculadas que o modelo pede (as do `.json`)."""
    df = read_table(source)
    add_derived(df, meta.get("derived") or [], strict=False)
    return df


# ---------------------------------------------------------------- filtros

FILTER_OPS = ("=", "!=", "<", "<=", ">", ">=", "contains", "empty")


def apply_filters(df: pd.DataFrame, filters: list[dict], strict: bool = True) -> tuple[pd.DataFrame, dict]:
    """Tira as linhas que algum filtro pega. Devolve a tabela e o resumo para a aba Dados:
    `{"before": n, "after": m, "removed": [por filtro], "errors": {índice: erro}}`."""
    info: dict = {"before": int(len(df)), "after": int(len(df)), "removed": [], "errors": {}}
    if not filters:
        return df, info
    out = pd.Series(False, index=df.index)
    for i, f in enumerate(filters):
        try:
            hit = filter_mask(df, f)
        except ValueError as e:
            if strict:
                raise ValueError(f"O filtro {i + 1}: {e}") from e
            info["errors"][str(i)] = str(e)
            info["removed"].append(0)
            continue
        info["removed"].append(int(hit.sum()))
        out |= hit
    kept = df[~out].reset_index(drop=True)
    info["after"] = int(len(kept))
    return kept, info


def filter_mask(df: pd.DataFrame, f: dict) -> pd.Series:
    """As linhas que o filtro tira."""
    column, op, value = f.get("column", ""), f.get("op", "="), str(f.get("value", "")).strip()
    if column not in df.columns:
        raise ValueError(f"a tabela não tem a coluna \"{column}\"")
    if op not in FILTER_OPS:
        raise ValueError(f"não conheço a condição \"{op}\"")
    s = df[column]
    empty = s.isna() | (s.astype("string").str.strip() == "").fillna(True)
    if op == "empty":
        return empty.astype(bool)
    if op == "contains":
        if not value:
            raise ValueError("escreva o texto que a coluna contém")
        return s.astype("string").str.contains(value, case=False, regex=False).fillna(False).astype(bool)
    if value == "" and op in ("=", "!="):
        # "= (vazio)" é o mesmo que está vazia; "≠ (vazio)" tira as que têm valor.
        return (empty if op == "=" else ~empty).astype(bool)
    left, right = _comparable(s, value)
    if op in ("=", "!="):
        hit = left == right
        if op == "!=":
            hit = ~hit & ~empty  # a vazia não é "diferente": tire-a com "está vazia"
        return hit.fillna(False).astype(bool)
    if isinstance(right, str):
        raise ValueError(f"\"{column}\" não é número nem data: use = , ≠ ou contém")
    ops = {"<": left < right, "<=": left <= right, ">": left > right, ">=": left >= right}
    return ops[op].fillna(False).astype(bool)


def _comparable(s: pd.Series, value: str):
    """A coluna e o valor no mesmo tipo: data, número ou texto."""
    if pd.api.types.is_datetime64_any_dtype(s):
        d = to_date(pd.Series([value]))[0]
        if pd.isna(d):
            raise ValueError(f"\"{value}\" não é uma data (ex.: 31/12/2024)")
        return s, d
    number = to_number(pd.Series([value]))[0]
    n = to_number(s)
    filled = s.notna() & (s.astype("string").str.strip() != "").fillna(False)
    if pd.notna(number) and filled.any() and n[filled].notna().mean() >= 0.9:
        return n, float(number)
    # Uma data escrita como texto (a coluna ainda não foi lida como data).
    if re.search(r"\d[/.-]\d", value) and filled.any():
        d = to_date(s)
        if d[filled].notna().mean() >= 0.75:
            day = to_date(pd.Series([value]))[0]
            if pd.notna(day):
                return d, day
    return s.astype("string").str.strip(), value


# ---------------------------------------------------------------- o formato da data

# As partes que a pessoa escreve no formato (como no Excel e no Delphi) e o que viram no strftime.
# A ordem importa: as mais longas primeiro. "mm" depois de hora ("hh:mm") são os minutos.
_DATE_TOKENS = [
    ("aaaa", "%Y"), ("yyyy", "%Y"), ("aa", "%y"), ("yy", "%y"),
    ("mmmm", "%B"), ("mmm", "%b"), ("mm", "%m"), ("m", "%m"),
    ("dd", "%d"), ("d", "%d"),
    ("hh", "%H"), ("h", "%H"), ("nn", "%M"), ("ss", "%S"), ("s", "%S"),
]


def strftime_format(fmt: str) -> str:
    """O formato da tela (`dd/mm/aaaa`, `aaaammdd`, `dd/mm/aaaa hh:mm`) no formato do Python.

    Um formato que já tem `%` (`%d/%m/%Y`) vale como está.
    """
    fmt = fmt.strip()
    if "%" in fmt:
        return fmt
    out, i, after_hour = [], 0, False
    low = fmt.lower()
    while i < len(fmt):
        for token, code in _DATE_TOKENS:
            if low.startswith(token, i):
                if token in ("mm", "m") and after_hour:
                    code = "%M"  # hh:mm: os minutos
                after_hour = code == "%H" or (after_hour and code not in ("%Y", "%y", "%d", "%m", "%b", "%B"))
                out.append(code)
                i += len(token)
                break
        else:
            out.append("%%" if fmt[i] == "%" else fmt[i])
            i += 1
    return "".join(out)


_MONTHS_PT = {
    "janeiro": "January", "fevereiro": "February", "março": "March", "marco": "March", "abril": "April",
    "maio": "May", "junho": "June", "julho": "July", "agosto": "August", "setembro": "September",
    "outubro": "October", "novembro": "November", "dezembro": "December",
    "jan": "Jan", "fev": "Feb", "mar": "Mar", "abr": "Apr", "mai": "May", "jun": "Jun", "jul": "Jul",
    "ago": "Aug", "set": "Sep", "out": "Oct", "nov": "Nov", "dez": "Dec",
}


def parse_date(s: pd.Series, fmt: str) -> tuple[pd.Series, int]:
    """A coluna como data, no formato dado, e quantos valores não seguiram o formato (ficam vazios)."""
    if pd.api.types.is_datetime64_any_dtype(s):
        return s, 0
    code = strftime_format(fmt)
    text = s.astype("string").str.strip()
    # Um número inteiro lido do CSV (20240131) volta a ser o texto que estava no arquivo.
    if pd.api.types.is_numeric_dtype(s):
        text = s.map(lambda v: "" if pd.isna(v) else (str(int(v)) if float(v).is_integer() else str(v))).astype("string")
    if "%b" in code or "%B" in code:
        # Os meses em português ("31/jan/2024", "5 de março de 2024") viram os do Python.
        names = "|".join(sorted(_MONTHS_PT, key=len, reverse=True))
        text = text.str.replace(rf"(?i)(?<![a-zà-ú])({names})(?![a-zà-ú])", lambda m: _MONTHS_PT[m.group(1).lower()], regex=True)
    parsed = pd.to_datetime(text, format=code, errors="coerce")
    failed = int((parsed.isna() & text.notna() & (text != "")).sum())
    return parsed, failed


def sheets(path: str | Path) -> list[str]:
    """As abas de um Excel."""
    from openpyxl import load_workbook

    book = load_workbook(path, read_only=True)
    try:
        return list(book.sheetnames)
    finally:
        book.close()


def connect_readonly(path: str | Path) -> sqlite3.Connection:
    """O banco aberto só para leitura: nem uma consulta com DELETE consegue mudar o arquivo."""
    uri = "file:" + quote(Path(path).resolve().as_posix(), safe="/:") + "?mode=ro"
    con = sqlite3.connect(uri, uri=True)
    con.execute("PRAGMA query_only = ON")
    return con


def sqlite_tables(path: str | Path) -> list[dict]:
    """As tabelas e as visões do banco, com o número de linhas das tabelas."""
    con = connect_readonly(path)
    try:
        rows = con.execute(
            "SELECT name, type FROM sqlite_master WHERE type IN ('table', 'view') "
            "AND name NOT LIKE 'sqlite_%' ORDER BY type, name"
        ).fetchall()
        out = []
        for name, kind in rows:
            count = None
            if kind == "table":
                count = con.execute(f"SELECT COUNT(*) FROM {_quote_ident(name)}").fetchone()[0]
            out.append({"name": name, "kind": "view" if kind == "view" else "table", "rows": count})
        return out
    finally:
        con.close()


def _read_sqlite(path: Path, source: dict, max_rows: int | None) -> pd.DataFrame:
    query = (source.get("query") or "").strip().rstrip(";").strip()
    table = (source.get("table") or "").strip()
    if not query and not table:
        names = [t["name"] for t in sqlite_tables(path)]
        if len(names) != 1:
            raise ValueError("Escolha a tabela do banco (ou escreva uma consulta).")
        table = names[0]
    sql = query or f"SELECT * FROM {_quote_ident(table)}"
    if max_rows is not None:
        sql = f"SELECT * FROM ({sql}) LIMIT {int(max_rows)}"
    con = connect_readonly(path)
    try:
        return pd.read_sql_query(sql, con)
    except (sqlite3.Error, pd.errors.DatabaseError) as e:
        text = str(e).lower()
        if "readonly" in text or "query_only" in text or "read-only" in text:
            raise ValueError("O Lerdo só lê o banco: a consulta tem que ser um SELECT.") from e
        raise ValueError(f"A consulta não rodou no banco: {e}") from e
    finally:
        con.close()


def _quote_ident(name: str) -> str:
    return '"' + name.replace('"', '""') + '"'


def _read_csv(path: Path, max_rows: int | None) -> pd.DataFrame:
    raw = path.read_bytes()[:256 * 1024]
    encoding = _encoding(raw)
    sample = raw.decode(encoding, errors="replace")
    sep = _separator(sample, path.suffix.lower())
    # O CSV do Excel brasileiro: ponto e vírgula entre as colunas e vírgula nos decimais.
    decimal = "," if sep == ";" and re.search(r"\d,\d", sample) else "."
    return pd.read_csv(path, sep=sep, decimal=decimal, encoding=encoding, nrows=max_rows, low_memory=False)


def _encoding(raw: bytes) -> str:
    for encoding in ("utf-8-sig", "cp1252"):
        try:
            raw.decode(encoding)
            return encoding
        except UnicodeDecodeError as e:
            # O corte do pedaço lido pode partir um caractere no fim: isso não conta.
            if encoding == "utf-8-sig" and e.start >= len(raw) - 3:
                return encoding
    return "latin-1"


def _separator(sample: str, ext: str) -> str:
    if ext == ".tsv":
        return "\t"
    lines = [line for line in sample.splitlines()[:50] if line.strip()]
    try:
        return csv.Sniffer().sniff("\n".join(lines), delimiters=",;\t|").delimiter
    except csv.Error:
        counts = {s: sum(line.count(s) for line in lines) for s in ",;\t|"}
        return max(counts, key=counts.get) if any(counts.values()) else ","


def _unique_names(names: list[str]) -> list[str]:
    seen: dict[str, int] = {}
    out = []
    for name in names:
        if name in seen:
            seen[name] += 1
            name = f"{name} ({seen[name]})"
        seen.setdefault(name, 1)
        out.append(name)
    return out


# ---------------------------------------------------------------- tipos


def detect_kinds(df: pd.DataFrame) -> dict[str, str]:
    return {col: detect_kind(df[col], col) for col in df.columns}


def detect_kind(s: pd.Series, name: str = "") -> str:
    values = s.dropna()
    n = len(values)
    if n == 0:
        return "category"
    if pd.api.types.is_bool_dtype(s):
        return "category"
    if pd.api.types.is_datetime64_any_dtype(s):
        return "date"
    distinct = values.nunique()
    unique_ratio = distinct / n
    if pd.api.types.is_numeric_dtype(s):
        integer = pd.api.types.is_integer_dtype(s) or bool(np.all(np.mod(values, 1) == 0))
        if integer and n >= 20 and distinct == n and (ID_NAMES.search(name) or _is_sequence(values)):
            return "id"
        return "number"
    text = values.astype(str).str.strip()
    if _numbers_ratio(text) >= 0.95:
        return "number"
    if _dates_ratio(text) >= 0.9:
        return "date"
    length = text.str.len().mean()
    if n >= 20 and unique_ratio > 0.95:
        return "text" if length > 40 else "id"
    if length > 60 or (n >= 50 and unique_ratio > 0.5):
        return "text"
    return "category"


def _is_sequence(values: pd.Series) -> bool:
    diffs = np.diff(np.sort(values.to_numpy(dtype=float)))
    return len(diffs) > 0 and bool(np.all(diffs == 1))


def _numbers_ratio(text: pd.Series) -> float:
    return float(to_number(text).notna().mean())


def _dates_ratio(text: pd.Series) -> float:
    sample = text.head(200)
    if not sample.str.contains(r"\d", regex=True).all():
        return 0.0
    if sample.str.fullmatch(r"[+-]?\d+([.,]\d+)?").any():
        return 0.0  # números soltos (anos, códigos) não são datas
    return float(to_date(sample).notna().mean())


def to_number(s: pd.Series) -> pd.Series:
    """A coluna como número; aceita a vírgula decimal ("1,5") e o milhar com ponto ("1.234,5")."""
    if pd.api.types.is_bool_dtype(s):
        return s.astype(float)
    if pd.api.types.is_numeric_dtype(s):
        return s.astype(float)
    text = s.astype("string").str.strip()
    # Float desde o começo: um "20" (inteiro) e um "10,5" na mesma coluna não brigam pelo tipo.
    plain = pd.to_numeric(text, errors="coerce").astype("Float64")
    comma = text.str.contains(",", regex=False, na=False)
    if comma.any():
        br = text.where(comma).str.replace(".", "", regex=False).str.replace(",", ".", regex=False)
        plain = plain.where(~comma, pd.to_numeric(br, errors="coerce"))
    return plain.astype(float)


def to_date(s: pd.Series) -> pd.Series:
    if pd.api.types.is_datetime64_any_dtype(s):
        return s
    text = s.astype("string").str.strip()
    iso = pd.to_datetime(text, errors="coerce", format="ISO8601")
    if iso.notna().mean() >= 0.9:
        return iso
    return pd.to_datetime(text, errors="coerce", dayfirst=True, format="mixed")


def to_category(s: pd.Series) -> pd.Series:
    """A coluna como texto, com o vazio como a categoria `EMPTY` (o mesmo que o ONNX recebe)."""
    text = s.astype("string")
    if pd.api.types.is_float_dtype(s):
        # 1.0 e 1 são a mesma categoria
        text = s.map(lambda v: "" if pd.isna(v) else (str(int(v)) if float(v).is_integer() else str(v))).astype("string")
    return text.fillna(EMPTY).str.strip().astype(object)


def problem_type(s: pd.Series, kind: str | None = None) -> str:
    """O que prever numa coluna: `category` (uma categoria) ou `number` (um número)."""
    kind = kind or detect_kind(s)
    if kind != "number":
        return "category"
    values = to_number(s).dropna()
    if len(values) and np.all(np.mod(values, 1) == 0) and values.nunique() <= 10:
        return "category"  # 0/1, notas de 1 a 5
    return "number"


# ---------------------------------------------------------------- o resumo e os avisos


TOP_VALUES = 10
HIST_BINS = 12


def histogram(values: pd.Series, bins: int = HIST_BINS) -> dict:
    """As faixas e quantas linhas caem em cada uma (o gráfico da coluna na aba Dados)."""
    arr = values.to_numpy(dtype="float64")
    arr = arr[np.isfinite(arr)]
    if not len(arr):
        return {"edges": [], "counts": []}
    lo, hi = float(arr.min()), float(arr.max())
    if lo == hi:
        return {"edges": [lo, hi], "counts": [int(len(arr))]}
    counts, edges = np.histogram(arr, bins=min(bins, max(1, len(np.unique(arr)))))
    return {"edges": [float(e) for e in edges], "counts": [int(c) for c in counts]}


def date_periods(values: pd.Series) -> dict:
    """Quantas linhas em cada período (o gráfico da data na aba Dados): por dia num período curto,
    por mês até uns anos e por ano depois disso."""
    days = (values.max() - values.min()).days
    if days <= 62:
        freq, fmt = "D", "%d/%m"
    elif days <= 365 * 4:
        freq, fmt = "M", "%m/%Y"
    else:
        freq, fmt = "Y", "%Y"
    counts = values.dt.to_period(freq).value_counts().sort_index()
    return {"labels": [p.strftime(fmt) for p in counts.index], "counts": [int(c) for c in counts]}


def summary(df: pd.DataFrame, kinds: dict[str, str]) -> list[dict]:
    out = []
    for col in df.columns:
        s = df[col]
        kind = kinds.get(col, "category")
        item = {
            "name": col,
            "kind": kind,
            "missing": int(s.isna().sum() + (s.astype("string").str.strip() == "").sum()),
            "distinct": int(s.nunique(dropna=True)),
        }
        if kind == "number":
            values = to_number(s).dropna()
            if len(values):
                item.update(min=float(values.min()), max=float(values.max()), mean=float(values.mean()))
                item["hist"] = histogram(values)
        elif kind == "date":
            values = to_date(s).dropna()
            if len(values):
                item.update(min=values.min().isoformat(), max=values.max().isoformat())
                item["periods"] = date_periods(values)
        elif kind == "category":
            top = to_category(s).value_counts().head(TOP_VALUES)
            item["top"] = [{"value": str(v), "count": int(c)} for v, c in top.items()]
        out.append(item)
    return out


def warnings(df: pd.DataFrame, kinds: dict[str, str], target: str | None = None) -> list[dict]:
    """O que pode atrapalhar o treino, uma frase por aviso."""
    out = []
    rows = len(df)
    if rows == 0:
        return [{"code": "empty", "column": None, "message": "A tabela não tem nenhuma linha."}]
    for col in df.columns:
        s = df[col]
        failed, fmt = df.attrs.get("date_failed", {}).get(col, (0, ""))
        if failed:
            out.append({"code": "date_format", "column": col,
                        "message": f"{failed} valores de \"{col}\" não seguem o formato \"{fmt}\" e ficaram vazios."})
        empty = float(s.isna().mean())
        if empty >= 0.5:
            out.append({"code": "mostly_empty", "column": col,
                         "message": f"\"{col}\" está {round(empty * 100)}% vazia."})
        if col == target:
            continue
        if kinds.get(col) == "id":
            out.append({"code": "id", "column": col,
                        "message": f"\"{col}\" parece um identificador (um valor por linha) e fica fora do treino."})
        elif s.nunique(dropna=False) <= 1:
            out.append({"code": "constant", "column": col,
                        "message": f"\"{col}\" tem o mesmo valor em todas as linhas e não ajuda o modelo."})
    if target and target in df.columns:
        out.extend(_target_warnings(df, kinds, target))
    return out


def formula_columns(formula: str) -> set[str]:
    """Os nomes que uma conta usa (os entre colchetes e os soltos), para o aviso de vazamento."""
    names = {m.strip() for m in re.findall(r"\[([^\]]+)\]", formula)}
    names |= set(re.findall(r"[^\W\d][\w]*", re.sub(r"\[[^\]]+\]", " ", formula)))
    return names


def derived_warnings(derived: list[dict], target: str | None) -> list[dict]:
    """Uma conta que usa a coluna a prever entrega a resposta ao modelo."""
    out = []
    if not target:
        return out
    for d in derived:
        if d.get("formula") and (target in formula_columns(d["formula"])
                                 or ascii_name(target) in formula_columns(d["formula"])):
            name = derived_name(d)
            out.append({"code": "derived_leak", "column": name,
                        "message": f"\"{name}\" usa \"{target}\", a coluna a prever: ela entrega a resposta "
                                   f"e não existe na hora de prever. Tire-a ou tire-a do treino."})
    return out


def _target_warnings(df: pd.DataFrame, kinds: dict[str, str], target: str) -> list[dict]:
    out = []
    y = df[target]
    known = y.notna()
    if known.sum() < len(df):
        out.append({"code": "target_missing", "column": target,
                    "message": f"{int((~known).sum())} linhas estão sem \"{target}\" e ficam fora do treino."})
    kind = problem_type(y, kinds.get(target))
    if kind == "category":
        counts = to_category(y[known]).value_counts()
        if len(counts) >= 2 and counts.iloc[-1] / counts.sum() < 0.05:
            out.append({"code": "imbalance", "column": target,
                        "message": f"A classe \"{counts.index[-1]}\" tem só {int(counts.iloc[-1])} linhas "
                                   f"({counts.iloc[-1] / counts.sum():.1%}): o equilíbrio das classes ajuda."})
        if len(counts) < 2:
            out.append({"code": "one_class", "column": target,
                        "message": f"\"{target}\" tem uma só categoria: não há o que prever."})
    for col in df.columns:
        if col == target or kinds.get(col) not in ("number", "category"):
            continue
        if _leaks(df[col][known], y[known], kinds[col], kind):
            out.append({"code": "leak", "column": col,
                        "message": f"\"{col}\" quase entrega \"{target}\": confira se ela existe antes da resposta "
                                   f"(senão o acerto no teste será bem pior que no treino)."})
    return out


def _leaks(x: pd.Series, y: pd.Series, xkind: str, ykind: str) -> bool:
    if len(x) < 30:
        return False
    if xkind == "number" and ykind == "number":
        a, b = to_number(x), to_number(y)
        ok = a.notna() & b.notna()
        if ok.sum() < 30 or a[ok].std() == 0 or b[ok].std() == 0:
            return False
        return abs(float(np.corrcoef(a[ok], b[ok])[0, 1])) > 0.98
    if xkind == "category" and ykind == "category":
        xs, ys = to_category(x), to_category(y)
        if xs.nunique() > len(xs) * 0.5 or xs.nunique() < ys.nunique():
            return False
        majority = pd.crosstab(xs, ys).max(axis=1).sum()
        return majority / len(xs) > 0.99
    return False


# ---------------------------------------------------------------- a marca dos dados


def fingerprint(df: pd.DataFrame) -> dict:
    """As linhas e um hash do conteúdo: dois treinos com a mesma marca viram os mesmos dados."""
    digest = hashlib.sha256()
    digest.update("\x1f".join(map(str, df.columns)).encode("utf-8"))
    if len(df):
        hashed = pd.util.hash_pandas_object(df.astype("string"), index=False).to_numpy()
        digest.update(hashed.tobytes())
    return {"rows": int(len(df)), "columns": int(df.shape[1]), "hash": digest.hexdigest()[:16]}


# ---------------------------------------------------------------- o preparo


def features(kinds: dict[str, str], target: str | None = None, ignored: list[str] | None = None) -> list[str]:
    """As colunas que entram no modelo, na ordem da tabela."""
    skip = set(ignored or [])
    return [c for c, k in kinds.items() if k in ("number", "category") and c != target and c not in skip]


def model_frame(df: pd.DataFrame, columns: list[str], kinds: dict[str, str]) -> pd.DataFrame:
    """As colunas no formato do preparo (e do ONNX): números em float, categorias em texto."""
    out = {}
    for col in columns:
        out[col] = to_number(df[col]) if kinds[col] == "number" else to_category(df[col])
    return pd.DataFrame(out, index=df.index)


def frequent_categories(x: pd.DataFrame, kinds: dict[str, str], rare: float = 0.01) -> dict[str, list[str]]:
    """As categorias que ficam (as do treino com pelo menos `rare` das linhas); as outras viram "outras"."""
    out = {}
    for col in x.columns:
        if kinds[col] != "category":
            continue
        share = x[col].value_counts(normalize=True)
        keep = sorted(str(v) for v, f in share.items() if f >= rare)
        out[col] = keep or sorted(str(v) for v in share.index[:1])
    return out


def build_preprocessor(x_train: pd.DataFrame, kinds: dict[str, str], scale: str = "standard",
                       impute: str = "median", rare: float = 0.01):
    """O `ColumnTransformer` do preparo, aprendido só no treino (o `fit` fica com quem chama).

    - números: os vazios pela mediana, a média ou zero; a escala padronizada, de 0 a 1 ou nenhuma;
    - categorias: o one-hot das categorias frequentes do treino; as raras e as novas ficam com
      todas as colunas em zero ("outras").

    As árvores (LightGBM, XGBoost) usam `scale="none"`: elas não precisam da escala, e a conta da
    escala em float32 no ONNX (float64 no Python) muda um pouco o valor e põe uma linha do outro lado
    de um corte de árvore. A escala é das redes e dos modelos de distância (grupos, PCA).
    """
    from sklearn.compose import ColumnTransformer
    from sklearn.impute import SimpleImputer
    from sklearn.pipeline import Pipeline
    from sklearn.preprocessing import MinMaxScaler, OneHotEncoder, StandardScaler

    numbers = [c for c in x_train.columns if kinds[c] == "number"]
    categories = [c for c in x_train.columns if kinds[c] == "category"]
    parts = []
    if numbers:
        if impute == "zero":
            imputer = SimpleImputer(strategy="constant", fill_value=0.0, keep_empty_features=True)
        else:
            imputer = SimpleImputer(strategy=impute if impute in ("mean", "median") else "median",
                                    keep_empty_features=True)
        steps = [("vazios", imputer)]
        if scale == "standard":
            steps.append(("escala", StandardScaler()))
        elif scale == "minmax":
            steps.append(("escala", MinMaxScaler()))
        parts.append(("numeros", Pipeline(steps), numbers))
    if categories:
        frequent = frequent_categories(x_train[categories], kinds, rare)
        parts.append(("categorias", OneHotEncoder(categories=[frequent[c] for c in categories],
                                                  handle_unknown="ignore", sparse_output=False,
                                                  dtype=np.float32), categories))
    if not parts:
        raise ValueError("Nenhuma coluna de número ou de categoria para o modelo.")
    return ColumnTransformer(parts, remainder="drop", verbose_feature_names_out=False)


# ---------------------------------------------------------------- o inspect


def inspect(job: dict) -> dict:
    """O que a aba Dados mostra: as colunas, os tipos, o resumo, os avisos, a prévia e a marca."""
    source = job["source"]
    path = Path(source["path"])
    kind = kind_of_file(path)
    info: dict = {"format": kind}
    if kind == "sqlite":
        info["tables"] = sqlite_tables(path)
        if not (source.get("table") or source.get("query")) and len(info["tables"]) != 1:
            return info  # a tela pede a tabela antes de ler
    if kind == "excel":
        info["sheets"] = sheets(path)
    # A aba Dados mostra o erro de uma coluna calculada ou de um filtro em vez de parar.
    df = read_table(dict(source, strict=False))
    kinds = detect_kinds(df)
    kinds.update({c: k for c, k in (job.get("kinds") or {}).items() if c in kinds and k in KINDS})
    suggested = _suggest_target(df, kinds)
    # Sem a coluna escolhida, os avisos e o tipo do problema saem da sugerida.
    target = job.get("target") or suggested
    if target is not None and target not in df.columns:
        raise ValueError(f"A tabela não tem a coluna \"{target}\".")
    preview = int(job.get("preview", 50))
    head = df.head(preview)
    info.update(
        columns=list(df.columns),
        kinds=kinds,
        summary=summary(df, kinds),
        warnings=derived_warnings(source.get("derived") or [], target) + warnings(df, kinds, target),
        preview=[[_cell(v) for v in row] for row in head.itertuples(index=False)],
        fingerprint=fingerprint(df),
        suggested_target=suggested,
        derived=[derived_name(d) for d in source.get("derived") or [] if derived_name(d) in df.columns],
        derived_errors=df.attrs.get("derived_errors", {}),
        filtered=df.attrs.get("filtered", {}),
    )
    if target:
        info["problem"] = problem_type(df[target], kinds.get(target))
    return info


def _cell(v) -> str:
    """Um valor da prévia como texto; a data sem a hora quando ela é meia-noite."""
    if pd.isna(v):
        return ""
    if isinstance(v, pd.Timestamp):
        return v.strftime("%Y-%m-%d") if v == v.normalize() else v.strftime("%Y-%m-%d %H:%M:%S")
    return str(v)


def _suggest_target(df: pd.DataFrame, kinds: dict[str, str]) -> str | None:
    """A última coluna que possa ser prevista (número ou categoria)."""
    for col in reversed(df.columns):
        if kinds.get(col) in ("number", "category"):
            return col
    return None


def run_inspect(job: dict) -> None:
    from .events import emit

    emit("table", **inspect(job))


def ascii_name(name: str) -> str:
    """Um nome só com letras, números e _ (as entradas do ONNX)."""
    text = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode("ascii")
    text = re.sub(r"[^0-9A-Za-z_]+", "_", text).strip("_") or "coluna"
    return "c_" + text if text[0].isdigit() else text


def input_names(columns: list[str]) -> dict[str, str]:
    """O nome da entrada do ONNX de cada coluna (sem acentos e sem repetir)."""
    out: dict[str, str] = {}
    used: set[str] = set()
    for col in columns:
        base = ascii_name(col)
        name, i = base, 2
        while name.lower() in used:
            name, i = f"{base}_{i}", i + 1
        used.add(name.lower())
        out[col] = name
    return out

