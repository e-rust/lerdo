//! As caixas sugeridas para anotar: o comando `suggest` do worker (o modelo do projeto, o OWLv2
//! ou o Grounding DINO) e a leitura dos eventos dele, para a aba Anotar e para o MCP.
//!
//! Sugestão não é anotação: nada aqui grava os `.txt`. A tela mostra as caixas tracejadas e só as
//! aceitas viram anotação (pelo `annotate::write`).

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::annotate;
use crate::gallery::NormBox;
use crate::options::SUGGEST_SOURCES;
use crate::pyenv;
use crate::store::{Project, Task};
use crate::worker::{self, Output, Process};

/// O ONNX do último treino que deu certo (detecção), se ainda existe.
pub fn project_onnx(project: &Project) -> Option<String> {
    if project.task != Task::Detection {
        return None;
    }
    project.last_run.as_ref().filter(|r| r.status == "done" && Path::new(&r.onnx).is_file()).map(|r| r.onnx.clone())
}

/// As fontes que servem a cada tarefa: as caixas na detecção, o contorno (o SAM 3) na
/// segmentação e os pontos nos pontos-chave.
pub fn sources_for(task: Task) -> &'static [&'static str] {
    match task {
        Task::Segmentation => &["sam3"],
        Task::Keypoints => &["vitpose", "mediapipe-face", "mediapipe-hand"],
        _ => &["project", "owlv2", "gdino", "sam3", "qwen3vl"],
    }
}

/// A fonte de verdade: `auto` vira o modelo do projeto (se já treinou) ou o OWLv2 na detecção,
/// o SAM 3 na segmentação e o ViTPose nos pontos-chave.
pub fn resolve(project: &Project, wanted: &str) -> Result<&'static str, String> {
    let wanted = if wanted.trim().is_empty() { "auto" } else { wanted.trim() };
    let allowed = sources_for(project.task);
    if wanted != "auto" && SUGGEST_SOURCES.iter().any(|(k, _)| *k == wanted) && !allowed.contains(&wanted) {
        let names: Vec<&str> = allowed.iter().map(|k| label(k)).collect();
        return Err(format!("{} não serve a {}: use {}.", label(wanted), project.task.label().to_lowercase(), names.join(", ")));
    }
    match wanted {
        "auto" => Ok(match project.task {
            Task::Segmentation => "sam3",
            Task::Keypoints => "vitpose",
            _ if project_onnx(project).is_some() => "project",
            _ => "owlv2",
        }),
        "project" if project_onnx(project).is_none() => {
            Err("O projeto ainda não tem um modelo treinado: treine antes, ou peça as sugestões ao OWLv2 ou ao Grounding DINO.".into())
        }
        other => SUGGEST_SOURCES
            .iter()
            .map(|(k, _)| *k)
            .find(|k| *k == other && *k != "auto")
            .ok_or_else(|| format!("Fonte desconhecida: {other} (auto, {}).", allowed.join(", "))),
    }
}

/// O nome da fonte, como a tela mostra.
pub fn label(source: &str) -> &'static str {
    SUGGEST_SOURCES.iter().find(|(k, _)| *k == source).map_or("", |(_, t)| t)
}

/// O que pedir: as imagens, a fonte (vazio: a das opções), a confiança (`None`: a das opções)
/// e se há um treino rodando (aí os modelos por texto vão para a CPU, para não disputar a GPU).
pub struct Request<'a> {
    pub images: &'a [PathBuf],
    pub source: &'a str,
    pub threshold: Option<f64>,
    pub busy: bool,
}

/// Começa o worker. Devolve o processo, os eventos e a fonte usada.
pub fn start(project: &Project, req: &Request) -> Result<(Process, Receiver<Output>, &'static str), String> {
    annotate::check(project)?;
    if !pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente).".into());
    }
    let names = annotate::classes(project);
    if names.is_empty() {
        return Err("O projeto ainda não tem classes: crie as classes antes de pedir sugestões.".into());
    }
    if req.images.is_empty() {
        return Err("Não há imagens para sugerir.".into());
    }
    let advanced = &project.train.advanced;
    let wanted = if req.source.trim().is_empty() { advanced.suggest_source.as_str() } else { req.source };
    let source = resolve(project, wanted)?;
    let threshold = req.threshold.unwrap_or(advanced.suggest_threshold).clamp(0.01, 0.99);
    let job = json!({
        "source": source,
        "images": req.images.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        "classes": names,
        "prompts": annotate::prompt_list(project, &names),
        "onnx": project_onnx(project).unwrap_or_default(),
        "threshold": threshold,
        "max_boxes": advanced.suggest_max.max(1),
        "device": if req.busy { "cpu" } else { "auto" },
        "keypoints": if project.task == Task::Keypoints { annotate::schema(project).names.len() } else { 0 },
        "extras_dir": crate::store::app_dir().join("extras"),
    });
    // Um arquivo por fonte: o worker lê no começo, e a próxima chamada pode regravar.
    let job_path = project.dir().join(format!("suggest_{source}.json"));
    std::fs::create_dir_all(project.dir()).map_err(|e| e.to_string())?;
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    crate::trainer::install()?;
    let mut cmd = pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "suggest", "--job"]).arg(&job_path);
    let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    Ok((process, rx, source))
}

/// Um evento do worker, já com as caixas nas classes do projeto.
pub enum Event {
    /// Carregando ou baixando o modelo.
    Stage(String),
    Image { path: PathBuf, index: usize, total: usize, boxes: Vec<NormBox>, error: Option<String> },
    /// O fim: `avg_ms`, `device`, `model`.
    Done(Value),
    Error(String),
}

pub fn parse(v: &Value, names: &[String]) -> Option<Event> {
    let kind = v.get("type").and_then(Value::as_str)?;
    Some(match kind {
        "stage" => Event::Stage(worker::text(v, "message")),
        "suggestion" => {
            let boxes = v
                .get("boxes")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|b| {
                    let class = b.get("class")?.as_u64()? as usize;
                    let r = b.get("box")?.as_array()?;
                    let n = |i: usize| r.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                    Some(NormBox {
                        label: annotate::class_name(names, class),
                        class,
                        x: n(0),
                        y: n(1),
                        w: n(2),
                        h: n(3),
                        score: b.get("score").and_then(Value::as_f64).map(|s| s as f32),
                        // O SAM 3 dá o contorno; o ViTPose e o MediaPipe, os pontos.
                        polygon: b
                            .get("polygon")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(|p| Some((p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32)))
                            .collect(),
                        points: b
                            .get("keypoints")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(|p| Some((p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32, p.get(2).and_then(Value::as_f64).unwrap_or(2.0) as f32)))
                            .collect(),
                        ..Default::default()
                    })
                })
                .collect();
            let error = v.get("error").and_then(Value::as_str).map(str::to_string);
            let count = |k: &str| worker::num(v, k).unwrap_or(0.0) as usize;
            Event::Image { path: PathBuf::from(worker::text(v, "image")), index: count("index"), total: count("total"), boxes, error }
        }
        "done" => Event::Done(v.clone()),
        "error" => Event::Error(worker::text(v, "message")),
        _ => return None,
    })
}

/// As sugestões de uma imagem (o resultado do [`run`]).
pub struct Found {
    pub path: PathBuf,
    pub boxes: Vec<NormBox>,
    pub error: Option<String>,
}

/// Roda e espera (o MCP): as sugestões de cada imagem, o fim (`avg_ms`, `device`, `model`) e a
/// fonte usada. Passou de `limit`, o worker é derrubado e volta o que chegou.
pub fn run(project: &Project, req: &Request, limit: Duration) -> Result<(Vec<Found>, Value, &'static str), String> {
    let names = annotate::classes(project);
    let (process, rx, source) = start(project, req)?;
    let deadline = Instant::now() + limit;
    let (mut found, mut summary, mut error) = (Vec::new(), Value::Null, None);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(Output::Event(v)) => match parse(&v, &names) {
                Some(Event::Image { path, boxes, error, .. }) => found.push(Found { path, boxes, error }),
                Some(Event::Done(v)) => summary = v,
                Some(Event::Error(e)) => error = Some(e),
                _ => {}
            },
            Ok(Output::Exit(_)) => break,
            Ok(Output::Line(_)) => {}
            Err(_) => {
                process.kill();
                summary = json!({ "timeout": true });
                break;
            }
        }
    }
    match error {
        Some(e) if found.is_empty() => Err(format!("As sugestões falharam: {e}")),
        _ => Ok((found, summary, source)),
    }
}

// ---- Medir a fonte ----

/// A confiança mínima pedida ao medir: as caixas fracas também vêm, e a conta escolhe o limiar.
pub const MEASURE_THRESHOLD: f64 = 0.05;

/// As imagens já anotadas que entram na medição: até `limit`, espalhadas pela pasta (não só as
/// primeiras, que costumam ser parecidas).
pub fn measure_images(project: &Project, limit: usize) -> Vec<PathBuf> {
    let mut files = crate::scan::images_in(Path::new(&project.data.images));
    files.sort();
    let seen: Vec<PathBuf> = files.into_iter().filter(|f| annotate::seen(project, f)).collect();
    let limit = limit.max(1);
    if seen.len() <= limit {
        return seen;
    }
    (0..limit).map(|i| seen[i * seen.len() / limit].clone()).collect()
}

// ---- As mais duvidosas primeiro (aprendizado ativo) ----

/// Quantas imagens não vistas o "Duvidosas" olha, no máximo (espalhadas pela pasta).
pub const DOUBT_POOL: usize = 300;

/// As imagens ainda não vistas que entram na conta da dúvida: até `limit`, espalhadas.
pub fn unseen_images(project: &Project, limit: usize) -> Vec<PathBuf> {
    let mut files = crate::scan::images_in(Path::new(&project.data.images));
    files.sort();
    let seen = annotate::seen_all(project, &files);
    let unseen: Vec<PathBuf> = files.into_iter().zip(seen).filter(|(_, s)| !s).map(|(f, _)| f).collect();
    let limit = limit.max(1);
    if unseen.len() <= limit {
        return unseen;
    }
    (0..limit).map(|i| unseen[i * unseen.len() / limit].clone()).collect()
}

/// A dúvida do modelo numa imagem (0..1): a caixa com a confiança mais perto de 50% conta
/// mais, e as seguintes um pouco (várias caixas na dúvida pesam mais que uma). Sem caixa
/// nenhuma, 0: o modelo não viu nada (ou tem certeza de que não há).
pub fn doubt(boxes: &[NormBox]) -> f32 {
    let mut u: Vec<f32> = boxes.iter().filter_map(|b| b.score).map(|s| 1.0 - (2.0 * s.clamp(0.0, 1.0) - 1.0).abs()).collect();
    u.sort_by(|a, b| b.total_cmp(a));
    const WEIGHTS: [f32; 3] = [1.0, 0.25, 0.125];
    u.iter().zip(WEIGHTS).map(|(v, w)| v * w).sum::<f32>() / WEIGHTS.iter().sum::<f32>()
}

/// As imagens da mais duvidosa para a menos (empate: a ordem de chegada).
pub fn rank_by_doubt(found: &[(PathBuf, Vec<NormBox>)]) -> Vec<(PathBuf, f32)> {
    let mut ranked: Vec<(PathBuf, f32)> = found.iter().map(|(p, b)| (p.clone(), doubt(b))).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked
}

/// A sobreposição de duas caixas (0..1).
pub fn iou(a: &NormBox, b: &NormBox) -> f32 {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = ((a.x + a.w).min(b.x + b.w), (a.y + a.h).min(b.y + b.h));
    let inter = (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
    let union = a.w * a.h + b.w * b.h - inter;
    if union > 0.0 { inter / union } else { 0.0 }
}

/// Os acertos num limiar: uma sugestão acerta se cobre (IoU >= 0,5) uma caixa anotada ainda
/// livre, da mesma classe (`by_class`) ou de qualquer uma.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub threshold: f64,
    pub tp: usize,
    pub fp: usize,
    pub missed: usize,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
}

/// `pairs`: as caixas anotadas e as sugeridas de cada imagem.
pub fn score(pairs: &[(Vec<NormBox>, Vec<NormBox>)], threshold: f64, by_class: bool) -> Score {
    let (mut tp, mut fp, mut missed) = (0, 0, 0);
    for (truth, found) in pairs {
        let mut found: Vec<&NormBox> = found.iter().filter(|b| f64::from(b.score.unwrap_or(1.0)) >= threshold).collect();
        found.sort_by(|a, b| b.score.unwrap_or(1.0).total_cmp(&a.score.unwrap_or(1.0)));
        let mut used = vec![false; truth.len()];
        for f in found {
            let best = truth
                .iter()
                .enumerate()
                .filter(|(j, t)| !used[*j] && (!by_class || t.class == f.class))
                .map(|(j, t)| (j, iou(f, t)))
                .max_by(|a, b| a.1.total_cmp(&b.1));
            match best {
                Some((j, v)) if v >= 0.5 => {
                    used[j] = true;
                    tp += 1;
                }
                _ => fp += 1,
            }
        }
        missed += used.iter().filter(|u| !**u).count();
    }
    let ratio = |a: usize, b: usize| if b == 0 { 0.0 } else { a as f64 / b as f64 };
    let (precision, recall) = (ratio(tp, tp + fp), ratio(tp, tp + missed));
    let f1 = if precision + recall > 0.0 { 2.0 * precision * recall / (precision + recall) } else { 0.0 };
    Score { threshold, tp, fp, missed, precision, recall, f1 }
}

/// O resultado da medição de uma fonte.
#[derive(Clone, Debug, Default)]
pub struct Measure {
    pub images: usize,
    pub boxes: usize,
    /// No limiar das opções do projeto.
    pub current: Score,
    /// O limiar (de 0,05 em 0,05) com o melhor F1.
    pub best: Score,
    /// No limiar das opções, sem olhar a classe: acha o objeto, mesmo trocando a classe?
    pub any_class: Score,
}

pub fn measure(pairs: &[(Vec<NormBox>, Vec<NormBox>)], current: f64) -> Measure {
    let best = (1..20)
        .map(|k| score(pairs, f64::from(k) * 0.05, true))
        .fold(Score::default(), |best, s| if s.f1 > best.f1 { s } else { best });
    Measure {
        images: pairs.len(),
        boxes: pairs.iter().map(|(t, _)| t.len()).sum(),
        current: score(pairs, current, true),
        best,
        any_class: score(pairs, current, false),
    }
}

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

fn decimal(x: f64) -> String {
    format!("{x:.2}").trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// A medição em uma frase, para a tela.
pub fn describe(m: &Measure, source: &str) -> String {
    if m.images == 0 {
        return "Ainda não há imagens anotadas para medir: anote algumas antes.".into();
    }
    let c = &m.current;
    let mut text = format!(
        "{} em {} ({}): no limiar {}, {} das sugestões estão certas e {} das caixas anotadas foram achadas",
        label(source),
        crate::store::plural(m.images, "imagem anotada", "imagens anotadas"),
        crate::store::plural(m.boxes, "caixa", "caixas"),
        decimal(c.threshold),
        pct(c.precision),
        pct(c.recall),
    );
    if m.any_class.recall > c.recall + 0.05 {
        text.push_str(&format!(" ({} sem olhar a classe: confunde as classes)", pct(m.any_class.recall)));
    }
    if source == "project" {
        text.push_str(" (o modelo já viu as imagens do treino: o número sai otimista)");
    }
    if m.best.f1 > c.f1 + 0.01 {
        text.push_str(&format!(". O melhor limiar é {} (F1 {} contra {}).", decimal(m.best.threshold), pct(m.best.f1), pct(c.f1)));
    } else {
        text.push_str(&format!(". O limiar atual já é o melhor (F1 {}).", pct(c.f1)));
    }
    text
}

/// A medição em JSON, para o MCP.
pub fn measure_json(m: &Measure, source: &str) -> Value {
    let s = |s: &Score| {
        json!({ "threshold": (s.threshold * 100.0).round() / 100.0, "precision": (s.precision * 1000.0).round() / 1000.0,
                "recall": (s.recall * 1000.0).round() / 1000.0, "f1": (s.f1 * 1000.0).round() / 1000.0,
                "right": s.tp, "wrong": s.fp, "missed": s.missed })
    };
    json!({
        "source": source,
        "source_label": label(source),
        "images": m.images,
        "boxes": m.boxes,
        "at_threshold": s(&m.current),
        "best_threshold": s(&m.best),
        "ignoring_class": s(&m.any_class),
        "summary": describe(m, source),
    })
}
