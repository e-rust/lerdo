//! Os eventos do form fraTestar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Testar: o ONNX treinado respondendo sobre imagens escolhidas, de uma pasta ou do
//! projeto. Cada tarefa responde do seu jeito (a categoria, os rótulos, as caixas com contorno
//! ou pontos, a nota de anomalia com o mapa, os vizinhos parecidos), e toda imagem traz a
//! dúvida do modelo, que ordena as que valem a pena rotular primeiro.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::gallery::{self, NormBox, Sample, Thumb, file_name};
use crate::generated::FraTestar;
use crate::generated::frazoom;
use crate::store::{self, Task, ms_text};
use crate::worker::{self, Output, Process, num, text};
use crate::{pyenv, scan, session};

/// Quantas imagens do projeto o "Testar com imagens do projeto" sorteia.
const SAMPLE_SIZE: usize = 24;
/// O máximo de imagens de uma pasta num teste (a grade e o tempo ficam razoáveis).
const FOLDER_LIMIT: usize = 2000;
/// A confiança mínima das caixas no teste, ao abrir um projeto.
const DEFAULT_THRESHOLD: f64 = 0.5;

/// A nota de anomalia de uma imagem.
#[derive(Clone, Copy)]
struct Anomaly {
    score: f32,
    threshold: f32,
    anomalous: bool,
}

/// Um vizinho parecido (semelhança): o arquivo, a categoria e o cosseno.
#[derive(Clone)]
struct Neighbor {
    path: PathBuf,
    label: String,
    score: f32,
}

/// Uma imagem testada: o que se esperava (na amostra do projeto) e o que o modelo disse.
#[derive(Clone, Default)]
struct Tested {
    path: PathBuf,
    expected: Option<String>,
    size: Option<(u32, u32)>,
    /// Classificação e semelhança: as categorias mais prováveis com a confiança (ou o voto).
    top: Vec<(String, f32)>,
    /// Vários rótulos: os que passaram do limiar de cada um.
    labels: Vec<(String, f32)>,
    boxes: Vec<NormBox>,
    anomaly: Option<Anomaly>,
    /// Anomalia: a imagem com o mapa de calor por cima.
    heatmap: Option<PathBuf>,
    neighbors: Vec<Neighbor>,
    /// A dúvida do modelo, de 0 a 1.
    uncertainty: Option<f32>,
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
    /// A cadeia: o tempo do segundo modelo em todas as caixas da imagem.
    chain_ms: Option<f64>,
}

impl Tested {
    fn new(path: PathBuf, expected: Option<String>, size: Option<(u32, u32)>) -> Self {
        Self { path, expected, size, ..Self::default() }
    }

    /// A resposta comparável com o esperado: a categoria, os rótulos ou "boa"/"defeito".
    fn answer(&self) -> Option<String> {
        if let Some(a) = self.anomaly {
            return Some(if a.anomalous { "defeito".into() } else { "boa".into() });
        }
        if session::task() == Task::MultiLabel {
            return self.done.then(|| labels_text(&self.labels));
        }
        self.top.first().map(|(l, _)| l.clone())
    }

    /// Acertou o esperado (`None`: não há o que comparar).
    fn right(&self) -> Option<bool> {
        let expected = self.expected.as_ref()?;
        let answer = self.answer()?;
        Some(match self.anomaly {
            // Na anomalia a pasta diz só "boa" ou o nome do defeito.
            Some(a) => a.anomalous != scan::is_normal(expected),
            None => &answer == expected,
        })
    }
}

/// "gato, cachorro" (vários rótulos), como a galeria mostra o esperado.
fn labels_text(labels: &[(String, f32)]) -> String {
    if labels.is_empty() {
        return "nenhum rótulo".into();
    }
    let mut names: Vec<&str> = labels.iter().map(|(l, _)| l.as_str()).collect();
    names.sort_unstable();
    names.join(", ")
}

fn percent(x: f32) -> String {
    format!("{}%", store::decimal(f64::from(x) * 100.0, 0))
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
        Some(s) => format!("nenhuma caixa (a melhor: {})", percent(s)),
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
    if let Some(a) = t.anomaly {
        let what = if a.anomalous { "defeito" } else { "boa" };
        return format!("{what} · nota {}", store::decimal(f64::from(a.score), 2));
    }
    if session::task() == Task::MultiLabel {
        return labels_text(&t.labels);
    }
    match t.top.first() {
        Some((label, score)) => format!("{label} · {}", percent(*score)),
        None if t.boxes.is_empty() => no_boxes_label(t),
        None => gallery::boxes_label(&t.boxes),
    }
}

/// A legenda de baixo: o arquivo e, na amostra do projeto, se o modelo acertou (e a dúvida,
/// com as mais duvidosas primeiro).
fn test_detail(t: &Tested, doubt: bool) -> String {
    let name = match (&t.source, &t.variant) {
        (Some(source), Some(variant)) => format!("{variant} · {}", file_name(source)),
        _ => file_name(&t.path),
    };
    // O tempo (ou a dúvida) na frente: o nome do arquivo é o que pode ficar cortado.
    let name = match (doubt, t.uncertainty, t.ms) {
        (true, Some(u), _) => format!("dúvida {} · {name}", percent(u)),
        (_, _, Some(ms)) => match t.chain_ms {
            Some(chain) => format!("{} + {} na cadeia · {name}", ms_text(ms), ms_text(chain)),
            None => format!("{} · {name}", ms_text(ms)),
        },
        _ => name,
    };
    match (t.right(), &t.expected) {
        (Some(true), _) => format!("acertou · {name}"),
        (Some(false), Some(expected)) => format!("errou (é {expected}) · {name}"),
        _ => name,
    }
}

/// As caixas do evento do worker, com o contorno ou os pontos de cada uma.
fn read_boxes(v: &Value) -> Vec<NormBox> {
    let skeleton: gallery::Skeleton = Arc::new(
        v.get("skeleton")
            .and_then(Value::as_array)
            .map(|pairs| {
                pairs
                    .iter()
                    .filter_map(|p| Some((p.get(0)?.as_u64()? as usize, p.get(1)?.as_u64()? as usize)))
                    .collect()
            })
            .unwrap_or_default(),
    );
    let floats = |x: &Value| -> Vec<f32> { x.as_array().map(|a| a.iter().filter_map(|n| n.as_f64().map(|n| n as f32)).collect()).unwrap_or_default() };
    v.get("boxes")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|b| {
                    let r = floats(b.get("box")?);
                    // Na cadeia, a resposta do segundo modelo vai junto do nome da caixa.
                    let chained = b.get("chain").map(|c| text(c, "text")).filter(|t| !t.is_empty());
                    let label = match chained {
                        Some(next) => format!("{} → {next}", text(b, "label")),
                        None => text(b, "label"),
                    };
                    (r.len() == 4).then(|| NormBox {
                        label,
                        class: b.get("class").and_then(Value::as_u64).unwrap_or(0) as usize,
                        x: r[0],
                        y: r[1],
                        w: r[2],
                        h: r[3],
                        score: num(b, "score").map(|s| s as f32),
                        polygon: b
                            .get("polygon")
                            .and_then(Value::as_array)
                            .map(|ps| ps.iter().map(floats).filter(|p| p.len() >= 2).map(|p| (p[0], p[1])).collect())
                            .unwrap_or_default(),
                        points: b
                            .get("keypoints")
                            .and_then(Value::as_array)
                            .map(|ps| ps.iter().map(floats).filter(|p| p.len() >= 3).map(|p| (p[0], p[1], p[2])).collect())
                            .unwrap_or_default(),
                        skeleton: skeleton.clone(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A aba está à vista (a largura decide as colunas: só então a grade é desenhada).
    active: bool,
    /// O evento de redimensionar já está ligado.
    resize_bound: bool,
    /// Os testes da última rodada, na ordem em que chegaram (ou da maior dúvida).
    tested: Vec<Tested>,
    process: Option<Process>,
    /// O teste falhou inteiro (o worker mandou `error`).
    error: Option<String>,
    /// Os cartões dos testes e o escolhido (índice em `tested`).
    cards: Vec<crate::generated::Panel>,
    selected: Option<usize>,
    /// Os projetos da lista da cadeia (o id de cada item depois de "Nenhum").
    chain_ids: Vec<String>,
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
        self.lyLimiar.set_visible(ui, session::task().boxes());
        self.nbLimiar.set_value(ui, DEFAULT_THRESHOLD);
        self.fill_chain(ui);
        self.data.tested.clear();
        self.render(ui);
        self.lblTeste.set_text(ui, "Escolha imagens para ver o que o modelo responde.");
        self.show_tiles_note(ui);
        self.preview(ui, None);
    }

    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        self.data.active = active;
        if active {
            self.show_tiles_note(ui);
            self.render(ui);
        }
    }

    /// A linha da cadeia: os projetos que recebem os recortes e, nos pontos-chave, os pontos que
    /// endireitam o recorte.
    fn fill_chain(&mut self, ui: &mut Ui) {
        let project = session::project();
        let starts = crate::chain::starts(&project);
        self.lyCadeia.set_visible(ui, starts);
        if !starts {
            return;
        }
        let candidates = crate::chain::candidates(&project);
        let mut items = vec!["Nenhum (só este modelo)".to_string()];
        items.extend(candidates.iter().map(|p| format!("{} ({})", p.name, p.task.label())));
        self.data.chain_ids = candidates.iter().map(|p| p.id.clone()).collect();
        self.cbCadeia.set_items(ui, &items);
        let index = self.data.chain_ids.iter().position(|id| *id == project.chain.project).map_or(0, |i| i + 1);
        self.cbCadeia.set_item_index(ui, index as i64);
        let points = project.task == Task::Keypoints;
        self.lblAlinhar.set_visible(ui, points);
        self.edtAlinhar.set_visible(ui, points);
        self.edtAlinhar.set_text(ui, project.chain.align.clone());
        if candidates.is_empty() {
            self.cbCadeia.set_hint(
                ui,
                "Nenhum projeto pronto para receber os recortes: treine um de classificação, vários rótulos, semelhança ou anomalia.",
            );
        }
    }

    /// Grava a cadeia no projeto.
    fn save_chain(&mut self, change: impl FnOnce(&mut store::Chain)) -> Result<(), String> {
        session::change(|p| change(&mut p.chain));
        session::project().save()
    }

    /// O teste em ladrilhos (aba Avançado) vale aqui: a linha das opções avisa.
    /// A nota dos ladrilhos ao lado do status (só aparece com eles ligados).
    fn show_tiles_note(&mut self, ui: &mut Ui) {
        let note = self.tiles_note();
        self.lblTesteOpcoes.set_visible(ui, !note.is_empty());
        self.lblTesteOpcoes.set_text(ui, note);
    }

    fn tiles_note(&self) -> String {
        let p = session::project();
        let a = &p.train.advanced;
        if p.task.boxes() && a.tiles {
            format!("Em ladrilhos de {} px (sobreposição {}%): mude na aba Avançado.", a.tile_size, store::decimal(a.tile_overlap * 100.0, 0))
        } else {
            String::new()
        }
    }

    /// Roda o ONNX nas imagens (`expected`: a categoria de cada uma, na amostra do projeto).
    fn run_test(&mut self, ui: &mut Ui, images: Vec<(PathBuf, Option<String>, Option<(u32, u32)>)>) -> Result<(), String> {
        if self.data.process.is_some() {
            return Err("Já há um teste em andamento.".into());
        }
        let project = session::project();
        let onnx = project.trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        if !pyenv::python_exe().is_file() {
            return Err("Prepare o ambiente de treino antes (Ambiente, na barra lateral).".into());
        }
        if images.is_empty() {
            return Ok(());
        }
        let job_path = project.dir().join("test_job.json");
        let mut job = json!({
            "onnx": onnx,
            "images": images.iter().map(|(p, _, _)| p.display().to_string()).collect::<Vec<_>>(),
            "threshold": self.nbLimiar.value(ui),
        });
        let advanced = &project.train.advanced;
        if project.task.boxes() && advanced.tiles {
            job["tiles"] = json!({ "size": advanced.tile_size, "overlap": advanced.tile_overlap });
        }
        if let Some(chain) = crate::chain::job(&project, &project.chain)? {
            job["chain"] = chain;
        }
        if project.task == Task::Anomaly {
            // Os mapas de calor de cada rodada substituem os da anterior.
            let dir = project.dir().join("test_heatmaps");
            let _ = std::fs::remove_dir_all(&dir);
            job["heatmaps_dir"] = json!(dir.join(store::now().to_string()));
        }
        // Também as cópias: cada imagem em cada receita da aba Cópias, gravadas numa pasta do
        // projeto (a prévia mostra o arquivo da cópia, com as caixas no lugar).
        if self.chkTesteGiro.checked(ui) {
            if project.copies.active().is_empty() {
                return Err("Não há cópias para testar: monte as receitas na aba Cópias.".into());
            }
            // Uma pasta por rodada: a imagem da prévia não confunde um arquivo novo com o de antes.
            let parent = project.dir().join("test_copies");
            let _ = std::fs::remove_dir_all(&parent);
            let _ = std::fs::remove_dir_all(project.dir().join("test_rotated"));
            let variants = parent.join(store::now().to_string());
            job["copies"] = json!(project.copies.active());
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
        self.set_buttons(ui, false);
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

    fn set_buttons(&mut self, ui: &mut Ui, enabled: bool) {
        self.btnEscolherTeste.set_enabled(ui, enabled);
        self.btnTestarAmostra.set_enabled(ui, enabled);
        self.btnTestarPasta.set_enabled(ui, enabled);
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
                    item.chain_ms = num(&v, "chain_ms");
                    item.uncertainty = num(&v, "uncertainty").map(|u| u as f32);
                    if let (Some(w), Some(h)) = (num(&v, "width"), num(&v, "height")) {
                        item.size = Some((w as u32, h as u32));
                    }
                    if let Some(e) = v.get("error").and_then(Value::as_str) {
                        item.error = Some(e.to_string());
                    }
                    let pairs = |key: &str| -> Vec<(String, f32)> {
                        v.get(key)
                            .and_then(Value::as_array)
                            .map(|a| a.iter().map(|t| (text(t, "label"), num(t, "score").unwrap_or(0.0) as f32)).collect())
                            .unwrap_or_default()
                    };
                    item.top = pairs("top");
                    item.labels = pairs("labels");
                    item.boxes = read_boxes(&v);
                    item.anomaly = v.get("anomalous").and_then(Value::as_bool).map(|anomalous| Anomaly {
                        score: num(&v, "score").unwrap_or(0.0) as f32,
                        threshold: num(&v, "threshold").unwrap_or(0.0) as f32,
                        anomalous,
                    });
                    item.heatmap = v.get("heatmap").and_then(Value::as_str).map(PathBuf::from);
                    item.neighbors = v
                        .get("neighbors")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .map(|n| Neighbor { path: PathBuf::from(text(n, "image")), label: text(n, "label"), score: num(n, "score").unwrap_or(0.0) as f32 })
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
                    self.set_buttons(ui, true);
                    if self.data.error.is_none() {
                        let done = self.data.tested.iter().filter(|t| t.done).count();
                        let checked: Vec<bool> = self.data.tested.iter().filter_map(Tested::right).collect();
                        let summary = if checked.is_empty() {
                            format!("{done} imagens testadas.")
                        } else {
                            let right = checked.iter().filter(|r| **r).count();
                            format!("{done} imagens testadas: acertou {right} de {}.", checked.len())
                        };
                        let speed = average_ms(&self.data.tested).map_or(String::new(), |(avg, model, _)| format!(" Média: {}.", speed_text(avg, model)));
                        self.lblTeste.set_text(ui, format!("{summary}{speed}"));
                    }
                    if self.chkOrdenarDuvida.checked(ui) {
                        self.sort_by_doubt();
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

    /// As mais duvidosas primeiro (as cópias ficam junto da imagem de onde saíram).
    fn sort_by_doubt(&mut self) {
        let doubt = |t: &Tested| t.uncertainty.unwrap_or(-1.0);
        self.data.tested.sort_by(|a, b| doubt(b).total_cmp(&doubt(a)));
        self.data.selected = None;
    }

    /// A grade dos testes (só com a aba à vista).
    fn render(&mut self, ui: &mut Ui) {
        if !self.data.active && !self.data.tested.is_empty() {
            return;
        }
        let doubt = self.chkOrdenarDuvida.checked(ui);
        let thumbs: Vec<Thumb> = self
            .data
            .tested
            .iter()
            .map(|t| Thumb {
                // Anomalia: a miniatura já mostra onde o modelo vê o defeito.
                path: t.heatmap.clone().unwrap_or_else(|| t.path.clone()),
                title: test_title(t),
                detail: test_detail(t, doubt),
                boxes: t.boxes.clone(),
                size: t.size,
            })
            .collect();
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
        if let Some(u) = t.uncertainty {
            lines.push(format!("Dúvida do modelo: {}", percent(u)));
        }
        let task = session::task();
        match task {
            Task::Anomaly => {
                if let Some(a) = t.anomaly {
                    let verdict = if a.anomalous { "defeito (passou do limiar)" } else { "boa" };
                    lines.push(format!(
                        "Nota {} · limiar {}: {verdict}",
                        store::decimal(f64::from(a.score), 3),
                        store::decimal(f64::from(a.threshold), 3)
                    ));
                    lines.push("O mapa mostra onde a imagem foge das peças boas (vermelho: mais diferente).".into());
                }
            }
            Task::MultiLabel => {
                lines.push(format!("Rótulos: {}", labels_text(&t.labels)));
                for (label, score) in &t.top {
                    lines.push(format!("{label}: {}%", store::decimal(f64::from(*score) * 100.0, 1)));
                }
            }
            Task::Similarity => {
                for (label, score) in &t.top {
                    lines.push(format!("{label}: {} do voto", percent(*score)));
                }
                if !t.neighbors.is_empty() {
                    lines.push("Mais parecidas:".into());
                }
                for n in &t.neighbors {
                    lines.push(format!("{} · {} · {}", store::decimal(f64::from(n.score), 3), n.label, file_name(&n.path)));
                }
            }
            _ if task.boxes() => {
                lines.push(if t.boxes.is_empty() { no_boxes_label(&t) } else { gallery::boxes_label(&t.boxes) });
            }
            _ => {
                for (label, score) in &t.top {
                    lines.push(format!("{label}: {}%", store::decimal(f64::from(*score) * 100.0, 1)));
                }
            }
        }
        self.lblPreviaTesteDetalhe.set_text(ui, lines.join("\n"));
        let path = t.heatmap.clone().unwrap_or(t.path.clone());
        let size = t.size.or_else(|| gallery::image_size(&path));
        frazoom::show(ui, self.frPreviaTeste, Some((path, size, t.boxes)));
    }

    pub fn btnEscolherTeste_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        session::project().trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        self.dlgTeste.execute(ui);
        Ok(())
    }

    /// Sorteia imagens do próprio projeto: mostra se o modelo acertou.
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
        // Com caixas, o esperado não é uma resposta só: não há "acertou".
        let compare = !session::task().boxes();
        let images = order
            .into_iter()
            .take(SAMPLE_SIZE)
            .map(|i| {
                let s: &Sample = &listing.samples[i];
                (s.path.clone(), compare.then(|| s.label.clone()), s.size)
            })
            .collect();
        self.run_test(ui, images)
    }

    pub fn dlgTeste_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let images = value.into_iter().map(|p| (PathBuf::from(p), None, None)).collect();
        self.run_test(ui, images)
    }

    pub fn btnTestarPasta_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        session::project().trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        self.dlgPastaTeste.execute(ui);
        Ok(())
    }

    pub fn chkOrdenarDuvida_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = sender;
        if value && self.data.process.is_none() {
            self.sort_by_doubt();
        }
        self.render(ui);
    }

    pub fn dlgPastaTeste_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(dir) = value.into_iter().next() else { return Ok(()) };
        let images = scan::image_files(Path::new(&dir), FOLDER_LIMIT);
        if images.is_empty() {
            return Err(format!("Não há imagens em {dir}."));
        }
        let note = if images.len() >= FOLDER_LIMIT { format!(" (as primeiras {FOLDER_LIMIT})") } else { String::new() };
        self.run_test(ui, images.into_iter().map(|p| (p, None, None)).collect())?;
        self.lblTeste.set_text(ui, format!("Carregando o modelo...{note}"));
        Ok(())
    }

    pub fn cbCadeia_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = (sender, value);
        let index = self.cbCadeia.item_index(ui);
        let id = usize::try_from(index - 1).ok().and_then(|i| self.data.chain_ids.get(i)).cloned().unwrap_or_default();
        self.save_chain(|c| c.project = id)
    }

    pub fn edtAlinhar_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) -> Result<(), String> {
        let _ = sender;
        // Confere já (o número de pontos do projeto); o texto pela metade não grava, só avisa.
        let count = crate::annotate::schema(&session::project()).names.len();
        if let Err(e) = crate::chain::parse_align(&value, (count > 0).then_some(count)) {
            self.lblTeste.set_text(ui, e);
            return Ok(());
        }
        self.save_chain(|c| c.align = value.trim().to_string())
    }
}
