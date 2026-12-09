//! Os eventos do form fraTesteTabela: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Testar das tabelas (no lugar do Testar das imagens): o ONNX do último treino prevê as
//! linhas da validação ou de outra tabela, a grade mostra a previsão (e a confiança, e se
//! acertou) de cada linha, e o painel mostra os padrões: a importância das colunas e a matriz de
//! confusão (numa categoria) ou o previsto × real (num número). Quem roda o ONNX é o Python
//! (`crate::tables::predict`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::generated::{ChartSeries, ChartSeriesKind, ChartSeriesPoint, ColumnSpec, FraTesteTabela};
use crate::{runs, session, store, tables, worker};

/// As tabelas que o teste abre.
const TABLE_FILTER: &str =
    "Tabelas|*.csv;*.tsv;*.txt;*.xlsx;*.xlsm;*.parquet;*.pq;*.sqlite;*.sqlite3;*.db|Todos os arquivos|*.*";
/// Quantas colunas cabem na grade.
const GRID_COLUMNS: usize = 60;
/// As colunas que a previsão acrescenta (vão para o começo da grade).
const PREDICTION_COLUMNS: &[&str] = &["previsão", "confiança", "acertou", "erro"];
/// Quantas colunas o gráfico da importância mostra.
const IMPORTANCE_BARS: usize = 15;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O último teste (a fonte, as linhas e o nome): o Salvar refaz a previsão e grava.
    last: Option<Tested>,
    /// Um teste em andamento.
    busy: bool,
    /// O treino que a aba mostra (o início dele): outro treino terminado refaz a aba.
    shown: Option<u64>,
}

/// O treino concluído do projeto aberto (o início dele).
fn finished_run() -> Option<u64> {
    let project = session::project();
    project.trained_onnx()?;
    project.last_run.as_ref().map(|r| r.started)
}

#[derive(Clone)]
struct Tested {
    source: Value,
    rows: Option<Vec<u64>>,
    what: String,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraTesteTabela {
    /// Outro projeto (ou um treino novo): a aba volta ao começo, com a importância do treino.
    pub fn load(&mut self, ui: &mut Ui) {
        self.data.last = None;
        self.data.shown = finished_run();
        self.btnTesteSalvar.set_enabled(ui, false);
        let _ = data_set(ui, self.cdsTeste.id).load_json(&Value::Array(Vec::new()));
        self.memMatriz.set_text(ui, "");
        self.chtPrevisto.set_series(ui, &[]);
        if !session::task().table() {
            return;
        }
        let trained = session::project().trained_onnx();
        self.lblTesteResumo.set_text(
            ui,
            if trained.is_some() {
                "Teste na validação (as linhas que o modelo não viu ao aprender) ou noutra tabela com as mesmas colunas."
            } else {
                "Treine o projeto antes de testar: ainda não há um ONNX."
            },
        );
        let importance = trained.and_then(|p| metadata(&p)).and_then(|m| m.get("importance").cloned()).unwrap_or(Value::Null);
        self.show_importance(ui, &importance);
    }

    /// A aba apareceu: um treino terminado depois do último teste muda o que ela mostra.
    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        if active && !self.data.busy && (self.data.last.is_none() || self.data.shown != finished_run()) {
            self.load(ui);
        }
    }

    fn onnx() -> Result<PathBuf, String> {
        session::project().trained_onnx().ok_or_else(|| "Treine o projeto antes de testar: ainda não há um ONNX.".to_string())
    }

    /// Roda o ONNX numa thread e mostra o resultado.
    fn run(&mut self, ui: &mut Ui, tested: Tested, save: Option<String>) -> Result<(), String> {
        if self.data.busy {
            return Err("Espere o teste em andamento terminar.".into());
        }
        let onnx = Self::onnx()?;
        self.data.busy = true;
        self.set_buttons(ui, false);
        self.lblTesteResumo.set_text(ui, if save.is_some() { "Gravando as previsões..." } else { "Prevendo..." });
        let form = self.form.id;
        let (source, rows) = (tested.source.clone(), tested.rows.clone());
        ui.background(form, move || tables::predict(&onnx, source, rows, save), move |ui, result| {
            ui.with_form(form, move |f: &mut FraTesteTabela, ui| f.done(ui, tested, result));
        });
        Ok(())
    }

    fn set_buttons(&mut self, ui: &mut Ui, enabled: bool) {
        self.btnTesteValidacao.set_enabled(ui, enabled);
        self.btnTesteArquivo.set_enabled(ui, enabled);
        self.btnTesteSalvar.set_enabled(ui, enabled && self.data.last.is_some());
    }

    fn done(&mut self, ui: &mut Ui, tested: Tested, result: Result<Value, String>) {
        self.data.busy = false;
        let res = match result {
            Ok(res) => res,
            Err(e) => {
                self.set_buttons(ui, true);
                self.lblTesteResumo.set_text(ui, format!("⚠ {e}"));
                return;
            }
        };
        let what = tested.what.clone();
        self.data.last = Some(tested);
        self.set_buttons(ui, true);
        self.lblTesteResumo.set_text(ui, summary_text(&res, &what));
        self.fill_grid(ui, &res);
        self.show_importance(ui, res.get("importance").unwrap_or(&Value::Null));
        self.show_patterns(ui, &res);
        let saved = worker::text(&res, "saved");
        if !saved.is_empty() {
            let text = format!("A tabela com as previsões foi gravada em:\n{saved}");
            message_dlg(ui, &text, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
        }
    }

    /// A grade: as colunas da previsão primeiro, depois as da tabela (os campos são c0, c1...:
    /// os nomes da tabela podem ter espaços e acentos).
    fn fill_grid(&mut self, ui: &mut Ui, res: &Value) {
        let columns: Vec<String> =
            res.get("columns").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let mut order: Vec<usize> = (0..columns.len()).filter(|&i| PREDICTION_COLUMNS.contains(&columns[i].as_str())).collect();
        order.extend((0..columns.len()).filter(|&i| !PREDICTION_COLUMNS.contains(&columns[i].as_str())));
        order.truncate(GRID_COLUMNS);
        let specs: Vec<ColumnSpec> = order
            .iter()
            .map(|&i| ColumnSpec {
                field: format!("c{i}"),
                title: first_upper(&columns[i]),
                width: Some(if PREDICTION_COLUMNS.contains(&columns[i].as_str()) { 100.0 } else { 120.0 }),
                ..Default::default()
            })
            .collect();
        let rows: Vec<Value> = res
            .get("preview")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_array)
            .map(|row| {
                let mut obj = serde_json::Map::new();
                for &i in &order {
                    let cell = row.get(i).and_then(Value::as_str).unwrap_or_default();
                    // A confiança vai em %, como no resto do app.
                    let text = match cell.parse::<f64>() {
                        Ok(x) if columns[i] == "confiança" => format!("{}%", store::decimal(x * 100.0, 1)),
                        // A previsão e o erro de um número, curtos como no resumo.
                        Ok(x) if PREDICTION_COLUMNS.contains(&columns[i].as_str()) => short_number(x),
                        // Os números da tabela com a vírgula, como a previsão ao lado (sem
                        // arredondar: é o valor que estava no arquivo).
                        Ok(x) if x.is_finite() && !cell.contains(['e', 'E']) => cell.replace('.', ","),
                        _ => short_cell(cell),
                    };
                    obj.insert(format!("c{i}"), json!(text));
                }
                Value::Object(obj)
            })
            .collect();
        self.dgTeste.set_columns(ui, &specs);
        if let Err(e) = data_set(ui, self.cdsTeste.id).load_json(&Value::Array(rows)) {
            self.lblTesteResumo.set_text(ui, e.message);
        }
    }

    /// A importância das colunas: as que mais pesam em cima.
    fn show_importance(&mut self, ui: &mut Ui, importance: &Value) {
        let items: Vec<&Value> = importance.as_array().into_iter().flatten().take(IMPORTANCE_BARS).collect();
        let labels: Vec<String> = items.iter().map(|r| worker::text(r, "column")).collect();
        let values: Vec<f64> = items.iter().map(|r| r.get("permutation").and_then(Value::as_f64).unwrap_or(0.0).max(0.0)).collect();
        self.chtImportancia.set_labels(ui, &labels);
        let series = if values.is_empty() { Vec::new() } else { vec![ChartSeries { name: "Queda".into(), values, ..Default::default() }] };
        self.chtImportancia.set_series(ui, &series);
    }

    /// Numa categoria, o resultado por classe e a matriz de confusão; num número, o previsto ×
    /// real (os pontos perto da diagonal acertaram).
    fn show_patterns(&mut self, ui: &mut Ui, res: &Value) {
        let number = worker::text(res, "problem") == "number";
        let actual: Vec<f64> = res.get("actual").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).collect();
        let predicted: Vec<f64> = res.get("predicted").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).collect();
        self.chtPrevisto.set_visible(ui, number);
        self.memMatriz.set_visible(ui, !number);
        if number {
            let (lo, hi) = actual.iter().chain(&predicted).fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            let mut series = Vec::new();
            if !actual.is_empty() {
                series.push(ChartSeries { name: "Linhas".into(), x: actual, values: predicted, kind: ChartSeriesKind::Scatter, ..Default::default() });
                series.push(ChartSeries {
                    name: "Acerto perfeito".into(),
                    x: vec![lo, hi],
                    values: vec![lo, hi],
                    kind: ChartSeriesKind::Line,
                    dash: vec![4.0, 4.0],
                    point: ChartSeriesPoint::None,
                    ..Default::default()
                });
            }
            self.chtPrevisto.set_title(ui, "Previsto (vertical) × real (horizontal)");
            self.chtPrevisto.set_series(ui, &series);
            return;
        }
        let text = match per_class(res) {
            Some(v) => runs::per_class_lines(&v).join("\n"),
            None => "A tabela testada não tem a coluna prevista: sem a resposta, não dá para medir o acerto.".to_string(),
        };
        self.memMatriz.set_text(ui, text);
    }

    pub fn btnTesteValidacao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        Self::onnx()?;
        let project = session::project();
        let rows = tables::val_rows(&project).ok_or("O último treino não guardou as linhas da validação: treine de novo.")?;
        let tested = Tested { source: project.data.table_source(), rows: Some(rows), what: "validação".into() };
        self.run(ui, tested, None)
    }

    pub fn btnTesteArquivo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        Self::onnx()?;
        self.dlgTesteTabela.set_filter(ui, TABLE_FILTER);
        self.dlgTesteTabela.execute(ui);
        Ok(())
    }

    pub fn btnTesteSalvar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.data.last.as_ref().ok_or("Teste uma tabela antes de salvar.")?;
        self.dlgSalvarPrevisoes.execute(ui);
        Ok(())
    }

    pub fn dlgTesteTabela_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(path) = value.into_iter().next() else { return Ok(()) };
        // Um banco usa a tabela (ou a consulta) do projeto: o mesmo formato, outro arquivo.
        let project = session::project();
        let mut source = project.data.table_source();
        let same_kind = store::table_format(&path) == store::table_format(&project.data.file);
        if !same_kind {
            source = json!({ "path": "", "sheet": "", "table": "", "query": "" });
        }
        source["path"] = json!(path);
        let name = std::path::Path::new(&path).file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned());
        self.run(ui, Tested { source, rows: None, what: name }, None)
    }

    pub fn dlgSalvarPrevisoes_select(&mut self, ui: &mut Ui, sender: crate::generated::SaveDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(path) = value.into_iter().next() else { return Ok(()) };
        let tested = self.data.last.clone().ok_or("Teste uma tabela antes de salvar.")?;
        self.run(ui, tested, Some(path))
    }
}

/// O `.json` ao lado do ONNX (as colunas, as classes, as métricas e a importância).
fn metadata(onnx: &std::path::Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(onnx.with_extension("json")).ok()?).ok()
}

/// "1.234 linhas da validação. Acerto 87,3% (156 erros)." ou "R² 0,872 · erro médio 1,2".
fn summary_text(res: &Value, what: &str) -> String {
    let rows = res.get("rows").and_then(Value::as_u64).unwrap_or(0);
    let head = format!("{} {} de {what}.", tables::thousands(rows), if rows == 1 { "linha" } else { "linhas" });
    let target = worker::text(res, "target");
    if let Some(acc) = res.get("accuracy").and_then(Value::as_f64) {
        let wrong = res.get("wrong").and_then(Value::as_u64).unwrap_or(0);
        return format!(
            "{head} Acerto {}% ({} {}): a grade mostra se cada linha acertou.",
            store::decimal(acc * 100.0, 1),
            tables::thousands(wrong),
            if wrong == 1 { "erro" } else { "erros" }
        );
    }
    if let Some(r2) = res.get("r2").and_then(Value::as_f64) {
        let mae = res.get("mae").and_then(Value::as_f64).unwrap_or(0.0);
        return format!("{head} R² {} · erro médio {}: a grade mostra o erro de cada linha.", store::decimal(r2, 3), short_number(mae));
    }
    format!("{head} A tabela não tem \"{target}\": a grade mostra só a previsão.")
}

/// A precisão, o recall e o F1 de cada classe a partir da matriz (o formato do `per_class`).
fn per_class(res: &Value) -> Option<Value> {
    let labels: Vec<String> = res.get("labels")?.as_array()?.iter().filter_map(Value::as_str).map(str::to_string).collect();
    let matrix: Vec<Vec<f64>> =
        res.get("confusion")?.as_array()?.iter().map(|r| r.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()).collect();
    if labels.len() != matrix.len() {
        return None;
    }
    let rows: Vec<Value> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let hit = matrix[i].get(i).copied().unwrap_or(0.0);
            let count: f64 = matrix[i].iter().sum();
            let said: f64 = matrix.iter().map(|r| r.get(i).copied().unwrap_or(0.0)).sum();
            let precision = if said > 0.0 { hit / said } else { 0.0 };
            let recall = if count > 0.0 { hit / count } else { 0.0 };
            let f1 = if precision + recall > 0.0 { 2.0 * precision * recall / (precision + recall) } else { 0.0 };
            json!({ "label": label, "precision": precision, "recall": recall, "f1": f1, "count": count as u64 })
        })
        .collect();
    Some(json!({ "rows": rows, "labels": labels, "confusion": res.get("confusion") }))
}

/// "previsão" → "Previsão" (o título da coluna).
/// Um número curto para o resumo: 25.510 com o ponto dos milhares, ou 0,123.
fn short_number(x: f64) -> String {
    // Um inteiro fica inteiro (uma categoria "1" continua "1").
    if x.abs() >= 1000.0 || x.fract() == 0.0 {
        tables::thousands_signed(x.round() as i64)
    } else if x.abs() >= 10.0 {
        store::decimal(x, 1)
    } else {
        store::decimal(x, 3)
    }
}

fn first_upper(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if PREDICTION_COLUMNS.contains(&text) => c.to_uppercase().chain(chars).collect(),
        _ => text.to_string(),
    }
}

/// Um número comprido do Python (0.8734512) fica com até 4 casas.
fn short_cell(cell: &str) -> String {
    match cell.parse::<f64>() {
        Ok(x) if cell.contains('.') && x.is_finite() => {
            let text = format!("{x:.4}");
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        _ => cell.to_string(),
    }
}
