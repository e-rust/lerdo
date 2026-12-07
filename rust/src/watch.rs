//! A aba Câmera: o teste do modelo do projeto num vídeo gravado ou numa câmera (RTSP).
//!
//! O worker `watch` (`trainer/lerdo_trainer/watch.py`) abre a fonte pelo OpenCV, roda o ONNX (e a
//! cadeia, se houver) a cada `every` segundos de vídeo, segue cada objeto entre os quadros e
//! marca um alerta quando um objeto da regra fica tempo bastante em cena, com a foto (a caixa
//! desenhada). É um teste, para medir o modelo e treinar de novo: o Lerdo não avisa nenhum outro
//! sistema e não é para rodar em produção.
//!
//! Os alertas ficam no projeto (`camera/alerts.jsonl`, um por linha) e a revisão de uma pessoa
//! (Confirmar ou Descartar) em `camera/review.json`: o modelo erra, e um alerta é um pedido de
//! olhar, nunca uma acusação.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::pyenv;
use crate::store::{self, Project, Watch};
use crate::worker::{self, Output, Process};

/// A revisão de um alerta.
pub const CONFIRMED: &str = "confirmado";
pub const DISCARDED: &str = "descartado";

/// A pasta da câmera no projeto (as fotos dos alertas e a lista).
pub fn camera_dir(project: &Project) -> PathBuf {
    project.dir().join("camera")
}

fn alerts_path(project: &Project) -> PathBuf {
    camera_dir(project).join("alerts.jsonl")
}

fn review_path(project: &Project) -> PathBuf {
    camera_dir(project).join("review.json")
}

/// A fonte é ao vivo (um endereço ou o número de uma webcam), e não um arquivo.
pub fn is_live(source: &str) -> bool {
    let source = source.trim();
    source.contains("://") || (!source.is_empty() && source.chars().all(|c| c.is_ascii_digit()))
}

/// "pessoa, carro" → ["pessoa", "carro"].
pub fn split_list(text: &str) -> Vec<String> {
    text.split([',', ';']).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

/// Os segundos como a tela mostra: 75 → "01:15"; com hora, "1:02:03".
pub fn time_text(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// O job do worker. Erro: o projeto não acha caixas, ainda não treinou, a fonte falta ou a
/// cadeia não serve.
pub fn job(project: &Project, watch: &Watch, events_dir: &Path) -> Result<Value, String> {
    if project.task == store::Task::Motion {
        return motion_job(project, watch, events_dir);
    }
    if !project.task.boxes() {
        return Err(format!(
            "O vídeo e a câmera usam um modelo que acha caixas (detecção, segmentação ou pontos-chave); {} é de {}.",
            project.name,
            project.task.label()
        ));
    }
    let onnx = project.trained_onnx().ok_or("Treine o modelo antes de analisar um vídeo.")?;
    let source = watch.source.trim();
    if source.is_empty() {
        return Err("Escolha o vídeo ou escreva o endereço da câmera.".into());
    }
    if !is_live(source) && !Path::new(source).is_file() {
        return Err(format!("Vídeo não encontrado: {source}"));
    }
    let mut job = json!({
        "onnx": onnx,
        "threshold": watch.threshold.clamp(0.01, 0.99),
        "source": source,
        "every": watch.every.clamp(0.04, 60.0),
        "alert": {
            "classes": split_list(&watch.classes),
            "chain_labels": split_list(&watch.chain_labels),
            "min_seconds": watch.min_seconds.clamp(0.0, 3600.0),
            "cooldown": watch.cooldown.clamp(0.0, 86_400.0),
        },
        "events_dir": events_dir,
    });
    if let Some(chain) = crate::chain::job(project, &project.chain)? {
        job["chain"] = chain;
    }
    Ok(job)
}

/// O job de um projeto de movimento: o modelo treinado (se houver), as referências marcadas na
/// aba Trechos (a comparação pelo DTW) e de onde vêm os pontos do corpo.
fn motion_job(project: &Project, watch: &Watch, events_dir: &Path) -> Result<Value, String> {
    let source = watch.source.trim();
    if source.is_empty() {
        return Err("Escolha o vídeo ou escreva o endereço da câmera.".into());
    }
    if !is_live(source) && !Path::new(source).is_file() {
        return Err(format!("Vídeo não encontrado: {source}"));
    }
    let references = crate::motion::Segments::load(project).references();
    let onnx = project.trained_onnx();
    if onnx.is_none() && references.is_empty() {
        return Err("Treine o modelo ou marque um trecho como referência na aba Trechos (a comparação sem treino).".into());
    }
    let a = &project.train.advanced;
    Ok(json!({
        "source": source,
        "events_dir": events_dir,
        "alert": {
            "classes": split_list(&watch.classes),
            "cooldown": watch.cooldown.clamp(0.0, 86_400.0),
        },
        "motion": {
            "onnx": onnx,
            "threshold": a.motion_threshold.clamp(0.01, 0.99),
            "dtw": a.motion_dtw.max(0.0),
            "references": references,
            "root": project.data.dir,
            "pose": crate::motion::pose_job(project)?,
            "pose_cache": crate::motion::pose_cache(project),
            "fps": a.motion_fps,
            "window": a.motion_window,
            "stride": a.motion_stride,
        },
    }))
}

/// Começa o worker com a configuração do projeto. Devolve o processo, a saída e o nome da
/// análise (a pasta das fotos dentro de `camera/`).
pub fn start(project: &Project) -> Result<(Process, Receiver<Output>, String), String> {
    if !pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente).".into());
    }
    let run = store::now().to_string();
    let events_dir = camera_dir(project).join(&run);
    let job = job(project, &project.watch, &events_dir)?;
    std::fs::create_dir_all(&events_dir).map_err(|e| e.to_string())?;
    let job_path = camera_dir(project).join("watch.json");
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    crate::trainer::install()?;
    let mut cmd = pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "watch", "--job"]).arg(&job_path);
    let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    Ok((process, rx, run))
}

/// Um alerta (como o worker manda e como fica na lista do projeto).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Alert {
    /// A análise (a pasta das fotos).
    pub run: String,
    /// O número do alerta na análise (de 1).
    pub id: u64,
    /// Os segundos de vídeo.
    pub time: f64,
    /// A hora do computador quando saiu (ao vivo, a hora do fato).
    pub clock: String,
    /// O número do objeto seguido.
    pub track: u64,
    pub label: String,
    pub score: f64,
    /// A resposta da cadeia (vazio: sem cadeia).
    pub chain: String,
    /// A caixa, de 0 a 1 (x, y, largura, altura).
    #[serde(rename = "box")]
    pub area: [f64; 4],
    pub snapshot: Option<String>,
    pub source: String,
    /// A revisão: vazio (falta revisar), `confirmado` ou `descartado`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub verdict: String,
}

impl Alert {
    /// A chave da revisão.
    pub fn key(&self) -> String {
        format!("{}:{}", self.run, self.id)
    }

    /// A linha da lista na tela.
    pub fn line(&self) -> String {
        let chain = if self.chain.is_empty() { String::new() } else { format!(" → {}", self.chain) };
        let verdict = match self.verdict.as_str() {
            CONFIRMED => " ✓",
            DISCARDED => " ✗",
            _ => "",
        };
        format!("{}  #{} {}{} ({:.0}%){}", time_text(self.time), self.track, self.label, chain, self.score * 100.0, verdict)
    }
}

/// Um evento do worker.
#[derive(Debug, PartialEq)]
pub enum Event {
    /// A fonte abriu: o tamanho, os quadros por segundo e a duração (0: ao vivo).
    Opened { width: u32, height: u32, fps: f64, seconds: f64, live: bool },
    /// Carregando, ou a câmera caiu e está reabrindo.
    Stage(String),
    Progress { fraction: f64, time: f64, tracks: u64, objects: u64, alerts: u64, avg_ms: f64 },
    Alert(Alert),
    /// O fim (do arquivo): os segundos analisados, os quadros, os alertas, por hora, os objetos.
    Done { seconds: f64, frames: u64, alerts: u64, per_hour: f64, objects: u64, avg_ms: f64 },
    Error(String),
}

fn int(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

/// O evento (o `run`: a análise, que o worker não sabe).
pub fn parse(v: &Value, run: &str) -> Option<Event> {
    let num = |key: &str| worker::num(v, key).unwrap_or(0.0);
    Some(match v.get("type").and_then(Value::as_str)? {
        "opened" => Event::Opened {
            width: int(v, "width") as u32,
            height: int(v, "height") as u32,
            fps: num("fps"),
            seconds: num("seconds"),
            live: v.get("live").and_then(Value::as_bool).unwrap_or(false),
        },
        "stage" => Event::Stage(worker::text(v, "message")),
        "progress" => Event::Progress {
            fraction: num("fraction"),
            time: num("time"),
            tracks: int(v, "tracks"),
            objects: int(v, "objects"),
            alerts: int(v, "alerts"),
            avg_ms: num("avg_ms"),
        },
        "alert" => {
            let mut alert: Alert = serde_json::from_value(v.clone()).ok()?;
            alert.run = run.to_string();
            alert.verdict.clear();
            Event::Alert(alert)
        }
        "done" => Event::Done {
            seconds: num("seconds"),
            frames: int(v, "frames"),
            alerts: int(v, "alerts"),
            per_hour: num("alerts_per_hour"),
            objects: int(v, "objects"),
            avg_ms: num("avg_ms"),
        },
        "error" => Event::Error(worker::text(v, "message")),
        _ => return None,
    })
}

/// Guarda um alerta no fim da lista do projeto.
pub fn record(project: &Project, alert: &Alert) -> Result<(), String> {
    std::fs::create_dir_all(camera_dir(project)).map_err(|e| e.to_string())?;
    let mut line = serde_json::to_string(&Alert { verdict: String::new(), ..alert.clone() }).map_err(|e| e.to_string())?;
    line.push('\n');
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(alerts_path(project))
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .map_err(|e| format!("Não foi possível gravar o alerta: {e}"))
}

fn reviews(project: &Project) -> BTreeMap<String, String> {
    std::fs::read_to_string(review_path(project)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Os alertas do projeto, do mais novo para o mais velho, com a revisão de cada um.
pub fn alerts(project: &Project) -> Vec<Alert> {
    let review = reviews(project);
    let text = std::fs::read_to_string(alerts_path(project)).unwrap_or_default();
    let mut list: Vec<Alert> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Alert>(l).ok())
        .map(|mut a| {
            a.verdict = review.get(&a.key()).cloned().unwrap_or_default();
            a
        })
        .collect();
    list.reverse();
    list
}

/// Marca a revisão de um alerta (`CONFIRMED`, `DISCARDED` ou vazio para desfazer).
pub fn review(project: &Project, key: &str, verdict: &str) -> Result<(), String> {
    if ![CONFIRMED, DISCARDED, ""].contains(&verdict) {
        return Err(format!("Revisão inválida: \"{verdict}\" (use {CONFIRMED} ou {DISCARDED})."));
    }
    let mut map = reviews(project);
    if verdict.is_empty() {
        map.remove(key);
    } else {
        map.insert(key.to_string(), verdict.to_string());
    }
    std::fs::create_dir_all(camera_dir(project)).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    std::fs::write(review_path(project), text).map_err(|e| format!("Não foi possível gravar a revisão: {e}"))
}

/// A conta da revisão: (confirmados, descartados, sem revisão).
pub fn review_counts(list: &[Alert]) -> (usize, usize, usize) {
    let count = |v: &str| list.iter().filter(|a| a.verdict == v).count();
    (count(CONFIRMED), count(DISCARDED), count(""))
}
