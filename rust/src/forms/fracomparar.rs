//! Os eventos do form fraComparar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Comparar: os treinos do projeto numa tabela e num gráfico.

#[allow(unused_imports)]
use aylis::prelude::*;

use serde_json::{Value, json};

use crate::generated::{ChartSeries, ColumnSpec, FraComparar};
use crate::store::{self, Task};
use crate::{runs, session};

/// Quantos treinos (os mais recentes) entram no gráfico: mais que isso embola.
const COMPARE_CURVES: usize = 6;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A aba está à vista.
    active: bool,
    /// Os treinos do projeto (do mais antigo ao mais novo).
    runs: Vec<runs::Run>,
    /// O treino escolhido na tabela (o número dele): a curva dele fica em destaque.
    selected: Option<usize>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraComparar {
    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        self.data.active = active;
        self.refresh(ui);
    }

    /// Relê os treinos, se a aba está à vista (ela também relê ao aparecer).
    pub fn refresh(&mut self, ui: &mut Ui) {
        if self.data.active {
            self.load(ui);
        }
    }

    /// Lê os treinos do projeto e refaz a tabela e o gráfico.
    fn load(&mut self, ui: &mut Ui) {
        let task = session::task();
        self.data.runs = runs::list(&session::project());
        let metrics = self.metrics();
        let labels: Vec<&str> = metrics.iter().map(|m| m.label).collect();
        let keep = self.cbMetricaComp.item_index(ui).clamp(0, metrics.len() as i64 - 1);
        self.cbMetricaComp.set_items(ui, &labels);
        self.cbMetricaComp.set_item_index(ui, keep);

        // A primeira métrica que os treinos têm (numa tabela, o F1 de uma categoria ou o R² de um número).
        let headline = metrics[0];
        // Em %: as métricas de 0 a 1 (a acurácia, o mAP). A silhueta (de −1 a 1) e o MASE vão como são.
        let percent = headline.higher && task != Task::Patterns;
        let table = task.table();
        self.set_columns(ui, table);
        let loss_key = if task == Task::Classification { "val_loss" } else { "train_loss" };
        // O melhor resultado entre os treinos (marcado na situação); no empate, a menor perda final.
        let best_number = self
            .data
            .runs
            .iter()
            .filter_map(|r| r.best(headline).map(|(v, _)| (v, r.last(loss_key).unwrap_or(f64::MAX), r.number)))
            .fold(None, |best: Option<(f64, f64, usize)>, (v, loss, n)| match best {
                Some((b, bl, _)) if (if headline.higher { b > v } else { b < v }) || (b == v && bl <= loss) => best,
                _ => Some((v, loss, n)),
            })
            .map(|(_, _, n)| n);
        // Do mais novo ao mais velho: o treino que acabou de rodar fica em cima.
        let rows: Vec<Value> = self
            .data
            .runs
            .iter()
            .rev()
            .map(|r| {
                let best = r.best(headline);
                let mut status = r.status_label().to_string();
                if Some(r.number) == best_number {
                    status.push_str(" · o melhor");
                }
                json!({
                    "numero": r.number,
                    "quando": store::ago(r.started),
                    "modelo": r.model,
                    "epocas": r.epochs,
                    // A tabela não tem lote de imagens.
                    "lote": if table { Value::Null } else { json!(r.batch) },
                    "taxa": runs::short_number(r.lr),
                    // Em %, com uma casa (acurácia e mAP vão de 0 a 1); número, para ordenar certo.
                    // O MASE da série vai como é (abaixo de 1 ganhou da régua).
                    "resultado": best.map(|(v, _)| if percent { (v * 1000.0).round() / 10.0 } else { (v * 1000.0).round() / 1000.0 }),
                    "melhor_epoca": best.map(|(_, e)| e),
                    "perda_final": r.last(loss_key).map(|v| (v * 10_000.0).round() / 10_000.0),
                    "tempo": r.seconds.map(runs::duration).unwrap_or_default(),
                    // O tempo médio por imagem do ONNX, em ms (número, para ordenar certo).
                    "velocidade": r.ms.map(|v| (v * 10.0).round() / 10.0),
                    "situacao": status,
                })
            })
            .collect();
        let count = rows.len();
        if let Err(e) = data_set(ui, self.cdsTreinos.id).load_json(&Value::Array(rows)) {
            self.lblComparar.set_text(ui, e.message);
            return;
        }
        // O resultado é a primeira métrica da tarefa (o AUROC na anomalia, o mAP 50-95 na detecção).
        let name = headline.label.trim_end_matches([' ', '↑', '↓']);
        let what = if task == Task::Patterns {
            format!("a melhor {}, de −1 a 1 (maior é melhor)", name.to_lowercase())
        } else if headline.higher {
            format!("o melhor valor de {name}, em % (maior é melhor)")
        } else {
            format!("o {name} no fim (menor é melhor; abaixo de 1, ganhou da régua)")
        };
        self.lblComparar.set_text(
            ui,
            format!(
                "{count} {}. Resultado: {what}. O gráfico mostra os {} mais recentes; escolha uma linha para destacar a curva dela.",
                if count == 1 { "treino" } else { "treinos" },
                COMPARE_CURVES.min(count)
            ),
        );
        self.data.selected = None;
        self.render(ui);
    }

    /// As colunas da grade: numa tabela, rodadas no lugar de épocas e sem o lote e o tempo por
    /// imagem (que não existem ali).
    fn set_columns(&mut self, ui: &mut Ui, table: bool) {
        let col = |field: &str, title: &str, width: f64| ColumnSpec { field: field.into(), title: title.into(), width: Some(width), ..Default::default() };
        let mut specs = vec![col("numero", "#", 40.0), col("quando", "Quando", 80.0), col("modelo", "Modelo", 180.0)];
        if session::task() == Task::Patterns {
            specs.extend([
                col("epocas", "Épocas", 65.0),
                col("taxa", "Taxa", 70.0),
                col("resultado", "Resultado ↑", 100.0),
                col("perda_final", "Perda final ↓", 100.0),
            ]);
        } else if session::task() == Task::Forecast {
            specs.extend([
                col("epocas", "Rodadas", 70.0),
                col("taxa", "Taxa", 70.0),
                col("resultado", "MASE ↓", 80.0),
                col("melhor_epoca", "Rodada", 70.0),
                col("perda_final", "Perda final ↓", 100.0),
            ]);
        } else if table {
            specs.extend([
                col("epocas", "Rodadas", 70.0),
                col("taxa", "Taxa", 70.0),
                col("resultado", "Resultado % ↑", 115.0),
                col("melhor_epoca", "Melhor rodada", 105.0),
                col("perda_final", "Perda final ↓", 100.0),
            ]);
        } else {
            specs.extend([
                col("epocas", "Épocas", 65.0),
                col("lote", "Lote", 55.0),
                col("taxa", "Taxa", 70.0),
                col("resultado", "Resultado % ↑", 115.0),
                col("melhor_epoca", "Melhor época", 95.0),
                col("perda_final", "Perda final ↓", 100.0),
                col("velocidade", "ms/imagem ↓", 100.0),
            ]);
        }
        specs.extend([col("tempo", "Tempo", 80.0), col("situacao", "Situação", 120.0)]);
        self.dgTreinos.set_columns(ui, &specs);
    }

    /// As métricas da tarefa que algum treino tem (numa tabela, as de categoria ou as de número,
    /// nunca as duas); sem nenhuma, todas.
    fn metrics(&self) -> Vec<&'static runs::Metric> {
        let all = runs::metrics(session::task());
        let had: Vec<&runs::Metric> = all.iter().filter(|m| self.data.runs.iter().any(|r| r.best(m).is_some())).collect();
        if had.is_empty() { all.iter().collect() } else { had }
    }

    /// O gráfico: uma curva por treino (os mais recentes), na métrica escolhida.
    fn render(&mut self, ui: &mut Ui) {
        let metrics = self.metrics();
        let metric = usize::try_from(self.cbMetricaComp.item_index(ui)).ok().and_then(|i| metrics.get(i).copied()).unwrap_or(metrics[0]);
        let shown: Vec<&runs::Run> = self.data.runs.iter().rev().filter(|r| !r.metrics.is_empty()).take(COMPARE_CURVES).collect();
        let longest = shown.iter().map(|r| r.metrics.len()).max().unwrap_or(0);
        // A época de cada ponto vem do treino mais longo (as árvores mandam um ponto a cada tantas rodadas).
        let labels: Vec<String> = match shown.iter().max_by_key(|r| r.metrics.len()) {
            Some(r) => (0..longest).map(|i| r.epoch_of(i).to_string()).collect(),
            None => Vec::new(),
        };
        let series: Vec<ChartSeries> = shown
            .iter()
            .rev()
            .map(|r| {
                // Sem o valor numa época: repete o anterior (as curvas do mesmo tamanho). Antes do
                // primeiro, o primeiro (o MASE da série só vem no fim: a linha fica reta nele).
                let raw = r.values(metric.key);
                let mut last = raw.iter().flatten().next().copied();
                let values = raw
                    .into_iter()
                    .map(|v| {
                        last = v.or(last);
                        last.unwrap_or(0.0)
                    })
                    .collect();
                let highlighted = self.data.selected == Some(r.number);
                ChartSeries {
                    name: r.title(),
                    values,
                    width: Some(if highlighted { 4.0 } else { 1.5 }),
                    ..Default::default()
                }
            })
            .collect();
        let per = match session::task() {
            Task::Patterns if metric.key == "silhouette" => "número de grupos",
            Task::Patterns => "época",
            t if t.table() => "rodada",
            _ => "época",
        };
        self.chtComparar.set_title(ui, format!("{} por {per}", metric.label));
        self.chtComparar.set_labels(ui, &labels);
        self.chtComparar.set_series(ui, &series);
    }

    pub fn cbMetricaComp_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.render(ui);
    }

    /// Outra linha na tabela: a curva desse treino fica em destaque.
    pub fn cdsTreinos_after_scroll(&mut self, ui: &mut Ui, sender: crate::generated::ClientDataSet) {
        let number = view(ui, sender.id).value("numero").ok().and_then(|v| v.as_i64()).and_then(|n| usize::try_from(n).ok());
        if number != self.data.selected {
            self.data.selected = number;
            self.render(ui);
        }
    }
}
