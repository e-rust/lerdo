//! Os eventos do form fraAnotar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Anotar: desenhar, mover, redimensionar e apagar as formas de cada imagem, com as classes
//! ao lado: os retângulos na detecção, os contornos na segmentação e, nos pontos-chave, a caixa e
//! os pontos de cada objeto (os pontos e o esqueleto também ao lado). Cada mudança grava na hora
//! (o `.txt` do YOLO ou o `.json` do COCO); gravar, mesmo sem nada, diz que a imagem foi vista.
//! A conta do desenho e os arquivos ficam em `annotate.rs`.
//!
//! O Sugerir pede caixas a um modelo (`suggest.rs`) para esta imagem e as próximas não vistas.
//! Elas ficam na memória, tracejadas, até serem aceitas (aí viram caixas e são gravadas). A
//! varinha (a anotação assistida, `assist.rs`) liga o SAM: um clique no objeto e ele propõe o
//! contorno (ou a caixa justa), que também só vira anotação ao ser aceito.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use aylis::prelude::handles::ColorRef;

use crate::annotate::{self, Handle, Kind, Mapping};
use crate::assist::{self, Event as AssistEvent};
use crate::gallery::{self, NormBox, BOX_COLORS};
use crate::generated::{FraAnotar, FraCaixa, FraCaixaComponents, FraForma, FraPonto, FrmProjeto};
use crate::session;
use crate::store::{self, Project};
use crate::suggest::{self, Event};
use crate::worker::{Output, Process};

/// A distância (em pixels da tela) em que a borda de uma caixa se deixa pegar.
const GRAB_PX: f32 = 7.0;

/// O que o mouse está fazendo.
#[derive(Clone)]
enum Drag {
    /// Desenhando uma caixa nova, do ponto `from` (0..1 da imagem).
    Draw { from: (f32, f32) },
    /// Mexendo na caixa `index` (`handle`: o miolo ou uma borda), a partir de `from`.
    Edit { index: usize, handle: Handle, from: (f32, f32), original: NormBox, moved: bool },
    /// Movendo a imagem ampliada (o botão direito ou o do meio).
    Pan { last: (f32, f32) },
    /// Mexendo no vértice `vertex` do contorno `index`.
    Vertex { index: usize, vertex: usize, moved: bool },
    /// Mexendo no ponto-chave `point` do objeto `index`.
    Point { index: usize, point: usize, moved: bool },
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os eventos da área já estão ligados.
    bound: bool,
    /// A aba está à vista.
    active: bool,
    /// O projeto destas imagens (o id) e o motivo de não dar para anotar.
    project: String,
    blocked: Option<String>,
    /// As imagens do projeto, na ordem da galeria, e quais já foram vistas.
    images: Vec<PathBuf>,
    seen: Vec<bool>,
    index: usize,
    classes: Vec<String>,
    /// A classe das caixas novas.
    class: usize,
    /// As caixas da imagem à vista, a selecionada e o tamanho dela em pixels.
    boxes: Vec<NormBox>,
    selected: Option<usize>,
    size: Option<(u32, u32)>,
    drag: Option<Drag>,
    /// Os retângulos na tela, um por caixa, e o da caixa sendo desenhada.
    frames: Vec<FraCaixaComponents>,
    rubber: Option<FraCaixaComponents>,
    /// Algo mudou desde que a aba apareceu: a galeria e a conferência releem ao sair.
    dirty: bool,
    /// O MCP mudou as anotações com a aba escondida: as imagens são relidas quando ela aparecer.
    outdated: bool,
    /// As listas estão sendo preenchidas pelo código (o `on_change` delas não é do usuário).
    syncing: bool,
    /// As caixas sugeridas de cada imagem, ainda não aceitas, e os retângulos delas na tela.
    suggestions: HashMap<PathBuf, Vec<NormBox>>,
    hints: Vec<FraCaixaComponents>,
    /// O pedido de sugestões rodando, a fonte dele e o andamento (ou o erro) para a barra.
    worker: Option<Process>,
    source: &'static str,
    note: String,
    /// O Medir rodando: as caixas anotadas de cada imagem medida e as sugeridas que já voltaram.
    measuring: Option<Vec<(PathBuf, Vec<NormBox>)>>,
    measured: HashMap<PathBuf, Vec<NormBox>>,
    /// A nota da barra é o resultado (ou o andamento) do Medir, não do Sugerir.
    measure_note: bool,
    /// O desfazer e o refazer, e o estado gravado da imagem à vista (o "antes" da próxima mudança).
    history: annotate::History,
    before: Option<annotate::Snapshot>,
    /// O que se anota (caixas, contornos ou pontos) e, nos pontos-chave, os pontos do projeto.
    kind: Kind,
    schema: annotate::Schema,
    /// O contorno sendo desenhado (os vértices já postos, em 0..1).
    drawing: Vec<(f32, f32)>,
    /// O ponto-chave que o próximo clique marca no objeto selecionado.
    point: usize,
    /// O Duvidosas rodando: as caixas (com a confiança) de cada imagem que já voltou.
    doubting: Option<Vec<(PathBuf, Vec<NormBox>)>>,
    /// A fila das mais duvidosas: o "Próxima não anotada" segue esta ordem antes da pasta.
    doubt: Vec<PathBuf>,
    /// A anotação assistida (o SAM): ligada, o worker vivo e pronto, o que foi apontado nesta
    /// imagem, o pedido esperado, a forma proposta e a frase do andamento.
    assist_on: bool,
    assistant: Option<assist::Assistant>,
    assist_ready: bool,
    assist_prompt: assist::Prompt,
    assist_wait: Option<u64>,
    assist_shape: Option<NormBox>,
    assist_note: String,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraAnotar {
    // ---- O projeto e as imagens ----

    /// Lê as imagens do projeto aberto (numa thread: pastas grandes demoram). A mesma imagem
    /// continua à vista se o projeto é o mesmo (o MCP mudou algo e a página recarregou).
    pub fn load(&mut self, ui: &mut Ui) {
        self.bind_events(ui);
        let project = session::project();
        let keep = (self.data.project == project.id).then(|| self.data.images.get(self.data.index).cloned()).flatten();
        if self.data.project != project.id {
            self.data.history.clear();
            self.stop_suggesting();
            self.data.suggestions.clear();
            self.data.note.clear();
            self.data.doubt.clear();
            self.stop_assist();
        }
        self.data.project = project.id.clone();
        self.data.images.clear();
        self.data.seen.clear();
        self.data.boxes.clear();
        self.data.selected = None;
        self.data.size = None;
        self.data.blocked = annotate::check(&project).err();
        self.data.classes = if self.data.blocked.is_none() { annotate::classes(&project) } else { Vec::new() };
        self.data.class = 0;
        self.data.kind = annotate::kind(&project);
        self.data.schema = if self.data.blocked.is_none() { annotate::schema(&project) } else { annotate::Schema::default() };
        self.data.drawing.clear();
        self.data.point = 0;
        self.setup_kind(ui);
        self.show_picture(ui, None);
        if let Some(why) = self.data.blocked.clone() {
            self.lblPosicao.set_text(ui, "");
            self.lblDicaAnotar.set_text(ui, why);
            self.update_controls(ui);
            return;
        }
        self.lblPosicao.set_text(ui, "Lendo as imagens...");
        self.lblDicaAnotar.set_text(ui, "");
        self.update_controls(ui);
        let form = self.form.id;
        ui.background(
            form,
            move || {
                let mut files = crate::scan::images_in(std::path::Path::new(&project.data.images));
                files.sort();
                let seen = annotate::seen_all(&project, &files);
                (files, seen)
            },
            move |ui, (files, seen)| {
                ui.with_form(form, move |f: &mut FraAnotar, ui| f.loaded(ui, files, seen, keep));
            },
        );
    }

    fn loaded(&mut self, ui: &mut Ui, files: Vec<PathBuf>, seen: Vec<bool>, keep: Option<PathBuf>) {
        if files.is_empty() {
            self.lblPosicao.set_text(ui, "Nenhuma imagem na pasta.");
            self.update_controls(ui);
            return;
        }
        // A de antes, se ainda existe; senão a primeira não anotada.
        let start = keep
            .and_then(|k| files.iter().position(|f| *f == k))
            .or_else(|| seen.iter().position(|s| !s))
            .unwrap_or(0);
        self.data.images = files;
        self.data.seen = seen;
        self.fill_classes(ui);
        self.go(ui, start);
    }

    /// A aba apareceu ou sumiu. Ao sair, se algo mudou, a galeria e a conferência releem.
    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        let was = std::mem::replace(&mut self.data.active, active);
        if active && !was {
            if std::mem::take(&mut self.data.outdated) {
                self.load(ui);
            } else {
                self.reload_current(ui);
            }
            self.place(ui, true);
            let _ = ui.set_focus(self.lyArea.id);
        }
        if !active && was && std::mem::take(&mut self.data.dirty) {
            ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.annotations_changed(ui));
        }
    }

    /// O MCP mudou caixas ou classes: à vista, relê agora (a mesma imagem continua); escondida,
    /// quando aparecer.
    pub fn external_change(&mut self, ui: &mut Ui) {
        // Os arquivos mudaram por fora: o desfazer voltaria a um estado que não existe mais.
        self.data.history.clear();
        if self.data.active {
            self.load(ui);
        } else {
            self.data.outdated = true;
        }
    }

    /// Relê as classes e as caixas da imagem à vista (do disco).
    fn reload_current(&mut self, ui: &mut Ui) {
        if self.data.blocked.is_some() || self.data.images.is_empty() {
            return;
        }
        let project = session::project();
        self.data.classes = annotate::classes(&project);
        self.data.schema = annotate::schema(&project);
        self.fill_classes(ui);
        let index = self.data.index;
        self.read_image(&project, index);
        self.after_change(ui, false);
    }

    fn project(&self) -> Project {
        session::project()
    }

    /// Mostra a imagem `index` (com a primeira imagem inteira, sem zoom).
    fn go(&mut self, ui: &mut Ui, index: usize) {
        if self.data.images.is_empty() {
            return;
        }
        self.finish_drag(ui);
        let index = index.min(self.data.images.len() - 1);
        self.data.index = index;
        self.whole_picture(ui);
        self.data.selected = None;
        self.data.drawing.clear();
        self.clear_assist_prompt();
        if self.data.assist_ready {
            self.data.assist_note.clear();
        }
        let project = self.project();
        self.read_image(&project, index);
        let path = self.data.images[index].clone();
        self.show_picture(ui, Some(path));
        self.after_change(ui, false);
    }

    fn read_image(&mut self, project: &Project, index: usize) {
        let path = &self.data.images[index];
        let boxes = annotate::read(project, path, &self.data.classes);
        if let Some(seen) = self.data.seen.get_mut(index) {
            *seen = boxes.is_some();
        }
        self.data.boxes = boxes.unwrap_or_default();
        self.data.before = Some(annotate::Snapshot { image: path.clone(), boxes: self.data.boxes.clone(), seen: self.data.seen.get(index).copied().unwrap_or(false) });
        self.data.size = gallery::image_size(path);
        if self.data.selected.is_some_and(|s| s >= self.data.boxes.len()) {
            self.data.selected = None;
        }
    }

    fn show_picture(&mut self, ui: &mut Ui, path: Option<PathBuf>) {
        self.imgFoto.set_visible(ui, path.is_some());
        if let Some(path) = path {
            let _ = self.imgFoto.set_image_file(ui, &path.display().to_string());
        }
        self.place(ui, true);
    }

    /// A próxima (ou a anterior) que ainda não foi vista, a partir da atual.
    fn next_unseen(&self) -> Option<usize> {
        // Primeiro a fila das duvidosas (as que ainda não foram vistas).
        for path in &self.data.doubt {
            if let Some(i) = self.data.images.iter().position(|p| p == path)
                && i != self.data.index
                && !self.data.seen.get(i).copied().unwrap_or(true)
            {
                return Some(i);
            }
        }
        let n = self.data.images.len();
        (1..=n).map(|k| (self.data.index + k) % n).find(|i| !self.data.seen.get(*i).copied().unwrap_or(true))
    }

    // ---- Gravar ----

    /// Grava as caixas da imagem à vista (a imagem passa a contar como vista).
    fn save(&mut self, ui: &mut Ui) {
        let Some(path) = self.data.images.get(self.data.index).cloned() else { return };
        match annotate::write(&self.project(), &path, &self.data.boxes) {
            Ok(()) => {
                if let Some(before) = self.data.before.take().filter(|b| b.image == path) {
                    self.data.history.record(before);
                }
                self.data.before = Some(annotate::Snapshot { image: path.clone(), boxes: self.data.boxes.clone(), seen: true });
                if let Some(seen) = self.data.seen.get_mut(self.data.index) {
                    *seen = true;
                }
                self.data.dirty = true;
                self.after_change(ui, true);
            }
            Err(e) => {
                let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            }
        }
    }

    /// Os textos, as listas e o desenho depois de uma mudança (`saved`: acabou de gravar).
    fn after_change(&mut self, ui: &mut Ui, saved: bool) {
        let classes = self.data.classes.clone();
        for b in &mut self.data.boxes {
            b.label = annotate::class_name(&classes, b.class);
        }
        self.prune_suggestions();
        self.fill_boxes(ui);
        self.fill_points(ui);
        self.show_status(ui, saved);
        self.show_suggestion_bar(ui);
        self.update_controls(ui);
        self.place(ui, true);
    }

    fn show_status(&mut self, ui: &mut Ui, saved: bool) {
        let total = self.data.images.len();
        if total == 0 {
            return;
        }
        let done = self.data.seen.iter().filter(|s| **s).count();
        let path = &self.data.images[self.data.index];
        let dims = self.data.size.map_or(String::new(), |(w, h)| format!(" · {w}×{h}"));
        // A posição primeiro: com a barra cheia (os botões da varinha e das duvidosas), o fim da
        // linha é cortado; a linha inteira fica na dica.
        let position = format!("{}/{total} · {done} anotadas · {}{dims}", self.data.index + 1, gallery::file_name(path));
        self.lblPosicao.set_hint(ui, format!("Imagem {} de {total} · {done} anotadas\n{}{dims}", self.data.index + 1, path.display()));
        self.lblPosicao.set_text(ui, position);
        let seen = self.data.seen.get(self.data.index).copied().unwrap_or(false);
        let project = self.project();
        let file = annotate::storage_path(&project, path);
        let text = if let Some(hint) = self.mode_hint() {
            hint
        } else if self.data.classes.is_empty() {
            "Comece pelas classes: escreva o nome da primeira ao lado e clique em Adicionar.".to_string()
        } else if !seen {
            match self.data.kind {
                Kind::Polygons => "Não anotada: clique em volta de cada objeto para o contorno ou, se não há nenhum, clique em Sem objetos.".to_string(),
                _ => "Não anotada: desenhe as caixas (arraste na imagem) ou, se não há nenhum objeto, clique em Sem objetos.".to_string(),
            }
        } else if self.data.boxes.is_empty() {
            format!("Vista, sem objetos. Gravado em {}", file.display())
        } else {
            let prefix = if saved { "Gravado" } else { "Anotada" };
            let what = match self.data.kind {
                Kind::Boxes => store::plural(self.data.boxes.len(), "caixa", "caixas"),
                Kind::Polygons => store::plural(self.data.boxes.len(), "contorno", "contornos"),
                Kind::Points => store::plural(self.data.boxes.len(), "objeto", "objetos"),
            };
            format!("{prefix}: {what} em {}", file.display())
        };
        self.lblDicaAnotar.set_text(ui, text);
    }

    fn update_controls(&mut self, ui: &mut Ui) {
        let ok = self.data.blocked.is_none() && !self.data.images.is_empty();
        let n = self.data.images.len();
        self.btnAnterior.set_enabled(ui, ok && self.data.index > 0);
        self.btnProxima.set_enabled(ui, ok && self.data.index + 1 < n);
        self.btnProximaNaoAnotada.set_enabled(ui, ok && self.next_unseen().is_some());
        self.btnSemObjetos.set_enabled(ui, ok && self.data.boxes.is_empty() && !self.data.classes.is_empty());
        self.btnApagarCaixa.set_enabled(ui, ok && self.data.selected.is_some());
        self.btnDesfazer.set_enabled(ui, ok && self.data.history.can_undo());
        self.btnRefazer.set_enabled(ui, ok && self.data.history.can_redo());
        self.btnRenomearClasse.set_enabled(ui, self.data.blocked.is_none() && !self.data.classes.is_empty());
        self.btnAdicionarClasse.set_enabled(ui, self.data.blocked.is_none());
        self.edtClasse.set_enabled(ui, self.data.blocked.is_none());
        let running = self.data.worker.is_some();
        let measuring = self.data.measuring.is_some();
        let can = ok && !self.data.classes.is_empty() && self.data.kind == Kind::Boxes;
        let free = self.data.blocked.is_none();
        self.btnAdicionarPonto.set_enabled(ui, free);
        self.edtPonto.set_enabled(ui, free);
        self.btnRenomearPonto.set_enabled(ui, free && !self.data.schema.names.is_empty());
        self.edtEsqueleto.set_enabled(ui, free && self.data.schema.names.len() >= 2);
        self.btnEsqueleto.set_enabled(ui, free && self.data.schema.names.len() >= 2);
        self.btnSugerir.set_enabled(ui, if running { !measuring } else { can });
        self.btnSugerir.set_text(ui, if running && !measuring { "Parar" } else { "Sugerir" });
        let doubting = self.data.doubting.is_some();
        self.btnSugerir.set_enabled(ui, if running { !measuring && !doubting } else { can });
        self.btnSugerir.set_text(ui, if running && !measuring && !doubting { "Parar" } else { "Sugerir" });
        self.btnMedir.set_enabled(ui, if running { measuring } else { can });
        self.btnMedir.set_text(ui, if measuring { "Parar" } else { "Medir" });
        let assist_ok = ok && !self.data.classes.is_empty() && self.assist_kind();
        self.btnAssistida.set_enabled(ui, assist_ok || self.data.assist_on);
        self.btnAssistida.set_checked(ui, self.data.assist_on);
        let trained = suggest::project_onnx(&self.project()).is_some();
        self.btnDuvidosas.set_enabled(ui, if running { doubting } else { can && trained });
        self.btnDuvidosas.set_icon(ui, if doubting { "fluent:stop" } else { "fluent:question-circle" });
        self.edtPergunta.set_enabled(ui, self.data.blocked.is_none() && !self.data.classes.is_empty());
    }

    // ---- As listas ----

    fn fill_classes(&mut self, ui: &mut Ui) {
        self.data.syncing = true;
        let items: Vec<String> = self
            .data
            .classes
            .iter()
            .enumerate()
            .map(|(i, name)| if i < 9 { format!("{}  {name}", i + 1) } else { format!("    {name}") })
            .collect();
        self.lbClasses.set_items(ui, &items);
        if self.data.class >= self.data.classes.len() {
            self.data.class = 0;
        }
        self.lbClasses.set_item_index(ui, if self.data.classes.is_empty() { -1 } else { self.data.class as i64 });
        self.data.syncing = false;
        self.show_prompt(ui);
    }

    /// A pergunta em inglês da classe escolhida (vazio: a classe ainda usa o próprio nome).
    fn show_prompt(&mut self, ui: &mut Ui) {
        let project = self.project();
        let text = self.data.classes.get(self.data.class).and_then(|c| annotate::prompts(&project).get(c).cloned()).unwrap_or_default();
        self.data.syncing = true;
        self.edtPergunta.set_text(ui, text);
        self.data.syncing = false;
    }

    fn fill_boxes(&mut self, ui: &mut Ui) {
        self.data.syncing = true;
        let size = self.data.size;
        let items: Vec<String> = self
            .data
            .boxes
            .iter()
            .enumerate()
            .map(|(i, b)| match (self.data.kind, size) {
                (Kind::Polygons, _) => format!("{}. {} · {} vértices", i + 1, b.label, b.polygon.len()),
                (Kind::Points, _) => {
                    let marked = b.points.iter().filter(|p| p.2 > 0.0).count();
                    format!("{}. {} · {marked} de {} pontos", i + 1, b.label, self.data.schema.names.len())
                }
                (_, Some((w, h))) => format!("{}. {} · {}×{} px", i + 1, b.label, (b.w * w as f32).round(), (b.h * h as f32).round()),
                (_, None) => format!("{}. {}", i + 1, b.label),
            })
            .collect();
        self.lbCaixas.set_items(ui, &items);
        self.lbCaixas.set_item_index(ui, self.data.selected.map_or(-1, |s| s as i64));
        self.data.syncing = false;
    }

    /// Escolhe a classe das caixas novas e, com uma caixa selecionada, troca a dela.
    fn choose_class(&mut self, ui: &mut Ui, class: usize) {
        if class >= self.data.classes.len() {
            return;
        }
        let changed = self.data.class != class;
        self.data.class = class;
        self.data.syncing = true;
        self.lbClasses.set_item_index(ui, class as i64);
        self.data.syncing = false;
        if changed {
            self.show_prompt(ui);
        }
        if let Some(i) = self.data.selected {
            if self.data.boxes[i].class != class {
                self.data.boxes[i].class = class;
                self.save(ui);
            }
        }
    }

    fn select(&mut self, ui: &mut Ui, index: Option<usize>) {
        let before = self.data.selected;
        self.data.selected = index.filter(|i| *i < self.data.boxes.len());
        if self.data.selected != before {
            // Outro objeto: o próximo clique marca o primeiro ponto que falta nele.
            let count = self.data.schema.names.len();
            self.data.point = self.data.selected.and_then(|i| annotate::next_point(&self.data.boxes[i], count, 0)).unwrap_or(0);
            if self.data.kind != Kind::Boxes {
                self.place(ui, true);
            }
            self.fill_points(ui);
        }
        if let Some(i) = self.data.selected {
            // A classe da caixa vira a escolhida (as novas saem iguais).
            let class = self.data.boxes[i].class;
            if class != self.data.class {
                self.data.class = class;
                self.data.syncing = true;
                self.lbClasses.set_item_index(ui, class as i64);
                self.data.syncing = false;
                self.show_prompt(ui);
            }
        }
        self.data.syncing = true;
        self.lbCaixas.set_item_index(ui, self.data.selected.map_or(-1, |s| s as i64));
        self.data.syncing = false;
        self.update_controls(ui);
        self.paint_selection(ui);
    }

    fn delete_selected(&mut self, ui: &mut Ui) {
        if let Some(i) = self.data.selected.take() {
            self.data.boxes.remove(i);
            self.save(ui);
        }
    }

    /// Desfaz (ou refaz) a última mudança, indo para a imagem dela se for outra.
    fn undo(&mut self, ui: &mut Ui, redo: bool) {
        if self.data.blocked.is_some() || self.data.images.is_empty() {
            return;
        }
        self.finish_drag(ui);
        let target = if redo { self.data.history.redo_image() } else { self.data.history.undo_image() }.map(Path::to_path_buf);
        let Some(target) = target else {
            self.lblDicaAnotar.set_text(ui, if redo { "Nada para refazer." } else { "Nada para desfazer." });
            return;
        };
        let Some(index) = self.data.images.iter().position(|i| *i == target) else {
            // A imagem saiu da pasta: o histórico dela não vale mais.
            self.data.history.clear();
            self.update_controls(ui);
            return;
        };
        if index != self.data.index {
            self.go(ui, index);
        }
        let seen = self.data.seen.get(index).copied().unwrap_or(false);
        let now = annotate::Snapshot { image: target, boxes: self.data.boxes.clone(), seen };
        let back = if redo { self.data.history.redo(now) } else { self.data.history.undo(now) };
        let Some(back) = back else { return };
        if let Err(e) = annotate::restore(&self.project(), &back) {
            let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            return;
        }
        if let Some(s) = self.data.seen.get_mut(index) {
            *s = back.seen;
        }
        self.data.boxes = back.boxes.clone();
        self.data.selected = None;
        self.data.before = Some(back);
        self.data.dirty = true;
        self.after_change(ui, true);
    }

    fn mark_empty(&mut self, ui: &mut Ui) -> Result<(), String> {
        if self.data.images.is_empty() || self.data.blocked.is_some() {
            return Ok(());
        }
        if !self.data.boxes.is_empty() {
            return Err("Esta imagem tem caixas: apague-as antes de marcá-la como sem objetos.".into());
        }
        self.save(ui);
        if self.project().train.advanced.annotate_next {
            if let Some(next) = self.next_unseen() {
                self.go(ui, next);
            }
        }
        Ok(())
    }

    // ---- O desenho ----

    fn bind_events(&mut self, ui: &mut Ui) {
        if std::mem::replace(&mut self.data.bound, true) {
            return;
        }
        let form = self.form.id;
        ui.on(self.imgFoto.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraAnotar, ui| f.place(ui, true));
        });
        for event in ["on_wheel", "on_gesture", "on_pointer_down", "on_pointer_move", "on_pointer_up", "on_dbl_click", "on_key_down"] {
            ui.on(self.lyArea.id, event, move |ui, _, args| {
                let args = args.clone();
                ui.with_form(form, move |f: &mut FraAnotar, ui| f.on_input(ui, event, &args));
            });
        }
    }

    /// Onde a imagem está agora: o zoom é o do `Image`, e aqui o mouse fica livre para desenhar.
    fn mapping(&self, ui: &Ui) -> Option<Mapping> {
        self.data.size?;
        let r = ImageView::image_rect(ui, self.imgFoto.id)?;
        Some(Mapping { origin: (r.x, r.y), size: (r.width, r.height) })
    }

    /// Volta à imagem inteira (as caixas, o `place` refaz).
    fn whole_picture(&self, ui: &mut Ui) {
        ImageView::set_view(ui, self.imgFoto.id, 1.0, PointF::ZERO);
    }

    /// Anda com a imagem ampliada.
    fn pan(&self, ui: &mut Ui, by: PointF) {
        if let Some(v) = ImageView::view(ui, self.imgFoto.id) {
            ImageView::set_view(ui, self.imgFoto.id, v.zoom, PointF::new(v.offset.x + by.x, v.offset.y + by.y));
        }
    }

    /// Amplia (ou reduz) `factor` vezes, com o ponto `at` da área parado no lugar.
    fn zoom_by(&self, ui: &mut Ui, factor: f32, at: PointF) {
        if let Some(v) = ImageView::view(ui, self.imgFoto.id) {
            ImageView::zoom_at(ui, self.imgFoto.id, v.zoom * factor, at);
        }
    }

    /// Põe a folha das caixas bem em cima da imagem; `redraw`: refaz as caixas.
    fn place(&mut self, ui: &mut Ui, redraw: bool) {
        if let Some(map) = self.mapping(ui) {
            self.lyFolha.set_left(ui, f64::from(map.origin.0));
            self.lyFolha.set_top(ui, f64::from(map.origin.1));
            self.lyFolha.set_width(ui, f64::from(map.size.0));
            self.lyFolha.set_height(ui, f64::from(map.size.1));
        }
        if redraw {
            self.draw_boxes(ui);
        }
    }

    /// O retângulo de uma caixa dentro da folha (em pixels da tela).
    fn sheet_rect(map: &Mapping, b: &NormBox) -> (f32, f32, f32, f32) {
        let (x, y) = map.to_sheet((b.x, b.y));
        (x, y, (b.w * map.size.0).max(2.0), (b.h * map.size.1).max(2.0))
    }

    fn set_rect(ui: &mut Ui, frame: &FraCaixaComponents, rect: (f32, f32, f32, f32)) {
        frame.form.set_left(ui, f64::from(rect.0));
        frame.form.set_top(ui, f64::from(rect.1));
        frame.form.set_width(ui, f64::from(rect.2));
        frame.form.set_height(ui, f64::from(rect.3));
    }

    fn draw_boxes(&mut self, ui: &mut Ui) {
        let old: Vec<ComponentId> = ui.children(self.lyFolha.id).iter().copied().filter(|c| *c != self.imgFoto.id).collect();
        ui.free_many(&old);
        self.data.frames.clear();
        self.data.rubber = None;
        let Some(map) = self.mapping(ui) else { return };
        for b in self.data.boxes.clone() {
            let Ok(frame) = FraCaixa::create_in(ui, self.lyFolha.id) else { continue };
            Self::set_rect(ui, &frame, Self::sheet_rect(&map, &b));
            let color = BOX_COLORS[b.class % BOX_COLORS.len()];
            frame.lblCaixa.set_text(ui, b.label.clone());
            frame.lblCaixa.set_text_color(ui, ColorRef::token(color));
            frame.rcCaixa.set_stroke(ui, ColorRef::token(if self.data.kind == Kind::Polygons { "transparent" } else { color }));
            self.data.frames.push(frame);
        }
        self.draw_shapes(ui, &map);
        self.data.hints.clear();
        for b in self.current_suggestions() {
            let Ok(frame) = FraCaixa::create_in(ui, self.lyFolha.id) else { continue };
            Self::set_rect(ui, &frame, Self::sheet_rect(&map, &b));
            let color = BOX_COLORS[b.class % BOX_COLORS.len()];
            let score = b.score.map_or(String::new(), |s| format!(" {:.0}%", s * 100.0));
            frame.lblCaixa.set_text(ui, format!("{}{score}?", b.label));
            frame.lblCaixa.set_text_color(ui, ColorRef::token(color));
            frame.rcCaixa.set_stroke(ui, ColorRef::token(color));
            frame.rcCaixa.set_stroke_dash(ui, &[5.0, 4.0]);
            frame.rcCaixa.set_stroke_width(ui, 1.5);
            self.data.hints.push(frame);
        }
        self.draw_assist(ui, &map);
        self.paint_selection(ui);
    }

    /// A caixa selecionada fica mais grossa e levemente pintada.
    fn paint_selection(&mut self, ui: &mut Ui) {
        if self.data.kind == Kind::Polygons {
            return;
        }
        for (i, frame) in self.data.frames.clone().iter().enumerate() {
            let on = self.data.selected == Some(i);
            let color = BOX_COLORS[self.data.boxes.get(i).map_or(0, |b| b.class) % BOX_COLORS.len()];
            frame.rcCaixa.set_stroke_width(ui, if on { 3.5 } else { 2.0 });
            frame.rcCaixa.set_fill(ui, if on { ColorRef::token(&format!("{color}/15")) } else { ColorRef::token("transparent") });
        }
    }

    /// Termina um arrasto que ficou pela metade (o botão solto fora da área).
    fn finish_drag(&mut self, ui: &mut Ui) {
        if let Some(Drag::Edit { moved: true, .. } | Drag::Vertex { moved: true, .. } | Drag::Point { moved: true, .. }) = self.data.drag {
            self.data.drag = None;
            self.save(ui);
        }
        self.data.drag = None;
        if let Some(rubber) = self.data.rubber.take() {
            ui.free(rubber.form.id);
        }
    }

    fn on_input(&mut self, ui: &mut Ui, event: &str, args: &EventArgs) {
        if self.data.blocked.is_some() || self.data.images.is_empty() {
            return;
        }
        match (event, args) {
            ("on_wheel", EventArgs::Wheel(e)) => {
                // Um dente da roda vem com 100: cerca de 20%.
                self.zoom_by(ui, 1.0018f32.powf(e.delta.y.clamp(-400.0, 400.0)), e.position);
                self.place(ui, true);
            }
            ("on_gesture", EventArgs::Gesture(e)) => {
                self.zoom_by(ui, e.delta_scale, e.center);
                self.pan(ui, e.pan);
                self.place(ui, true);
            }
            ("on_pointer_down", EventArgs::Pointer(e)) => {
                let _ = ui.set_focus(self.lyArea.id);
                self.pointer_down(ui, e);
            }
            ("on_pointer_move", EventArgs::Pointer(e)) => self.pointer_move(ui, e),
            ("on_pointer_up", EventArgs::Pointer(e)) => self.pointer_up(ui, e),
            ("on_dbl_click", _) => {
                if self.data.kind == Kind::Polygons && !self.data.drawing.is_empty() {
                    self.close_drawing(ui);
                } else {
                    // O segundo clique já começou uma caixa: com a imagem noutro lugar, o soltar a gravaria.
                    self.finish_drag(ui);
                    self.whole_picture(ui);
                    self.place(ui, true);
                }
            }
            ("on_key_down", EventArgs::Key(k)) => {
                if self.key(ui, k) {
                    ui.suppress_key();
                }
            }
            _ => {}
        }
    }

    fn pointer_down(&mut self, ui: &mut Ui, e: &PointerEvent) {
        self.finish_drag(ui);
        let at = (e.position.x, e.position.y);
        if e.button != PointerButton::Primary {
            self.data.drag = Some(Drag::Pan { last: at });
            self.lyArea.set_cursor(ui, CursorShape::Grabbing);
            return;
        }
        let Some(map) = self.mapping(ui) else { return };
        let p = map.to_norm(at);
        let tol = map.tolerance(GRAB_PX);
        let kind = self.data.kind;
        if self.data.assist_on && self.assist_kind() {
            // Na varinha, todo clique (ou caixa arrastada) é um pedido ao SAM.
            if (0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1) {
                self.data.drag = Some(Drag::Draw { from: p });
            }
            return;
        }
        if kind == Kind::Polygons {
            return self.polygon_down(ui, p, tol, e.modifiers.shift);
        }
        if kind == Kind::Points && self.points_down(ui, p, tol, e.modifiers.shift) {
            return;
        }
        match annotate::hit(&self.data.boxes, self.data.selected, p, tol) {
            Some((index, handle)) => {
                self.select(ui, Some(index));
                let original = self.data.boxes[index].clone();
                self.data.drag = Some(Drag::Edit { index, handle, from: p, original, moved: false });
            }
            None => {
                let hints = self.current_suggestions();
                if let Some((index, _)) = annotate::hit(&hints, None, p, map.tolerance(GRAB_PX)) {
                    self.accept(ui, Some(index));
                    return;
                }
                self.select(ui, None);
                if self.data.classes.is_empty() {
                    self.lblDicaAnotar.set_text(ui, "Antes de desenhar, crie uma classe ao lado (o nome e Adicionar).");
                    let _ = ui.set_focus(self.edtClasse.id);
                    return;
                }
                if (0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1) {
                    self.data.drag = Some(Drag::Draw { from: p });
                }
            }
        }
    }

    fn pointer_move(&mut self, ui: &mut Ui, e: &PointerEvent) {
        let at = (e.position.x, e.position.y);
        let Some(drag) = self.data.drag.clone() else {
            // Sem arrasto: o cursor diz o que o clique faria.
            if let Some(map) = self.mapping(ui) {
                let p = map.to_norm(at);
                let cursor = match self.data.kind {
                    _ if self.data.assist_on && self.assist_kind() => CursorShape::Crosshair,
                    Kind::Polygons if self.data.drawing.is_empty() && annotate::hit_polygon(&self.data.boxes, p).is_some() => CursorShape::Move,
                    Kind::Polygons => CursorShape::Crosshair,
                    _ => annotate::cursor(annotate::hit(&self.data.boxes, self.data.selected, p, map.tolerance(GRAB_PX)).map(|h| h.1)),
                };
                self.lyArea.set_cursor(ui, cursor);
            }
            return;
        };
        match drag {
            Drag::Pan { last } => {
                self.pan(ui, PointF::new(at.0 - last.0, at.1 - last.1));
                self.data.drag = Some(Drag::Pan { last: at });
                self.place(ui, false);
            }
            Drag::Draw { from } => {
                let Some(map) = self.mapping(ui) else { return };
                let (x, y, w, h) = annotate::from_corners(from, map.to_norm(at));
                let b = NormBox { x, y, w, h, ..NormBox::default() };
                let rect = Self::sheet_rect(&map, &b);
                let rubber = match self.data.rubber {
                    Some(r) => r,
                    None => {
                        let Ok(frame) = FraCaixa::create_in(ui, self.lyFolha.id) else { return };
                        let color = BOX_COLORS[self.data.class % BOX_COLORS.len()];
                        frame.rcCaixa.set_stroke(ui, ColorRef::token(color));
                        frame.rcCaixa.set_stroke_dash(ui, &[6.0, 4.0]);
                        frame.lblCaixa.set_text_color(ui, ColorRef::token(color));
                        frame.lblCaixa.set_text(ui, annotate::class_name(&self.data.classes, self.data.class));
                        self.data.rubber = Some(frame);
                        frame
                    }
                };
                Self::set_rect(ui, &rubber, rect);
            }
            Drag::Edit { index, handle, from, original, .. } => {
                let Some(map) = self.mapping(ui) else { return };
                let p = map.to_norm(at);
                let d = (p.0 - from.0, p.1 - from.1);
                let moved = if handle == Handle::Move && self.data.kind != Kind::Boxes {
                    annotate::shift_shape(&original, d)
                } else {
                    annotate::drag(&original, handle, d)
                };
                let rect = Self::sheet_rect(&map, &moved);
                self.data.boxes[index] = moved;
                self.data.drag = Some(Drag::Edit { index, handle, from, original, moved: true });
                if self.data.kind == Kind::Boxes {
                    if let Some(frame) = self.data.frames.get(index).copied() {
                        Self::set_rect(ui, &frame, rect);
                    }
                } else {
                    self.place(ui, true);
                }
            }
            Drag::Vertex { index, vertex, .. } => {
                let Some(map) = self.mapping(ui) else { return };
                let p = map.to_norm(at);
                let b = &mut self.data.boxes[index];
                if let Some(v) = b.polygon.get_mut(vertex) {
                    *v = (p.0.clamp(0.0, 1.0), p.1.clamp(0.0, 1.0));
                }
                annotate::fit_polygon(b);
                self.data.drag = Some(Drag::Vertex { index, vertex, moved: true });
                self.place(ui, true);
            }
            Drag::Point { index, point, .. } => {
                let Some(map) = self.mapping(ui) else { return };
                let p = map.to_norm(at);
                if let Some(k) = self.data.boxes[index].points.get_mut(point) {
                    *k = (p.0.clamp(0.0, 1.0), p.1.clamp(0.0, 1.0), k.2.max(1.0));
                }
                self.data.drag = Some(Drag::Point { index, point, moved: true });
                self.place(ui, true);
            }
        }
    }

    fn pointer_up(&mut self, ui: &mut Ui, e: &PointerEvent) {
        let Some(drag) = self.data.drag.take() else { return };
        match drag {
            Drag::Pan { .. } => self.lyArea.set_cursor(ui, CursorShape::Crosshair),
            Drag::Draw { from } => {
                if let Some(rubber) = self.data.rubber.take() {
                    ui.free(rubber.form.id);
                }
                let Some(map) = self.mapping(ui) else { return };
                let (x, y, w, h) = annotate::from_corners(from, map.to_norm((e.position.x, e.position.y)));
                // Pequena demais (um clique sem querer): não vira caixa.
                let min = self.project().train.advanced.annotate_min_px.max(1) as f32;
                let (iw, ih) = self.data.size.map_or((1.0, 1.0), |(w, h)| (w as f32, h as f32));
                let small = w * iw < min || h * ih < min;
                if self.data.assist_on && self.assist_kind() {
                    // Um clique é um ponto (Shift: não é do objeto); um arrasto, a caixa em volta.
                    if small {
                        self.assist_ask(ui, Some((from.0, from.1, !e.modifiers.shift)), None);
                    } else {
                        self.assist_ask(ui, None, Some((x, y, w, h)));
                    }
                    return;
                }
                if small {
                    return;
                }
                let class = self.data.class;
                let label = annotate::class_name(&self.data.classes, class);
                let points = if self.data.kind == Kind::Points { vec![(0.0, 0.0, 0.0); self.data.schema.names.len()] } else { Vec::new() };
                self.data.boxes.push(NormBox { label, class, x, y, w, h, points, ..NormBox::default() });
                self.data.selected = Some(self.data.boxes.len() - 1);
                self.data.point = 0;
                self.save(ui);
            }
            Drag::Edit { moved, .. } | Drag::Vertex { moved, .. } | Drag::Point { moved, .. } => {
                if moved {
                    self.save(ui);
                }
            }
        }
    }

    /// As teclas da área: devolve se a tecla foi usada.
    fn key(&mut self, ui: &mut Ui, k: &KeyEvent) -> bool {
        if (k.modifiers.ctrl || k.modifiers.meta) && !k.modifiers.alt {
            match k.key {
                Key::Char('z' | 'Z') => self.undo(ui, k.modifiers.shift),
                Key::Char('y' | 'Y') => self.undo(ui, true),
                _ => return false,
            }
            return true;
        }
        if k.modifiers.ctrl || k.modifiers.alt || k.modifiers.meta {
            return false;
        }
        match k.key {
            Key::Char(c @ '1'..='9') => {
                self.choose_class(ui, c as usize - '1' as usize);
            }
            Key::Enter if self.data.assist_shape.is_some() => self.accept_assist(ui),
            Key::Escape if self.data.assist_on && !self.data.assist_prompt.is_empty() => {
                self.clear_assist_prompt();
                self.data.assist_note.clear();
                self.place(ui, true);
                self.show_status(ui, false);
            }
            Key::Char('w') if self.assist_kind() => {
                if let Err(e) = self.toggle_assist(ui) {
                    self.lblDicaAnotar.set_text(ui, e);
                }
            }
            Key::Backspace if !self.data.drawing.is_empty() => {
                self.data.drawing.pop();
                self.place(ui, true);
                self.show_status(ui, false);
            }
            Key::Delete | Key::Backspace => self.delete_selected(ui),
            Key::Enter if !self.data.drawing.is_empty() => self.close_drawing(ui),
            Key::Char('v') if self.data.kind == Kind::Points => self.toggle_visible(ui),
            Key::Char('x') if self.data.kind == Kind::Points => self.clear_point(ui),
            Key::Left | Key::Char('a') => {
                if self.data.index > 0 {
                    self.go(ui, self.data.index - 1);
                }
            }
            Key::Right | Key::Char('d') => {
                if self.data.index + 1 < self.data.images.len() {
                    self.go(ui, self.data.index + 1);
                }
            }
            Key::Char('n') => {
                if let Some(next) = self.next_unseen() {
                    self.go(ui, next);
                }
            }
            Key::Char('e') => {
                if let Err(e) = self.mark_empty(ui) {
                    self.lblDicaAnotar.set_text(ui, e);
                }
            }
            Key::Escape => {
                self.finish_drag(ui);
                if !self.data.drawing.is_empty() {
                    self.data.drawing.clear();
                    self.place(ui, true);
                    self.show_status(ui, false);
                } else {
                    self.select(ui, None);
                }
            }
            Key::Enter if !self.current_suggestions().is_empty() => self.accept(ui, None),
            Key::Char('s') if self.data.kind == Kind::Boxes => {
                if let Err(e) = self.toggle_suggest(ui) {
                    self.data.note = e;
                    self.show_suggestion_bar(ui);
                }
            }
            _ => return false,
        }
        true
    }

    // ---- Contornos e pontos ----

    /// Arruma a tela para o tipo do projeto: a seção dos pontos só nos pontos-chave, as
    /// sugestões só nas caixas, e as dicas de cada um.
    fn setup_kind(&mut self, ui: &mut Ui) {
        let kind = self.data.kind;
        self.lyPontos.set_visible(ui, kind == Kind::Points);
        let boxes = kind == Kind::Boxes;
        // O Sugerir vale nos três (as caixas, o contorno do SAM 3 e os pontos do ViTPose e do
        // MediaPipe); a pergunta em inglês, só nas fontes por texto (caixas e contornos).
        let text = matches!(kind, Kind::Boxes | Kind::Polygons);
        self.lblPergunta.set_visible(ui, text);
        self.lyPergunta.set_visible(ui, text);
        self.btnSugerir.set_visible(ui, true);
        self.btnDuvidosas.set_visible(ui, boxes);
        let assisted = matches!(kind, Kind::Boxes | Kind::Polygons);
        self.btnAssistida.set_visible(ui, assisted);
        if !assisted {
            self.stop_assist();
        }
        self.lySugestoes.set_visible(ui, self.lySugestoes.visible(ui));
        // Nos pontos-chave a seção dos pontos precisa de espaço: as listas encolhem.
        let points = kind == Kind::Points;
        self.lbClasses.set_height(ui, if points { 76.0 } else { 120.0 });
        self.lbCaixas.set_height(ui, if points { 76.0 } else { 110.0 });
        self.lblClassesDica.set_text(ui, match kind {
            Kind::Boxes => "A escolhida vale para as caixas novas (ou as teclas 1 a 9). Com uma caixa selecionada, troca a dela.",
            Kind::Polygons => "A escolhida vale para os contornos novos (ou as teclas 1 a 9). Com um selecionado, troca a dele.",
            Kind::Points => "A escolhida vale para os objetos novos (ou as teclas 1 a 9). Com um selecionado, troca a dele.",
        });
        self.lblCaixasTitulo.set_text(ui, match kind {
            Kind::Boxes => "Caixas desta imagem",
            Kind::Polygons => "Contornos desta imagem",
            Kind::Points => "Objetos desta imagem",
        });
        self.btnApagarCaixa.set_text(ui, match kind {
            Kind::Boxes => "Apagar a caixa",
            Kind::Polygons => "Apagar o contorno",
            Kind::Points => "Apagar o objeto",
        });
        let text = match kind {
            Kind::Boxes => "Arraste na imagem para desenhar uma caixa. Clique numa caixa para selecionar; arraste o miolo para mover e as bordas para mudar o tamanho.\nRoda do mouse: zoom. Botão direito arrastando: mover a imagem. Dois cliques fora das caixas: a imagem inteira.\nTeclas: 1 a 9 classe · Delete apaga · Ctrl+Z/Ctrl+Y: desfazer/refazer · A/D ou setas: anterior/próxima · N: próxima não anotada · E: sem objetos · S: sugerir · W: anotação assistida · Enter: aceitar as sugeridas · Esc: solta a seleção.",
            Kind::Polygons => "Clique em volta do objeto, ponto a ponto; clique no primeiro ponto, dê dois cliques ou Enter para fechar (Backspace tira o último, Esc cancela).\nClique num contorno para selecionar; arraste o miolo para mover e um vértice para ajustar. Shift+clique num lado põe um vértice; Shift+clique num vértice tira.\nTeclas: 1 a 9 classe · Delete apaga · Ctrl+Z/Ctrl+Y: desfazer/refazer · A/D: anterior/próxima · N: próxima não anotada · E: sem objetos · W: anotação assistida (o SAM contorna o objeto clicado).",
            Kind::Points => "Arraste para a caixa de um objeto; depois cada clique marca o ponto escolhido na lista Pontos e passa ao seguinte. Arraste um ponto para ajustar; Shift+clique nele tira.\nV: o ponto escolhido fica visível ou escondido (atrás de algo) · X: tira o ponto · Esc: solta o objeto.\nTeclas: 1 a 9 classe · Delete apaga o objeto · Ctrl+Z/Ctrl+Y · A/D · N · E.",
        };
        self.lblAtalhos.set_text(ui, text);
        self.edtEsqueleto.set_text(ui, skeleton_text(&self.data.schema.skeleton));
    }

    /// A dica do momento (desenhando um contorno, ou o ponto que o próximo clique marca).
    fn mode_hint(&self) -> Option<String> {
        if self.data.assist_on {
            let base = "Assistida: clique no objeto (de novo para incluir uma parte, Shift+clique para tirar, arraste para uma caixa em volta). Enter aceita, Esc limpa.";
            return Some(if self.data.assist_note.is_empty() { base.to_string() } else { format!("{} · {base}", self.data.assist_note) });
        }
        if !self.data.assist_note.is_empty() {
            return Some(self.data.assist_note.clone());
        }
        if !self.data.drawing.is_empty() {
            return Some(format!(
                "Contorno com {}: clique no primeiro ponto, dois cliques ou Enter fecham; Backspace tira o último; Esc cancela.",
                store::plural(self.data.drawing.len(), "ponto", "pontos")
            ));
        }
        if self.data.kind != Kind::Points {
            return None;
        }
        if self.data.schema.names.is_empty() {
            return Some("Defina os pontos de cada objeto ao lado (o nome e +), na ordem, antes de marcar.".into());
        }
        let b = self.data.boxes.get(self.data.selected?)?;
        let name = self.data.schema.names.get(self.data.point)?;
        let marked = b.points.get(self.data.point).is_some_and(|p| p.2 > 0.0);
        Some(if marked {
            format!("Ponto {} ({name}) marcado: arraste-o para mudar de lugar; V: visível ou escondido; X: tira.", self.data.point + 1)
        } else {
            format!("Clique na imagem para marcar o ponto {} ({name}). Se ele não aparece, escolha outro na lista.", self.data.point + 1)
        })
    }

    /// A lista dos pontos do objeto selecionado (ou só os nomes, sem objeto).
    fn fill_points(&mut self, ui: &mut Ui) {
        if self.data.kind != Kind::Points {
            return;
        }
        let selected = self.data.selected.and_then(|i| self.data.boxes.get(i));
        let items: Vec<String> = self
            .data
            .schema
            .names
            .iter()
            .enumerate()
            .map(|(k, name)| {
                let state = match selected.and_then(|b| b.points.get(k)).map(|p| p.2) {
                    None => String::new(),
                    Some(v) if v >= 2.0 => " · visível".into(),
                    Some(v) if v > 0.0 => " · escondido".into(),
                    Some(_) => " · falta".into(),
                };
                format!("{}. {name}{state}", k + 1)
            })
            .collect();
        self.data.syncing = true;
        self.lbPontos.set_items(ui, &items);
        let index = if self.data.schema.names.is_empty() { -1 } else { self.data.point.min(self.data.schema.names.len() - 1) as i64 };
        self.lbPontos.set_item_index(ui, index);
        self.data.syncing = false;
    }

    /// Um caminho (contorno ou linhas) na folha, nos pixels da tela.
    fn add_path(&self, ui: &mut Ui, pieces: &[Vec<(f32, f32)>], closed: bool, color: &str, fill: Option<u8>, width: f32) {
        let Some((rect, data)) = annotate::svg_path(pieces, closed) else { return };
        let Ok(frame) = FraForma::create_in(ui, self.lyFolha.id) else { return };
        frame.form.set_left(ui, f64::from(rect.0));
        frame.form.set_top(ui, f64::from(rect.1));
        frame.form.set_width(ui, f64::from(rect.2));
        frame.form.set_height(ui, f64::from(rect.3));
        frame.pthForma.set_data(ui, data);
        frame.pthForma.set_stroke(ui, ColorRef::token(color));
        frame.pthForma.set_stroke_width(ui, f64::from(width));
        let fill = fill.map_or("transparent".to_string(), |a| format!("{color}/{a}"));
        frame.pthForma.set_fill(ui, ColorRef::token(&fill));
    }

    /// Um ponto redondo na folha (`filled`: cheio; senão só o contorno, para os escondidos).
    fn add_dot(&self, ui: &mut Ui, center: (f32, f32), size: f32, color: &str, filled: bool) {
        let Ok(frame) = FraPonto::create_in(ui, self.lyFolha.id) else { return };
        frame.form.set_left(ui, f64::from(center.0 - size / 2.0));
        frame.form.set_top(ui, f64::from(center.1 - size / 2.0));
        frame.form.set_width(ui, f64::from(size));
        frame.form.set_height(ui, f64::from(size));
        frame.elpPonto.set_fill(ui, ColorRef::token(if filled { color } else { "#FFFFFF" }));
        frame.elpPonto.set_stroke(ui, ColorRef::token(if filled { "#FFFFFF" } else { color }));
    }

    /// Os contornos, os pontos com o esqueleto e o contorno sendo desenhado.
    fn draw_shapes(&mut self, ui: &mut Ui, map: &Mapping) {
        let at = |n: (f32, f32)| map.to_sheet(n);
        let boxes = self.data.boxes.clone();
        for (i, b) in boxes.iter().enumerate() {
            let color = BOX_COLORS[b.class % BOX_COLORS.len()];
            let selected = self.data.selected == Some(i);
            match self.data.kind {
                Kind::Polygons if b.polygon.len() >= 3 => {
                    let points: Vec<(f32, f32)> = b.polygon.iter().map(|p| at(*p)).collect();
                    self.add_path(ui, &[points.clone()], true, color, Some(if selected { 40 } else { 20 }), if selected { 3.0 } else { 2.0 });
                    if selected {
                        for p in points {
                            self.add_dot(ui, p, 9.0, color, true);
                        }
                    }
                }
                Kind::Points => {
                    let lines: Vec<Vec<(f32, f32)>> = self
                        .data
                        .schema
                        .skeleton
                        .iter()
                        .filter_map(|(a, c)| {
                            let (pa, pc) = (b.points.get(*a)?, b.points.get(*c)?);
                            (pa.2 > 0.0 && pc.2 > 0.0).then(|| vec![at((pa.0, pa.1)), at((pc.0, pc.1))])
                        })
                        .collect();
                    self.add_path(ui, &lines, false, color, None, 2.0);
                    for (k, p) in b.points.iter().enumerate() {
                        if p.2 > 0.0 {
                            let size = if selected && k == self.data.point { 14.0 } else { 10.0 };
                            self.add_dot(ui, at((p.0, p.1)), size, color, p.2 >= 2.0);
                        }
                    }
                }
                _ => {}
            }
        }
        if !self.data.drawing.is_empty() {
            let color = BOX_COLORS[self.data.class % BOX_COLORS.len()];
            let points: Vec<(f32, f32)> = self.data.drawing.iter().map(|p| at(*p)).collect();
            self.add_path(ui, &[points.clone()], false, color, None, 2.0);
            for (k, p) in points.into_iter().enumerate() {
                self.add_dot(ui, p, if k == 0 { 13.0 } else { 9.0 }, color, k != 0);
            }
        }
    }

    /// O clique na segmentação: continua o contorno sendo desenhado, pega um vértice ou um
    /// contorno, ou começa um contorno novo.
    fn polygon_down(&mut self, ui: &mut Ui, p: (f32, f32), tol: (f32, f32), shift: bool) {
        if !self.data.drawing.is_empty() {
            let closes = self.data.drawing.len() >= 3 && annotate::near_vertex(&self.data.drawing[..1], p, tol).is_some();
            if closes {
                self.close_drawing(ui);
            } else {
                self.data.drawing.push((p.0.clamp(0.0, 1.0), p.1.clamp(0.0, 1.0)));
                self.place(ui, true);
                self.show_status(ui, false);
            }
            return;
        }
        if let Some(i) = self.data.selected {
            let polygon = self.data.boxes[i].polygon.clone();
            if let Some(vertex) = annotate::near_vertex(&polygon, p, tol) {
                if shift {
                    if polygon.len() > 3 {
                        self.data.boxes[i].polygon.remove(vertex);
                        annotate::fit_polygon(&mut self.data.boxes[i]);
                        self.save(ui);
                    }
                    return;
                }
                self.data.drag = Some(Drag::Vertex { index: i, vertex, moved: false });
                return;
            }
            if shift {
                if let Some((side, q)) = annotate::near_edge(&polygon, p, tol) {
                    self.data.boxes[i].polygon.insert(side + 1, q);
                    self.place(ui, true);
                    self.data.drag = Some(Drag::Vertex { index: i, vertex: side + 1, moved: true });
                    return;
                }
            }
        }
        if let Some(index) = annotate::hit_polygon(&self.data.boxes, p) {
            self.select(ui, Some(index));
            let original = self.data.boxes[index].clone();
            self.data.drag = Some(Drag::Edit { index, handle: Handle::Move, from: p, original, moved: false });
            return;
        }
        self.select(ui, None);
        if self.data.classes.is_empty() {
            self.lblDicaAnotar.set_text(ui, "Antes de desenhar, crie uma classe ao lado (o nome e Adicionar).");
            let _ = ui.set_focus(self.edtClasse.id);
            return;
        }
        if (0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1) {
            self.data.drawing.push(p);
            self.place(ui, true);
            self.show_status(ui, false);
        }
    }

    /// Fecha o contorno sendo desenhado: vira um objeto da classe escolhida e é gravado.
    fn close_drawing(&mut self, ui: &mut Ui) {
        let tol = self.mapping(ui).map_or((0.005, 0.005), |m| m.tolerance(3.0));
        let drawn = std::mem::take(&mut self.data.drawing);
        let Some(polygon) = annotate::close_polygon(&drawn, tol) else {
            self.lblDicaAnotar.set_text(ui, "Um contorno precisa de pelo menos três pontos diferentes.");
            self.place(ui, true);
            return;
        };
        let class = self.data.class;
        let mut b = NormBox { label: annotate::class_name(&self.data.classes, class), class, polygon, ..NormBox::default() };
        annotate::fit_polygon(&mut b);
        self.data.boxes.push(b);
        self.data.selected = Some(self.data.boxes.len() - 1);
        self.save(ui);
    }

    /// O clique nos pontos-chave: pega um ponto marcado ou marca o ponto escolhido no objeto
    /// selecionado. Devolve `false` para seguir como nas caixas (selecionar, desenhar a caixa).
    fn points_down(&mut self, ui: &mut Ui, p: (f32, f32), tol: (f32, f32), shift: bool) -> bool {
        // Um ponto já marcado: o do selecionado primeiro.
        let mut order: Vec<usize> = (0..self.data.boxes.len()).collect();
        if let Some(s) = self.data.selected {
            order.retain(|i| *i != s);
            order.insert(0, s);
        }
        for index in order {
            if let Some(point) = annotate::near_point(&self.data.boxes[index].points, p, tol) {
                if self.data.selected != Some(index) {
                    self.select(ui, Some(index));
                }
                self.data.point = point;
                if shift {
                    self.data.boxes[index].points[point] = (0.0, 0.0, 0.0);
                    self.save(ui);
                } else {
                    self.data.drag = Some(Drag::Point { index, point, moved: false });
                    self.fill_points(ui);
                    self.place(ui, true);
                    self.show_status(ui, false);
                }
                return true;
            }
        }
        // Marcar o ponto escolhido no objeto selecionado (as bordas da caixa ainda redimensionam).
        let Some(index) = self.data.selected else { return false };
        let count = self.data.schema.names.len();
        if count == 0 || self.data.point >= count || !(0.0..=1.0).contains(&p.0) || !(0.0..=1.0).contains(&p.1) {
            return false;
        }
        let b = &self.data.boxes[index];
        let on_edge = matches!(annotate::hit(std::slice::from_ref(b), Some(0), p, tol), Some((_, h)) if h != Handle::Move);
        let pending = annotate::next_point(b, count, 0).is_some() || b.points.get(self.data.point).is_some_and(|k| k.2 <= 0.0);
        if on_edge || !pending {
            return false;
        }
        let b = &mut self.data.boxes[index];
        b.points.resize(count.max(b.points.len()), (0.0, 0.0, 0.0));
        b.points[self.data.point] = (p.0, p.1, 2.0);
        let next = annotate::next_point(b, count, self.data.point + 1);
        if let Some(next) = next {
            self.data.point = next;
        }
        self.save(ui);
        true
    }

    /// V: o ponto escolhido fica visível ou escondido (atrás de algo, mas no lugar).
    fn toggle_visible(&mut self, ui: &mut Ui) {
        let Some(index) = self.data.selected else { return };
        let Some(k) = self.data.boxes[index].points.get_mut(self.data.point) else { return };
        if k.2 <= 0.0 {
            return;
        }
        k.2 = if k.2 >= 2.0 { 1.0 } else { 2.0 };
        self.save(ui);
    }

    /// X: tira o ponto escolhido (fica "falta").
    fn clear_point(&mut self, ui: &mut Ui) {
        let Some(index) = self.data.selected else { return };
        let Some(k) = self.data.boxes[index].points.get_mut(self.data.point) else { return };
        if k.2 > 0.0 {
            *k = (0.0, 0.0, 0.0);
            self.save(ui);
        }
    }

    /// Grava os pontos do projeto e relê a imagem (as anotações ganham os pontos novos).
    fn save_schema(&mut self, ui: &mut Ui, schema: annotate::Schema) -> Result<(), String> {
        let project = self.project();
        annotate::set_schema(&project, &schema)?;
        self.data.schema = annotate::schema(&project);
        self.data.dirty = true;
        // Mudou o arquivo de todas as imagens: o desfazer não volta para antes disso.
        self.data.history.clear();
        self.edtEsqueleto.set_text(ui, skeleton_text(&self.data.schema.skeleton));
        self.reload_current(ui);
        Ok(())
    }

    fn add_point_name(&mut self, ui: &mut Ui) -> Result<(), String> {
        let mut schema = self.data.schema.clone();
        schema.names.push(self.edtPonto.text(ui));
        self.save_schema(ui, schema)?;
        self.edtPonto.set_text(ui, "");
        Ok(())
    }

    fn save_skeleton(&mut self, ui: &mut Ui) -> Result<(), String> {
        let skeleton = parse_skeleton(&self.edtEsqueleto.text(ui), self.data.schema.names.len())?;
        let schema = annotate::Schema { skeleton, ..self.data.schema.clone() };
        self.save_schema(ui, schema)
    }

    // ---- As sugestões ----

    fn current_path(&self) -> Option<PathBuf> {
        self.data.images.get(self.data.index).cloned()
    }

    fn current_suggestions(&self) -> Vec<NormBox> {
        self.current_path().and_then(|p| self.data.suggestions.get(&p).cloned()).unwrap_or_default()
    }

    /// Some com as sugestões que caem em cima de uma caixa já anotada (o mesmo objeto).
    fn prune_suggestions(&mut self) {
        let Some(path) = self.current_path() else { return };
        let boxes = &self.data.boxes;
        if let Some(list) = self.data.suggestions.get_mut(&path) {
            list.retain(|s| boxes.iter().all(|b| suggest::iou(s, b) < 0.5));
            if list.is_empty() {
                self.data.suggestions.remove(&path);
            }
        }
    }

    /// Aceita uma sugestão (`None`: todas da imagem): viram caixas e são gravadas.
    fn accept(&mut self, ui: &mut Ui, index: Option<usize>) {
        let Some(path) = self.current_path() else { return };
        let Some(list) = self.data.suggestions.get_mut(&path) else { return };
        let taken: Vec<NormBox> = match index {
            Some(i) if i < list.len() => vec![list.remove(i)],
            Some(_) => return,
            None => std::mem::take(list),
        };
        if list.is_empty() {
            self.data.suggestions.remove(&path);
        }
        for mut b in taken {
            b.score = None;
            self.data.boxes.push(b);
        }
        self.data.selected = index.map(|_| self.data.boxes.len() - 1);
        self.save(ui);
    }

    /// O Sugerir: começa um pedido, ou para o que está rodando.
    fn toggle_suggest(&mut self, ui: &mut Ui) -> Result<(), String> {
        if self.data.worker.is_some() {
            self.stop_suggesting();
            self.data.note = "Parado.".into();
            self.update_controls(ui);
            self.show_suggestion_bar(ui);
            return Ok(());
        }
        let Some(current) = self.current_path() else { return Ok(()) };
        let project = self.project();
        // Esta imagem e as próximas não vistas que ainda não têm sugestão.
        let mut images = vec![current.clone()];
        let n = self.data.images.len();
        let batch = project.train.advanced.suggest_batch as usize;
        for k in 1..n {
            if images.len() > batch {
                break;
            }
            let i = (self.data.index + k) % n;
            let path = &self.data.images[i];
            if !self.data.seen.get(i).copied().unwrap_or(true) && !self.data.suggestions.contains_key(path) {
                images.push(path.clone());
            }
        }
        let req = suggest::Request { images: &images, source: "", threshold: None, busy: session::training() };
        let (process, rx, source) = suggest::start(&project, &req)?;
        self.data.suggestions.remove(&current);
        self.data.measure_note = false;
        self.data.note = format!("{}: começando ({})...", suggest::label(source), store::plural(images.len(), "imagem", "imagens"));
        self.listen(ui, process, rx, source);
        self.after_change(ui, false);
        Ok(())
    }

    /// Passa a receber os eventos do worker que começou.
    fn listen(&mut self, ui: &mut Ui, process: Process, rx: std::sync::mpsc::Receiver<Output>, source: &'static str) {
        self.data.worker = Some(process);
        self.data.source = source;
        let poster = ui.poster();
        let form = self.form.id;
        crate::worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraAnotar, ui| f.on_suggest_output(ui, batch));
            });
        });
        self.update_controls(ui);
    }

    /// O Medir: a fonte das opções nas imagens já anotadas, comparada com as caixas delas (ou
    /// para a medição que está rodando).
    fn toggle_measure(&mut self, ui: &mut Ui) -> Result<(), String> {
        if self.data.worker.is_some() {
            self.stop_suggesting();
            self.data.note = "Parado.".into();
            self.update_controls(ui);
            self.show_suggestion_bar(ui);
            return Ok(());
        }
        let project = self.project();
        let images = suggest::measure_images(&project, project.train.advanced.suggest_measure as usize);
        if images.is_empty() {
            return Err("Ainda não há imagens anotadas para medir: anote algumas antes.".into());
        }
        let truth: Vec<(PathBuf, Vec<NormBox>)> =
            images.iter().map(|p| (p.clone(), annotate::read(&project, p, &self.data.classes).unwrap_or_default())).collect();
        let req = suggest::Request { images: &images, source: "", threshold: Some(suggest::MEASURE_THRESHOLD), busy: session::training() };
        let (process, rx, source) = suggest::start(&project, &req)?;
        self.data.measuring = Some(truth);
        self.data.measured.clear();
        self.data.measure_note = true;
        self.data.note = format!("Medindo ({}) em {}...", suggest::label(source), store::plural(images.len(), "imagem anotada", "imagens anotadas"));
        self.listen(ui, process, rx, source);
        self.show_suggestion_bar(ui);
        Ok(())
    }

    /// O Duvidosas: o modelo do projeto nas imagens não vistas, e a fila da mais duvidosa para
    /// a menos (ou para o que está rodando).
    fn toggle_doubt(&mut self, ui: &mut Ui) -> Result<(), String> {
        if self.data.worker.is_some() {
            self.stop_suggesting();
            self.data.note = "Parado.".into();
            self.update_controls(ui);
            self.show_suggestion_bar(ui);
            return Ok(());
        }
        let project = self.project();
        if suggest::project_onnx(&project).is_none() {
            return Err("O Duvidosas usa o modelo do projeto: treine antes.".into());
        }
        let images = suggest::unseen_images(&project, suggest::DOUBT_POOL);
        if images.is_empty() {
            return Err("Todas as imagens já foram vistas.".into());
        }
        let req = suggest::Request { images: &images, source: "project", threshold: Some(suggest::MEASURE_THRESHOLD), busy: session::training() };
        let (process, rx, source) = suggest::start(&project, &req)?;
        self.data.doubting = Some(Vec::new());
        self.data.measure_note = true;
        self.data.note = format!("Procurando as duvidosas em {}...", store::plural(images.len(), "imagem não vista", "imagens não vistas"));
        self.listen(ui, process, rx, source);
        self.show_suggestion_bar(ui);
        Ok(())
    }

    /// O fim do Duvidosas: a fila, e a primeira dela na tela.
    fn finish_doubt(&mut self, ui: &mut Ui) {
        let Some(found) = self.data.doubting.take() else { return };
        let ranked = suggest::rank_by_doubt(&found);
        self.set_doubt_order(ui, ranked.iter().map(|(p, _)| p.clone()).collect());
        if let Some((_, top)) = ranked.first() {
            self.data.note = format!(
                "{} na fila, da mais duvidosa (dúvida {:.0}%) para a menos: \"Próxima não anotada\" segue esta ordem.",
                store::plural(ranked.len(), "imagem", "imagens"),
                top * 100.0
            );
        }
    }

    /// A ordem das mais duvidosas (do Duvidosas ou do MCP) e a primeira na tela.
    pub fn set_doubt_order(&mut self, ui: &mut Ui, order: Vec<PathBuf>) {
        let count = order.len();
        self.data.doubt = order;
        if self.data.note.is_empty() || self.data.doubting.is_none() {
            self.data.measure_note = true;
            self.data.note = format!("{} na fila das duvidosas: \"Próxima não anotada\" segue esta ordem.", store::plural(count, "imagem", "imagens"));
        }
        let first = self
            .data
            .doubt
            .iter()
            .find_map(|path| self.data.images.iter().position(|p| p == path).filter(|i| !self.data.seen.get(*i).copied().unwrap_or(true)));
        match first {
            Some(i) if i != self.data.index => self.go(ui, i),
            _ => {
                self.update_controls(ui);
                self.show_suggestion_bar(ui);
            }
        }
    }

    /// O fim do Medir: a conta e a frase na barra.
    fn finish_measure(&mut self) {
        let Some(truth) = self.data.measuring.take() else { return };
        let pairs: Vec<(Vec<NormBox>, Vec<NormBox>)> =
            truth.into_iter().map(|(path, t)| (t, self.data.measured.remove(&path).unwrap_or_default())).collect();
        self.data.measured.clear();
        let current = self.project().train.advanced.suggest_threshold;
        self.data.note = suggest::describe(&suggest::measure(&pairs, current), self.data.source);
    }

    fn stop_suggesting(&mut self) {
        if let Some(process) = self.data.worker.take() {
            process.kill();
        }
        self.data.measuring = None;
        self.data.measured.clear();
        self.data.doubting = None;
    }

    fn on_suggest_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
        if self.data.worker.is_none() {
            return; // parado: o resto que ainda chegou fica de fora
        }
        let current = self.current_path();
        let mut redraw = false;
        let mut ended = false;
        let mut doubt_done = false;
        let label = suggest::label(self.data.source);
        for out in batch {
            match out {
                Output::Event(v) => match suggest::parse(&v, &self.data.classes) {
                    Some(Event::Stage(text)) => self.data.note = text,
                    Some(Event::Image { path, index, total, boxes, .. }) if self.data.doubting.is_some() => {
                        self.data.note = format!("Procurando as duvidosas: {index} de {total} imagens");
                        // As caixas firmes ficam como sugestões, para aceitar ao chegar nela.
                        let threshold = self.project().train.advanced.suggest_threshold as f32;
                        let firm: Vec<NormBox> = boxes.iter().filter(|b| b.score.unwrap_or(1.0) >= threshold).cloned().collect();
                        if !firm.is_empty() {
                            self.data.suggestions.insert(path.clone(), firm);
                        }
                        redraw |= current.as_ref() == Some(&path);
                        if let Some(list) = self.data.doubting.as_mut() {
                            list.push((path, boxes));
                        }
                    }
                    Some(Event::Image { path, index, total, boxes, .. }) if self.data.measuring.is_some() => {
                        self.data.note = format!("Medindo ({label}): {index} de {total} imagens anotadas");
                        self.data.measured.insert(path, boxes);
                    }
                    Some(Event::Image { path, index, total, boxes, error }) => {
                        self.data.note = match &error {
                            Some(e) => format!("{label}: {index} de {total} · erro em {}: {e}", gallery::file_name(&path)),
                            None => format!("{label}: {index} de {total} imagens"),
                        };
                        if !boxes.is_empty() {
                            self.data.suggestions.insert(path.clone(), boxes);
                        }
                        redraw |= current.as_ref() == Some(&path);
                    }
                    Some(Event::Done(_)) if self.data.measuring.is_some() => self.finish_measure(),
                    Some(Event::Done(_)) if self.data.doubting.is_some() => doubt_done = true,
                    Some(Event::Done(v)) => {
                        let ms = crate::worker::num(&v, "avg_ms").unwrap_or(0.0);
                        let device = crate::worker::text(&v, "device");
                        self.data.note = format!("{label} · {ms:.0} ms por imagem · {device}");
                    }
                    Some(Event::Error(e)) => {
                        self.data.measuring = None;
                        self.data.doubting = None;
                        self.data.note = format!("As sugestões falharam: {e}");
                    }
                    None => {}
                },
                Output::Exit(_) => ended = true,
                Output::Line(_) => {}
            }
        }
        if ended {
            self.data.worker = None;
            self.data.measuring = None;
            // Parou antes do fim (o worker caiu): a fila sai com o que chegou.
            doubt_done |= self.data.doubting.as_ref().is_some_and(|l| !l.is_empty());
            if !doubt_done {
                self.data.doubting = None;
            }
            self.update_controls(ui);
        }
        if doubt_done {
            self.finish_doubt(ui);
            if self.data.worker.is_some() {
                // O fim chegou antes da saída do processo: o botão volta já.
                self.update_controls(ui);
            }
            return;
        }
        if redraw {
            self.after_change(ui, false);
        } else {
            self.show_suggestion_bar(ui);
        }
    }

    /// A barra das sugestões: quantas há nesta imagem e o andamento do pedido.
    fn show_suggestion_bar(&mut self, ui: &mut Ui) {
        let count = self.current_suggestions().len();
        let running = self.data.worker.is_some();
        let show = count > 0 || running || !self.data.note.is_empty();
        self.lySugestoes.set_visible(ui, show && self.data.blocked.is_none());
        self.btnAceitarSugestoes.set_visible(ui, count > 0);
        self.btnDescartarSugestoes.set_text(ui, if running { "Parar" } else if count > 0 { "Descartar" } else { "Fechar" });
        let text = if count > 0 {
            let what = store::plural(count, "caixa sugerida", "caixas sugeridas");
            format!("{what}: clique numa para aceitar. {}", self.data.note)
        } else if running || self.data.measure_note || self.data.note.is_empty() {
            self.data.note.clone()
        } else {
            format!("Nenhuma sugestão nesta imagem · {}", self.data.note)
        };
        self.lblSugestoes.set_text(ui, text);
    }

    // ---- A anotação assistida (o SAM) ----

    fn assist_kind(&self) -> bool {
        matches!(self.data.kind, Kind::Boxes | Kind::Polygons)
    }

    /// A varinha: liga (o SAM carrega uma vez e fica esperando) ou desliga.
    fn toggle_assist(&mut self, ui: &mut Ui) -> Result<(), String> {
        if self.data.assist_on {
            self.stop_assist();
            self.update_controls(ui);
            self.place(ui, true);
            self.show_status(ui, false);
            return Ok(());
        }
        if self.data.classes.is_empty() {
            return Err("Antes da varinha, crie uma classe ao lado (o nome e Adicionar).".into());
        }
        let (assistant, rx, label) = assist::start(&self.project(), session::training())?;
        self.data.assistant = Some(assistant);
        self.data.assist_on = true;
        self.data.assist_ready = false;
        self.clear_assist_prompt();
        self.data.assist_note = format!("Carregando o {label} (na primeira vez, baixando)...");
        let poster = ui.poster();
        let form = self.form.id;
        crate::worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraAnotar, ui| f.on_assist_output(ui, batch));
            });
        });
        self.update_controls(ui);
        self.show_status(ui, false);
        Ok(())
    }

    fn stop_assist(&mut self) {
        if let Some(assistant) = self.data.assistant.take() {
            assistant.stop();
        }
        self.data.assist_on = false;
        self.data.assist_ready = false;
        self.clear_assist_prompt();
        self.data.assist_note.clear();
    }

    fn clear_assist_prompt(&mut self) {
        self.data.assist_prompt = assist::Prompt::default();
        self.data.assist_wait = None;
        self.data.assist_shape = None;
    }

    /// Junta o ponto (ou troca a caixa) ao que foi apontado nesta imagem e pede o contorno.
    fn assist_ask(&mut self, ui: &mut Ui, point: Option<(f32, f32, bool)>, area: Option<(f32, f32, f32, f32)>) {
        if let Some((x, y, on)) = point {
            self.data.assist_prompt.points.push((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0), on));
        }
        if area.is_some() {
            self.data.assist_prompt.area = area;
        }
        let Some(path) = self.current_path() else { return };
        let Some(assistant) = self.data.assistant.as_mut() else { return };
        match assistant.ask(&path, &self.data.assist_prompt) {
            Ok(id) => {
                self.data.assist_wait = Some(id);
                if self.data.assist_ready {
                    self.data.assist_note = "Contornando...".into();
                }
            }
            Err(e) => {
                self.stop_assist();
                self.data.assist_note = e;
            }
        }
        self.place(ui, true);
        self.show_status(ui, false);
        self.update_controls(ui);
    }

    fn on_assist_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
        if self.data.assistant.is_none() {
            return; // desligada: o resto que ainda chegou fica de fora
        }
        let mut redraw = false;
        for out in batch {
            match out {
                Output::Event(v) => match assist::parse(&v) {
                    Some(AssistEvent::Stage(text)) => self.data.assist_note = text,
                    Some(AssistEvent::Ready(device)) => {
                        self.data.assist_ready = true;
                        self.data.assist_note = if self.data.assist_wait.is_some() { "Contornando...".into() } else { format!("SAM pronto ({}).", if device.starts_with("cuda") { "na GPU" } else { "na CPU" }) };
                    }
                    Some(AssistEvent::Mask { id, polygon, area, score }) if Some(id) == self.data.assist_wait => {
                        self.data.assist_wait = None;
                        let class = self.data.class;
                        let label = annotate::class_name(&self.data.classes, class);
                        let mut b = NormBox { label, class, x: area.0, y: area.1, w: area.2, h: area.3, score: Some(score), ..NormBox::default() };
                        if self.data.kind == Kind::Polygons {
                            b.polygon = polygon;
                            annotate::fit_polygon(&mut b);
                        }
                        self.data.assist_shape = Some(b);
                        self.data.assist_note = format!("Proposta do SAM (nota {:.0}%): Enter aceita", score * 100.0);
                        redraw = true;
                    }
                    Some(AssistEvent::Failed { id, error }) if Some(id) == self.data.assist_wait => {
                        self.data.assist_wait = None;
                        self.data.assist_note = error;
                        redraw = true;
                    }
                    Some(AssistEvent::Error(e)) => self.data.assist_note = format!("O SAM falhou: {e}"),
                    _ => {}
                },
                Output::Exit(_) => {
                    let note = std::mem::take(&mut self.data.assist_note);
                    self.stop_assist();
                    self.data.assist_note = if note.starts_with("O SAM falhou") { note } else { "A anotação assistida parou (o SAM fechou).".into() };
                    redraw = true;
                }
                Output::Line(_) => {}
            }
        }
        if redraw {
            self.place(ui, true);
        }
        self.update_controls(ui);
        self.show_status(ui, false);
    }

    /// A proposta do SAM vira anotação (na classe escolhida).
    fn accept_assist(&mut self, ui: &mut Ui) {
        let Some(mut b) = self.data.assist_shape.take() else { return };
        b.score = None;
        b.class = self.data.class;
        b.label = annotate::class_name(&self.data.classes, b.class);
        self.data.boxes.push(b);
        self.data.selected = Some(self.data.boxes.len() - 1);
        self.clear_assist_prompt();
        self.data.assist_note = "Aceito: clique no próximo objeto".into();
        self.save(ui);
    }

    /// A proposta (tracejada) e os pontos apontados: verdes os do objeto, vermelhos os de fora.
    fn draw_assist(&mut self, ui: &mut Ui, map: &Mapping) {
        if !self.data.assist_on {
            return;
        }
        let at = |n: (f32, f32)| map.to_sheet(n);
        let color = BOX_COLORS[self.data.class % BOX_COLORS.len()];
        if let Some(b) = self.data.assist_shape.clone() {
            if self.data.kind == Kind::Polygons && b.polygon.len() >= 3 {
                let points: Vec<(f32, f32)> = b.polygon.iter().map(|p| at(*p)).collect();
                self.add_path(ui, &[points], true, color, Some(35), 2.5);
            } else if let Ok(frame) = FraCaixa::create_in(ui, self.lyFolha.id) {
                Self::set_rect(ui, &frame, Self::sheet_rect(map, &b));
                frame.lblCaixa.set_text(ui, format!("{}?", b.label));
                frame.lblCaixa.set_text_color(ui, ColorRef::token(color));
                frame.rcCaixa.set_stroke(ui, ColorRef::token(color));
                frame.rcCaixa.set_stroke_dash(ui, &[5.0, 4.0]);
                frame.rcCaixa.set_stroke_width(ui, 2.0);
            }
        }
        if let Some((x, y, w, h)) = self.data.assist_prompt.area
            && let Ok(frame) = FraCaixa::create_in(ui, self.lyFolha.id)
        {
            let b = NormBox { x, y, w, h, ..NormBox::default() };
            Self::set_rect(ui, &frame, Self::sheet_rect(map, &b));
            frame.lblCaixa.set_text(ui, "");
            frame.rcCaixa.set_stroke(ui, ColorRef::token("#FFFFFF"));
            frame.rcCaixa.set_stroke_dash(ui, &[3.0, 3.0]);
            frame.rcCaixa.set_stroke_width(ui, 1.0);
        }
        for (x, y, on) in self.data.assist_prompt.points.clone() {
            self.add_dot(ui, at((x, y)), 12.0, if on { "#22C55E" } else { "#EF4444" }, true);
        }
    }

    // ---- Handlers ----

    pub fn btnAnterior_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.data.index > 0 {
            self.go(ui, self.data.index - 1);
        }
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnProxima_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.go(ui, self.data.index + 1);
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnProximaNaoAnotada_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(next) = self.next_unseen() {
            self.go(ui, next);
        }
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnSemObjetos_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.mark_empty(ui)?;
        let _ = ui.set_focus(self.lyArea.id);
        Ok(())
    }

    pub fn lbClasses_change(&mut self, ui: &mut Ui, sender: crate::generated::ListBox, value: String) {
        let _ = value;
        if self.data.syncing {
            return;
        }
        if let Ok(class) = usize::try_from(sender.item_index(ui)) {
            self.choose_class(ui, class);
        }
        if let Some(name) = self.data.classes.get(self.data.class).cloned() {
            self.edtClasse.set_text(ui, name);
        }
        let _ = ui.set_focus(self.lyArea.id);
    }

    fn add_class(&mut self, ui: &mut Ui) -> Result<(), String> {
        let name = self.edtClasse.text(ui);
        let project = self.project();
        let index = annotate::add_class(&project, &name)?;
        self.data.classes = annotate::classes(&project);
        self.data.class = index;
        self.data.dirty = true;
        self.edtClasse.set_text(ui, "");
        self.fill_classes(ui);
        self.after_change(ui, false);
        Ok(())
    }

    pub fn btnAdicionarClasse_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.add_class(ui)
    }

    /// `on_key_down`: Enter no nome da classe acrescenta.
    pub fn edtClasse_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if value.key == Key::Enter {
            ui.suppress_key();
            self.add_class(ui)?;
        }
        Ok(())
    }

    pub fn btnRenomearClasse_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let name = self.edtClasse.text(ui);
        let project = self.project();
        annotate::rename_class(&project, self.data.class, &name)?;
        self.data.classes = annotate::classes(&project);
        self.data.dirty = true;
        self.edtClasse.set_text(ui, "");
        self.fill_classes(ui);
        self.after_change(ui, false);
        Ok(())
    }

    pub fn lbCaixas_change(&mut self, ui: &mut Ui, sender: crate::generated::ListBox, value: String) {
        let _ = value;
        if self.data.syncing {
            return;
        }
        let index = usize::try_from(sender.item_index(ui)).ok();
        self.select(ui, index);
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnApagarCaixa_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.delete_selected(ui);
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnSugerir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.toggle_suggest(ui)?;
        let _ = ui.set_focus(self.lyArea.id);
        Ok(())
    }

    pub fn btnAceitarSugestoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.accept(ui, None);
        let _ = ui.set_focus(self.lyArea.id);
    }

    /// Descarta as sugestões desta imagem; rodando, para o pedido; sem nada, fecha a barra.
    pub fn btnDescartarSugestoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.data.worker.is_some() {
            self.stop_suggesting();
            self.data.note = "Parado.".into();
            self.update_controls(ui);
        } else if let Some(path) = self.current_path().filter(|p| self.data.suggestions.contains_key(p)) {
            self.data.suggestions.remove(&path);
        } else {
            self.data.note.clear();
        }
        self.after_change(ui, false);
        let _ = ui.set_focus(self.lyArea.id);
    }

    /// A pergunta em inglês da classe escolhida: gravada a cada mudança.
    pub fn edtPergunta_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) -> Result<(), String> {
        let _ = (ui, sender);
        if self.data.syncing {
            return Ok(());
        }
        let Some(class) = self.data.classes.get(self.data.class).cloned() else { return Ok(()) };
        annotate::set_prompt(&self.project(), &class, &value)
    }

    pub fn btnMedir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.toggle_measure(ui)?;
        let _ = ui.set_focus(self.lyArea.id);
        Ok(())
    }

    pub fn btnDesfazer_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.undo(ui, false);
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnRefazer_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.undo(ui, true);
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn lbPontos_change(&mut self, ui: &mut Ui, sender: crate::generated::ListBox, value: String) {
        let _ = value;
        if self.data.syncing {
            return;
        }
        if let Ok(k) = usize::try_from(sender.item_index(ui)) {
            self.data.point = k;
            if let Some(name) = self.data.schema.names.get(k) {
                self.edtPonto.set_text(ui, name.clone());
            }
            self.place(ui, true);
            self.show_status(ui, false);
        }
        let _ = ui.set_focus(self.lyArea.id);
    }

    pub fn btnRenomearPonto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let mut schema = self.data.schema.clone();
        let Some(name) = schema.names.get_mut(self.data.point) else { return Ok(()) };
        *name = self.edtPonto.text(ui);
        self.save_schema(ui, schema)?;
        self.edtPonto.set_text(ui, "");
        Ok(())
    }

    pub fn btnAdicionarPonto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.add_point_name(ui)
    }

    /// `on_key_down`: Enter no nome do ponto acrescenta.
    pub fn edtPonto_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if value.key == Key::Enter {
            ui.suppress_key();
            self.add_point_name(ui)?;
        }
        Ok(())
    }

    pub fn btnEsqueleto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.save_skeleton(ui)
    }

    /// `on_key_down`: Enter no esqueleto grava.
    pub fn edtEsqueleto_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if value.key == Key::Enter {
            ui.suppress_key();
            self.save_skeleton(ui)?;
        }
        Ok(())
    }

    pub fn btnDuvidosas_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.toggle_doubt(ui)?;
        let _ = ui.set_focus(self.lyArea.id);
        Ok(())
    }

    pub fn btnAssistida_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let result = self.toggle_assist(ui);
        let _ = ui.set_focus(self.lyArea.id);
        result
    }
}

/// O esqueleto como se escreve no campo: `1-2, 2-3` (os pontos contados a partir de 1).
fn skeleton_text(skeleton: &[(usize, usize)]) -> String {
    skeleton.iter().map(|(a, b)| format!("{}-{}", a + 1, b + 1)).collect::<Vec<_>>().join(", ")
}

/// Lê `1-2, 2-3` (vírgulas, espaços ou ponto e vírgula entre as ligações).
fn parse_skeleton(text: &str, count: usize) -> Result<Vec<(usize, usize)>, String> {
    let mut out = Vec::new();
    for part in text.split([',', ';', ' ']).map(str::trim).filter(|p| !p.is_empty()) {
        let (a, b) = part.split_once('-').ok_or_else(|| format!("\"{part}\": escreva as ligações como 1-2, 2-3."))?;
        let (a, b): (usize, usize) = (a.trim().parse().map_err(|_| format!("\"{part}\" não é uma ligação."))?, b.trim().parse().map_err(|_| format!("\"{part}\" não é uma ligação."))?);
        if a == 0 || b == 0 || a > count || b > count {
            return Err(format!("{part}: os pontos vão de 1 a {count}."));
        }
        out.push((a - 1, b - 1));
    }
    Ok(out)
}
