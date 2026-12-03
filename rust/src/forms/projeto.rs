//! Os eventos do form frmProjeto: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;

use serde_json::{Value, json};

use std::sync::Arc;

use crate::gallery::{self, Listing, NormBox, Sample, Thumb};
use crate::generated::{ChartSeries, FrmPrincipal, FrmProjeto, ListViewItem};
use crate::store::{self, AnnFormat, LastRun, Project, Task};
use crate::worker::{self, Output, Process};
use crate::{pyenv, scan};

/// Quantas miniaturas por página da galeria.
const PAGE_SIZE: usize = 48;
/// Quantas imagens do projeto o "Testar com imagens do projeto" sorteia.
const SAMPLE_SIZE: usize = 24;
/// A confiança mínima das caixas no teste, ao abrir um projeto.
const DEFAULT_THRESHOLD: f64 = 0.5;
/// As métricas de cada época, uma linha JSON por época, na pasta do treino: o gráfico do
/// último treino volta ao abrir o projeto, e a aba Comparar lê todos.
use crate::runs::{self, METRICS_FILE};

/// As abas da página do projeto, na ordem do TabControl.
const TAB_GALLERY: i64 = 1;
const TAB_COPIES: i64 = 2;
const TAB_TEST: i64 = 4;
const TAB_COMPARE: i64 = 5;
/// Quantos treinos (os mais recentes) entram no gráfico da comparação: mais que isso embola.
const COMPARE_CURVES: usize = 6;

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

/// "23,4 ms" (com uma casa abaixo de 100 ms).
fn ms_text(ms: f64) -> String {
    store::decimal(ms, if ms < 100.0 { 1 } else { 0 }) + " ms"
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

fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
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

thread_local! {
    /// O projeto em treino: um por vez (a GPU é uma só). A tela principal consulta.
    static RUNNING: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// O id do projeto que está treinando agora.
pub fn running_project() -> Option<String> {
    RUNNING.with(|r| r.borrow().clone())
}

/// Quantas linhas de log a tela guarda.
const LOG_LINES: usize = 500;

/// Uma curva do gráfico: a chave da métrica no evento do worker, o nome e o eixo.
struct Curve {
    key: &'static str,
    label: &'static str,
    right: bool,
}

// O nome de cada curva diz para que lado é melhor: ↓ menor, ↑ maior.
const CLASSIFICATION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "val_acc", label: "Acurácia ↑", right: true },
];

const DETECTION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "map50_95", label: "mAP 50-95 ↑", right: true },
    Curve { key: "map50", label: "mAP 50 ↑", right: true },
];

/// Como ler o gráfico, embaixo dele.
fn how_to_read(task: Task) -> &'static str {
    match task {
        Task::Classification => {
            "Embaixo: a época (uma passada por todas as imagens).\n\
             Esquerda: a perda, o quanto o modelo ainda erra (↓ menor é melhor: o que importa é ela cair).\n\
             Direita: a acurácia na validação, de 0 a 1 = acertar 100% (↑ maior é melhor)."
        }
        Task::Detection => {
            "Embaixo: a época (uma passada por todas as imagens).\n\
             Esquerda: a perda, o quanto o modelo ainda erra (↓ menor é melhor: o que importa é ela cair).\n\
             Direita: o mAP na validação, de 0 a 1 = achar 100% das caixas (↑ maior é melhor).\n\
             O mAP não mede a confiança das caixas: confira na aba Testar."
        }
    }
}

fn curves(task: Task) -> &'static [Curve] {
    match task {
        Task::Classification => CLASSIFICATION_CURVES,
        Task::Detection => DETECTION_CURVES,
    }
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    project: Project,
    /// A pasta dos dados, no fim da linha de baixo do título.
    source_line: String,
    /// O form principal (atualiza a lista quando o treino termina).
    owner: Option<ComponentId>,
    data_ok: bool,
    process: Option<Process>,
    stopping: bool,
    /// O worker já disse como terminou (`done` ou `error`).
    finished: bool,
    log: VecDeque<String>,
    /// O número de cada época no eixo X.
    epochs: Vec<String>,
    /// Os valores de cada curva, na ordem de `curves`.
    values: Vec<Vec<f64>>,
    /// Quais curvas já receberam algum valor.
    seen: Vec<bool>,
    /// A pasta do treino em andamento (onde as métricas ficam gravadas).
    run_dir: Option<PathBuf>,
    /// As imagens do projeto (lidas numa thread), para a galeria e a amostra de teste.
    listing: Option<Arc<Listing>>,
    /// Os índices em `listing.samples` que passam no filtro da galeria.
    filtered: Vec<usize>,
    /// A página da galeria (a partir de 0).
    gallery_page: usize,
    /// A galeria está desatualizada (refeita quando a aba aparecer).
    gallery_dirty: bool,
    /// Os testes da última rodada, na ordem em que chegaram.
    tested: Vec<Tested>,
    test_process: Option<Process>,
    /// O teste falhou inteiro (o worker mandou `error`).
    test_error: Option<String>,
    /// A velocidade do ONNX medida no fim do treino em andamento (`avg_ms`, `avg_model_ms`,
    /// `images`, `device`), gravada no `run.json` dele.
    speed: Option<Value>,
    /// O campo da aba Projeto que o diálogo de pasta ou arquivo aberto vai preencher.
    project_pick: Option<crate::generated::Edit>,
    /// Os cartões da página da galeria à vista e a imagem escolhida (índice em `filtered`).
    gallery_cards: Vec<crate::generated::Panel>,
    gallery_selected: Option<usize>,
    /// Os cartões dos testes e o escolhido (índice em `tested`).
    test_cards: Vec<crate::generated::Panel>,
    test_selected: Option<usize>,
    /// Os eventos de redimensionar já ligados (uma vez por janela).
    resize_bound: bool,
    /// Os treinos do projeto na aba Comparar (do mais antigo ao mais novo).
    compare_runs: Vec<runs::Run>,
    /// O treino escolhido na tabela (o número dele): a curva dele fica em destaque.
    compare_selected: Option<usize>,
    /// A cópia escolhida na aba Cópias (índice em `project.copies.recipes`).
    copy_selected: Option<usize>,
    /// A tela da aba Cópias está sendo preenchida pelo código: os `on_change` não gravam.
    copy_loading: bool,
    /// Qual imagem do projeto a prévia das cópias usa (índice em `listing.samples`).
    copy_pick: usize,
    /// A prévia em andamento, e se algo mudou no meio dela (refeita quando ela acabar).
    copy_process: Option<Process>,
    copy_dirty: bool,
    /// A prévia está desatualizada (refeita quando a aba aparecer).
    copy_stale: bool,
    /// A rodada da prévia (a pasta de cada uma, para a miniatura não confundir arquivos).
    copy_run: u64,
    /// A imagem da prévia e o que cada receita deu (na ordem da lista).
    copy_sample: Option<Sample>,
    copy_results: Vec<Option<CopyResult>>,
    /// As receitas da prévia em andamento (a de cada evento `copy`, pelo índice).
    copy_job: Vec<store::Recipe>,
    /// Os cartões da prévia e a receita de cada um (`None`: a original).
    copy_cards: Vec<crate::generated::Panel>,
    copy_card_recipes: Vec<Option<usize>>,
}

/// Uma cópia da prévia: o arquivo, as caixas levadas junto e o tamanho (ou o erro).
#[derive(Clone)]
struct CopyResult {
    /// A receita que gerou esta cópia (para reaproveitar a cópia quando a lista muda).
    recipe: store::Recipe,
    path: PathBuf,
    boxes: Vec<NormBox>,
    size: Option<(u32, u32)>,
    error: Option<String>,
}

fn num(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmProjeto {
    /// Mostra o projeto (a janela é reaproveitada entre projetos).
    pub fn load(&mut self, ui: &mut Ui, project: Project, owner: ComponentId) {
        self.data.owner = Some(owner);
        self.form.set_caption(ui, format!("{} - Lerdo", project.name));
        self.lblTitulo.set_text(ui, project.name.clone());
        let source = match project.task {
            Task::Classification => project.data.dir.clone(),
            Task::Detection => project.data.images.clone(),
        };
        // A linha de baixo do título: o tipo, o resumo dos dados (vem do `scanned`) e a pasta.
        self.data.source_line = source;

        let models = store::models(project.task);
        let labels: Vec<&str> = models.iter().map(|m| m.label).collect();
        self.cbModelo.set_items(ui, &labels);
        let model = models.iter().position(|m| m.key == project.train.model).unwrap_or(0);
        self.cbModelo.set_item_index(ui, model as i64);
        self.nbEpocas.set_value(ui, f64::from(project.train.epochs));
        self.nbLote.set_value(ui, f64::from(project.train.batch_size));
        self.nbTaxa.set_value(ui, project.train.lr);
        let device = store::DEVICES.iter().position(|d| *d == project.train.device).unwrap_or(0);
        self.cbDispositivo.set_item_index(ui, device as i64);
        self.cbDesempenho.set_item_index(ui, i64::from(!project.train.auto));
        self.nbProcessos.set_value(ui, f64::from(project.train.workers));
        let cache = store::CACHES.iter().position(|c| *c == project.train.cache).unwrap_or(0);
        self.cbMemoria.set_item_index(ui, cache as i64);
        self.chkVariacaoPadrao.set_checked(ui, project.train.default_augment);

        let onnx = project.last_run.as_ref().filter(|r| r.status == "done" && std::path::Path::new(&r.onnx).is_file());
        match onnx {
            Some(run) => self.show_onnx(ui, &run.onnx, &run.summary),
            None => {
                self.lblOnnx.set_text(ui, "Ainda não treinado.");
                self.btnAbrirPasta.set_enabled(ui, false);
            }
        }
        let detection = project.task == Task::Detection;
        self.lblComoLer.set_text(ui, how_to_read(project.task));
        self.data.project = project;
        self.show_performance(ui);
        self.chkTesteGiro.set_checked(ui, false);
        self.reset_copies(ui);
        self.fill_project_tab(ui);
        self.clear_run(ui);
        self.lblEtapa.set_text(ui, "Pronto para treinar.");
        self.show_last_run(ui);
        self.rescan(ui);

        // A galeria e os testes do projeto anterior saem; a confiança mínima volta ao padrão.
        self.lyLimiar.set_visible(ui, detection);
        self.nbLimiar.set_value(ui, DEFAULT_THRESHOLD);
        self.data.tested.clear();
        self.render_tests(ui);
        self.lblTeste.set_text(ui, "Escolha imagens para ver o que o modelo responde.");
        self.preview_test(ui, None);
        self.bind_resize(ui);
        self.load_gallery(ui);
        if self.tcProjeto.tab_index(ui) == TAB_COMPARE {
            self.load_comparison(ui);
        }
    }

    /// A pasta de um treino (`runs\<início>`).
    fn run_dir_of(&self, started: u64) -> PathBuf {
        self.data.project.dir().join("runs").join(started.to_string())
    }

    /// O gráfico, o log das épocas e a situação do último treino, lidos do `metrics.jsonl`
    /// que ele gravou (os treinos de antes desse arquivo ficam só com a situação).
    fn show_last_run(&mut self, ui: &mut Ui) {
        let Some(run) = self.data.project.last_run.clone() else { return };
        let path = self.run_dir_of(run.started).join(METRICS_FILE);
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    self.on_metric(ui, &v);
                }
            }
            let lines: Vec<&str> = self.data.log.iter().map(String::as_str).collect();
            self.memLog.set_text(ui, lines.join("\n"));
        }
        let when = store::ago(run.started);
        let (status, progress) = match run.status.as_str() {
            "done" => (format!("concluído {when}"), 1.0),
            "failed" => (format!("falhou {when}"), 0.0),
            "stopped" => (format!("parado {when}"), 0.0),
            _ => (format!("interrompido {when}"), 0.0),
        };
        let summary = if run.summary.is_empty() { String::new() } else { format!(" · {}", run.summary) };
        self.lblEtapa.set_text(ui, format!("Último treino: {status}{summary}"));
        self.pbTreino.set_value(ui, progress);
    }

    /// Refaz as grades quando a área muda de tamanho (o número de colunas muda).
    fn bind_resize(&mut self, ui: &mut Ui) {
        if self.data.resize_bound {
            return;
        }
        self.data.resize_bound = true;
        let form = self.form.id;
        ui.on(self.sbGaleria.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FrmProjeto, ui| f.render_gallery(ui));
        });
        ui.on(self.sbTeste.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FrmProjeto, ui| f.render_tests(ui));
        });
        ui.on(self.sbPreviaCopias.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FrmProjeto, ui| f.render_copy_preview(ui));
        });
    }

    // ---- A galeria ----

    /// Lê as imagens do projeto numa thread (pastas grandes no OneDrive demoram).
    fn load_gallery(&mut self, ui: &mut Ui) {
        self.data.listing = None;
        self.data.filtered.clear();
        self.data.gallery_page = 0;
        self.lblGaleria.set_text(ui, "Lendo as imagens...");
        self.cbFiltro.set_items(ui, &["Todas"]);
        self.cbFiltro.set_item_index(ui, 0);
        let old = ui.children(self.flowGaleria.id).to_vec();
        ui.free_many(&old);
        self.preview_gallery(ui, None);
        let project = self.data.project.clone();
        let form = self.form.id;
        ui.background(form, move || gallery::list(&project), move |ui, listing| {
            ui.with_form(form, move |f: &mut FrmProjeto, ui| f.gallery_loaded(ui, listing));
        });
    }

    fn gallery_loaded(&mut self, ui: &mut Ui, listing: Result<Listing, String>) {
        let listing = match listing {
            Ok(l) => l,
            Err(e) => {
                self.lblGaleria.set_text(ui, e);
                return;
            }
        };
        // "Todas" e cada categoria com quantas imagens tem (na detecção: quantas imagens a têm).
        let mut items = vec![format!("Todas ({})", listing.samples.len())];
        for (i, class) in listing.classes.iter().enumerate() {
            let n = listing
                .samples
                .iter()
                .filter(|s| if s.boxes.is_empty() { s.label == *class } else { s.boxes.iter().any(|b| b.class == i) })
                .count();
            items.push(format!("{class} ({n})"));
        }
        self.cbFiltro.set_items(ui, &items);
        self.cbFiltro.set_item_index(ui, 0);
        self.data.listing = Some(Arc::new(listing));
        self.apply_filter(ui);
        // A prévia das cópias esperava as imagens.
        self.refresh_copy_preview(ui);
    }

    /// Recalcula o que passa no filtro e volta à primeira página.
    fn apply_filter(&mut self, ui: &mut Ui) {
        let Some(listing) = self.data.listing.clone() else { return };
        let choice = self.cbFiltro.item_index(ui);
        self.data.filtered = listing
            .samples
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                let Some(class) = usize::try_from(choice - 1).ok() else { return true };
                match listing.classes.get(class) {
                    Some(name) if s.boxes.is_empty() => s.label == *name,
                    Some(_) => s.boxes.iter().any(|b| b.class == class),
                    None => true,
                }
            })
            .map(|(i, _)| i)
            .collect();
        self.data.gallery_page = 0;
        let pages = self.data.filtered.len().div_ceil(PAGE_SIZE).max(1);
        self.pgGaleria.set_length(ui, pages as i64);
        self.pgGaleria.set_page(ui, 1);
        // Com uma página só, as setas não levam a lugar nenhum.
        self.pgGaleria.set_visible(ui, pages > 1);
        self.data.gallery_selected = None;
        self.data.gallery_dirty = true;
        self.render_gallery(ui);
    }

    /// Mostra a página atual da galeria (só com a aba à vista: a largura decide as colunas).
    pub fn render_gallery(&mut self, ui: &mut Ui) {
        if self.tcProjeto.tab_index(ui) != TAB_GALLERY {
            return;
        }
        self.data.gallery_dirty = false;
        let Some(listing) = self.data.listing.clone() else { return };
        let total = self.data.filtered.len();
        let start = (self.data.gallery_page * PAGE_SIZE).min(total);
        let end = (start + PAGE_SIZE).min(total);
        let thumbs: Vec<Thumb> = self.data.filtered[start..end]
            .iter()
            .map(|&i| {
                let s = &listing.samples[i];
                Thumb {
                    path: s.path.clone(),
                    title: s.label.clone(),
                    detail: file_name(&s.path),
                    boxes: s.boxes.clone(),
                    size: s.size,
                }
            })
            .collect();
        self.lblGaleria.set_text(
            ui,
            if total == 0 { "Nenhuma imagem.".to_string() } else { format!("{}–{} de {} imagens", start + 1, end, total) },
        );
        let form = self.form.id;
        self.data.gallery_cards = gallery::fill_grid(ui, self.form.id, self.flowGaleria, self.sbGaleria.id, &thumbs, move |ui, i| {
            ui.with_form(form, move |f: &mut FrmProjeto, ui| f.preview_gallery(ui, Some(start + i)));
        });
        // A escolhida continua marcada se estiver nesta página.
        let selected = self.data.gallery_selected.and_then(|s| s.checked_sub(start)).filter(|i| *i < thumbs.len());
        gallery::mark_selected(ui, &self.data.gallery_cards, selected);
    }

    /// A imagem grande à direita da galeria (`index` em `filtered`), com as caixas.
    fn preview_gallery(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.gallery_selected = index;
        let start = self.data.gallery_page * PAGE_SIZE;
        let on_page = index.and_then(|i| i.checked_sub(start)).filter(|i| *i < self.data.gallery_cards.len());
        gallery::mark_selected(ui, &self.data.gallery_cards, on_page);
        let sample = index
            .and_then(|i| self.data.filtered.get(i).copied())
            .and_then(|i| self.data.listing.as_ref().map(|l| l.samples[i].clone()));
        let Some(sample) = sample else {
            self.lblPrevia.set_text(ui, "Clique numa imagem");
            self.lblPreviaDetalhe.set_text(ui, "");
            self.imgPrevia.set_visible(ui, false);
            gallery::draw_boxes(ui, self.lyPrevia.id, self.imgPrevia.id, (0.0, 0.0), None, &[]);
            return;
        };
        self.lblPrevia.set_text(ui, file_name(&sample.path));
        let size = sample.size.or_else(|| gallery::image_size(&sample.path));
        let dims = size.map_or(String::new(), |(w, h)| format!("{w}×{h} · "));
        self.lblPreviaDetalhe.set_text(ui, format!("{dims}{}\n{}", sample.label, sample.path.display()));
        self.show_preview(ui, self.lyPrevia.id, self.imgPrevia, &sample.path, size, &sample.boxes);
    }

    fn show_preview(&mut self, ui: &mut Ui, layer: ComponentId, image: crate::generated::Image, path: &std::path::Path, size: Option<(u32, u32)>, boxes: &[NormBox]) {
        image.set_visible(ui, true);
        let _ = image.set_image_file(ui, &path.display().to_string());
        let area = gallery::size_of(ui, layer);
        gallery::draw_boxes(ui, layer, image.id, area, size, boxes);
    }

    // ---- O teste do ONNX ----

    /// O ONNX do último treino concluído.
    fn trained_onnx(&self) -> Option<PathBuf> {
        let run = self.data.project.last_run.as_ref()?;
        let path = PathBuf::from(&run.onnx);
        (run.status == "done" && path.is_file()).then_some(path)
    }

    /// Roda o ONNX nas imagens (`expected`: a categoria de cada uma, na amostra do projeto).
    fn run_test(&mut self, ui: &mut Ui, images: Vec<(PathBuf, Option<String>, Option<(u32, u32)>)>) -> Result<(), String> {
        if self.data.test_process.is_some() {
            return Err("Já há um teste em andamento.".into());
        }
        let onnx = self.trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        if !pyenv::python_exe().is_file() {
            return Err("Prepare o ambiente de treino antes (Ambiente, na barra lateral).".into());
        }
        if images.is_empty() {
            return Ok(());
        }
        let job_path = self.data.project.dir().join("test_job.json");
        let mut job = json!({
            "onnx": onnx,
            "images": images.iter().map(|(p, _, _)| p.display().to_string()).collect::<Vec<_>>(),
            "threshold": self.nbLimiar.value(ui),
        });
        // Também as cópias: cada imagem em cada receita da aba Cópias, gravadas numa pasta do
        // projeto (a prévia mostra o arquivo da cópia, com as caixas no lugar).
        if self.chkTesteGiro.checked(ui) {
            if self.data.project.copies.active().is_empty() {
                return Err("Não há cópias para testar: monte as receitas na aba Cópias.".into());
            }
            // Uma pasta por rodada: a imagem da prévia não confunde um arquivo novo com o de antes.
            let parent = self.data.project.dir().join("test_copies");
            let _ = std::fs::remove_dir_all(&parent);
            let _ = std::fs::remove_dir_all(self.data.project.dir().join("test_rotated"));
            let variants = parent.join(store::now().to_string());
            job["copies"] = self.copies_job();
            job["variants_dir"] = json!(variants);
        }
        std::fs::write(&job_path, job.to_string()).map_err(|e| format!("Não foi possível gravar o teste: {e}"))?;
        crate::trainer::install()?;
        let mut cmd = pyenv::python();
        cmd.args(["-m", crate::trainer::PACKAGE, "predict", "--job"]).arg(&job_path);
        let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
        self.data.test_process = Some(process);
        self.data.tested = images
            .into_iter()
            .map(|(path, expected, size)| Tested::new(path, expected, size))
            .collect();
        self.data.test_error = None;
        self.btnEscolherTeste.set_enabled(ui, false);
        self.btnTestarAmostra.set_enabled(ui, false);
        self.lblTeste.set_text(ui, "Carregando o modelo...");
        self.preview_test(ui, None);
        self.render_tests(ui);
        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FrmProjeto, ui| f.on_test_output(ui, batch));
            });
        });
        Ok(())
    }

    fn on_test_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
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
                    self.data.test_error = Some(message);
                }
                Output::Exit(_) => {
                    self.data.test_process = None;
                    self.btnEscolherTeste.set_enabled(ui, true);
                    self.btnTestarAmostra.set_enabled(ui, true);
                    if self.data.test_error.is_none() {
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
            self.render_tests(ui);
        }
    }

    /// A grade dos testes (só com a aba à vista).
    fn render_tests(&mut self, ui: &mut Ui) {
        if self.tcProjeto.tab_index(ui) != TAB_TEST && !self.data.tested.is_empty() {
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
        self.data.test_cards = gallery::fill_grid(ui, self.form.id, self.flowTeste, self.sbTeste.id, &thumbs, move |ui, i| {
            ui.with_form(form, move |f: &mut FrmProjeto, ui| f.preview_test(ui, Some(i)));
        });
        gallery::mark_selected(ui, &self.data.test_cards, self.data.test_selected);
    }

    fn preview_test(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.test_selected = index;
        gallery::mark_selected(ui, &self.data.test_cards, index);
        let Some(t) = index.and_then(|i| self.data.tested.get(i).cloned()) else {
            self.lblPreviaTeste.set_text(ui, "Clique numa imagem");
            self.lblPreviaTesteDetalhe.set_text(ui, "");
            self.imgPreviaTeste.set_visible(ui, false);
            gallery::draw_boxes(ui, self.lyPreviaTeste.id, self.imgPreviaTeste.id, (0.0, 0.0), None, &[]);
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
        if self.data.project.task == Task::Detection {
            lines.push(if t.boxes.is_empty() { no_boxes_label(&t) } else { gallery::boxes_label(&t.boxes) });
        }
        self.lblPreviaTesteDetalhe.set_text(ui, lines.join("\n"));
        let size = t.size.or_else(|| gallery::image_size(&t.path));
        self.show_preview(ui, self.lyPreviaTeste.id, self.imgPreviaTeste, &t.path, size, &t.boxes);
    }

    fn show_onnx(&mut self, ui: &mut Ui, path: &str, summary: &str) {
        let extra = if summary.is_empty() { String::new() } else { format!("\n{summary}") };
        self.lblOnnx.set_text(ui, format!("{path}{extra}\n\nAo lado: o .json com as classes e o pré-processamento."));
        self.btnAbrirPasta.set_enabled(ui, true);
    }

    /// Limpa o gráfico, o log e a barra para um treino novo.
    fn clear_run(&mut self, ui: &mut Ui) {
        let n = curves(self.data.project.task).len();
        self.data.epochs.clear();
        self.data.values = vec![Vec::new(); n];
        self.data.seen = vec![false; n];
        self.data.log.clear();
        self.data.finished = false;
        self.data.stopping = false;
        self.data.speed = None;
        self.chtMetricas.set_series(ui, &[]);
        self.chtMetricas.set_labels(ui, &Vec::<String>::new());
        self.memLog.set_text(ui, "");
        self.pbTreino.set_value(ui, 0.0);
    }

    /// Confere os dados numa thread (pastas grandes demoram).
    fn rescan(&mut self, ui: &mut Ui) {
        self.lblTipo.set_text(ui, format!("{} · verificando os dados... · {}", self.data.project.task.label(), self.data.source_line));
        self.lblTipo.set_hint(ui, "");
        self.lblDadosProj.set_text(ui, "Verificando os dados...");
        self.data.data_ok = false;
        self.update_buttons(ui);
        let project = self.data.project.clone();
        let form = self.form.id;
        ui.background(form, move || scan::scan(&project), move |ui, summary| {
            ui.with_form(form, move |f: &mut FrmProjeto, ui| f.scanned(ui, summary));
        });
    }

    /// O resumo dos dados vai ao lado da pasta: a primeira linha (ou, com problema, o problema
    /// inteiro numa linha); o resumo completo (as categorias) fica na dica.
    fn scanned(&mut self, ui: &mut Ui, summary: scan::Summary) {
        let short = if summary.ok {
            summary.text.lines().next().unwrap_or_default().to_string()
        } else {
            let text: Vec<&str> = summary.text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            format!("⚠ {}", text.join(" "))
        };
        // O resumo antes da pasta: um caminho comprido corta o fim da linha, e não o resumo.
        self.lblTipo.set_text(ui, format!("{} · {short} · {}", self.data.project.task.label(), self.data.source_line));
        self.lblTipo.set_hint(ui, summary.text.clone());
        let mark = if summary.ok { "" } else { "⚠ " };
        self.lblDadosProj.set_text(ui, format!("{mark}Os dados: {}", summary.text));
        if !summary.ok {
            let _ = message_dlg(ui, &format!("Os dados do projeto têm um problema:\n\n{}", summary.text), DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
        }
        self.data.data_ok = summary.ok;
        self.update_buttons(ui);
    }

    fn update_buttons(&mut self, ui: &mut Ui) {
        let running = self.data.process.is_some();
        self.btnTreinar.set_enabled(ui, !running && self.data.data_ok);
        self.btnParar.set_enabled(ui, running);
        self.btnVerificar.set_enabled(ui, !running);
        self.btnSalvarProjeto.set_enabled(ui, !running);
        self.btnExcluir.set_enabled(ui, !running);
        self.gbTreino.set_enabled(ui, !running);
        self.update_copy_buttons(ui);
    }

    /// O que está na tela vira as opções de treino do projeto.
    fn read_settings(&self, ui: &Ui) -> store::TrainSettings {
        let models = store::models(self.data.project.task);
        let model = usize::try_from(self.cbModelo.item_index(ui)).ok().and_then(|i| models.get(i)).unwrap_or(&models[0]);
        let device = usize::try_from(self.cbDispositivo.item_index(ui)).ok().and_then(|i| store::DEVICES.get(i)).unwrap_or(&"auto");
        store::TrainSettings {
            model: model.key.to_string(),
            epochs: self.nbEpocas.value(ui).round().max(1.0) as u32,
            batch_size: self.nbLote.value(ui).round().max(1.0) as u32,
            lr: self.nbTaxa.value(ui).max(1e-7),
            device: device.to_string(),
            auto: self.cbDesempenho.item_index(ui) != 1,
            workers: self.nbProcessos.value(ui).round().max(0.0) as u32,
            cache: usize::try_from(self.cbMemoria.item_index(ui))
                .ok()
                .and_then(|i| store::CACHES.get(i))
                .unwrap_or(&"auto")
                .to_string(),
            default_augment: self.chkVariacaoPadrao.checked(ui),
        }
    }

    /// As receitas que mudam alguma coisa, no formato do job (veja `augment.py`).
    fn copies_job(&self) -> Value {
        json!(self.data.project.copies.active())
    }

    /// O job.json que o worker lê (veja `trainer/lerdo_trainer`).
    fn job(&self, run_dir: &std::path::Path) -> Value {
        let p = &self.data.project;
        let t = &p.train;
        let data = match p.task {
            Task::Classification => json!({ "dir": p.data.dir, "val_fraction": 0.2 }),
            Task::Detection => match p.data.format {
                store::AnnFormat::Yolo => json!({
                    "format": "yolo", "images": p.data.images, "labels": p.data.labels,
                    "classes": p.data.classes, "val_fraction": 0.2,
                }),
                store::AnnFormat::Coco => json!({
                    "format": "coco", "images": p.data.images, "annotations": p.data.annotations,
                    "val_fraction": 0.2,
                }),
            },
        };
        // No automático o worker escolhe (0 e `auto`).
        let (batch, workers, cache) = if t.auto { (0, 0, "auto") } else { (t.batch_size, t.workers, t.cache.as_str()) };
        let train = match p.task {
            Task::Classification => json!({
                "model": t.model, "epochs": t.epochs, "batch_size": batch, "lr": t.lr,
                "device": t.device, "workers": workers, "cache": cache,
                "default_augment": t.default_augment,
            }),
            // O RF-DETR soma 4 lotes antes de cada passo: o lote efetivo fica 4x maior.
            Task::Detection => json!({
                "size": t.model, "epochs": t.epochs, "batch_size": batch, "grad_accum_steps": 4,
                "lr": t.lr, "device": t.device, "workers": workers,
                "default_augment": t.default_augment,
            }),
        };
        json!({
            "task": p.task.key(),
            "out_dir": run_dir,
            "onnx_path": p.onnx_path(),
            "data": data,
            "train": train,
            "base_models": store::base_models_dir(),
            "copies": if p.copies.enabled { self.copies_job() } else { Value::Null },
        })
    }

    fn start(&mut self, ui: &mut Ui) -> Result<(), String> {
        if !pyenv::status().is_some_and(|s| s.ready) || !pyenv::python_exe().is_file() {
            return Err("Prepare o ambiente de treino antes (botão Ambiente, na tela principal).".into());
        }
        if running_project().is_some() {
            return Err("Já há um treino em andamento.".into());
        }
        self.data.project.train = self.read_settings(ui);
        let started = store::now();
        let run_dir: PathBuf = self.data.project.dir().join("runs").join(started.to_string());
        std::fs::create_dir_all(&run_dir).map_err(|e| format!("Não foi possível criar {}: {e}", run_dir.display()))?;
        let job_path = run_dir.join("job.json");
        let job = serde_json::to_string_pretty(&self.job(&run_dir)).map_err(|e| e.to_string())?;
        std::fs::write(&job_path, job).map_err(|e| format!("Não foi possível gravar o job: {e}"))?;
        crate::trainer::install()?;

        let mut cmd = pyenv::python();
        cmd.args(["-m", crate::trainer::PACKAGE, "train", "--job"]).arg(&job_path).current_dir(&run_dir);
        let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;

        self.data.project.last_run = Some(LastRun { started, status: "running".into(), ..Default::default() });
        self.data.project.save()?;
        RUNNING.with(|r| *r.borrow_mut() = Some(self.data.project.id.clone()));
        self.data.process = Some(process);
        self.clear_run(ui);
        self.data.run_dir = Some(run_dir);
        self.lblEtapa.set_text(ui, "Iniciando o Python...");
        self.update_buttons(ui);
        self.notify_owner(ui);

        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FrmProjeto, ui| f.on_output(ui, batch));
            });
        });
        Ok(())
    }

    // ---- O que o servidor MCP pede (pela janela principal) ----

    /// Começa o treino do projeto aberto, como o botão Treinar.
    pub fn agent_start(&mut self, ui: &mut Ui) -> Result<Value, String> {
        if !self.data.data_ok && self.data.listing.is_none() {
            // A conferência dos dados roda numa thread: aqui confere já, para não treinar dados quebrados.
            let summary = scan::scan(&self.data.project);
            if !summary.ok {
                return Err(format!("Os dados do projeto têm um problema:\n{}", summary.text));
            }
        }
        self.start(ui)?;
        let started = self.data.project.last_run.as_ref().map_or(0, |r| r.started);
        Ok(json!({ "started": started, "run_dir": self.data.run_dir }))
    }

    /// Para o treino em andamento, como o botão Parar.
    pub fn agent_stop(&mut self, ui: &mut Ui) -> Result<Value, String> {
        let process = self.data.process.clone().ok_or("Nenhum treino em andamento.")?;
        self.data.stopping = true;
        self.lblEtapa.set_text(ui, "Parando...");
        process.kill();
        Ok(json!({ "stopped": self.data.project.name }))
    }

    /// A etapa, a barra e o fim do log, se o projeto `id` é o aberto.
    pub fn agent_progress(&self, ui: &Ui, id: &str) -> Value {
        if self.data.project.id != id {
            return Value::Null;
        }
        let tail: Vec<&String> = self.data.log.iter().rev().take(30).collect();
        json!({
            "running": self.data.process.is_some(),
            "stage": self.lblEtapa.text(ui),
            "progress": self.pbTreino.value(ui),
            "log_tail": tail.into_iter().rev().collect::<Vec<_>>(),
        })
    }

    fn notify_owner(&mut self, ui: &mut Ui) {
        if let Some(owner) = self.data.owner {
            ui.with_form(owner, |f: &mut FrmPrincipal, ui| f.refresh(ui));
        }
    }

    fn push_log(&mut self, line: String) {
        self.data.log.push_back(line);
        while self.data.log.len() > LOG_LINES {
            self.data.log.pop_front();
        }
    }

    fn on_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
        let mut log_changed = false;
        for out in batch {
            match out {
                Output::Line(line) => {
                    self.push_log(line);
                    log_changed = true;
                }
                Output::Event(event) => {
                    self.on_event(ui, &event);
                    log_changed = true;
                }
                Output::Exit(code) => {
                    self.on_exit(ui, code);
                    log_changed = true;
                }
            }
        }
        if log_changed {
            let text: Vec<&str> = self.data.log.iter().map(String::as_str).collect();
            self.memLog.set_text(ui, text.join("\n"));
            // O fim do log à vista: o `go_to_line` rola mesmo sem o foco (o `caret_line` não rola).
            let last = self.data.log.len().saturating_sub(1);
            if let Some(memo) = ui.get_mut::<aylis::prelude::Memo>(self.memLog.id) {
                memo.go_to_line(last);
            }
        }
    }

    fn on_event(&mut self, ui: &mut Ui, v: &Value) {
        match v.get("type").and_then(Value::as_str).unwrap_or_default() {
            "stage" => {
                let message = text(v, "message");
                self.push_log(format!("== {message}"));
                self.lblEtapa.set_text(ui, message);
                if text(v, "stage") == "export" {
                    self.pbTreino.set_value(ui, 0.97);
                }
            }
            "dataset" => {
                let classes = v.get("classes").and_then(Value::as_array).map_or(0, Vec::len);
                self.push_log(format!(
                    "Dados: {classes} classes, {} imagens para treinar e {} para validar.",
                    v.get("train").and_then(Value::as_u64).unwrap_or(0),
                    v.get("val").and_then(Value::as_u64).unwrap_or(0)
                ));
            }
            "progress" => {
                let (epoch, epochs) = (num(v, "epoch").unwrap_or(1.0), num(v, "epochs").unwrap_or(1.0).max(1.0));
                let (step, steps) = (num(v, "step").unwrap_or(0.0), num(v, "steps").unwrap_or(1.0).max(1.0));
                self.pbTreino.set_value(ui, ((epoch - 1.0 + step / steps) / epochs * 0.95).clamp(0.0, 0.95));
                let loss = num(v, "loss").map_or(String::new(), |l| format!(" · perda {}", store::decimal(l, 4)));
                self.lblEtapa.set_text(ui, format!("Época {epoch}/{epochs} · passo {step}/{steps}{loss}"));
            }
            "metric" => {
                self.on_metric(ui, v);
                if let Some(dir) = &self.data.run_dir {
                    use std::io::Write;
                    let file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(METRICS_FILE));
                    if let Ok(mut file) = file {
                        let _ = writeln!(file, "{v}");
                    }
                }
            }
            "done" => {
                self.data.finished = true;
                let onnx = text(v, "onnx");
                let summary = match self.data.project.task {
                    Task::Classification => num(v, "val_acc").map(|a| format!("acurácia {}%", store::decimal(a * 100.0, 1))),
                    Task::Detection => {
                        let best = self.best("map50");
                        best.map(|m| format!("mAP50 {}", store::decimal(m, 3)))
                    }
                }
                .unwrap_or_default();
                // A velocidade medida no fim (vazia se não deu para medir) entra no resumo.
                let speed = v.get("speed").filter(|s| s.get("avg_ms").is_some()).cloned();
                let summary = match speed.as_ref().and_then(|s| num(s, "avg_ms")) {
                    Some(ms) if summary.is_empty() => format!("{} por imagem", ms_text(ms)),
                    Some(ms) => format!("{summary} · {} por imagem", ms_text(ms)),
                    None => summary,
                };
                self.data.speed = speed;
                self.pbTreino.set_value(ui, 1.0);
                self.lblEtapa.set_text(ui, "Pronto: o ONNX foi gerado.");
                self.show_onnx(ui, &onnx, &summary);
                // O treino terminou, mas o modelo não aprendeu (acurácia no nível do chute).
                let warning = text(v, "warning");
                if !warning.is_empty() {
                    self.lblEtapa.set_text(ui, "Pronto, mas o modelo não aprendeu: veja o aviso.");
                    self.push_log(format!("== Aviso: {warning}"));
                    let _ = message_dlg(ui, &warning, DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
                }
                if let Some(run) = self.data.project.last_run.as_mut() {
                    run.status = "done".into();
                    run.onnx = onnx;
                    run.summary = summary;
                }
            }
            "error" => {
                self.data.finished = true;
                let message = text(v, "message");
                for line in text(v, "detail").lines() {
                    self.push_log(line.to_string());
                }
                self.lblEtapa.set_text(ui, format!("Falhou: {message}"));
                if let Some(run) = self.data.project.last_run.as_mut() {
                    run.status = if self.data.stopping { "stopped".into() } else { "failed".into() };
                }
                if !self.data.stopping {
                    let _ = message_dlg(ui, &format!("O treino falhou.\n\n{message}"), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
                }
            }
            _ => {}
        }
    }

    fn best(&self, key: &str) -> Option<f64> {
        let i = curves(self.data.project.task).iter().position(|c| c.key == key)?;
        if !self.data.seen.get(i).copied().unwrap_or(false) {
            return None;
        }
        self.data.values[i].iter().copied().fold(None, |best, v| Some(best.map_or(v, |b: f64| b.max(v))))
    }

    /// Fim de uma época: uma coluna nova no gráfico.
    fn on_metric(&mut self, ui: &mut Ui, v: &Value) {
        let (epoch, epochs) = (num(v, "epoch").unwrap_or(0.0), num(v, "epochs").unwrap_or(1.0).max(1.0));
        self.data.epochs.push(format!("{epoch}"));
        let defs = curves(self.data.project.task);
        let mut parts = Vec::new();
        for (i, curve) in defs.iter().enumerate() {
            let value = num(v, curve.key);
            if let Some(x) = value {
                self.data.seen[i] = true;
                // No log, sem a seta do sentido (ela é para a legenda do gráfico).
                // Só a inicial vai a minúscula ("Perda" → "perda"), e não numa sigla ("mAP").
                let label = curve.label.trim_end_matches(['↓', '↑']).trim_end();
                let mut chars = label.chars();
                let name = match (chars.next(), chars.next()) {
                    (Some(first), Some(second)) if second.is_lowercase() => {
                        format!("{}{}", first.to_lowercase(), &label[first.len_utf8()..])
                    }
                    _ => label.to_string(),
                };
                parts.push(format!("{name} {}", store::decimal(x, 4)));
            }
            // Sem o valor nesta época: repete o anterior, para as curvas ficarem do mesmo tamanho.
            let fill = value.or_else(|| self.data.values[i].last().copied()).unwrap_or(0.0);
            self.data.values[i].push(fill);
        }
        let series: Vec<ChartSeries> = defs
            .iter()
            .enumerate()
            .filter(|(i, _)| self.data.seen[*i])
            .map(|(i, c)| ChartSeries {
                name: c.label.to_string(),
                values: self.data.values[i].clone(),
                right_axis: c.right,
                ..Default::default()
            })
            .collect();
        self.chtMetricas.set_labels(ui, &self.data.epochs);
        self.chtMetricas.set_series(ui, &series);
        self.pbTreino.set_value(ui, (epoch / epochs * 0.95).clamp(0.0, 0.95));
        self.lblEtapa.set_text(ui, format!("Época {epoch}/{epochs} concluída"));
        self.push_log(format!("Época {epoch}/{epochs}: {}", parts.join(" · ")));
    }

    /// O processo terminou: grava como foi e libera a tela.
    fn on_exit(&mut self, ui: &mut Ui, code: Option<i32>) {
        self.data.process = None;
        RUNNING.with(|r| *r.borrow_mut() = None);
        if !self.data.finished {
            let (status, message) = if self.data.stopping {
                ("stopped", "Treino parado.".to_string())
            } else {
                ("failed", format!("O Python terminou sem concluir (código {}).", code.map_or("?".into(), |c| c.to_string())))
            };
            self.lblEtapa.set_text(ui, message.clone());
            self.push_log(format!("== {message}"));
            if let Some(run) = self.data.project.last_run.as_mut() {
                run.status = status.into();
            }
        }
        if let Err(e) = self.data.project.save() {
            self.push_log(e);
        }
        if let Some(run) = &self.data.project.last_run {
            runs::write_end(&self.data.project, run.started, &run.status, self.data.speed.take());
        }
        self.update_buttons(ui);
        self.notify_owner(ui);
        if self.tcProjeto.tab_index(ui) == TAB_COMPARE {
            self.load_comparison(ui);
        }
    }

    // ---- A comparação entre treinos ----

    /// Lê os treinos do projeto e refaz a tabela e o gráfico.
    fn load_comparison(&mut self, ui: &mut Ui) {
        let task = self.data.project.task;
        let metrics = runs::metrics(task);
        let labels: Vec<&str> = metrics.iter().map(|m| m.label).collect();
        let keep = self.cbMetricaComp.item_index(ui).clamp(0, metrics.len() as i64 - 1);
        self.cbMetricaComp.set_items(ui, &labels);
        self.cbMetricaComp.set_item_index(ui, keep);

        self.data.compare_runs = runs::list(&self.data.project);
        let headline = &metrics[0];
        let loss_key = if task == Task::Classification { "val_loss" } else { "train_loss" };
        // O melhor resultado entre os treinos (marcado na situação); no empate, a menor perda final.
        let best_number = self
            .data
            .compare_runs
            .iter()
            .filter_map(|r| r.best(headline).map(|(v, _)| (v, r.last(loss_key).unwrap_or(f64::MAX), r.number)))
            .fold(None, |best: Option<(f64, f64, usize)>, (v, loss, n)| match best {
                Some((b, bl, _)) if b > v || (b == v && bl <= loss) => best,
                _ => Some((v, loss, n)),
            })
            .map(|(_, _, n)| n);
        // Do mais novo ao mais velho: o treino que acabou de rodar fica em cima.
        let rows: Vec<Value> = self
            .data
            .compare_runs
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
                    "lote": r.batch,
                    "taxa": runs::short_number(r.lr),
                    // Em %, com uma casa (acurácia e mAP vão de 0 a 1); número, para ordenar certo.
                    "resultado": best.map(|(v, _)| (v * 1000.0).round() / 10.0),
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
        let what = if task == Task::Classification { "a melhor acurácia na validação, em %" } else { "o melhor mAP 50-95, em %" };
        self.lblComparar.set_text(
            ui,
            format!(
                "{count} treinos. Resultado: {what} (maior é melhor). O gráfico mostra os {} mais recentes; escolha uma linha para destacar a curva dela.",
                COMPARE_CURVES.min(count)
            ),
        );
        self.data.compare_selected = None;
        self.render_comparison(ui);
    }

    /// O gráfico: uma curva por treino (os mais recentes), na métrica escolhida.
    fn render_comparison(&mut self, ui: &mut Ui) {
        let metrics = runs::metrics(self.data.project.task);
        let metric = usize::try_from(self.cbMetricaComp.item_index(ui)).ok().and_then(|i| metrics.get(i)).unwrap_or(&metrics[0]);
        let shown: Vec<&runs::Run> = self.data.compare_runs.iter().rev().filter(|r| !r.metrics.is_empty()).take(COMPARE_CURVES).collect();
        let longest = shown.iter().map(|r| r.metrics.len()).max().unwrap_or(0);
        let labels: Vec<String> = (1..=longest).map(|e| e.to_string()).collect();
        let series: Vec<ChartSeries> = shown
            .iter()
            .rev()
            .map(|r| {
                // Sem o valor numa época: repete o anterior (as curvas do mesmo tamanho).
                let mut last = None;
                let values = r
                    .values(metric.key)
                    .into_iter()
                    .map(|v| {
                        last = v.or(last);
                        last.unwrap_or(0.0)
                    })
                    .collect();
                let highlighted = self.data.compare_selected == Some(r.number);
                ChartSeries {
                    name: r.title(),
                    values,
                    width: Some(if highlighted { 4.0 } else { 1.5 }),
                    ..Default::default()
                }
            })
            .collect();
        self.chtComparar.set_title(ui, format!("{} por época", metric.label));
        self.chtComparar.set_labels(ui, &labels);
        self.chtComparar.set_series(ui, &series);
    }

    /// `on_close_query`: `Err(mensagem)` recusa (o `?` repassa).
    pub fn form_close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (ui, sender, args);
        if self.data.process.is_some() {
            return Err("O treino está em andamento: pare antes de fechar a janela.".into());
        }
        Ok(())
    }

    pub fn btnVerificar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.rescan(ui);
    }

    pub fn btnParar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(process) = &self.data.process {
            self.data.stopping = true;
            self.lblEtapa.set_text(ui, "Parando...");
            process.kill();
        }
    }

    pub fn btnTreinar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.start(ui)
    }

    pub fn btnAbrirPasta_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = (ui, sender);
        // A pasta do ONNX do último treino (a pasta escolhida pode ter mudado depois dele).
        let last = self.trained_onnx().and_then(|p| p.parent().map(PathBuf::from));
        let dir = last.unwrap_or_else(|| self.data.project.onnx_dir());
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(dir);
        let _ = cmd.spawn();
    }

    /// Outra aba: a galeria e os testes se arrumam na largura de agora.
    pub fn tcProjeto_change(&mut self, ui: &mut Ui, sender: crate::generated::TabControl, value: i64) {
        let _ = sender;
        match value {
            TAB_COPIES if self.data.copy_stale => self.refresh_copy_preview(ui),
            TAB_GALLERY => self.render_gallery(ui),
            TAB_TEST => self.render_tests(ui),
            TAB_COMPARE => self.load_comparison(ui),
            _ => {}
        }
    }

    pub fn cbFiltro_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.apply_filter(ui);
    }

    pub fn pgGaleria_change(&mut self, ui: &mut Ui, sender: crate::generated::Pagination, value: i64) {
        let _ = sender;
        self.data.gallery_page = usize::try_from(value - 1).unwrap_or(0);
        self.render_gallery(ui);
        self.sbGaleria.set_scroll_position(ui, 0.0);
    }

    pub fn btnEscolherTeste_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.trained_onnx().ok_or("Treine o projeto antes de testar: ainda não há um ONNX.")?;
        self.dlgTeste.execute(ui);
        Ok(())
    }

    /// Sorteia imagens do próprio projeto: na classificação, mostra se o modelo acertou.
    pub fn btnTestarAmostra_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let listing = self.data.listing.clone().ok_or("As imagens do projeto ainda estão sendo lidas.")?;
        let mut order: Vec<usize> = (0..listing.samples.len()).collect();
        // Embaralha (xorshift com a hora de semente): uma amostra diferente a cada clique.
        let mut seed = store::now() | 1;
        for i in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(i, (seed % (i as u64 + 1)) as usize);
        }
        let classification = self.data.project.task == Task::Classification;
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

    pub fn cbMetricaComp_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.render_comparison(ui);
    }

    /// Outra linha na tabela: a curva desse treino fica em destaque.
    pub fn cdsTreinos_after_scroll(&mut self, ui: &mut Ui, sender: crate::generated::ClientDataSet) {
        let number = view(ui, sender.id).value("numero").ok().and_then(|v| v.as_i64()).and_then(|n| usize::try_from(n).ok());
        if number != self.data.compare_selected {
            self.data.compare_selected = number;
            self.render_comparison(ui);
        }
    }

    pub fn btnExcluir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let project = self.data.project.clone();
        if let Some(owner) = self.data.owner {
            ui.with_form(owner, move |f: &mut FrmPrincipal, ui| f.delete_project(ui, project));
        }
    }

    // ---- As cópias com filtros (aba Cópias) ----

    /// A aba Cópias de um projeto recém-aberto: a lista, a primeira receita e a prévia de novo.
    fn reset_copies(&mut self, ui: &mut Ui) {
        if let Some(process) = self.data.copy_process.take() {
            process.kill();
        }
        self.data.copy_run += 1;
        self.data.copy_dirty = false;
        self.data.copy_pick = 0;
        self.data.copy_sample = None;
        self.data.copy_results.clear();
        self.data.copy_loading = true;
        self.chkCopias.set_checked(ui, self.data.project.copies.enabled);
        self.data.copy_loading = false;
        let first = (!self.data.project.copies.recipes.is_empty()).then_some(0);
        self.fill_copy_list(ui, first);
        self.lblPreviaCopias.set_text(ui, "Prévia");
        self.lblPreviaCopiasInfo.set_text(ui, "Lendo as imagens do projeto...");
        let old = ui.children(self.flowPreviaCopias.id).to_vec();
        ui.free_many(&old);
        self.data.copy_cards.clear();
        self.data.copy_card_recipes.clear();
        self.data.copy_stale = true;
    }

    /// O texto das linhas da lista e o resumo, sem mexer no editor (que pode estar sendo usado).
    fn refresh_copy_items(&mut self, ui: &mut Ui) {
        let items: Vec<ListViewItem> = self
            .data
            .project
            .copies
            .recipes
            .iter()
            .enumerate()
            .map(|(i, r)| ListViewItem {
                title: format!("Cópia {}", i + 1),
                detail: if r.is_active() { r.label() } else { "sem filtro (fica fora do treino)".into() },
            })
            .collect();
        self.data.copy_loading = true;
        self.lvCopias.set_items(ui, &items);
        self.lvCopias.set_item_index(ui, self.data.copy_selected.map_or(-1, |i| i as i64));
        self.data.copy_loading = false;
        self.update_copy_summary(ui);
    }

    /// Refaz a lista e põe a receita `selected` no editor.
    fn fill_copy_list(&mut self, ui: &mut Ui, selected: Option<usize>) {
        self.data.copy_selected = selected;
        self.refresh_copy_items(ui);
        self.show_copy(ui, selected);
    }

    fn update_copy_summary(&mut self, ui: &mut Ui) {
        let copies = &self.data.project.copies;
        let n = copies.active().len();
        let text = match (n, copies.enabled) {
            (0, _) => "Nenhuma cópia ainda: clique em Nova cópia e escolha os filtros dela.".to_string(),
            (n, true) => format!(
                "Cada imagem de treino vira {}: a original e {}. A validação fica com as imagens como são.",
                n + 1,
                plural(n, "cópia", "cópias")
            ),
            (n, false) => format!("{} montada(s), mas fora do treino: marque \"Gerar estas cópias no treino\".", plural(n, "cópia", "cópias")),
        };
        self.lblCopias.set_text(ui, text);
    }

    fn update_copy_buttons(&mut self, ui: &mut Ui) {
        let running = self.data.process.is_some();
        let has = self.data.copy_selected.is_some();
        self.chkCopias.set_enabled(ui, !running);
        self.btnNovaCopia.set_enabled(ui, !running);
        self.btnDuplicarCopia.set_enabled(ui, !running && has);
        self.btnRemoverCopia.set_enabled(ui, !running && has);
        self.pnlFiltros.set_enabled(ui, !running && has);
    }

    /// Põe a receita `index` no editor (sem gravar: os `on_change` esperam o `copy_loading`).
    fn show_copy(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.copy_selected = index;
        let recipe = index.and_then(|i| self.data.project.copies.recipes.get(i).cloned()).unwrap_or_default();
        self.data.copy_loading = true;
        self.lblCopiaSel.set_text(ui, index.map_or_else(|| "Nenhuma cópia escolhida".to_string(), |i| format!("Cópia {}", i + 1)));
        self.nbRecorteMin.set_value(ui, recipe.crop_min);
        self.nbRecorteMax.set_value(ui, recipe.crop_max);
        let anchor = store::CROP_ANCHORS.iter().position(|(key, _)| *key == recipe.crop_anchor).unwrap_or(0);
        self.cbRecorteDe.set_item_index(ui, anchor as i64);
        self.cbRecorteProp.set_item_index(ui, i64::from(recipe.crop_aspect == "manter"));
        self.nbGirar.set_value(ui, recipe.rotate);
        self.edtCantos.set_text(ui, store::color_text(&recipe.fill));
        let flip = store::FLIPS.iter().position(|(key, _)| *key == recipe.flip).unwrap_or(0);
        self.cbEspelhar.set_item_index(ui, flip as i64);
        self.nbBrilho.set_value(ui, recipe.brightness);
        self.nbContraste.set_value(ui, recipe.contrast);
        self.nbSaturacao.set_value(ui, recipe.saturation);
        self.nbMatiz.set_value(ui, recipe.hue);
        self.nbGama.set_value(ui, recipe.gamma);
        self.chkPretoBranco.set_checked(ui, recipe.gray);
        self.nbDesfoque.set_value(ui, recipe.blur);
        self.nbNitidez.set_value(ui, recipe.sharpen);
        self.nbRuido.set_value(ui, recipe.noise);
        self.nbJpeg.set_value(ui, f64::from(recipe.jpeg));
        self.data.copy_loading = false;
        self.update_copy_buttons(ui);
        self.mark_copy_card(ui);
    }

    /// A receita escolhida também escolhida na lista e no editor (o clique num cartão da prévia).
    fn select_copy(&mut self, ui: &mut Ui, index: usize) {
        self.data.copy_loading = true;
        self.lvCopias.set_item_index(ui, index as i64);
        self.data.copy_loading = false;
        self.show_copy(ui, Some(index));
    }

    fn mark_copy_card(&mut self, ui: &mut Ui) {
        let selected = self.data.copy_selected;
        let card = self.data.copy_card_recipes.iter().position(|r| r.is_some() && *r == selected);
        gallery::mark_selected(ui, &self.data.copy_cards, card);
    }

    /// O editor mudou: a receita escolhida passa a ser o que está nele. Uma cor ainda pela
    /// metade (no meio da digitação) fica com a de antes até ficar válida.
    fn copy_edited(&mut self, ui: &mut Ui) {
        if self.data.copy_loading {
            return;
        }
        let Some(index) = self.data.copy_selected else { return };
        let Some(old) = self.data.project.copies.recipes.get(index).cloned() else { return };
        let flip = usize::try_from(self.cbEspelhar.item_index(ui)).ok().and_then(|i| store::FLIPS.get(i)).map_or("none", |(key, _)| *key);
        let anchor = usize::try_from(self.cbRecorteDe.item_index(ui)).ok().and_then(|i| store::CROP_ANCHORS.get(i));
        let recipe = store::Recipe {
            crop_min: self.nbRecorteMin.value(ui).clamp(10.0, 100.0),
            crop_max: self.nbRecorteMax.value(ui).clamp(10.0, 100.0),
            crop_anchor: anchor.map_or("aleatorio", |(key, _)| *key).to_string(),
            crop_aspect: if self.cbRecorteProp.item_index(ui) == 1 { "manter" } else { "livre" }.to_string(),
            rotate: self.nbGirar.value(ui),
            fill: store::parse_color(&self.edtCantos.text(ui)).unwrap_or_else(|_| old.fill.clone()),
            flip: flip.to_string(),
            brightness: self.nbBrilho.value(ui),
            contrast: self.nbContraste.value(ui),
            saturation: self.nbSaturacao.value(ui),
            hue: self.nbMatiz.value(ui),
            gamma: self.nbGama.value(ui),
            gray: self.chkPretoBranco.checked(ui),
            blur: self.nbDesfoque.value(ui),
            sharpen: self.nbNitidez.value(ui),
            noise: self.nbRuido.value(ui),
            jpeg: self.nbJpeg.value(ui).round().clamp(0.0, 100.0) as u32,
        };
        if recipe == old {
            return;
        }
        self.data.project.copies.recipes[index] = recipe;
        self.save_copies(ui);
        self.refresh_copy_items(ui);
        self.refresh_copy_preview(ui);
    }

    fn save_copies(&mut self, ui: &mut Ui) {
        if let Err(e) = self.data.project.save() {
            let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
        }
    }

    /// A lista mudou (uma receita a mais ou a menos): grava, refaz a lista e a prévia.
    fn copies_changed(&mut self, ui: &mut Ui, selected: Option<usize>) {
        self.save_copies(ui);
        self.fill_copy_list(ui, selected);
        self.refresh_copy_preview(ui);
    }

    /// Refaz a prévia: uma imagem do projeto passada por cada receita da lista, pelo mesmo
    /// código do treino (`augment.py`). Uma prévia por vez: o que muda no meio espera ela.
    fn refresh_copy_preview(&mut self, ui: &mut Ui) {
        if self.tcProjeto.tab_index(ui) != TAB_COPIES {
            self.data.copy_stale = true;
            return;
        }
        if self.data.copy_process.is_some() {
            self.data.copy_dirty = true;
            return;
        }
        self.data.copy_stale = false;
        self.data.copy_dirty = false;
        let Some(listing) = self.data.listing.clone() else {
            // O `gallery_loaded` chama de novo quando as imagens chegarem.
            self.lblPreviaCopiasInfo.set_text(ui, "Lendo as imagens do projeto...");
            self.data.copy_stale = true;
            return;
        };
        if listing.samples.is_empty() {
            self.lblPreviaCopiasInfo.set_text(ui, "O projeto não tem imagens.");
            return;
        }
        let sample = listing.samples[self.data.copy_pick % listing.samples.len()].clone();
        let recipes = self.data.project.copies.recipes.clone();
        self.lblPreviaCopias.set_text(ui, format!("Prévia: {}", file_name(&sample.path)));
        // As cópias de antes ficam à vista até as novas chegarem (a grade não pisca): na mesma
        // imagem, pela posição quando a lista tem o mesmo tamanho (uma receita editada) e, senão,
        // pela receita igual (uma linha a mais ou a menos desloca as outras).
        let same_image = self.data.copy_sample.as_ref().is_some_and(|s| s.path == sample.path);
        let old = std::mem::take(&mut self.data.copy_results);
        self.data.copy_results = if !same_image {
            vec![None; recipes.len()]
        } else if old.len() == recipes.len() {
            old
        } else {
            let mut pool: Vec<Option<CopyResult>> = old;
            recipes
                .iter()
                .map(|r| pool.iter_mut().find(|slot| slot.as_ref().is_some_and(|c| c.recipe == *r)).and_then(Option::take))
                .collect()
        };
        self.data.copy_sample = Some(sample.clone());
        self.render_copy_preview(ui);
        let info = if recipes.is_empty() {
            "A imagem como é. Clique em Nova cópia: cada cópia aparece aqui ao lado dela.".to_string()
        } else if !pyenv::python_exe().is_file() {
            "Prepare o ambiente de treino (Ambiente, na barra lateral) para ver a prévia: ela usa o mesmo código do treino.".to_string()
        } else {
            match self.start_copy_preview(ui, &sample, &recipes) {
                Ok(()) => format!("Gerando {}...", plural(recipes.len(), "cópia", "cópias")),
                Err(e) => e,
            }
        };
        self.lblPreviaCopiasInfo.set_text(ui, info);
    }

    fn start_copy_preview(&mut self, ui: &mut Ui, sample: &Sample, recipes: &[store::Recipe]) -> Result<(), String> {
        // Uma pasta por rodada: a miniatura não confunde o arquivo novo com o de antes. A pasta da
        // rodada anterior fica: os cartões à vista mostram os arquivos dela até os novos chegarem.
        let parent = self.data.project.dir().join("copies_preview");
        let previous = self.data.copy_run.to_string();
        if let Ok(entries) = std::fs::read_dir(&parent) {
            for entry in entries.flatten().filter(|e| e.path().is_dir() && e.file_name().to_string_lossy() != previous.as_str()) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
        std::fs::create_dir_all(&parent).map_err(|e| format!("Não foi possível criar a pasta da prévia: {e}"))?;
        self.data.copy_run += 1;
        let run = self.data.copy_run;
        let boxes: Vec<[f64; 5]> = sample
            .boxes
            .iter()
            .map(|b| [b.class as f64, f64::from(b.x), f64::from(b.y), f64::from(b.w), f64::from(b.h)])
            .collect();
        let job = json!({
            "image": sample.path,
            "boxes": boxes,
            "copies": recipes,
            "out_dir": parent.join(run.to_string()),
        });
        let job_path = parent.join("job.json");
        std::fs::write(&job_path, job.to_string()).map_err(|e| format!("Não foi possível gravar a prévia: {e}"))?;
        crate::trainer::install()?;
        let mut cmd = pyenv::python();
        cmd.args(["-m", crate::trainer::PACKAGE, "preview", "--job"]).arg(&job_path);
        let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
        self.data.copy_process = Some(process);
        self.data.copy_job = recipes.to_vec();
        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FrmProjeto, ui| f.on_copy_output(ui, run, batch));
            });
        });
        Ok(())
    }

    fn on_copy_output(&mut self, ui: &mut Ui, run: u64, batch: Vec<Output>) {
        // A saída de uma prévia que já não vale (o projeto mudou no meio).
        if run != self.data.copy_run {
            return;
        }
        let classes = self.data.listing.as_ref().map(|l| l.classes.clone()).unwrap_or_default();
        let (mut changed, mut ended) = (false, false);
        for out in batch {
            match out {
                Output::Event(v) if text(&v, "type") == "copy" => {
                    let Some(index) = v.get("index").and_then(Value::as_u64).map(|i| i as usize) else { continue };
                    let boxes = v
                        .get("boxes")
                        .and_then(Value::as_array)
                        .map(|list| {
                            list.iter()
                                .filter_map(|b| {
                                    let r: Vec<f64> = b.as_array()?.iter().filter_map(Value::as_f64).collect();
                                    let class = *r.first()? as usize;
                                    (r.len() == 5).then(|| NormBox {
                                        label: classes.get(class).cloned().unwrap_or_else(|| format!("classe_{class}")),
                                        class,
                                        x: r[1] as f32,
                                        y: r[2] as f32,
                                        w: r[3] as f32,
                                        h: r[4] as f32,
                                        score: None,
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let size = match (num(&v, "width"), num(&v, "height")) {
                        (Some(w), Some(h)) => Some((w as u32, h as u32)),
                        _ => None,
                    };
                    let recipe = self.data.copy_job.get(index).cloned().unwrap_or_default();
                    if v.get("error").is_none() {
                        gallery::preload(std::path::Path::new(&text(&v, "image")));
                    }
                    if let Some(slot) = self.data.copy_results.get_mut(index) {
                        *slot = Some(CopyResult {
                            recipe,
                            path: PathBuf::from(text(&v, "image")),
                            boxes,
                            size,
                            error: v.get("error").and_then(Value::as_str).map(str::to_string),
                        });
                        changed = true;
                    }
                }
                Output::Event(v) if text(&v, "type") == "error" => {
                    self.lblPreviaCopiasInfo.set_text(ui, format!("A prévia falhou: {}", text(&v, "message")));
                }
                Output::Exit(_) => ended = true,
                _ => {}
            }
        }
        if changed {
            self.render_copy_preview(ui);
        }
        if ended {
            self.data.copy_process = None;
            if self.data.copy_dirty {
                self.refresh_copy_preview(ui);
            } else if self.data.copy_results.iter().all(Option::is_some) {
                let n = self.data.copy_results.len();
                self.lblPreviaCopiasInfo.set_text(
                    ui,
                    format!("A original e {}, feitas pelo mesmo código do treino. Clique numa cópia para editá-la.", plural(n, "cópia", "cópias")),
                );
            }
        }
    }

    /// A grade da prévia: a original e as cópias que já chegaram, na ordem da lista.
    fn render_copy_preview(&mut self, ui: &mut Ui) {
        let Some(sample) = self.data.copy_sample.clone() else { return };
        let mut thumbs = vec![Thumb {
            path: sample.path.clone(),
            title: "Original".into(),
            detail: file_name(&sample.path),
            boxes: sample.boxes.clone(),
            size: sample.size,
        }];
        let mut recipes = vec![None];
        for (i, result) in self.data.copy_results.iter().enumerate() {
            let Some(r) = result else { continue };
            let label = self.data.project.copies.recipes.get(i).map(store::Recipe::label).unwrap_or_default();
            thumbs.push(Thumb {
                path: if r.error.is_some() { sample.path.clone() } else { r.path.clone() },
                title: format!("Cópia {}", i + 1),
                detail: r.error.as_ref().map_or(label, |e| format!("erro: {e}")),
                boxes: r.boxes.clone(),
                size: r.size,
            });
            recipes.push(Some(i));
        }
        let form = self.form.id;
        let map = recipes.clone();
        self.data.copy_cards = gallery::fill_grid(ui, form, self.flowPreviaCopias, self.sbPreviaCopias.id, &thumbs, move |ui, k| {
            if let Some(Some(i)) = map.get(k).copied() {
                ui.with_form(form, move |f: &mut FrmProjeto, ui| f.select_copy(ui, i));
            }
        });
        self.data.copy_card_recipes = recipes;
        self.mark_copy_card(ui);
    }

    /// Ligar ou desligar as cópias no treino já fica gravado no projeto.
    pub fn chkCopias_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = sender;
        if self.data.copy_loading || value == self.data.project.copies.enabled {
            return;
        }
        self.data.project.copies.enabled = value;
        self.save_copies(ui);
        self.update_copy_summary(ui);
    }

    pub fn btnNovaCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.data.project.copies.recipes.push(store::Recipe::default());
        let last = self.data.project.copies.recipes.len() - 1;
        self.copies_changed(ui, Some(last));
    }

    pub fn btnDuplicarCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(index) = self.data.copy_selected else { return };
        let Some(recipe) = self.data.project.copies.recipes.get(index).cloned() else { return };
        self.data.project.copies.recipes.insert(index + 1, recipe);
        self.copies_changed(ui, Some(index + 1));
    }

    pub fn btnRemoverCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(index) = self.data.copy_selected else { return };
        let recipes = &mut self.data.project.copies.recipes;
        if index >= recipes.len() {
            return;
        }
        recipes.remove(index);
        let selected = (!recipes.is_empty()).then(|| index.min(recipes.len() - 1));
        self.copies_changed(ui, selected);
    }

    pub fn lvCopias_change(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = sender;
        let index = usize::try_from(value).ok();
        if self.data.copy_loading || index == self.data.copy_selected {
            return;
        }
        self.show_copy(ui, index);
    }

    pub fn nbFiltro_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        self.copy_edited(ui);
    }

    pub fn edtCantos_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = (sender, value);
        self.copy_edited(ui);
    }

    pub fn cbEspelhar_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.copy_edited(ui);
    }

    pub fn chkPretoBranco_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = (sender, value);
        self.copy_edited(ui);
    }

    /// Sorteia outra imagem do projeto para a prévia.
    pub fn btnOutraImagem_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let total = self.data.listing.as_ref().map_or(0, |l| l.samples.len());
        if total > 1 {
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as usize);
            self.data.copy_pick = (self.data.copy_pick + 1 + nanos % (total - 1)) % total;
        }
        self.refresh_copy_preview(ui);
    }

    // ---- Os dados do projeto (aba Projeto) ----

    /// Os campos da aba Projeto com o que está gravado.
    fn fill_project_tab(&mut self, ui: &mut Ui) {
        let p = self.data.project.clone();
        self.edtNome.set_text(ui, p.name.clone());
        self.lblTipoProj.set_text(ui, format!("Tipo: {} (não muda depois de criado)", p.task.label()));
        self.edtPastaBase.set_text(ui, p.data.dir.clone());
        self.edtImagens.set_text(ui, p.data.images.clone());
        let coco = p.data.format == AnnFormat::Coco;
        self.rgFormato.set_item_index(ui, i64::from(coco));
        self.edtAnotacoes.set_text(ui, if coco { p.data.annotations.clone() } else { p.data.labels.clone() });
        self.edtClasses.set_text(ui, p.data.classes.clone());
        self.edtOnnxDir.set_text(ui, p.onnx_dir.clone());
        self.show_project_rows(ui);
    }

    fn project_format(&self, ui: &Ui) -> AnnFormat {
        if self.rgFormato.item_index(ui) == 1 { AnnFormat::Coco } else { AnnFormat::Yolo }
    }

    /// Classificação: a pasta base. Detecção: as imagens e os labels (YOLO: a pasta dos .txt e os
    /// nomes; COCO: o .json).
    fn show_project_rows(&mut self, ui: &mut Ui) {
        let detection = self.data.project.task == Task::Detection;
        let coco = self.project_format(ui) == AnnFormat::Coco;
        self.lyBaseProj.set_visible(ui, !detection);
        self.rgFormato.set_visible(ui, detection);
        self.lyImagensProj.set_visible(ui, detection);
        self.lyAnotacoesProj.set_visible(ui, detection);
        self.lyClassesProj.set_visible(ui, detection && !coco);
        self.lblAnotacoes.set_text(ui, if coco { "Arquivo COCO (.json) com os retângulos" } else { "Pasta dos .txt (os labels)" });
        self.edtAnotacoes.set_placeholder(ui, if coco { "C:\\dados\\anotacoes.json" } else { "Vazio: junto das imagens ou na pasta labels ao lado" });
        self.update_onnx_target(ui);
    }

    /// Onde o próximo treino grava o ONNX (o nome sai do nome do projeto).
    fn update_onnx_target(&mut self, ui: &mut Ui) {
        let path = self.data.project.onnx_path();
        self.lblOnnxArquivo.set_text(ui, format!("O próximo treino grava {} (e o .json ao lado).", path.display()));
        self.lblOnnxArquivo.set_hint(ui, path.display().to_string());
    }

    /// O nome, os dados e a pasta do ONNX da tela, conferidos.
    fn read_project_form(&self, ui: &Ui) -> Result<(String, store::DataSource, String), String> {
        let name = self.edtNome.text(ui).trim().to_string();
        if name.is_empty() {
            return Err("Dê um nome ao projeto.".into());
        }
        let text = |e: crate::generated::Edit| e.text(ui).trim().trim_matches('"').to_string();
        let mut data = store::DataSource::default();
        match self.data.project.task {
            Task::Classification => {
                data.dir = text(self.edtPastaBase);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err(format!("A pasta base não existe: {}", data.dir));
                }
            }
            Task::Detection => {
                data.format = self.project_format(ui);
                data.images = text(self.edtImagens);
                if !std::path::Path::new(&data.images).is_dir() {
                    return Err(format!("A pasta das imagens não existe: {}", data.images));
                }
                let annotations = text(self.edtAnotacoes);
                match data.format {
                    AnnFormat::Coco => {
                        if !std::path::Path::new(&annotations).is_file() {
                            return Err("Escolha o arquivo COCO (.json).".into());
                        }
                        data.annotations = annotations;
                    }
                    AnnFormat::Yolo => {
                        if !annotations.is_empty() && !std::path::Path::new(&annotations).is_dir() {
                            return Err(format!("A pasta dos labels não existe: {annotations}"));
                        }
                        data.labels = annotations;
                        data.classes = text(self.edtClasses);
                        if !data.classes.is_empty() && !std::path::Path::new(&data.classes).is_file() {
                            return Err(format!("O arquivo dos nomes das classes não existe: {}", data.classes));
                        }
                    }
                }
            }
        }
        Ok((name, data, text(self.edtOnnxDir)))
    }

    /// Escolher um caminho para o campo `edit` (o diálogo devolve em `dlgProjeto_select`).
    fn pick_project_path(&mut self, ui: &mut Ui, edit: crate::generated::Edit, folder: bool) {
        self.data.project_pick = Some(edit);
        if folder {
            self.dlgPastaProj.execute(ui);
        } else {
            self.dlgArquivoProj.execute(ui);
        }
    }

    /// Grava o nome, as pastas e a pasta do ONNX. Com outros dados, confere de novo e relê a galeria.
    pub fn btnSalvarProjeto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        if self.data.process.is_some() {
            return Err("Espere o treino terminar para mudar o projeto.".into());
        }
        let (name, data, onnx_dir) = self.read_project_form(ui)?;
        if !onnx_dir.is_empty() {
            std::fs::create_dir_all(&onnx_dir).map_err(|e| format!("Não foi possível usar a pasta do ONNX {onnx_dir}: {e}"))?;
        }
        let data_changed = serde_json::to_value(&data).ok() != serde_json::to_value(&self.data.project.data).ok();
        let old = self.data.project.clone();
        self.data.project.name = name.clone();
        self.data.project.data = data;
        self.data.project.onnx_dir = onnx_dir;
        if let Err(e) = self.data.project.save() {
            self.data.project = old;
            return Err(e);
        }
        self.form.set_caption(ui, format!("{name} - Lerdo"));
        self.lblTitulo.set_text(ui, name);
        self.data.source_line = match self.data.project.task {
            Task::Classification => self.data.project.data.dir.clone(),
            Task::Detection => self.data.project.data.images.clone(),
        };
        self.fill_project_tab(ui);
        self.notify_owner(ui);
        if data_changed {
            self.rescan(ui);
            self.load_gallery(ui);
        }
        Ok(())
    }

    pub fn btnDesfazerProjeto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.fill_project_tab(ui);
    }

    /// Abre no Explorer o caminho do campo ao lado do botão (um arquivo fica selecionado).
    pub fn btnAbrirCaminho_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let edit = [
            (self.btnAbrirBase.id, self.edtPastaBase),
            (self.btnAbrirImagens.id, self.edtImagens),
            (self.btnAbrirAnotacoes.id, self.edtAnotacoes),
            (self.btnAbrirClasses.id, self.edtClasses),
            (self.btnAbrirOnnxDir.id, self.edtOnnxDir),
        ]
        .into_iter()
        .find(|(id, _)| *id == sender.id)
        .map(|(_, edit)| edit)
        .ok_or("Botão desconhecido.")?;
        let text = edit.text(ui).trim().trim_matches('"').to_string();
        let path = if text.is_empty() && edit.id == self.edtOnnxDir.id {
            // A pasta padrão do ONNX pode ainda não existir (nenhum treino terminou).
            let dir = self.data.project.onnx_dir();
            let _ = std::fs::create_dir_all(&dir);
            dir
        } else if text.is_empty() && edit.id == self.edtAnotacoes.id {
            // Os labels sem pasta escolhida ficam junto das imagens.
            PathBuf::from(self.edtImagens.text(ui).trim())
        } else {
            PathBuf::from(&text)
        };
        let mut cmd = std::process::Command::new("explorer.exe");
        if path.is_file() {
            cmd.arg(format!("/select,{}", path.display()));
        } else if path.is_dir() {
            cmd.arg(&path);
        } else {
            return Err(format!("O caminho não existe: {}", path.display()));
        }
        cmd.spawn().map_err(|e| format!("Não foi possível abrir o Explorer: {e}"))?;
        Ok(())
    }

    pub fn btnPastaBase_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_project_path(ui, self.edtPastaBase, true);
    }

    pub fn rgFormato_change(&mut self, ui: &mut Ui, sender: crate::generated::RadioGroup, value: String) {
        let _ = (sender, value);
        self.show_project_rows(ui);
    }

    pub fn btnImagens_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_project_path(ui, self.edtImagens, true);
    }

    pub fn btnAnotacoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let coco = self.project_format(ui) == AnnFormat::Coco;
        self.pick_project_path(ui, self.edtAnotacoes, !coco);
    }

    pub fn btnClasses_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_project_path(ui, self.edtClasses, false);
    }

    pub fn btnOnnxDir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_project_path(ui, self.edtOnnxDir, true);
    }

    pub fn dlgProjeto_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) {
        let _ = sender;
        if let (Some(edit), Some(path)) = (self.data.project_pick.take(), value.into_iter().next()) {
            edit.set_text(ui, path);
        }
    }

    pub fn cbDesempenho_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.show_performance(ui);
    }

    /// No desempenho automático, o lote, os processos e o lugar das imagens não se escolhem.
    fn show_performance(&mut self, ui: &mut Ui) {
        let manual = self.cbDesempenho.item_index(ui) == 1;
        self.nbLote.set_enabled(ui, manual);
        self.nbProcessos.set_enabled(ui, manual);
        self.cbMemoria.set_enabled(ui, manual);
        // O RF-DETR lê as imagens do disco a cada época.
        let classification = self.data.project.task == Task::Classification;
        self.lyMemoria.set_visible(ui, classification);
        self.gbTreino.set_height(ui, if classification { 414.0 } else { 342.0 });
    }
}

/// "1 cópia", "3 cópias".
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
