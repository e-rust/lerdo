//! Os eventos do form fraTabela: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Dados das tabelas (no lugar da Galeria): a coluna a prever, o resumo das colunas (o
//! tipo, os vazios, a faixa), o gráfico da coluna escolhida, os avisos e as primeiras linhas.
//! A tabela é lida pelo `inspect` do Python (`crate::tables`); trocar a coluna a prever, o tipo
//! de uma coluna ou tirá-la do treino grava o projeto e pede a conferência de novo.

#[allow(unused_imports)]
use aylis::prelude::*;

use serde_json::{Value, json};

use crate::generated::{ChartSeries, ColumnSpec, FraTabela, FrmProjeto};
use crate::store::{self, COLUMN_KINDS, DataSource, Task};
use crate::{session, tables, worker};

/// Quantas colunas da prévia cabem na grade (as outras ficam no resumo).
const PREVIEW_COLUMNS: usize = 60;
/// O primeiro item da coluna das séries: a tabela inteira é uma série só.
const ONE_SERIES: &str = "(uma série só)";
/// Padrões: sem a coluna só para medir.
const NO_MEASURE: &str = "(nenhuma)";

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O último `inspect` lido.
    info: Option<Value>,
    /// A coluna escolhida no resumo.
    selected: Option<String>,
    /// Preenchendo os campos pelo código: as mudanças não gravam.
    filling: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraTabela {
    /// Lê a tabela do projeto aberto (o `inspect` guardado, se a conferência já leu).
    pub fn load(&mut self, ui: &mut Ui) {
        if !session::task().table() {
            return;
        }
        self.lblTabelaResumo.set_text(ui, "Lendo a tabela...");
        // Enquanto lê, o painel da coluna fica vazio (sem o gráfico de exemplo do designer).
        self.chtColuna.set_title(ui, "");
        self.chtColuna.set_labels(ui, &Vec::<String>::new());
        self.chtColuna.set_series(ui, &[]);
        self.lyFormatoData.set_visible(ui, false);
        self.lblFormatoDica.set_visible(ui, false);
        let data = session::project().data;
        if data.check(session::task()).is_err() {
            self.lblTabelaResumo.set_text(ui, "Escolha o arquivo da tabela na aba Projeto.");
            return;
        }
        let form = self.form.id;
        ui.background(form, move || tables::inspect(&data), move |ui, result| {
            ui.with_form(form, move |f: &mut FraTabela, ui| f.loaded(ui, result));
        });
    }

    fn loaded(&mut self, ui: &mut Ui, result: Result<Value, String>) {
        let info = match result {
            Ok(info) => info,
            Err(e) => {
                self.data.info = None;
                self.lblTabelaResumo.set_text(ui, format!("⚠ {e}"));
                self.lblTabelaAvisos.set_text(ui, "");
                return;
            }
        };
        let data = session::project().data;
        let series = session::task() == Task::Forecast;
        let patterns = session::task() == Task::Patterns;
        let (ok, text) = if series {
            tables::series_summary_of(&info, &data)
        } else if patterns {
            tables::patterns_summary_of(&info, &data)
        } else {
            tables::summary_of(&info, &data)
        };
        self.lySerie.set_visible(ui, series);
        self.lblAlvo.set_text(ui, if series { "Valor a prever" } else if patterns { "Só para medir" } else { "Coluna a prever" });
        self.cbAlvo.set_hint(
            ui,
            if patterns {
                "Opcional: a coluna que marca as linhas estranhas que você já conhece (uma fraude achada). Ela não entra no treino: só mede se a nota acha essas linhas."
            } else {
                ""
            },
        );
        let mut lines = text.lines();
        let first = lines.next().unwrap_or_default().to_string();
        self.lblTabelaResumo.set_text(ui, if ok { first } else { format!("⚠ {first}") });
        self.lblTabelaAvisos.set_text(ui, lines.collect::<Vec<_>>().join("\n"));
        self.data.filling = true;
        self.fill_target(ui, &info, &data);
        self.fill_columns(ui, &info, &data);
        self.fill_preview(ui, &info);
        self.data.filling = false;
        self.data.info = Some(info);
        let keep = self.data.selected.clone();
        self.show_column(ui, keep);
    }

    /// A coluna a prever: as que dão para prever (números e categorias).
    fn fill_target(&mut self, ui: &mut Ui, info: &Value, data: &DataSource) {
        if session::task() == Task::Patterns {
            // A coluna só para medir é opcional: "(nenhuma)" primeiro.
            let mut choices = vec![NO_MEASURE.to_string()];
            choices.extend(tables::columns(info).into_iter().filter(|c| matches!(tables::kind_of(info, c).as_str(), "number" | "category")));
            let measure = tables::measure_column(data);
            self.cbAlvo.set_items(ui, &choices);
            self.cbAlvo.set_item_index(ui, choices.iter().position(|c| *c == measure).map_or(0, |i| i as i64));
            return;
        }
        let series = session::task() == Task::Forecast;
        // A série prevê um número; a tabela, um número ou uma categoria.
        let choices: Vec<String> = tables::columns(info)
            .into_iter()
            .filter(|c| match tables::kind_of(info, c).as_str() {
                "number" => true,
                "category" => !series,
                _ => false,
            })
            .collect();
        let target = if series { tables::value_column(info, data) } else { tables::target(info, data) };
        self.cbAlvo.set_items(ui, &choices);
        let index = choices.iter().position(|c| *c == target).map_or(-1, |i| i as i64);
        self.cbAlvo.set_item_index(ui, index);
        if series {
            self.fill_series(ui, info, data);
        }
    }

    /// Série no tempo: a coluna da data (as de datas primeiro; uma data que não foi reconhecida
    /// também pode ser escolhida, e vira o tipo Data) e a coluna que separa as séries.
    fn fill_series(&mut self, ui: &mut Ui, info: &Value, data: &DataSource) {
        let columns = tables::columns(info);
        let value = tables::value_column(info, data);
        let mut dates: Vec<String> = columns.iter().filter(|c| tables::kind_of(info, c) == "date").cloned().collect();
        dates.extend(columns.iter().filter(|c| tables::kind_of(info, c) != "date" && **c != value).cloned());
        let date = tables::date_column(info, data);
        self.cbDataSerie.set_items(ui, &dates);
        self.cbDataSerie.set_item_index(ui, dates.iter().position(|c| *c == date).map_or(-1, |i| i as i64));
        let mut groups = vec![ONE_SERIES.to_string()];
        groups.extend(
            columns
                .iter()
                .filter(|c| **c != value && **c != date && matches!(tables::kind_of(info, c).as_str(), "category" | "id" | "text" | "number"))
                .cloned(),
        );
        let series = data.series_column.trim();
        self.cbColunaSerie.set_items(ui, &groups);
        self.cbColunaSerie.set_item_index(ui, groups.iter().position(|c| c == series).map_or(0, |i| i as i64));
        self.lblSerieDica.set_text(
            ui,
            if series.is_empty() {
                "A tabela inteira é uma série: um valor por data.".to_string()
            } else {
                format!("{} juntas num modelo só.", store::plural(tables::distinct(info, series) as usize, "série", "séries"))
            },
        );
    }

    /// O resumo: uma linha por coluna.
    fn fill_columns(&mut self, ui: &mut Ui, info: &Value, data: &DataSource) {
        let series = session::task() == Task::Forecast;
        let patterns = session::task() == Task::Patterns;
        let target = if series {
            tables::value_column(info, data)
        } else if patterns {
            tables::measure_column(data)
        } else {
            tables::target(info, data)
        };
        // A série usa só a data, o valor e a coluna das séries: as outras ficam fora.
        let features = if series {
            Vec::new()
        } else if patterns {
            tables::pattern_features(info, data)
        } else {
            tables::features(info, data)
        };
        let date = if series { tables::date_column(info, data) } else { String::new() };
        let group = data.series_column.trim().to_string();
        let rows: Vec<Value> = info
            .get("summary")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|item| {
                let name = worker::text(item, "name");
                let kind = worker::text(item, "kind");
                let use_text = if name == target && !target.is_empty() {
                    if series {
                        "o valor"
                    } else if patterns {
                        "só mede"
                    } else {
                        "a resposta"
                    }
                } else if series && name == date {
                    "a data"
                } else if series && !group.is_empty() && name == group {
                    "separa as séries"
                } else if series {
                    "fora"
                } else if features.contains(&name) {
                    "entra"
                } else if kind == "date" && !patterns {
                    "separa a validação"
                } else {
                    "fora"
                };
                json!({
                    "nome": name,
                    "tipo": tables::kind_label(&kind),
                    "treino": use_text,
                    "vazios": item.get("missing").and_then(Value::as_u64).unwrap_or(0),
                    "diferentes": item.get("distinct").and_then(Value::as_u64).unwrap_or(0),
                    "faixa": range_text(item, &kind),
                })
            })
            .collect();
        if let Err(e) = data_set(ui, self.cdsColunas.id).load_json(&Value::Array(rows)) {
            self.lblTabelaAvisos.set_text(ui, e.message);
        }
    }

    /// As primeiras linhas, com o nome de cada coluna no título (os campos são c0, c1...: os nomes
    /// da tabela podem ter espaços e acentos).
    fn fill_preview(&mut self, ui: &mut Ui, info: &Value) {
        let columns: Vec<String> = tables::columns(info).into_iter().take(PREVIEW_COLUMNS).collect();
        let specs: Vec<ColumnSpec> = columns
            .iter()
            .enumerate()
            .map(|(i, name)| ColumnSpec { field: format!("c{i}"), title: name.clone(), width: Some(120.0), ..Default::default() })
            .collect();
        let rows: Vec<Value> = info
            .get("preview")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_array)
            .map(|row| {
                let mut obj = serde_json::Map::new();
                for (i, _) in columns.iter().enumerate() {
                    let cell = row.get(i).and_then(Value::as_str).unwrap_or_default();
                    obj.insert(format!("c{i}"), json!(cell));
                }
                Value::Object(obj)
            })
            .collect();
        let shown = rows.len();
        self.dgPrevia.set_columns(ui, &specs);
        if let Err(e) = data_set(ui, self.cdsPrevia.id).load_json(&Value::Array(rows)) {
            self.lblPrevia.set_text(ui, e.message);
            return;
        }
        let total = tables::columns(info).len();
        let more = if total > columns.len() { format!(" (as {} primeiras colunas)", columns.len()) } else { String::new() };
        self.lblPrevia.set_text(ui, format!("As primeiras {shown} linhas{more}"));
    }

    /// O painel da coluna escolhida: o tipo, se entra no treino e o gráfico.
    fn show_column(&mut self, ui: &mut Ui, column: Option<String>) {
        let Some(info) = self.data.info.clone() else { return };
        let columns = tables::columns(&info);
        let Some(name) = column.filter(|c| columns.contains(c)).or_else(|| columns.first().cloned()) else { return };
        self.data.selected = Some(name.clone());
        let data = session::project().data;
        let kind = tables::kind_of(&info, &name);
        let patterns = session::task() == Task::Patterns;
        let target = if patterns { tables::measure_column(&data) } else { tables::target(&info, &data) };
        self.data.filling = true;
        self.lblColunaNome.set_text(ui, name.clone());
        let labels: Vec<&str> = COLUMN_KINDS.iter().map(|(_, l)| *l).collect();
        self.cbTipoColuna.set_items(ui, &labels);
        let index = COLUMN_KINDS.iter().position(|(k, _)| *k == kind).map_or(-1, |i| i as i64);
        self.cbTipoColuna.set_item_index(ui, index);
        let series = session::task() == Task::Forecast;
        let usable = matches!(kind.as_str(), "number" | "category") && name != target;
        // Na série, as colunas não entram uma a uma: a caixa some.
        self.chkUsarColuna.set_visible(ui, !series);
        self.chkUsarColuna.set_checked(ui, usable && !data.ignored.contains(&name));
        self.chkUsarColuna.set_enabled(ui, usable);
        self.chkUsarColuna.set_text(
            ui,
            if name == target && patterns {
                "Só mede (fora do treino)"
            } else if name == target {
                "É a coluna a prever"
            } else if kind == "date" && patterns {
                "Fora do modelo: as datas não entram nos padrões"
            } else if kind == "date" {
                "Fora do modelo: a data separa a validação"
            } else {
                "Entra no treino"
            },
        );
        let item = info
            .get("summary")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|i| worker::text(i, "name") == name)
            .cloned()
            .unwrap_or(Value::Null);
        // A data: o formato (vazio: descoberto sozinho) e o período lido com ele.
        let date = kind == "date";
        self.lyFormatoData.set_visible(ui, date);
        self.lblFormatoDica.set_visible(ui, date);
        if date {
            self.edtFormatoData.set_text(ui, data.date_formats.get(&name).cloned().unwrap_or_default());
            self.lblFormatoDica.set_text(ui, date_range_text(&item));
        }
        self.data.filling = false;
        self.draw_chart(ui, &item, &kind);
    }

    /// Os números num histograma, as categorias nas barras dos valores mais comuns.
    fn draw_chart(&mut self, ui: &mut Ui, item: &Value, kind: &str) {
        let (title, labels, values): (&str, Vec<String>, Vec<f64>) = match kind {
            "number" => {
                let edges: Vec<f64> = item.pointer("/hist/edges").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).collect();
                let counts: Vec<f64> = item.pointer("/hist/counts").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).collect();
                let labels = counts.iter().enumerate().map(|(i, _)| short(edges.get(i).copied().unwrap_or(0.0))).collect();
                ("Quantas linhas em cada faixa", labels, counts)
            }
            "category" => {
                let top: Vec<&Value> = item.get("top").and_then(Value::as_array).into_iter().flatten().collect();
                let labels = top.iter().map(|t| display_value(&worker::text(t, "value"))).collect();
                let values = top.iter().map(|t| t.get("count").and_then(Value::as_f64).unwrap_or(0.0)).collect();
                ("Os valores mais comuns", labels, values)
            }
            "date" => {
                let labels = item.pointer("/periods/labels").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
                let values = item.pointer("/periods/counts").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).collect();
                ("Quantas linhas em cada período", labels, values)
            }
            _ => ("Sem gráfico para este tipo", Vec::new(), Vec::new()),
        };
        self.chtColuna.set_kind(ui, ChartKind::Bar);
        self.chtColuna.set_title(ui, title);
        self.chtColuna.set_labels(ui, &labels);
        let series = if values.is_empty() { Vec::new() } else { vec![ChartSeries { name: "Linhas".into(), values, ..Default::default() }] };
        self.chtColuna.set_series(ui, &series);
    }

    /// Muda os dados do projeto, grava e pede a conferência de novo (ela relê esta aba).
    fn change_data(&mut self, ui: &mut Ui, f: impl FnOnce(&mut DataSource)) -> Result<(), String> {
        if session::training() {
            return Err("Espere o treino terminar para mudar as colunas.".into());
        }
        let mut project = session::project();
        f(&mut project.data);
        project.save()?;
        session::change(move |p| *p = project);
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.project_saved(ui, true));
        Ok(())
    }

    pub fn cbAlvo_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = sender;
        if self.data.filling || value.is_empty() {
            return Ok(());
        }
        // Padrões: "(nenhuma)" tira a coluna só para medir.
        let value = if session::task() == Task::Patterns && value == NO_MEASURE { String::new() } else { value };
        self.change_data(ui, move |d| {
            // A coluna a prever não fica tirada do treino.
            d.ignored.retain(|c| *c != value);
            d.target = value;
        })
    }

    pub fn cbDataSerie_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = sender;
        if self.data.filling || value.is_empty() {
            return Ok(());
        }
        let is_date = self.data.info.as_ref().is_some_and(|info| tables::kind_of(info, &value) == "date");
        self.change_data(ui, move |d| {
            // Uma coluna que não foi lida como data passa a ser data (e o painel pede o formato).
            if !is_date {
                d.kinds.insert(value.clone(), "date".into());
            }
            d.date_column = value;
        })?;
        self.load(ui);
        Ok(())
    }

    pub fn cbColunaSerie_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = sender;
        if self.data.filling {
            return Ok(());
        }
        let column = if value == ONE_SERIES { String::new() } else { value };
        self.change_data(ui, move |d| d.series_column = column)?;
        self.load(ui);
        Ok(())
    }

    pub fn btnTabelaLer_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        tables::forget();
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.rescan(ui));
    }

    pub fn cbTipoColuna_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = (sender, value);
        if self.data.filling {
            return Ok(());
        }
        let Some(column) = self.data.selected.clone() else { return Ok(()) };
        let Some((kind, _)) = usize::try_from(self.cbTipoColuna.item_index(ui)).ok().and_then(|i| COLUMN_KINDS.get(i)) else {
            return Ok(());
        };
        let kind = kind.to_string();
        self.change_data(ui, move |d| {
            d.kinds.insert(column, kind);
        })
    }

    /// O formato da data da coluna escolhida: grava e lê a tabela de novo com ele.
    pub fn btnFormatoData_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let Some(column) = self.data.selected.clone() else { return Ok(()) };
        let format = self.edtFormatoData.text(ui).trim().to_string();
        self.change_data(ui, move |d| {
            if format.is_empty() {
                // Sem o formato, o tipo volta a ser o descoberto (o "data" forçado pelo formato sai).
                if d.date_formats.remove(&column).is_some() && d.kinds.get(&column).is_some_and(|k| k == "date") {
                    d.kinds.remove(&column);
                }
            } else {
                d.date_formats.insert(column.clone(), format);
                // Com o formato, a coluna é uma data (um 20240131 seria lido como número).
                d.kinds.insert(column, "date".into());
            }
        })
    }

    pub fn chkUsarColuna_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) -> Result<(), String> {
        let _ = sender;
        if self.data.filling {
            return Ok(());
        }
        let Some(column) = self.data.selected.clone() else { return Ok(()) };
        self.change_data(ui, move |d| {
            d.ignored.retain(|c| *c != column);
            if !value {
                d.ignored.push(column);
            }
        })
    }

    /// Outra linha no resumo: o painel mostra essa coluna.
    pub fn cdsColunas_after_scroll(&mut self, ui: &mut Ui, sender: crate::generated::ClientDataSet) {
        if self.data.filling {
            return;
        }
        let name = view(ui, sender.id).value("nome").ok().and_then(|v| v.as_str().map(str::to_string));
        if name.is_some() && name != self.data.selected {
            self.show_column(ui, name);
        }
    }
}

/// A faixa de uma coluna no resumo: o menor e o maior (e a média), ou os valores mais comuns.
fn range_text(item: &Value, kind: &str) -> String {
    match kind {
        "number" => match (item.get("min").and_then(Value::as_f64), item.get("max").and_then(Value::as_f64)) {
            (Some(lo), Some(hi)) => {
                let mean = item.get("mean").and_then(Value::as_f64).map(|m| format!(" (média {})", short(m))).unwrap_or_default();
                format!("{} · {}{mean}", short(lo), short(hi))
            }
            _ => String::new(),
        },
        "date" => {
            let day = |k: &str| worker::text(item, k).chars().take(10).collect::<String>();
            format!("{} · {}", day("min"), day("max"))
        }
        "category" => item
            .get("top")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .take(3)
            .map(|t| format!("{} ({})", display_value(&worker::text(t, "value")), t.get("count").and_then(Value::as_u64).unwrap_or(0)))
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}

/// O período de uma coluna de data, como a tela mostra ("De 31/01/2023 a 15/12/2024.").
pub fn date_range_text(item: &Value) -> String {
    let (min, max) = (worker::text(item, "min"), worker::text(item, "max"));
    if min.is_empty() || max.is_empty() {
        return "Nenhum valor virou data: escreva o formato (ex.: dd/mm/aaaa) e clique em Aplicar.".into();
    }
    format!("De {} a {}. Se as datas estão trocadas, escreva o formato e clique em Aplicar.", br_date(&min), br_date(&max))
}

/// "2024-01-31T10:30:00" → "31/01/2024 10:30" (sem a hora quando é meia-noite).
fn br_date(iso: &str) -> String {
    let (day, time) = iso.split_once('T').unwrap_or((iso, ""));
    let parts: Vec<&str> = day.split('-').collect();
    let day = match parts.as_slice() {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => day.to_string(),
    };
    // Os segundos zerados saem ("10:30:00" → "10:30").
    let time = time.strip_suffix(":00").unwrap_or(time);
    if time.is_empty() || time == "00:00" { day } else { format!("{day} {time}") }
}

/// O vazio aparece como "(vazio)".
fn display_value(value: &str) -> String {
    if value.is_empty() { "(vazio)".into() } else { value.to_string() }
}

/// Um número curto, com vírgula: inteiros sem casas; os outros com até 3 casas.
fn short(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return tables::thousands_signed(x as i64);
    }
    let places = if x.abs() >= 100.0 {
        1
    } else if x.abs() >= 1.0 {
        2
    } else {
        3
    };
    store::decimal(x, places)
}
