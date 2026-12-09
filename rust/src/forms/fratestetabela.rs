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

use crate::generated::{ChartSeries, ChartSeriesFill, ChartSeriesKind, ChartSeriesPoint, ColumnSpec, FraTesteTabela};
use crate::store::Task;
use crate::{runs, session, store, tables, worker};

/// As tabelas que o teste abre.
const TABLE_FILTER: &str =
    "Tabelas|*.csv;*.tsv;*.txt;*.xlsx;*.xlsm;*.parquet;*.pq;*.sqlite;*.sqlite3;*.db;*.duckdb|Todos os arquivos|*.*";
/// Quantas colunas cabem na grade.
const GRID_COLUMNS: usize = 60;
/// As colunas que a previsão acrescenta (vão para o começo da grade).
const PREDICTION_COLUMNS: &[&str] = &["previsão", "confiança", "acertou", "erro", "grupo", "nota", "estranha", "por quê"];
/// As cores dos grupos no mapa (a mesma ordem das barras do tamanho).
const GROUP_COLORS: &[&str] = &["#9333EA", "#0EA5E9", "#F59E0B", "#10B981", "#EF4444", "#64748B", "#EC4899", "#84CC16", "#14B8A6", "#A16207"];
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
    /// Série no tempo: o que o gráfico mostra (o `forecast.json` do treino ou a previsão de
    /// outra tabela), com uma entrada por série.
    chart: Option<Value>,
    /// O ponto de corte ou os pesos que o próximo teste grava antes de prever.
    cut: Option<Value>,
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
        // As colunas do projeto anterior saem junto com as linhas: ficam as do começo da tarefa.
        let start: &[&str] = if session::task() == Task::Patterns {
            &["grupo", "nota", "estranha", "por quê"]
        } else {
            &["previsão", "confiança", "acertou", "por quê"]
        };
        self.lyCorte.set_visible(ui, false);
        let specs: Vec<ColumnSpec> = start
            .iter()
            .enumerate()
            .map(|(i, c)| ColumnSpec {
                field: format!("c{i}"),
                title: first_upper(c),
                width: Some(if *c == "por quê" { 320.0 } else { 100.0 }),
                ..Default::default()
            })
            .collect();
        self.dgTeste.set_columns(ui, &specs);
        let _ = data_set(ui, self.cdsTeste.id).load_json(&Value::Array(Vec::new()));
        self.memMatriz.set_text(ui, "");
        self.chtPrevisto.set_series(ui, &[]);
        if !session::task().table() {
            return;
        }
        let series = session::task() == Task::Forecast;
        self.show_mode(ui, series);
        if series {
            return self.load_series(ui);
        }
        let patterns = session::task() == Task::Patterns;
        self.show_pattern_mode(ui, patterns);
        if patterns {
            let trained = session::project().trained_onnx();
            self.lblTesteResumo.set_text(
                ui,
                if trained.is_some() {
                    "Veja o grupo e a nota de cada linha da tabela do projeto (as mais estranhas primeiro) ou de outra tabela com as mesmas colunas."
                } else {
                    "Treine o projeto antes de testar: ainda não há um ONNX."
                },
            );
            self.chtImportancia.set_series(ui, &[]);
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
        let meta = trained.and_then(|p| metadata(&p));
        let importance = meta.as_ref().and_then(|m| m.get("importance").cloned()).unwrap_or(Value::Null);
        self.show_importance(ui, &importance);
        match meta.as_ref().and_then(|m| m.get("class_weights")) {
            Some(cw) => self.show_weights(ui, Some(cw)),
            None => self.show_threshold(ui, meta.as_ref().and_then(|m| m.get("threshold"))),
        }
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
        if session::task() == Task::Forecast {
            ui.background(form, move || tables::forecast(&onnx, source, save), move |ui, result| {
                ui.with_form(form, move |f: &mut FraTesteTabela, ui| f.series_done(ui, tested, result));
            });
            return Ok(());
        }
        let cut = self.data.cut.take();
        ui.background(form, move || tables::predict(&onnx, source, rows, save, cut), move |ui, result| {
            ui.with_form(form, move |f: &mut FraTesteTabela, ui| f.done(ui, tested, result));
        });
        Ok(())
    }

    // ---- Os padrões ----

    /// Os padrões usam a grade e o painel da tabela: o tamanho dos grupos no lugar do peso das
    /// colunas, o mapa no lugar do previsto × real e o que cada grupo tem de diferente embaixo.
    fn show_pattern_mode(&mut self, ui: &mut Ui, patterns: bool) {
        if patterns {
            self.btnTesteValidacao.set_text(ui, "Ver a tabela do projeto");
            self.btnTesteArquivo.set_text(ui, "Testar outra tabela...");
            self.btnTesteSalvar.set_text(ui, "Salvar com a nota...");
            self.btnTesteValidacao.set_hint(ui, "O grupo e a nota de cada linha da tabela do projeto, das mais estranhas para as menos.");
            // Em cima, o mapa (o gráfico do peso das colunas vira dispersão); embaixo, o texto.
            self.chtImportancia.set_kind(ui, ChartKind::Scatter);
            self.chtImportancia.set_title(ui, "O mapa (cor: o grupo; x: estranha)");
            self.chtPrevisto.set_visible(ui, false);
            self.memMatriz.set_visible(ui, true);
            self.memMatriz.set_text(ui, "");
            self.dlgSalvarPrevisoes.set_title(ui, "Salvar com o grupo e a nota");
        } else {
            self.chtImportancia.set_kind(ui, ChartKind::HorizontalBar);
            self.chtImportancia.set_title(ui, "Quanto cada coluna pesa");
            self.chtPrevisto.set_title(ui, "Previsto × real");
            self.dlgSalvarPrevisoes.set_title(ui, "Salvar com as previsões");
        }
    }

    /// O mapa e o tamanho e o que cada grupo tem de diferente.
    fn show_groups(&mut self, ui: &mut Ui, res: &Value) {
        let groups: Vec<Value> = res.get("groups").and_then(Value::as_array).cloned().unwrap_or_default();

        // O mapa: uma série de pontos por grupo e, por cima, as estranhas.
        let map = res.get("map").cloned().unwrap_or(Value::Null);
        let floats = |k: &str| -> Vec<f64> { map.get(k).and_then(Value::as_array).into_iter().flatten().map(|v| v.as_f64().unwrap_or(0.0)).collect() };
        let (xs, ys) = (floats("x"), floats("y"));
        let group: Vec<u64> = map.get("group").and_then(Value::as_array).into_iter().flatten().map(|v| v.as_u64().unwrap_or(0)).collect();
        let strange: Vec<bool> = map.get("strange").and_then(Value::as_array).into_iter().flatten().map(|v| v.as_bool().unwrap_or(false)).collect();
        let count = groups.len().max(1);
        let mut series = Vec::new();
        for g in 0..count {
            let pick: Vec<usize> = (0..xs.len()).filter(|&i| group.get(i).copied().unwrap_or(0) as usize == g && !strange.get(i).copied().unwrap_or(false)).collect();
            if pick.is_empty() {
                continue;
            }
            series.push(ChartSeries {
                name: if groups.is_empty() { "Linhas".into() } else { format!("Grupo {}", g + 1) },
                x: pick.iter().map(|&i| xs[i]).collect(),
                values: pick.iter().map(|&i| ys[i]).collect(),
                kind: ChartSeriesKind::Scatter,
                color: aylis::prelude::Color::from_hex(GROUP_COLORS[g % GROUP_COLORS.len()]),
                ..Default::default()
            });
        }
        let odd: Vec<usize> = (0..xs.len()).filter(|&i| strange.get(i).copied().unwrap_or(false)).collect();
        if !odd.is_empty() {
            series.push(ChartSeries {
                name: "Estranhas".into(),
                x: odd.iter().map(|&i| xs[i]).collect(),
                values: odd.iter().map(|&i| ys[i]).collect(),
                kind: ChartSeriesKind::Scatter,
                point: ChartSeriesPoint::Cross,
                color: aylis::prelude::Color::from_hex("#DC2626"),
                ..Default::default()
            });
        }
        self.chtImportancia.set_labels(ui, &Vec::<String>::new());
        self.chtImportancia.set_series(ui, &series);

        // Uma linha em branco entre os grupos: o texto quebra no painel estreito.
        let mut lines: Vec<String> = groups
            .iter()
            .map(|g| {
                let n = g.get("group").and_then(Value::as_u64).unwrap_or(0) + 1;
                let share = g.get("share").and_then(Value::as_f64).unwrap_or(0.0);
                let size = g.get("size").and_then(Value::as_u64).unwrap_or(0);
                let traits: Vec<String> =
                    g.get("traits").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(|t| format!("  • {t}")).collect();
                let body = if traits.is_empty() { format!("  • {}", worker::text(g, "text")) } else { traits.join("\n") };
                format!("Grupo {n}: {} linhas ({}%)\n{body}", tables::thousands(size), store::decimal(share * 100.0, 0))
            })
            .collect();
        if let Some(n) = res.get("outliers").and_then(Value::as_u64) {
            lines.push(format!(
                "{} acima da nota {}: as estranhas.\nElas vêm no topo da grade; o \"por quê\"\ndiz a coluna que puxou a nota.",
                store::plural(n as usize, "linha", "linhas"),
                store::decimal(res.get("threshold").and_then(Value::as_f64).unwrap_or(0.0), 3)
            ));
        }
        self.memMatriz.set_visible(ui, true);
        self.memMatriz.set_text(ui, lines.join("\n\n"));
    }

    // ---- A série no tempo ----

    /// A série mostra o gráfico no lugar da grade e dos padrões; os botões mudam de nome.
    fn show_mode(&mut self, ui: &mut Ui, series: bool) {
        self.lySerieTeste.set_visible(ui, series);
        self.dgTeste.set_visible(ui, !series);
        self.pnlPadroes.set_visible(ui, !series);
        self.splTeste.set_visible(ui, !series);
        let (first, second, third) = if series {
            ("Ver o treino", "Prever outra tabela...", "Salvar a previsão...")
        } else {
            ("Testar na validação", "Testar outra tabela...", "Salvar com as previsões...")
        };
        self.btnTesteValidacao.set_text(ui, first);
        self.btnTesteArquivo.set_text(ui, second);
        self.btnTesteSalvar.set_text(ui, third);
        self.btnTesteValidacao.set_hint(
            ui,
            if series {
                "Mostra o que o último treino deixou: o fim de cada série, a última validação (o que o modelo previu sem ver) e a previsão depois do fim."
            } else {
                "Prevê as linhas que ficaram para a validação no último treino: o modelo não as viu ao aprender."
            },
        );
        self.btnTesteArquivo.set_hint(
            ui,
            if series {
                "Abre outra tabela com as mesmas colunas (a mesma série, com os dados mais recentes) e prevê o horizonte depois do fim de cada série."
            } else {
                "Abre outra tabela (CSV, Excel, Parquet ou SQLite) com as mesmas colunas. Se ela tiver a coluna prevista, os erros aparecem."
            },
        );
        self.btnTesteSalvar.set_hint(
            ui,
            if series {
                "Grava a previsão num CSV: a data, a previsão e a faixa de cada passo (e a série, quando há várias)."
            } else {
                "Grava a tabela testada num CSV, com as colunas da previsão no fim."
            },
        );
    }

    /// O gráfico do último treino, sem rodar nada (o `forecast.json` da pasta do treino).
    fn load_series(&mut self, ui: &mut Ui) {
        self.data.chart = None;
        self.cbSerieTeste.set_items(ui, &Vec::<String>::new());
        self.chtSerie.set_series(ui, &[]);
        self.lblSerieMetricas.set_text(ui, "");
        let project = session::project();
        if project.trained_onnx().is_none() {
            self.lblTesteResumo.set_text(ui, "Treine o projeto antes de testar: ainda não há um ONNX.");
            return;
        }
        // O Salvar prevê a partir do fim da tabela do projeto.
        self.data.last = Some(Tested { source: project.data.table_source(), rows: None, what: "a tabela do projeto".into() });
        self.btnTesteSalvar.set_enabled(ui, true);
        match tables::forecast_chart(&project) {
            Some(chart) => {
                self.lblTesteResumo.set_text(ui, series_summary(&chart, None));
                self.show_chart(ui, chart);
            }
            None => self.lblTesteResumo.set_text(ui, "O último treino não guardou o gráfico: treine de novo."),
        }
    }

    fn series_done(&mut self, ui: &mut Ui, tested: Tested, result: Result<Value, String>) {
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
        self.lblTesteResumo.set_text(ui, series_summary(&res, Some(&what)));
        let saved = worker::text(&res, "saved");
        self.show_chart(ui, res);
        if !saved.is_empty() {
            let text = format!("A previsão foi gravada em:\n{saved}");
            message_dlg(ui, &text, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
        }
    }

    /// Guarda o gráfico e mostra a primeira série (a maior).
    fn show_chart(&mut self, ui: &mut Ui, chart: Value) {
        let keys: Vec<String> = series_items(&chart).iter().map(|s| worker::text(s, "key")).collect();
        self.data.chart = Some(chart);
        self.cbSerieTeste.set_items(ui, &keys);
        self.cbSerieTeste.set_item_index(ui, if keys.is_empty() { -1 } else { 0 });
        self.draw_series(ui, 0);
    }

    fn draw_series(&mut self, ui: &mut Ui, index: usize) {
        let Some(chart) = self.data.chart.clone() else { return };
        let items = series_items(&chart);
        let Some(item) = items.get(index) else {
            self.chtSerie.set_series(ui, &[]);
            return;
        };
        let (labels, series) = series_chart(item);
        self.chtSerie.set_labels(ui, &labels);
        self.chtSerie.set_series(ui, &series);
        self.lblSerieMetricas.set_text(ui, series_metrics(item));
    }

    pub fn cbSerieTeste_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = value;
        let index = sender.item_index(ui);
        if index >= 0 {
            self.draw_series(ui, index as usize);
        }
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
        let patterns = worker::text(&res, "task") == "patterns";
        let mut text = if patterns { patterns_text(&res, &what) } else { summary_text(&res, &what) };
        let changed = worker::text(&res, "changed");
        if !changed.is_empty() {
            text = format!("⚠ {changed}\n{text}");
        }
        self.lblTesteResumo.set_text(ui, text);
        self.fill_grid(ui, &res);
        if patterns {
            self.show_groups(ui, &res);
        } else {
            self.show_importance(ui, res.get("importance").unwrap_or(&Value::Null));
            self.show_patterns(ui, &res);
            if res.get("threshold").is_some() {
                self.show_threshold(ui, res.get("threshold"));
            } else if res.get("class_weights").is_some() {
                self.show_weights(ui, res.get("class_weights"));
            }
        }
        let saved = worker::text(&res, "saved");
        if !saved.is_empty() {
            let what = if patterns { "o grupo e a nota" } else { "as previsões" };
            let text = format!("A tabela com {what} foi gravada em:\n{saved}");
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
                width: Some(match columns[i].as_str() {
                    "por quê" => 320.0,
                    c if PREDICTION_COLUMNS.contains(&c) => 100.0,
                    _ => 120.0,
                }),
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
        if session::task() == Task::Forecast {
            self.load_series(ui);
            return Ok(());
        }
        let project = session::project();
        if session::task() == Task::Patterns {
            // Sem resposta, não há validação: a tabela inteira recebe o grupo e a nota.
            let tested = Tested { source: project.data.table_source(), rows: None, what: "a tabela do projeto".into() };
            return self.run(ui, tested, None);
        }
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
        // Os filtros e as repetidas são do treino: numa tabela nova, todas as linhas recebem a
        // previsão (as junções e as colunas calculadas vêm do .json do modelo).
        if let Some(obj) = source.as_object_mut() {
            obj.remove("filters");
            obj.remove("dedupe");
        }
        let name = std::path::Path::new(&path).file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned());
        self.run(ui, Tested { source, rows: None, what: name }, None)
    }

    pub fn dlgSalvarPrevisoes_select(&mut self, ui: &mut Ui, sender: crate::generated::SaveDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(path) = value.into_iter().next() else { return Ok(()) };
        let tested = self.data.last.clone().ok_or("Teste uma tabela antes de salvar.")?;
        self.run(ui, tested, Some(path))
    }

    /// O ponto de corte (duas classes): a linha aparece com o valor gravado e o que ele dá na validação.
    fn show_threshold(&mut self, ui: &mut Ui, cut: Option<&Value>) {
        let cut = cut.filter(|c| c.get("positive").is_some() && session::task() == Task::Tabular);
        self.lyCorte.set_visible(ui, cut.is_some());
        let Some(cut) = cut else { return };
        let value = cut.get("value").and_then(Value::as_f64).unwrap_or(0.5);
        self.edtCorte.set_text(ui, store::decimal(value, 2));
        self.edtCorte.set_width(ui, 70.0);
        self.edtCorte.set_hint(
            ui,
            "A chance da classe positiva a partir da qual o modelo responde ela (de 0,01 a 0,99; o padrão é 0,5). Mais baixo: acha mais casos e dá mais alarmes falsos.",
        );
        self.btnCorteAplicar.set_hint(ui, "Grava o ponto de corte no .json e no ONNX do modelo (vale aqui, no MCP e para quem usar o ONNX) e testa de novo.");
        self.btnCorteMelhor.set_hint(ui, "O ponto de corte que deu o melhor equilíbrio entre a precisão e a revocação na validação.");
        let positive = worker::text(cut, "positive");
        self.lblCorte.set_text(ui, "Ponto de corte");
        self.lblCorte.set_width(ui, 110.0);
        self.lblCorteDica.set_text(ui, format!("Responde \"{positive}\" com a chance a partir daqui. {}", tables::threshold_text(cut, value)));
    }

    /// Os pesos das classes (três ou mais), na mesma linha do ponto de corte.
    fn show_weights(&mut self, ui: &mut Ui, cw: Option<&Value>) {
        let cw = cw.filter(|c| c.get("labels").is_some() && session::task() == Task::Tabular);
        self.lyCorte.set_visible(ui, cw.is_some());
        let Some(cw) = cw else { return };
        self.lblCorte.set_text(ui, "Peso das classes");
        self.lblCorte.set_width(ui, 125.0);
        self.edtCorte.set_text(ui, tables::weights_text(cw, "values"));
        self.edtCorte.set_width(ui, 300.0);
        self.edtCorte.set_hint(
            ui,
            "classe = peso, separados por ; (1 = como o modelo aprendeu). Um peso maior faz o modelo responder mais aquela classe: acha mais casos dela e erra mais para o lado dela.",
        );
        self.btnCorteAplicar.set_hint(ui, "Grava os pesos no .json e no ONNX do modelo (valem aqui, no MCP e para quem usar o ONNX) e testa de novo.");
        self.btnCorteMelhor.set_hint(ui, "Os pesos que deram o melhor F1 médio (o equilíbrio entre as classes) na validação.");
        self.lblCorteDica.set_text(ui, tables::weights_hint(cw));
    }

    /// Grava o ponto de corte ou os pesos e testa de novo (o último teste, ou a validação).
    fn apply_cut(&mut self, ui: &mut Ui, cut: Value) -> Result<(), String> {
        if self.data.busy {
            return Err("Espere o teste em andamento terminar.".into());
        }
        let tested = match self.data.last.clone() {
            Some(tested) => tested,
            None => {
                let project = session::project();
                let rows = tables::val_rows(&project).ok_or("O último treino não guardou as linhas da validação: treine de novo.")?;
                Tested { source: project.data.table_source(), rows: Some(rows), what: "validação".into() }
            }
        };
        self.data.cut = Some(cut);
        let result = self.run(ui, tested, None);
        if result.is_err() {
            self.data.cut = None;
        }
        result
    }

    pub fn btnCorteAplicar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let onnx = Self::onnx()?;
        let text = self.edtCorte.text(ui);
        if let Some(cw) = tables::class_weights(&onnx) {
            let labels: Vec<String> = cw.get("labels").and_then(Value::as_array).into_iter().flatten().map(|l| l.as_str().map_or_else(|| l.to_string(), str::to_string)).collect();
            return self.apply_cut(ui, tables::weights_cut(&text, &labels)?);
        }
        let value: f64 = text
            .trim()
            .replace(',', ".")
            .parse()
            .map_err(|_| "Escreva o ponto de corte como um número de 0,01 a 0,99 (ex.: 0,3).".to_string())?;
        self.apply_cut(ui, tables::threshold_cut(value)?)
    }

    pub fn btnCorteMelhor_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let onnx = Self::onnx()?;
        if let Some(cw) = tables::class_weights(&onnx) {
            let best = cw.get("best").cloned().ok_or("Este modelo não tem os pesos de melhor F1 (treine de novo).")?;
            self.edtCorte.set_text(ui, tables::weights_text(&cw, "best"));
            return self.apply_cut(ui, json!({ "weights": best }));
        }
        let cut = tables::threshold(&onnx).ok_or("Este modelo não tem ponto de corte (treine de novo).")?;
        let best = cut.get("best_f1").and_then(Value::as_f64).unwrap_or(0.5);
        self.edtCorte.set_text(ui, store::decimal(best, 2));
        self.apply_cut(ui, tables::threshold_cut(best)?)
    }
}

/// As séries do gráfico (o `forecast.json` ou a previsão de outra tabela).
fn series_items(chart: &Value) -> Vec<Value> {
    chart.get("series").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// A data do eixo: o dia (`2024-03-15`) ou, com a hora, `2024-03-15 14:00`.
fn axis_date(iso: &str) -> String {
    let (day, time) = iso.split_once('T').unwrap_or((iso, ""));
    let time = time.get(..5).unwrap_or_default();
    if time.is_empty() || time == "00:00" { day.to_string() } else { format!("{day} {time}") }
}

fn floats(v: Option<&Value>, key: &str) -> Vec<f64> {
    v.and_then(|v| v.get(key)).and_then(Value::as_array).into_iter().flatten().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}

fn strings(v: Option<&Value>, key: &str) -> Vec<String> {
    v.and_then(|v| v.get(key)).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

/// O eixo (as datas da série e as do futuro) e as linhas: o real, a faixa e o previsto da última
/// validação, a faixa e a previsão do futuro. Onde a linha não tem valor, fica vazia (NaN).
fn series_chart(item: &Value) -> (Vec<String>, Vec<ChartSeries>) {
    let dates = strings(Some(item), "dates");
    let values = floats(Some(item), "values");
    let validation = item.get("validation");
    let future = item.get("future");
    let mut axis: Vec<String> = dates.clone();
    for d in strings(future, "dates") {
        if !axis.contains(&d) {
            axis.push(d);
        }
    }
    // O Chart não tem buracos numa linha: cada uma vai do começo do eixo até o fim do trecho dela.
    // Antes do trecho, a linha segue o real (e fica escondida embaixo dele, desenhado por último).
    let at = |list: &[String], vals: &[f64]| -> Vec<f64> {
        let Some(last) = list.last().and_then(|d| axis.iter().position(|x| x == d)) else { return Vec::new() };
        axis[..=last]
            .iter()
            .enumerate()
            .map(|(i, d)| match list.iter().position(|x| x == d) {
                Some(j) => vals.get(j).copied().unwrap_or(0.0),
                None => values.get(i).copied().unwrap_or(0.0),
            })
            .collect()
    };
    let line = |name: &str, values: Vec<f64>, color: &str, dash: bool| ChartSeries {
        name: name.into(),
        values,
        kind: ChartSeriesKind::Line,
        color: aylis::prelude::Color::from_hex(color),
        width: Some(2.0),
        dash: if dash { vec![6.0, 4.0] } else { Vec::new() },
        point: ChartSeriesPoint::None,
        ..Default::default()
    };
    // A faixa: a linha de cima, sem traço, e a de baixo pintada até ela.
    let band = |name: &str, high: Vec<f64>, low: Vec<f64>, color: &str, first: i64| {
        let top = ChartSeries { width: Some(0.0), ..line(&format!("{name} (90%)"), high, color, false) };
        let bottom = ChartSeries {
            width: Some(0.0),
            kind: ChartSeriesKind::Area,
            fill: ChartSeriesFill::Series,
            fill_series: first,
            ..line(&format!("{name} (10% a 90%)"), low, color, false)
        };
        [top, bottom]
    };
    let mut out = Vec::new();
    if validation.is_some() {
        let vd = strings(validation, "dates");
        let first = out.len() as i64;
        out.extend(band("Faixa na validação", at(&vd, &floats(validation, "high")), at(&vd, &floats(validation, "low")), "#F59E0B", first));
        out.push(line("Previsto na validação", at(&vd, &floats(validation, "mid")), "#F59E0B", true));
    }
    if future.is_some() {
        let fd = strings(future, "dates");
        let first = out.len() as i64;
        out.extend(band("Faixa", at(&fd, &floats(future, "high")), at(&fd, &floats(future, "low")), "#9333EA", first));
        out.push(line("Previsão", at(&fd, &floats(future, "mid")), "#9333EA", false));
    }
    // O real por cima de tudo (cobre o começo das outras linhas).
    out.push(line("Real", values.clone(), "#64748B", false));
    (axis.iter().map(|d| axis_date(d)).collect(), out)
}

/// As cores do gráfico (ele não tem legenda: a faixa são duas linhas) e o erro da última
/// validação da série escolhida.
fn series_metrics(item: &Value) -> String {
    const COLORS: &str = "Cinza: o real; laranja: o previsto na última validação; roxo: a previsão. A faixa clara vai de 10% a 90%.";
    let Some(v) = item.get("validation") else {
        return format!("{COLORS} Sem a resposta depois do fim, não dá para medir o erro.");
    };
    let num = |k: &str| v.get(k).and_then(Value::as_f64);
    let mut parts = Vec::new();
    if let Some(m) = num("mase") {
        let verdict = if m < 1.0 { "ganhou da régua" } else { "não ganhou da régua" };
        parts.push(format!("MASE {} ({verdict})", store::decimal(m, 2)));
    }
    if let Some(e) = num("smape") {
        parts.push(format!("erro de {}%", store::decimal(e * 100.0, 1)));
    }
    if let Some(c) = num("coverage") {
        parts.push(format!("{}% dentro da faixa", store::decimal(c * 100.0, 0)));
    }
    format!("Na última validação: {}. {COLORS}", parts.join(" · "))
}

/// "3 séries, um valor por dia; previsão de 14 dias depois do fim."
fn series_summary(chart: &Value, what: Option<&str>) -> String {
    let total = chart.get("total_series").and_then(Value::as_u64).unwrap_or_else(|| series_items(chart).len() as u64);
    let horizon = chart.get("horizon").and_then(Value::as_u64).unwrap_or(0);
    let freq = worker::text(chart, "frequency");
    let shown = series_items(chart).len() as u64;
    let mut text = format!(
        "{}, um valor por {freq}; a previsão vai {horizon} {} depois do fim.",
        store::plural(total as usize, "série", "séries"),
        if horizon == 1 { "passo" } else { "passos" }
    );
    if let Some(what) = what {
        text = format!("Previsto com {what}: {text}");
    }
    if shown < total {
        text.push_str(&format!(" O gráfico mostra as {shown} maiores."));
    }
    if let Some(skipped) = chart.get("skipped").and_then(Value::as_u64).filter(|n| *n > 0) {
        text.push_str(&format!(" {} curtas demais para a janela ficaram de fora.", store::plural(skipped as usize, "série", "séries")));
    }
    text
}

/// O `.json` ao lado do ONNX (as colunas, as classes, as métricas e a importância).
fn metadata(onnx: &std::path::Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(onnx.with_extension("json")).ok()?).ok()
}

/// "1.234 linhas da validação. Acerto 87,3% (156 erros)." ou "R² 0,872 · erro médio 1,2".
/// "1.515 linhas de a tabela do projeto: 3 grupos; 16 estranhas (AUC 0,997 com "fraude")."
fn patterns_text(res: &Value, what: &str) -> String {
    let rows = res.get("rows").and_then(Value::as_u64).unwrap_or(0);
    let mut parts = Vec::new();
    if let Some(g) = res.get("groups").and_then(Value::as_array) {
        parts.push(store::plural(g.len(), "grupo", "grupos"));
    }
    if let Some(n) = res.get("outliers").and_then(Value::as_u64) {
        let mut text = format!("{} {}", tables::thousands(n), if n == 1 { "estranha" } else { "estranhas" });
        if let Some(auc) = res.get("auc").and_then(Value::as_f64) {
            let precision = res.get("precision_at_k").and_then(Value::as_f64).unwrap_or(0.0);
            text.push_str(&format!(
                " (AUC {}; {}% das mais estranhas são as conhecidas)",
                store::decimal(auc, 3),
                store::decimal(precision * 100.0, 0)
            ));
        }
        parts.push(text);
    }
    format!("{} {} ({what}): {}.", tables::thousands(rows), if rows == 1 { "linha" } else { "linhas" }, parts.join("; "))
}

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
