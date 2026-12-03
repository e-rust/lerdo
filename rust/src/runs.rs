//! Os treinos de um projeto, para a comparação: os parâmetros (`job.json`), as métricas de cada
//! época (`metrics.jsonl`) e como terminou (`run.json`). Tudo na pasta de cada treino,
//! `runs\<início>`; o número do treino (#1, #2...) é a ordem em que começaram.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::store::{self, Project, Task};

pub const METRICS_FILE: &str = "metrics.jsonl";
const END_FILE: &str = "run.json";

/// Um treino.
pub struct Run {
    /// 1 = o mais antigo.
    pub number: usize,
    pub started: u64,
    pub model: String,
    pub epochs: u32,
    pub batch: u32,
    pub lr: f64,
    /// Uma linha por época, como o worker mandou (`train_loss`, `val_acc`, `map50`...).
    pub metrics: Vec<Value>,
    /// `done`, `failed`, `stopped`, `running` ou vazio (treino de antes do `run.json`).
    pub status: String,
    pub seconds: Option<u64>,
    /// O tempo médio por imagem do ONNX (ms, na CPU), medido no fim do treino.
    pub ms: Option<f64>,
}

/// Uma métrica que dá para comparar.
pub struct Metric {
    pub key: &'static str,
    pub label: &'static str,
    /// Maior é melhor (acurácia, mAP) ou menor (perda).
    pub higher: bool,
}

pub fn metrics(task: Task) -> &'static [Metric] {
    match task {
        Task::Classification => &[
            Metric { key: "val_acc", label: "Acurácia (validação) ↑", higher: true },
            Metric { key: "val_loss", label: "Perda na validação ↓", higher: false },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
        Task::Detection => &[
            Metric { key: "map50_95", label: "mAP 50-95 ↑", higher: true },
            Metric { key: "map50", label: "mAP 50 ↑", higher: true },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
    }
}

fn run_dir(project: &Project, started: u64) -> PathBuf {
    project.dir().join("runs").join(started.to_string())
}

/// Grava como o treino terminou (a situação, o fim e a velocidade do ONNX medida no fim,
/// `avg_ms`...), para a comparação.
pub fn write_end(project: &Project, started: u64, status: &str, speed: Option<Value>) {
    let end = json!({ "status": status, "finished": store::now(), "speed": speed });
    let _ = std::fs::write(run_dir(project, started).join(END_FILE), end.to_string());
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Os treinos do projeto, do mais antigo ao mais novo.
pub fn list(project: &Project) -> Vec<Run> {
    let Ok(entries) = std::fs::read_dir(project.dir().join("runs")) else { return Vec::new() };
    let mut started: Vec<u64> = entries.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect();
    started.sort_unstable();
    let models = store::models(project.task);
    started
        .into_iter()
        .filter_map(|started| {
            let dir = run_dir(project, started);
            let job = read_json(&dir.join("job.json"))?;
            let train = job.get("train")?;
            let key = train.get("model").or_else(|| train.get("size")).and_then(Value::as_str).unwrap_or_default();
            let model = models.iter().find(|m| m.key == key).map_or(key.to_string(), |m| m.label.to_string());
            // No desempenho automático o job vai com o lote 0: o escolhido está no perf.json.
            let batch = train.get("batch_size").and_then(Value::as_u64).filter(|b| *b > 0);
            let batch = batch.or_else(|| read_json(&dir.join("perf.json"))?.get("batch_size")?.as_u64());
            let metrics: Vec<Value> = std::fs::read_to_string(dir.join(METRICS_FILE))
                .unwrap_or_default()
                .lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect();
            let end = read_json(&dir.join(END_FILE));
            // Sem o run.json (treinos de antes dele): o último treino tem a situação no projeto.
            let status = end
                .as_ref()
                .and_then(|e| e.get("status")?.as_str().map(str::to_string))
                .or_else(|| project.last_run.as_ref().filter(|r| r.started == started).map(|r| r.status.clone()))
                .unwrap_or_default();
            let seconds = end.as_ref().and_then(|e| e.get("finished")?.as_u64()).map(|f| f.saturating_sub(started));
            Some(Run {
                number: 0,
                started,
                model,
                epochs: train.get("epochs").and_then(Value::as_u64).unwrap_or(0) as u32,
                batch: batch.unwrap_or(0) as u32,
                lr: train.get("lr").and_then(Value::as_f64).unwrap_or(0.0),
                metrics,
                status,
                seconds,
                ms: end.as_ref().and_then(|e| e.get("speed")?.get("avg_ms")?.as_f64()),
            })
        })
        .enumerate()
        .map(|(i, mut run)| {
            run.number = i + 1;
            run
        })
        .collect()
}

impl Run {
    /// Os valores de uma métrica, um por época (`None` onde a época não trouxe).
    pub fn values(&self, key: &str) -> Vec<Option<f64>> {
        self.metrics.iter().map(|m| m.get(key).and_then(Value::as_f64)).collect()
    }

    /// O melhor valor e a época dele (a partir de 1).
    pub fn best(&self, metric: &Metric) -> Option<(f64, usize)> {
        self.values(metric.key).into_iter().enumerate().filter_map(|(i, v)| Some((v?, i + 1))).fold(None, |best, (v, e)| {
            match best {
                Some((b, _)) if (metric.higher && b >= v) || (!metric.higher && b <= v) => best,
                _ => Some((v, e)),
            }
        })
    }

    /// O último valor de uma métrica.
    pub fn last(&self, key: &str) -> Option<f64> {
        self.values(key).into_iter().rev().flatten().next()
    }

    pub fn status_label(&self) -> &'static str {
        match self.status.as_str() {
            "done" => "concluído",
            "failed" => "falhou",
            "stopped" => "parado",
            "running" => "em andamento",
            _ => "—",
        }
    }

    /// "#3 · EfficientNet-B0 · 30 ép. · lote 32 · 0,0005": o nome da curva no gráfico (o modelo
    /// sem o "(equilibrado)", para a legenda caber).
    pub fn title(&self) -> String {
        let model = self.model.split(" (").next().unwrap_or(&self.model);
        format!("#{} · {} · {} ép. · lote {} · {}", self.number, model, self.epochs, self.batch, short_number(self.lr))
    }
}

/// "0,0005", "0,0001": a taxa sem os zeros do fim.
pub fn short_number(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// "45 s", "3 min 20 s", "1 h 05 min".
pub fn duration(seconds: u64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min {:02} s", seconds / 60, seconds % 60),
        _ => format!("{} h {:02} min", seconds / 3600, seconds % 3600 / 60),
    }
}
