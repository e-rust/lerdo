//! A anotação assistida: o SAM (Segment Anything) contorna o objeto clicado na aba Anotar.
//!
//! O worker `segment` (`trainer/lerdo_trainer/segment.py`) carrega o modelo uma vez e fica
//! vivo: cada pedido (os pontos clicados e, se houver, a caixa arrastada) vai por uma linha da
//! entrada, e o contorno volta no evento `mask`. Como nas sugestões, nada aqui grava: a tela
//! mostra o contorno proposto e só o aceito vira anotação.

use std::io::Write;
use std::path::Path;
use std::process::ChildStdin;
use std::sync::mpsc::Receiver;

use serde_json::{Value, json};

use crate::options::ASSIST_MODELS;
use crate::pyenv;
use crate::store::Project;
use crate::worker::{self, Output, Process};

/// O nome no Hugging Face de cada modelo das opções (`assist_model`).
pub fn model_name(key: &str) -> &'static str {
    match key {
        "slimsam" => "Zigeng/SlimSAM-uniform-77",
        "sam-large" => "facebook/sam-vit-large",
        "sam2-tiny" => "facebook/sam2.1-hiera-tiny",
        "sam2-small" => "facebook/sam2.1-hiera-small",
        "sam2-base" => "facebook/sam2.1-hiera-base-plus",
        "sam2-large" => "facebook/sam2.1-hiera-large",
        _ => "facebook/sam-vit-base",
    }
}

/// O nome do modelo como a tela mostra.
pub fn model_label(key: &str) -> &'static str {
    ASSIST_MODELS.iter().find(|(k, _)| *k == key).map_or("SAM", |(_, t)| t)
}

/// O que o usuário apontou numa imagem (tudo de 0 a 1): os pontos (`true`: do objeto;
/// `false`: não é do objeto) e a caixa arrastada em volta (x, y, largura, altura).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prompt {
    pub points: Vec<(f32, f32, bool)>,
    pub area: Option<(f32, f32, f32, f32)>,
}

impl Prompt {
    pub fn is_empty(&self) -> bool {
        self.points.is_empty() && self.area.is_none()
    }
}

/// A linha de um pedido, como o worker lê.
pub fn request_json(id: u64, image: &Path, prompt: &Prompt) -> Value {
    let points: Vec<Value> = prompt.points.iter().map(|(x, y, on)| json!([x, y, u8::from(*on)])).collect();
    let mut v = json!({ "id": id, "image": image.display().to_string(), "points": points });
    if let Some((x, y, w, h)) = prompt.area {
        v["box"] = json!([x, y, w, h]);
    }
    v
}

/// O worker vivo: o processo e a entrada dele.
pub struct Assistant {
    process: Process,
    input: ChildStdin,
    next: u64,
}

impl Assistant {
    /// Manda um pedido; devolve o número dele (o `id` que volta no evento).
    pub fn ask(&mut self, image: &Path, prompt: &Prompt) -> Result<u64, String> {
        self.next += 1;
        let line = request_json(self.next, image, prompt).to_string();
        writeln!(self.input, "{line}")
            .and_then(|()| self.input.flush())
            .map_err(|e| format!("O SAM parou de responder ({e}). Ligue a anotação assistida de novo."))?;
        Ok(self.next)
    }

    /// Fecha a entrada (o worker termina sozinho) e derruba o processo, se ainda estiver lá.
    pub fn stop(self) {
        drop(self.input);
        self.process.kill();
    }
}

/// Começa o worker com o modelo das opções. `busy`: há um treino rodando (o SAM vai para a CPU).
pub fn start(project: &Project, busy: bool) -> Result<(Assistant, Receiver<Output>, &'static str), String> {
    crate::annotate::check(project)?;
    if !pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente).".into());
    }
    let key = project.train.advanced.assist_model.as_str();
    let job = json!({ "model": model_name(key), "device": if busy { "cpu" } else { "auto" } });
    let job_path = project.dir().join("segment.json");
    std::fs::create_dir_all(project.dir()).map_err(|e| e.to_string())?;
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    crate::trainer::install()?;
    let mut cmd = pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "segment", "--job"]).arg(&job_path);
    let (process, rx, input) = worker::spawn_with_input(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    Ok((Assistant { process, input, next: 0 }, rx, model_label(key)))
}

/// Um evento do worker.
#[derive(Debug, PartialEq)]
pub enum Event {
    /// Carregando ou baixando o modelo.
    Stage(String),
    /// O modelo está pronto (o dispositivo).
    Ready(String),
    /// O contorno do pedido `id` (de 0 a 1), a caixa em volta e a nota do SAM.
    Mask { id: u64, polygon: Vec<(f32, f32)>, area: (f32, f32, f32, f32), score: f32 },
    /// O pedido `id` não deu certo (o worker continua).
    Failed { id: u64, error: String },
    /// O worker caiu.
    Error(String),
}

pub fn parse(v: &Value) -> Option<Event> {
    let kind = v.get("type").and_then(Value::as_str)?;
    Some(match kind {
        "stage" => Event::Stage(worker::text(v, "message")),
        "ready" => Event::Ready(worker::text(v, "device")),
        "mask" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0);
            if let Some(error) = v.get("error").and_then(Value::as_str) {
                return Some(Event::Failed { id, error: error.to_string() });
            }
            let polygon: Vec<(f32, f32)> = v
                .get("polygon")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    let p = p.as_array()?;
                    Some((p.first()?.as_f64()? as f32, p.get(1)?.as_f64()? as f32))
                })
                .collect();
            let n = |i: usize| v.get("box").and_then(|b| b.get(i)).and_then(Value::as_f64).unwrap_or(0.0) as f32;
            Event::Mask { id, polygon, area: (n(0), n(1), n(2), n(3)), score: worker::num(v, "score").unwrap_or(0.0) as f32 }
        }
        "error" => Event::Error(worker::text(v, "message")),
        _ => return None,
    })
}
