//! Os treinos de um projeto, para a comparação: os parâmetros (`job.json`), as métricas de cada
//! época (`metrics.jsonl`) e como terminou (`run.json`). Tudo na pasta de cada treino,
//! `runs\<início>`; o número do treino (#1, #2...) é a ordem em que começaram.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::store::{self, Project, Task};

pub const METRICS_FILE: &str = "metrics.jsonl";
/// O resultado por classe do fim do treino (a matriz de confusão, a precisão e o recall).
pub const PER_CLASS_FILE: &str = "per_class.json";
/// A importância das colunas no fim do treino de uma tabela.
pub const IMPORTANCE_FILE: &str = "importance.json";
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
        Task::MultiLabel => &[
            Metric { key: "val_map", label: "mAP ↑", higher: true },
            Metric { key: "val_f1", label: "F1 ↑", higher: true },
            Metric { key: "val_loss", label: "Perda na validação ↓", higher: false },
        ],
        Task::Detection => &[
            Metric { key: "map50_95", label: "mAP 50-95 ↑", higher: true },
            Metric { key: "map50", label: "mAP 50 ↑", higher: true },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
        Task::Segmentation => &[
            Metric { key: "mask_map50_95", label: "mAP do contorno 50-95 ↑", higher: true },
            Metric { key: "mask_map50", label: "mAP do contorno 50 ↑", higher: true },
            Metric { key: "map50", label: "mAP da caixa 50 ↑", higher: true },
        ],
        Task::Keypoints => &[
            Metric { key: "kp_map50_95", label: "mAP dos pontos 50-95 ↑", higher: true },
            Metric { key: "kp_map50", label: "mAP dos pontos 50 ↑", higher: true },
            Metric { key: "map50", label: "mAP da caixa 50 ↑", higher: true },
        ],
        Task::Anomaly => &[
            Metric { key: "auroc", label: "AUROC ↑", higher: true },
            Metric { key: "f1", label: "F1 ↑", higher: true },
        ],
        Task::Similarity => &[
            Metric { key: "val_recall1", label: "Acerto no 1º vizinho ↑", higher: true },
            Metric { key: "val_map_r", label: "mAP@R ↑", higher: true },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
        Task::Motion => &[
            Metric { key: "val_f1", label: "F1 dos movimentos ↑", higher: true },
            Metric { key: "val_acc", label: "Acerto das janelas ↑", higher: true },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
        // Uma categoria tem o F1 e o acerto; um número, o R² e o erro médio (a outra dupla fica vazia).
        Task::Tabular => &[
            Metric { key: "val_f1", label: "F1 ↑", higher: true },
            Metric { key: "val_acc", label: "Acerto ↑", higher: true },
            Metric { key: "val_r2", label: "R² ↑", higher: true },
            Metric { key: "val_mae", label: "Erro médio (MAE) ↓", higher: false },
        ],
        // A série: o MASE (abaixo de 1 ganhou da régua), o erro médio, o erro em % e quanto a
        // faixa de 80% cobriu de verdade.
        Task::Forecast => &[
            Metric { key: "mase", label: "MASE ↓", higher: false },
            Metric { key: "mae", label: "Erro médio (MAE) ↓", higher: false },
            Metric { key: "smape", label: "Erro em % (sMAPE) ↓", higher: false },
            Metric { key: "coverage", label: "Cobertura da faixa", higher: true },
            // As rodadas do LightGBM (a régua e o Chronos não têm).
            Metric { key: "val_loss", label: "Perda na validação ↓", higher: false },
            Metric { key: "train_loss", label: "Perda no treino ↓", higher: false },
        ],
        // Os padrões: a silhueta dos grupos e, com a coluna só para medir, a AUC da nota. O
        // resultado do fim fica no meta.json do treino (o gráfico é a silhueta por número de grupos).
        Task::Patterns => &[
            Metric { key: "silhouette", label: "Silhueta ↑", higher: true },
            Metric { key: "auc", label: "AUC das estranhas ↑", higher: true },
            Metric { key: "precision_at_k", label: "Acerto nas mais estranhas ↑", higher: true },
            Metric { key: "val_loss", label: "Perda na validação ↓", higher: false },
        ],
    }
}

fn run_dir(project: &Project, started: u64) -> PathBuf {
    project.dir().join("runs").join(started.to_string())
}

/// Grava como o treino terminou (a situação, o fim e a velocidade do ONNX medida no fim,
/// `avg_ms`...), para a comparação.
/// `seconds`: quanto ele treinou (sem o tempo que ficou parado).
pub fn write_end(project: &Project, started: u64, status: &str, speed: Option<Value>, seconds: f64) {
    let end = json!({ "status": status, "finished": store::now(), "seconds": seconds.round(), "speed": speed });
    let _ = std::fs::write(run_dir(project, started).join(END_FILE), end.to_string());
}

/// Quanto o último treino concluído levou entre a última época e o fim (gerar e conferir o
/// ONNX), em segundos.
pub fn export_seconds(project: &Project) -> Option<u64> {
    list(project).iter().rev().filter(|r| r.status == "done").find_map(|r| {
        let end = read_json(&run_dir(project, r.started).join(END_FILE))?.get("finished")?.as_u64()?;
        let epochs = std::fs::metadata(run_dir(project, r.started).join(METRICS_FILE)).ok()?.modified().ok()?;
        let epochs = epochs.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        Some(end.saturating_sub(epochs))
    })
}

/// Quanto um treino levou, em segundos. Sem o fim gravado (o app fechou no meio), até a última época.
pub fn total_seconds(project: &Project, started: u64) -> Option<u64> {
    let dir = run_dir(project, started);
    read_json(&dir.join(END_FILE)).and_then(|end| seconds_of(&end, started)).or_else(|| {
        let last = std::fs::metadata(dir.join(METRICS_FILE)).ok()?.modified().ok()?;
        Some(last.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs().saturating_sub(started))
    })
}

/// O tempo no `run.json` (os de antes de retomar só têm o fim).
fn seconds_of(end: &Value, started: u64) -> Option<u64> {
    let seconds = end.get("seconds").and_then(Value::as_f64).map(|s| s as u64);
    seconds.or_else(|| Some(end.get("finished")?.as_u64()?.saturating_sub(started)))
}

/// O último treino parou no meio e deixou um ponto para retomar.
pub fn can_resume(project: &Project) -> bool {
    project.last_run.as_ref().is_some_and(|run| {
        let dir = run_dir(project, run.started);
        matches!(run.status.as_str(), "stopped" | "failed") && (dir.join("last.pt").is_file() || dir.join("train/last.ckpt").is_file())
    })
}

/// Um treino retomado refaz as épocas depois da `done`: elas saem das métricas gravadas.
pub fn keep_epochs(run_dir: &Path, done: f64) {
    let path = run_dir.join(METRICS_FILE);
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let epoch = |line: &str| serde_json::from_str::<Value>(line).ok()?.get("epoch")?.as_f64();
    let kept: String = text.lines().filter(|l| epoch(l).is_some_and(|e| e <= done)).map(|l| format!("{l}\n")).collect();
    let _ = std::fs::write(path, kept);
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
            let mut model = models.iter().find(|m| m.key == key).map_or(key.to_string(), |m| m.label.to_string());
            // O Automático da tabela: o modelo que ganhou (gravado no meta.json do treino).
            if key == "auto" {
                if let Some(won) = read_json(&dir.join("meta.json")).and_then(|m| m.get("model")?.as_str().map(str::to_string)) {
                    let name = match won.as_str() {
                        "lightgbm" => "LightGBM",
                        "xgboost" => "XGBoost",
                        "mlp" => "rede neural",
                        other => other,
                    };
                    model = format!("Automático: {name}");
                }
            }
            // No desempenho automático o job vai com o lote 0: o escolhido está no perf.json.
            let batch = train.get("batch_size").and_then(Value::as_u64).filter(|b| *b > 0);
            let batch = batch.or_else(|| read_json(&dir.join("perf.json"))?.get("batch_size")?.as_u64());
            let mut metrics: Vec<Value> = std::fs::read_to_string(dir.join(METRICS_FILE))
                .unwrap_or_default()
                .lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect();
            // A série no tempo: o resultado do fim (o MASE do backtest) entra na última rodada;
            // a régua e o Chronos, sem rodadas, ficam com essa linha só.
            if let Some(Value::Object(scores)) = read_json(&dir.join("meta.json")).and_then(|m| m.get("scores").cloned()) {
                match metrics.last_mut() {
                    // Sem apagar o que a curva já tem (a silhueta de cada número de grupos).
                    Some(Value::Object(last)) => {
                        for (k, v) in scores {
                            last.entry(k).or_insert(v);
                        }
                    }
                    _ => metrics.push(Value::Object(scores)),
                }
            }
            let end = read_json(&dir.join(END_FILE));
            // Sem o run.json (treinos de antes dele): o último treino tem a situação no projeto.
            let status = end
                .as_ref()
                .and_then(|e| e.get("status")?.as_str().map(str::to_string))
                .or_else(|| project.last_run.as_ref().filter(|r| r.started == started).map(|r| r.status.clone()))
                .unwrap_or_default();
            let seconds = end.as_ref().and_then(|e| seconds_of(e, started));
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

    /// A época de cada linha: a que o worker mandou (as árvores mandam uma linha a cada tantas
    /// rodadas) ou a posição (a partir de 1).
    pub fn epoch_of(&self, index: usize) -> usize {
        self.metrics.get(index).and_then(|m| m.get("epoch")).and_then(Value::as_u64).map_or(index + 1, |e| e as usize)
    }

    /// O melhor valor e a época dele (a partir de 1).
    pub fn best(&self, metric: &Metric) -> Option<(f64, usize)> {
        self.values(metric.key).into_iter().enumerate().filter_map(|(i, v)| Some((v?, self.epoch_of(i)))).fold(None, |best, (v, e)| {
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

    /// "#3": o nome da curva no gráfico. A legenda é uma linha só, e o resto (o modelo, as
    /// épocas, a taxa) está na linha de mesmo número da tabela.
    pub fn title(&self) -> String {
        format!("#{}", self.number)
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

/// O resultado por classe (o evento `per_class` do worker) em linhas de texto: a precisão, o
/// recall e o F1 (ou o AP) de cada classe e, na classificação, a matriz de confusão.
/// As linhas do log com a importância das colunas (a queda da métrica ao embaralhar a coluna e a
/// parte dela no ganho das árvores), das que mais pesam para as que menos.
pub fn importance_lines(v: &Value) -> Vec<String> {
    let rows = v.get("columns").and_then(Value::as_array).cloned().unwrap_or_default();
    if rows.is_empty() {
        return Vec::new();
    }
    let mut lines = vec!["Importância das colunas (quanto a métrica cai sem a coluna):".to_string()];
    for row in &rows {
        let name = row.get("column").and_then(Value::as_str).unwrap_or("?");
        let drop = row.get("permutation").and_then(Value::as_f64).unwrap_or(0.0);
        let mut text = format!("  {name}: {}", store::decimal(drop, 3));
        if let Some(share) = row.get("model").and_then(Value::as_f64) {
            text.push_str(&format!(" · {}% do ganho das árvores", store::decimal(share * 100.0, 0)));
        }
        lines.push(text);
    }
    lines
}

pub fn per_class_lines(v: &Value) -> Vec<String> {
    let pct = |x: f64| format!("{}%", store::decimal(x * 100.0, 0));
    let mut lines = vec!["Resultado por classe (validação):".to_string()];
    for row in v.get("rows").and_then(Value::as_array).into_iter().flatten() {
        let mut parts = Vec::new();
        for (key, name) in [
            ("precision", "precisão"),
            ("recall", "recall"),
            ("f1", "F1"),
            ("ap", "AP"),
            ("ap50_95", "AP 50-95"),
            ("ap50", "AP 50"),
            ("box_ap50", "AP da caixa 50"),
        ] {
            if let Some(x) = row.get(key).and_then(Value::as_f64) {
                parts.push(format!("{name} {}", pct(x)));
            }
        }
        if let Some(n) = row.get("count").and_then(Value::as_u64) {
            parts.push(format!("{n} na validação"));
        }
        let label = row.get("label").and_then(Value::as_str).unwrap_or("?");
        lines.push(format!("  {label}: {}", if parts.is_empty() { "sem exemplos".into() } else { parts.join(" · ") }));
    }
    let labels: Vec<&str> = v.get("labels").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if let Some(matrix) = v.get("confusion").and_then(Value::as_array).filter(|m| !m.is_empty() && labels.len() == m.len()) {
        lines.push("Matriz de confusão (linha: a categoria certa; coluna: a que o modelo disse):".into());
        let width = labels.iter().map(|l| l.chars().count()).max().unwrap_or(4).clamp(4, 16);
        let cut = |l: &str| l.chars().take(width).collect::<String>();
        lines.push(format!("  {:width$} | {}", "", labels.iter().map(|l| format!("{:>width$}", cut(l))).collect::<Vec<_>>().join(" ")));
        for (label, row) in labels.iter().zip(matrix) {
            let cells: Vec<String> = row.as_array().into_iter().flatten().map(|n| format!("{:>width$}", n.as_u64().unwrap_or(0))).collect();
            lines.push(format!("  {:width$} | {}", cut(label), cells.join(" ")));
        }
    }
    lines
}
