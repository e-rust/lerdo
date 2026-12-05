//! Os eventos do form fraTestar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Testar: o ONNX treinado respondendo sobre imagens escolhidas ou do projeto.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::gallery::{self, NormBox, Sample, Thumb, file_name};
use crate::generated::FraTestar;
use crate::generated::frazoom;
use crate::store::{self, Task, ms_text};
use crate::worker::{self, Output, Process, num, text};
use crate::{pyenv, session};

/// Quantas imagens do projeto o "Testar com imagens do projeto" sorteia.
const SAMPLE_SIZE: usize = 24;
/// A confiança mínima das caixas no teste, ao abrir um projeto.
const DEFAULT_THRESHOLD: f64 = 0.5;

/// Uma imagem testada: o que se esperava (na amostra do projeto) e o que o modelo disse.
#[derive(Clone)]
struct Tested {
    path: PathBuf,
    expected: Option<String>,
    size: Option<(u32, u32)>,
    /// Classificação: as categorias mais prováveis com a confiança.
    top: Vec<(String, f32)>,
    boxes: Vec<NormBox>,
    error: Option<String>,
    /// O modelo já respondeu sobre esta imagem.
    done: bool,
    /// Detecção: a maior confiança na imagem, passando ou não da confiança mínima.
    best_score: Option<f32>,
    /// Uma cópia girada: a imagem de onde ela saiu e o giro ("90° · preto").
    source: Option<PathBuf>,
    variant: Option<String>,
    /// O tempo da imagem no ONNX, em ms: o caminho inteiro (letterbox, modelo e caixas) e só o modelo.
    ms: Option<f64>,
    model_ms: Option<f64>,
}

impl Tested {
    fn new(path: PathBuf, expected: Option<String>, size: Option<(u32, u32)>) -> Self {
        Self { path, expected, size, top: Vec::new(), boxes: Vec::new(), error: None, done: false, best_score: None, source: None, variant: None, ms: None, model_ms: None }
    }
}

/// A média de tempo dos testes que já responderam: o caminho inteiro e só o modelo.
fn average_ms(tested: &[Tested]) -> Option<(f64, f64, usize)> {
    let timed: Vec<(f64, f64)> = tested.iter().filter_map(|t| Some((t.ms?, t.model_ms.unwrap_or(0.0)))).collect();
    if timed.is_empty() {
        return None;
    }
    let n = timed.len() as f64;
    Some((timed.iter().map(|t| t.0).sum::<f64>() / n, timed.iter().map(|t| t.1).sum::<f64>() / n, timed.len()))
}

/// "23,4 ms por imagem (18,2 ms no modelo, CPU)".
fn speed_text(avg: f64, model: f64) -> String {
    format!("{} por imagem ({} no modelo, CPU)", ms_text(avg), ms_text(model))
}

/// "nenhuma caixa (a melhor: 12%)": o limite filtrou tudo, mas o modelo viu algo.
fn no_boxes_label(t: &Tested) -> String {
    match t.best_score {
        Some(s) => format!("nenhuma caixa (a melhor: {}%)", store::decimal(f64::from(s) * 100.0, 0)),
        None => "nenhuma caixa".into(),
    }
}

/// A legenda de cima da miniatura de um teste: a resposta do modelo.
fn test_title(t: &Tested) -> String {
    if t.error.is_some() {
        return "Erro".into();
    }
    if !t.done {
        return "Aguardando...".into();
    }
    match t.top.first() {
        Some((label, score)) => format!("{label} · {}%", store::decimal(f64::from(*score) * 100.0, 0)),
        None if t.boxes.is_empty() => no_boxes_label(t),
        None => gallery::boxes_label(&t.boxes),
    }
}

/// A legenda de baixo: o arquivo e, na amostra do projeto, se o modelo acertou.
fn test_detail(t: &Tested) -> String {
    let name = match (&t.source, &t.variant) {
        (Some(source), Some(variant)) => format!("{variant} · {}", file_name(source)),
        _ => file_name(&t.path),
    };
    // O tempo na frente: o nome do arquivo é o que pode ficar cortado.
    let name = match t.ms {
        Some(ms) => format!("{} · {name}", ms_text(ms)),
        None => name,
    };
    match (&t.expected, t.top.first()) {
        (Some(expected), Some((label, _))) if expected == label => format!("acertou · {name}"),
        (Some(expected), Some(_)) => format!("errou (é {expected}) · {name}"),
        _ => name,
    }
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A aba está à vista (a largura decide as colunas: só então a grade é desenhada).
    active: bool,
    /// O evento de redimensionar já está ligado.
    resize_bound: bool,
    /// Os testes da última rodada, na ordem em que chegaram.
    tested: Vec<Tested>,
    process: Option<Process>,
    /// O teste falhou inteiro (o worker mandou `error`).
    error: Option<String>,
    /// Os cartões dos testes e o escolhido (índice em `tested`).
    cards: Vec<crate::generated::Panel>,
    selected: Option<usize>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraTestar {
    /// Refaz a grade quando a área muda de tamanho (o número de colunas muda).
    fn bind_resize(&mut self, ui: &mut Ui) {
        if self.data.resize_bound {
            return;
        }
        self.data.resize_bound = true;
        let form = self.form.id;
        ui.on(self.sbTeste.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraTestar, ui| f.render(ui));
        });
    }

    /// Os testes do projeto anterior saem; a confiança mínima volta ao padrão.
    pub fn load(&mut self, ui: &mut Ui) {
        self.bind_resize(ui);
        self.chkTesteGiro.set_checked(ui, false);
        self.lyLimiar.set_visible(ui, session::task() == Task::Detection);
        self.nbLimiar.set_value(ui, DEFAULT_THRESHOLD);
        self.data.tested.clear();
        self.render(ui);
        self.lblTeste.set_text(ui, "Escolha imagens para ver o que o modelo responde.");
        self.preview(ui, None);
    }

    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        self.data.active = active;
        if active {
            self.render(ui);
        }
    }

    /// Roda o ONNX nas imagens (`expected`: a categoria de cada uma, na amostra do projeto).
    fn run_test(&mut self, ui: &mut Ui, images: Vec<(PathBuf, Option<String>, Option<(u32, u32)>)>) -> Result<(), String> {
        if self.data.process.is_some() {
            return Err("Já há um teste em andamento.".into());
        }
        let onnx = session::project().trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        if !pyenv::python_exe().is_file() {
            return Err("Prepare o ambiente de treino antes (Ambiente, na barra lateral).".into());
        }
        if images.is_empty() {
            return Ok(());
        }
        let job_path = session::project().dir().join("test_job.json");
        let mut job = json!({
            "onnx": onnx,
            "images": images.iter().map(|(p, _, _)| p.display().to_string()).collect::<Vec<_>>(),
            "threshold": self.nbLimiar.value(ui),
        });
        // Também as cópias: cada imagem em cada receita da aba Cópias, gravadas numa pasta do
        // projeto (a prévia mostra o arquivo da cópia, com as caixas no lugar).
        if self.chkTesteGiro.checked(ui) {
            if session::project().copies.active().is_empty() {
                return Err("Não há cópias para testar: monte as receitas na aba Cópias.".into());
            }
            // Uma pasta por rodada: a imagem da prévia não confunde um arquivo novo com o de antes.
            let parent = session::project().dir().join("test_copies");
            let _ = std::fs::remove_dir_all(&parent);
            let _ = std::fs::remove_dir_all(session::project().dir().join("test_rotated"));
            let variants = parent.join(store::now().to_string());
            job["copies"] = json!(session::project().copies.active());
            job["variants_dir"] = json!(variants);
        }
        std::fs::write(&job_path, job.to_string()).map_err(|e| format!("Não foi possível gravar o teste: {e}"))?;
        crate::trainer::install()?;
        let mut cmd = pyenv::python();
        cmd.args(["-m", crate::trainer::PACKAGE, "predict", "--job"]).arg(&job_path);
        let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
        self.data.process = Some(process);
        self.data.tested = images
            .into_iter()
            .map(|(path, expected, size)| Tested::new(path, expected, size))
            .collect();
        self.data.error = None;
        self.btnEscolherTeste.set_enabled(ui, false);
        self.btnTestarAmostra.set_enabled(ui, false);
        self.lblTeste.set_text(ui, "Carregando o modelo...");
        self.preview(ui, None);
        self.render(ui);
        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraTestar, ui| f.on_output(ui, batch));
            });
        });
        Ok(())
    }

    fn on_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
        let mut changed = false;
        for out in batch {
            match out {
                Output::Event(v) if text(&v, "type") == "prediction" => {
                    changed = true;
                    let path = text(&v, "image");
                    // Uma cópia girada entra logo depois da imagem de onde saiu (e das outras cópias dela).
                    let source = text(&v, "source");
                    if !source.is_empty() && !self.data.tested.iter().any(|t| t.path.display().to_string() == path) {
                        let same = |t: &Tested| t.path.display().to_string() == source || t.source.as_ref().is_some_and(|s| s.display().to_string() == source);
                        let Some(last) = self.data.tested.iter().rposition(same) else { continue };
                        let mut copy = Tested::new(PathBuf::from(&path), self.data.tested[last].expected.clone(), None);
                        copy.source = Some(PathBuf::from(&source));
                        copy.variant = Some(text(&v, "variant"));
                        self.data.tested.insert(last + 1, copy);
                    }
                    let Some(item) = self.data.tested.iter_mut().find(|t| t.path.display().to_string() == path) else { continue };
                    item.done = true;
                    item.best_score = num(&v, "best_score").map(|s| s as f32);
                    item.ms = num(&v, "ms");
                    item.model_ms = num(&v, "model_ms");
                    if let (Some(w), Some(h)) = (num(&v, "width"), num(&v, "height")) {
                        item.size = Some((w as u32, h as u32));
                    }
                    if let Some(e) = v.get("error").and_then(Value::as_str) {
                        item.error = Some(e.to_string());
                    }
                    item.top = v
                        .get("top")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().map(|t| (text(t, "label"), num(t, "score").unwrap_or(0.0) as f32)).collect())
                        .unwrap_or_default();
                    item.boxes = v
                        .get("boxes")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(|b| {
                                    let r: Vec<f32> = b.get("box")?.as_array()?.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
                                    (r.len() == 4).then(|| NormBox {
                                        label: text(b, "label"),
                                        class: b.get("class").and_then(Value::as_u64).unwrap_or(0) as usize,
                                        x: r[0],
                                        y: r[1],
                                        w: r[2],
                                        h: r[3],
                                        score: num(b, "score").map(|s| s as f32),
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let (i, n) = (num(&v, "index").unwrap_or(0.0), num(&v, "total").unwrap_or(0.0));
                    let speed = average_ms(&self.data.tested).map_or(String::new(), |(avg, model, _)| format!(" · {}", speed_text(avg, model)));
                    self.lblTeste.set_text(ui, format!("Testando: {i} de {n}{speed}"));
                }
                Output::Event(v) if text(&v, "type") == "error" => {
                    let message = text(&v, "message");
                    self.lblTeste.set_text(ui, format!("O teste falhou: {message}"));
                    self.data.error = Some(message);
                }
                Output::Exit(_) => {
                    self.data.process = None;
                    self.btnEscolherTeste.set_enabled(ui, true);
                    self.btnTestarAmostra.set_enabled(ui, true);
                    if self.data.error.is_none() {
                        let done = self.data.tested.iter().filter(|t| t.done).count();
                        let checked: Vec<&Tested> = self.data.tested.iter().filter(|t| t.expected.is_some() && !t.top.is_empty()).collect();
                        let summary = if checked.is_empty() {
                            format!("{done} imagens testadas.")
                        } else {
                            let right = checked.iter().filter(|t| t.expected.as_deref() == t.top.first().map(|(l, _)| l.as_str())).count();
                            format!("{done} imagens testadas: acertou {right} de {}.", checked.len())
                        };
                        let speed = average_ms(&self.data.tested).map_or(String::new(), |(avg, model, _)| format!(" Média: {}.", speed_text(avg, model)));
                        self.lblTeste.set_text(ui, format!("{summary}{speed}"));
                    }
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            self.render(ui);
        }
    }

    /// A grade dos testes (só com a aba à vista).
    fn render(&mut self, ui: &mut Ui) {
        if !self.data.active && !self.data.tested.is_empty() {
            return;
        }
        let thumbs: Vec<Thumb> = self.data.tested.iter().map(|t| Thumb {
            path: t.path.clone(),
            title: test_title(t),
            detail: test_detail(t),
            boxes: t.boxes.clone(),
            size: t.size,
        }).collect();
        let form = self.form.id;
        self.data.cards = gallery::fill_grid(ui, self.form.id, self.flowTeste, self.sbTeste.id, &thumbs, move |ui, i| {
            ui.with_form(form, move |f: &mut FraTestar, ui| f.preview(ui, Some(i)));
        });
        gallery::mark_selected(ui, &self.data.cards, self.data.selected);
    }

    fn preview(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.selected = index;
        gallery::mark_selected(ui, &self.data.cards, index);
        let Some(t) = index.and_then(|i| self.data.tested.get(i).cloned()) else {
            self.lblPreviaTeste.set_text(ui, "Clique numa imagem");
            self.lblPreviaTesteDetalhe.set_text(ui, "");
            frazoom::show(ui, self.frPreviaTeste, None);
            return;
        };
        self.lblPreviaTeste.set_text(ui, file_name(t.source.as_ref().unwrap_or(&t.path)));
        let mut lines = Vec::new();
        if let Some(variant) = &t.variant {
            lines.push(format!("Girada: {variant}"));
        }
        if let Some(e) = &t.error {
            lines.push(format!("Erro: {e}"));
        }
        if let Some(ms) = t.ms {
            lines.push(format!("Tempo: {} ({} no modelo, CPU)", ms_text(ms), ms_text(t.model_ms.unwrap_or(0.0))));
        }
        if let Some(expected) = &t.expected {
            lines.push(format!("Esperado: {expected}"));
        }
        for (label, score) in &t.top {
            lines.push(format!("{label}: {}%", store::decimal(f64::from(*score) * 100.0, 1)));
        }
        if session::task() == Task::Detection {
            lines.push(if t.boxes.is_empty() { no_boxes_label(&t) } else { gallery::boxes_label(&t.boxes) });
        }
        self.lblPreviaTesteDetalhe.set_text(ui, lines.join("\n"));
        let size = t.size.or_else(|| gallery::image_size(&t.path));
        frazoom::show(ui, self.frPreviaTeste, Some((t.path, size, t.boxes)));
    }

    pub fn btnEscolherTeste_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        session::project().trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        self.dlgTeste.execute(ui);
        Ok(())
    }

    /// Sorteia imagens do próprio projeto: na classificação, mostra se o modelo acertou.
    pub fn btnTestarAmostra_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let listing = session::listing().ok_or("As imagens do projeto ainda estão sendo lidas.")?;
        let mut order: Vec<usize> = (0..listing.samples.len()).collect();
        // Embaralha (xorshift com a hora de semente): uma amostra diferente a cada clique.
        let mut seed = store::now() | 1;
        for i in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(i, (seed % (i as u64 + 1)) as usize);
        }
        let classification = session::task() == Task::Classification;
        let images = order
            .into_iter()
            .take(SAMPLE_SIZE)
            .map(|i| {
                let s: &Sample = &listing.samples[i];
                (s.path.clone(), classification.then(|| s.label.clone()), s.size)
            })
            .collect();
        self.run_test(ui, images)
    }

    pub fn dlgTeste_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let images = value.into_iter().map(|p| (PathBuf::from(p), None, None)).collect();
        self.run_test(ui, images)
    }
}
