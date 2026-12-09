//! As tabelas (docs/TABELAS.md): o `inspect` do worker Python lê o arquivo (CSV, Excel, Parquet
//! ou SQLite) e devolve as colunas, os tipos, o resumo, os avisos, a prévia e a marca dos dados.
//! Nenhum banco é aberto aqui: quem lê é o Python, e o SQLite só para leitura.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::store::{self, DataSource, Project};
use crate::worker::{self, Output};

/// Quantas linhas a prévia da aba Dados mostra.
pub const PREVIEW_ROWS: usize = 200;

/// Os avisos que impedem o treino (os outros só avisam).
const BLOCKING: &[&str] = &["empty", "one_class"];

/// O último `inspect` (o job e a resposta): a conferência e a aba Dados leem o mesmo, sem rodar
/// o Python duas vezes.
static LAST: Mutex<Option<(String, Value)>> = Mutex::new(None);
static JOBS: AtomicU64 = AtomicU64::new(0);

/// O job do `inspect` para os dados de um projeto.
pub fn job(data: &DataSource) -> Value {
    json!({
        "source": data.table_source(),
        "target": data.target.trim(),
        "kinds": data.kinds,
        "preview": PREVIEW_ROWS,
    })
}

/// O `inspect` de `data` (o guardado, se os dados são os mesmos e o arquivo não mudou).
pub fn inspect(data: &DataSource) -> Result<Value, String> {
    let job = job(data);
    let key = format!("{job}|{}", modified(&data.file));
    if let Some((k, v)) = LAST.lock().ok().and_then(|l| l.clone()) {
        if k == key {
            return Ok(v);
        }
    }
    let info = run_inspect(&job)?;
    if let Ok(mut last) = LAST.lock() {
        *last = Some((key, info.clone()));
    }
    Ok(info)
}

/// Esquece o último `inspect` (o usuário pediu para verificar de novo).
pub fn forget() {
    if let Ok(mut last) = LAST.lock() {
        *last = None;
    }
}

/// A data de mudança do arquivo, para o guardado não valer depois que ele muda.
fn modified(path: &str) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// A linha de cada exemplo da validação do último treino (gravada pelo `tabular.py`).
pub fn val_rows(project: &Project) -> Option<Vec<u64>> {
    let run = project.last_run.as_ref()?;
    let text = std::fs::read_to_string(project.run_dir(run.started).join("val_rows.json")).ok()?;
    serde_json::from_str(&text).ok()
}

/// Roda o ONNX de uma tabela no worker (`predict` com `source`): a previsão de cada linha e os
/// padrões (a matriz de confusão ou o previsto × real, e a importância das colunas).
/// `rows`: só essas linhas da tabela (a validação); `save`: grava o CSV com as previsões.
/// `cut`: grava antes o ponto de corte ou os pesos das classes (`threshold_cut`, `weights_cut`)
/// no `.json` e no ONNX.
pub fn predict(onnx: &std::path::Path, source: Value, rows: Option<Vec<u64>>, save: Option<String>, cut: Option<Value>) -> Result<Value, String> {
    let mut job = json!({ "onnx": onnx, "source": source, "max_rows": PREVIEW_ROWS * 5 });
    if let Some(rows) = rows {
        job["rows"] = json!(rows);
    }
    if let Some(cut) = cut {
        job["cut"] = cut;
    }
    if let Some(save) = save {
        job["save"] = json!(save);
    }
    run_worker("predict", &job, "table_predictions")
}

/// Série no tempo: prevê o horizonte depois do fim de cada série da tabela (`forecast.predict`);
/// `save` grava o CSV com a data, a previsão e a faixa.
pub fn forecast(onnx: &std::path::Path, source: Value, save: Option<String>) -> Result<Value, String> {
    let mut job = json!({ "onnx": onnx, "source": source });
    if let Some(save) = save {
        job["save"] = json!(save);
    }
    run_worker("predict", &job, "forecast_predictions")
}

/// Série no tempo: o gráfico do último treino (o fim de cada série, a última validação e o
/// futuro), gravado pelo `forecast.py` na pasta do treino.
pub fn forecast_chart(project: &Project) -> Option<Value> {
    let run = project.last_run.as_ref()?;
    let text = std::fs::read_to_string(project.run_dir(run.started).join("forecast.json")).ok()?;
    serde_json::from_str(&text).ok()
}

/// Roda o `inspect` do worker e espera o evento `table` (ou o erro).
fn run_inspect(job: &Value) -> Result<Value, String> {
    run_worker("inspect", job, "table")
}

/// Roda um comando do worker com `job` e espera o evento `event` (ou o erro).
fn run_worker(command: &str, job: &Value, event: &str) -> Result<Value, String> {
    crate::pyenv::tables_ready()?;
    if !crate::pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto: clique em Ambiente.".into());
    }
    crate::trainer::install()?;
    let dir = store::app_dir().join("tables");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    let n = JOBS.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!("{command}-{}-{n}.json", std::process::id()));
    std::fs::write(&path, job.to_string()).map_err(|e| e.to_string())?;
    let mut cmd = crate::pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, command, "--job"]).arg(&path);
    let result = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"));
    let (_process, rx) = match result {
        Ok(spawned) => spawned,
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
    };
    let (mut info, mut error, mut last_lines) = (None, None, Vec::<String>::new());
    while let Ok(output) = rx.recv() {
        match output {
            Output::Event(v) => match v.get("type").and_then(Value::as_str).unwrap_or_default() {
                "error" => error = Some(worker::text(&v, "message")),
                kind if kind == event => info = Some(v),
                _ => {}
            },
            Output::Line(line) => {
                last_lines.push(line);
                if last_lines.len() > 5 {
                    last_lines.remove(0);
                }
            }
            Output::Exit(_) => break,
        }
    }
    let _ = std::fs::remove_file(&path);
    match (info, error) {
        (Some(v), _) => Ok(v),
        (None, Some(e)) => Err(e),
        (None, None) => Err(format!("O Python parou sem responder. {}", last_lines.join(" | "))),
    }
}

/// O texto de um tipo de coluna ("número", "categoria"...).
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "number" => "número",
        "category" => "categoria",
        "date" => "data",
        "text" => "texto",
        "id" => "identificador",
        _ => "?",
    }
}

/// O plural do tipo ("números", "categorias"...).
pub fn kind_plural(kind: &str) -> &'static str {
    match kind {
        "number" => "números",
        "category" => "categorias",
        "date" => "datas",
        "text" => "textos",
        "id" => "identificadores",
        _ => "?",
    }
}

/// "1.234" (o ponto dos milhares, como se lê no Brasil).
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// "-1.234" (com o sinal).
pub fn thousands_signed(n: i64) -> String {
    let text = thousands(n.unsigned_abs());
    if n < 0 { format!("-{text}") } else { text }
}

/// Os nomes das colunas de um `inspect`.
pub fn columns(info: &Value) -> Vec<String> {
    info.get("columns").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect()
}

/// O tipo de cada coluna (o descoberto, com as trocas do projeto já aplicadas pelo Python).
pub fn kind_of(info: &Value, column: &str) -> String {
    info.pointer(&format!("/kinds/{}", column.replace('~', "~0").replace('/', "~1")))
        .and_then(Value::as_str)
        .unwrap_or("category")
        .to_string()
}

/// A coluna a prever: a do projeto ou a sugerida.
pub fn target(info: &Value, data: &DataSource) -> String {
    let wanted = data.target.trim();
    if !wanted.is_empty() {
        return wanted.to_string();
    }
    worker::text(info, "suggested_target")
}

/// As colunas que entram no modelo: sem a resposta, sem as tiradas, sem IDs e sem datas (a data
/// separa a validação e serve às séries no tempo, mas não é entrada do ONNX). O texto livre entra
/// pelas palavras (o TF-IDF do `tabdata`).
pub fn features(info: &Value, data: &DataSource) -> Vec<String> {
    let target = target(info, data);
    columns(info)
        .into_iter()
        .filter(|c| *c != target && !data.ignored.contains(c) && matches!(kind_of(info, c).as_str(), "number" | "category" | "text"))
        .collect()
}

/// O ponto de corte de um modelo de duas classes (o `threshold` do `.json` ao lado do ONNX): a
/// classe positiva, o valor e a curva da validação.
pub fn threshold(onnx: &std::path::Path) -> Option<Value> {
    let text = std::fs::read_to_string(onnx.with_extension("json")).ok()?;
    let meta: Value = serde_json::from_str(&text).ok()?;
    meta.get("threshold").filter(|t| t.is_object()).cloned()
}

/// Os pesos das classes de um modelo de três classes ou mais (o `class_weights` do `.json`): as
/// classes, os pesos escolhidos, os de melhor F1 médio e o F1 médio de cada um na validação.
pub fn class_weights(onnx: &std::path::Path) -> Option<Value> {
    let text = std::fs::read_to_string(onnx.with_extension("json")).ok()?;
    let meta: Value = serde_json::from_str(&text).ok()?;
    meta.get("class_weights").filter(|t| t.is_object()).cloned()
}

/// O pedido que grava o ponto de corte junto com o próximo teste (`predict` com `cut`): o worker
/// muda o `.json` e o ONNX, e quem usar o ONNX fora do Lerdo já recebe a classe com o corte (o
/// próximo treino mantém o valor).
pub fn threshold_cut(value: f64) -> Result<Value, String> {
    if !value.is_finite() || value <= 0.0 || value >= 1.0 {
        return Err("O ponto de corte vai de 0,01 a 0,99.".into());
    }
    Ok(json!({ "threshold": (value * 1000.0).round() / 1000.0 }))
}

/// Os pesos como se escrevem na tela: "a = 1; b = 1,5; c = 3" (`key`: `values` ou `best`).
pub fn weights_text(cw: &Value, key: &str) -> String {
    let labels = cw.get("labels").and_then(Value::as_array).cloned().unwrap_or_default();
    let values = cw.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    labels
        .iter()
        .zip(values.iter())
        .map(|(l, v)| format!("{} = {}", l.as_str().map_or_else(|| l.to_string(), str::to_string), weight_number(v.as_f64().unwrap_or(1.0))))
        .collect::<Vec<_>>()
        .join("; ")
}

fn weight_number(v: f64) -> String {
    let text = format!("{:.3}", v);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

/// Lê "a = 1; b = 1,5" (as classes que faltam ficam como estão) no pedido do `predict`.
pub fn weights_cut(text: &str, labels: &[String]) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    for part in text.split([';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let (label, value) = part
            .rsplit_once('=')
            .or_else(|| part.rsplit_once(':'))
            .ok_or_else(|| format!("Escreva cada peso como classe = número (ex.: {} = 2): \"{part}\".", labels.first().map_or("a", String::as_str)))?;
        let label = label.trim().trim_matches('"');
        if !labels.iter().any(|l| l == label) {
            return Err(format!("O modelo não tem a classe \"{label}\" (as classes: {}).", labels.join(", ")));
        }
        let value: f64 = value
            .trim()
            .replace(',', ".")
            .parse()
            .map_err(|_| format!("O peso de \"{label}\" não é um número: \"{}\".", value.trim()))?;
        if !value.is_finite() || value <= 0.0 {
            return Err(format!("O peso de \"{label}\" precisa ser maior que zero (1 = como o modelo aprendeu)."));
        }
        out.insert(label.to_string(), json!(value));
    }
    if out.is_empty() {
        return Err("Escreva os pesos como classe = número, separados por ; (ex.: a = 1; b = 2).".into());
    }
    Ok(json!({ "weights": out }))
}

/// "Com esses pesos, o F1 médio na validação é 71% (sem pesos, 64%; o melhor, 74%)."
pub fn weights_hint(cw: &Value) -> String {
    let pct = |k: &str| cw.get(k).and_then(Value::as_f64).map(|v| format!("{}%", store::decimal(v * 100.0, 0)));
    let mut parts = Vec::new();
    if let Some(base) = pct("base_f1") {
        parts.push(format!("sem pesos, {base}"));
    }
    if let Some(best) = pct("best_f1") {
        parts.push(format!("com os de melhor F1, {best}"));
    }
    let tail = if parts.is_empty() { String::new() } else { format!(" ({})", parts.join("; ")) };
    match pct("f1") {
        Some(f1) => format!("Na validação, o F1 médio com esses pesos é {f1}{tail}."),
        None => format!("O F1 médio na validação{tail}: o teste mostra o acerto com os pesos de agora."),
    }
}

/// O aviso de que a tabela não é mais a do último treino (as linhas, o conteúdo ou os ajustes da
/// aba Dados): a marca (`fingerprint`) da tabela lida agora contra a do `.json` do modelo.
pub fn changed_since_training(project: &Project, info: &Value) -> Option<String> {
    let onnx = project.trained_onnx()?;
    let meta: Value = serde_json::from_str(&std::fs::read_to_string(onnx.with_extension("json")).ok()?).ok()?;
    let old = meta.get("fingerprint")?;
    let new = info.get("fingerprint")?;
    let hash = |v: &Value| v.get("hash").and_then(Value::as_str).map(str::to_string);
    let (old_hash, new_hash) = (hash(old)?, hash(new)?);
    if old_hash == new_hash {
        return None;
    }
    let rows = |v: &Value| v.get("rows").and_then(Value::as_u64).unwrap_or(0);
    let what = if rows(old) != rows(new) {
        format!("tinha {} linhas e agora tem {}", thousands(rows(old)), thousands(rows(new)))
    } else {
        "o mesmo número de linhas, com outro conteúdo ou outros ajustes".to_string()
    };
    Some(format!("A tabela mudou desde o último treino ({what}): o modelo não viu os dados de agora. Treine de novo para usá-los."))
}

/// O ponto da curva mais perto de `value`: "Em 0,30: avisa 18% das linhas; dos avisados, 72% eram
/// fraude (precisão); dos que eram, acha 91% (revocação)."
pub fn threshold_text(cut: &Value, value: f64) -> String {
    let positive = worker::text(cut, "positive");
    let point = cut.get("curve").and_then(Value::as_array).and_then(|c| {
        c.iter().min_by(|a, b| {
            let d = |p: &Value| (p.get("threshold").and_then(Value::as_f64).unwrap_or(0.0) - value).abs();
            d(a).total_cmp(&d(b))
        })
    });
    let pct = |p: &Value, k: &str| p.get(k).and_then(Value::as_f64).map_or("—".to_string(), |v| format!("{:.0}%", v * 100.0));
    let at = |v: f64| format!("{v:.2}").replace('.', ",");
    match point {
        Some(p) => {
            let t = p.get("threshold").and_then(Value::as_f64).unwrap_or(value);
            format!(
                "Na validação, em {}: avisa \"{positive}\" em {} das linhas; dos avisados, {} eram (precisão); dos que eram, acha {} (revocação).",
                at(t),
                pct(p, "flagged"),
                pct(p, "precision"),
                pct(p, "recall")
            )
        }
        None => format!("Responde \"{positive}\" quando a chance passa de {}.", at(value)),
    }
}

/// A conferência dos dados de um projeto de tabela: a primeira linha é o resumo; depois, os
/// avisos. `ok` falso quando não dá para treinar.
pub fn summary(project: &Project) -> (bool, String) {
    let data = &project.data;
    if let Err(e) = data.check(project.task) {
        return (false, e);
    }
    let info = match inspect(data) {
        Ok(info) => info,
        Err(e) => return (false, e),
    };
    match project.task {
        crate::store::Task::Forecast => series_summary_of(&info, data),
        crate::store::Task::Patterns => patterns_summary_of(&info, data),
        _ => summary_of(&info, data),
    }
}

/// Padrões: a coluna só para medir (a escolhida; vazia, nenhuma: aqui não há resposta a sugerir).
pub fn measure_column(data: &DataSource) -> String {
    data.target.trim().to_string()
}

/// Padrões: as colunas que entram (os números e as categorias, sem a que só mede e as tiradas).
pub fn pattern_features(info: &Value, data: &DataSource) -> Vec<String> {
    let measure = measure_column(data);
    columns(info)
        .into_iter()
        .filter(|c| *c != measure && !data.ignored.contains(c) && matches!(kind_of(info, c).as_str(), "number" | "category"))
        .collect()
}

/// O resumo dos Padrões: as linhas, as colunas que entram e a coluna só para medir.
pub fn patterns_summary_of(info: &Value, data: &DataSource) -> (bool, String) {
    let columns = columns(info);
    if columns.is_empty() {
        return summary_of(info, data);
    }
    let rows = info.pointer("/fingerprint/rows").and_then(Value::as_u64).unwrap_or(0);
    let n = pattern_features(info, data).len();
    let mut ok = true;
    let mut text = format!("{} linhas, {}.", thousands(rows), store::plural(columns.len(), "coluna", "colunas"));
    if n == 0 {
        ok = false;
        text.push_str(" Nenhuma coluna de número ou de categoria entra: confira os tipos e as colunas tiradas.");
    } else {
        text.push_str(&format!(" Procurar os padrões em {}.", store::plural(n, "coluna", "colunas")));
    }
    let measure = measure_column(data);
    if !measure.is_empty() {
        if columns.contains(&measure) {
            text.push_str(&format!(" \"{measure}\" só mede (fica fora do treino)."));
        } else {
            ok = false;
            text.push_str(&format!(" A tabela não tem a coluna \"{measure}\" (a que só mede): escolha outra ou nenhuma."));
        }
    }
    if rows > 0 && rows < 20 {
        ok = false;
        text.push_str(" São precisas pelo menos 20 linhas.");
    }
    for w in info.get("warnings").and_then(Value::as_array).into_iter().flatten() {
        // Os avisos da coluna a prever não valem: aqui não há resposta.
        if !matches!(worker::text(w, "code").as_str(), "target_missing" | "imbalance" | "one_class" | "leak") {
            text.push_str(&format!("\n⚠ {}", worker::text(w, "message")));
        }
    }
    (ok, text)
}

/// Série no tempo: a coluna do valor (a escolhida ou a última de números que não é a data).
pub fn value_column(info: &Value, data: &DataSource) -> String {
    let wanted = data.target.trim();
    if !wanted.is_empty() {
        return wanted.to_string();
    }
    let date = date_column(info, data);
    columns(info).into_iter().rev().find(|c| *c != date && kind_of(info, c) == "number").unwrap_or_default()
}

/// Série no tempo: a coluna da data (a escolhida ou a primeira de datas).
pub fn date_column(info: &Value, data: &DataSource) -> String {
    let wanted = data.date_column.trim();
    if !wanted.is_empty() {
        return wanted.to_string();
    }
    columns(info).into_iter().find(|c| kind_of(info, c) == "date").unwrap_or_default()
}

/// Quantos valores diferentes a coluna tem (o `distinct` do resumo).
pub fn distinct(info: &Value, column: &str) -> u64 {
    info.get("summary")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|i| worker::text(i, "name") == column)
        .and_then(|i| i.get("distinct")?.as_u64())
        .unwrap_or(0)
}

/// O resumo de uma série no tempo: as linhas, a data, o valor e quantas séries.
pub fn series_summary_of(info: &Value, data: &DataSource) -> (bool, String) {
    let columns = columns(info);
    if columns.is_empty() {
        return summary_of(info, data);
    }
    let rows = info.pointer("/fingerprint/rows").and_then(Value::as_u64).unwrap_or(0);
    let date = date_column(info, data);
    let value = value_column(info, data);
    let mut ok = true;
    let mut text = format!("{} linhas, {}.", thousands(rows), store::plural(columns.len(), "coluna", "colunas"));
    if date.is_empty() || !columns.contains(&date) {
        ok = false;
        text.push_str(" Escolha a coluna da data (se ela não foi reconhecida, diga o formato dela no painel da coluna).");
    } else if kind_of(info, &date) != "date" {
        ok = false;
        text.push_str(&format!(" A coluna \"{date}\" não foi lida como data: escolha o tipo Data e o formato dela no painel da coluna."));
    } else if value.is_empty() || !columns.contains(&value) {
        ok = false;
        text.push_str(" Escolha a coluna do valor (uma coluna de números).");
    } else if kind_of(info, &value) != "number" {
        ok = false;
        text.push_str(&format!(" A coluna \"{value}\" não é de números: a série prevê um número."));
    } else {
        let series = data.series_column.trim();
        let how = if series.is_empty() {
            "uma série".to_string()
        } else {
            let n = distinct(info, series);
            format!("{} (uma por \"{series}\")", store::plural(n as usize, "série", "séries"))
        };
        text.push_str(&format!(" Prever \"{value}\" pela data \"{date}\": {how}."));
    }
    for w in info.get("warnings").and_then(Value::as_array).into_iter().flatten() {
        // Os avisos da coluna a prever (o vazamento, a classe rara) não valem para a série.
        if !matches!(worker::text(w, "code").as_str(), "target_missing" | "imbalance" | "one_class" | "leak" | "id") {
            text.push_str(&format!("\n⚠ {}", worker::text(w, "message")));
        }
    }
    (ok, text)
}

/// O resumo de um `inspect` já feito.
pub fn summary_of(info: &Value, data: &DataSource) -> (bool, String) {
    let columns = columns(info);
    if columns.is_empty() {
        // O SQLite com várias tabelas e nenhuma escolhida: o Python só listou as tabelas.
        let names: Vec<String> = info
            .get("tables")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|t| t.get("name")?.as_str().map(str::to_string))
            .collect();
        return (
            false,
            if names.is_empty() {
                "O banco não tem tabelas.".into()
            } else {
                format!("Escolha a tabela do banco (na aba Projeto) ou escreva uma consulta. As tabelas: {}.", names.join(", "))
            },
        );
    }
    let rows = info.pointer("/fingerprint/rows").and_then(Value::as_u64).unwrap_or(0);
    let mut counts: Vec<(String, usize)> = Vec::new();
    for c in &columns {
        let kind = kind_of(info, c);
        match counts.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, n)) => *n += 1,
            None => counts.push((kind, 1)),
        }
    }
    let kinds: Vec<String> = counts.iter().map(|(k, n)| store::plural(*n, kind_label(k), kind_plural(k))).collect();
    let target = target(info, data);
    let mut ok = true;
    let mut text = format!(
        "{} linhas, {} ({}).",
        thousands(rows),
        store::plural(columns.len(), "coluna", "colunas"),
        kinds.join(", ")
    );
    if target.is_empty() {
        ok = false;
        text.push_str(" Nenhuma coluna dá para prever (números ou categorias).");
    } else if !columns.contains(&target) {
        ok = false;
        text.push_str(&format!(" A tabela não tem a coluna \"{target}\": escolha a coluna a prever."));
    } else {
        let problem = match worker::text(info, "problem").as_str() {
            "number" => "um número",
            "category" => "uma categoria",
            _ => "a resposta",
        };
        let n = features(info, data).len();
        text.push_str(&format!(" Prever \"{target}\" ({problem}) com {}.", store::plural(n, "coluna", "colunas")));
        if n == 0 {
            ok = false;
        }
    }
    for w in info.get("warnings").and_then(Value::as_array).into_iter().flatten() {
        let code = worker::text(w, "code");
        if BLOCKING.contains(&code.as_str()) {
            ok = false;
        }
        text.push_str(&format!("\n⚠ {}", worker::text(w, "message")));
    }
    (ok, text)
}