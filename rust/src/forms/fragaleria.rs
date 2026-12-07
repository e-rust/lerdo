//! Os eventos do form fraGaleria: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Galeria: as imagens do projeto em páginas, com a escolhida em tamanho grande. Nas
//! tarefas com pastas de categoria, a escolhida muda de categoria (vai para a outra pasta); nos
//! vários rótulos, os rótulos dela mudam no CSV (`labeling.rs`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::gallery::{self, Listing, Thumb, file_name};
use crate::labeling::{self, Mode};
use crate::video::{self, Info};
use crate::generated::{FraGaleria, FrmProjeto};
use crate::generated::frazoom;
use crate::session;

/// Quantas miniaturas por página.
const PAGE_SIZE: usize = 48;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A aba está à vista (a largura decide as colunas: só então a grade é desenhada).
    active: bool,
    /// O evento de redimensionar já está ligado.
    resize_bound: bool,
    /// Os índices em `Listing::samples` que passam no filtro.
    filtered: Vec<usize>,
    /// A página (a partir de 0).
    page: usize,
    /// Os cartões da página à vista e a imagem escolhida (índice em `filtered`).
    cards: Vec<crate::generated::Panel>,
    selected: Option<usize>,
    /// Os vídeos escolhidos para importar e o que cada um tem (ou o erro).
    videos: Vec<(PathBuf, Result<Info, String>)>,
    /// A importação rodando: ligar para parar.
    stop: Option<Arc<AtomicBool>>,
    /// Uma imagem mudou de categoria ou de rótulos: a conferência relê ao sair da aba.
    dirty: bool,
}

/// O último item da lista das categorias de destino: abre o campo do nome novo.
const NEW_TARGET: &str = "Nova categoria...";

/// O item da categoria nova, no fim da lista.
const NEW_CATEGORY: &str = "Outra (digite abaixo)";

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraGaleria {
    /// Refaz a grade quando a área muda de tamanho (o número de colunas muda).
    fn bind_resize(&mut self, ui: &mut Ui) {
        if self.data.resize_bound {
            return;
        }
        self.data.resize_bound = true;
        let form = self.form.id;
        ui.on(self.sbGaleria.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraGaleria, ui| f.render(ui));
        });
    }

    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        let was = std::mem::replace(&mut self.data.active, active);
        self.render(ui);
        if was && !active && std::mem::take(&mut self.data.dirty) {
            ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.rescan(ui));
        }
    }

    /// Lê as imagens do projeto numa thread (pastas grandes no OneDrive demoram).
    pub fn load(&mut self, ui: &mut Ui) {
        self.bind_resize(ui);
        session::set_listing(None);
        self.data.filtered.clear();
        self.data.page = 0;
        self.lblGaleria.set_text(ui, "Lendo as imagens...");
        self.cbFiltro.set_items(ui, &["Todas"]);
        self.cbFiltro.set_item_index(ui, 0);
        let old = ui.children(self.flowGaleria.id).to_vec();
        ui.free_many(&old);
        self.data.cards.clear();
        self.preview(ui, None);
        let project = session::project();
        let form = self.form.id;
        ui.background(form, move || gallery::list(&project), move |ui, listing| {
            ui.with_form(form, move |f: &mut FraGaleria, ui| f.loaded(ui, listing));
        });
    }

    fn loaded(&mut self, ui: &mut Ui, listing: Result<Listing, String>) {
        let listing = match listing {
            Ok(l) => l,
            Err(e) => {
                self.lblGaleria.set_text(ui, e);
                return;
            }
        };
        self.fill_filter(ui, &listing, 0);
        self.setup_labeling(ui, &listing);
        session::set_listing(Some(Arc::new(listing)));
        self.apply_filter(ui);
        // A prévia das cópias esperava as imagens.
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.images_loaded(ui));
    }

    /// "Todas" e cada categoria com quantas imagens tem (na detecção: quantas imagens a têm).
    fn fill_filter(&mut self, ui: &mut Ui, listing: &Listing, index: i64) {
        let mut items = vec![format!("Todas ({})", listing.samples.len())];
        for (i, class) in listing.classes.iter().enumerate() {
            let n = listing.samples.iter().filter(|s| matches_class(s, class, i)).count();
            items.push(format!("{class} ({n})"));
        }
        self.cbFiltro.set_items(ui, &items);
        self.cbFiltro.set_item_index(ui, index.min(items.len() as i64 - 1));
    }

    /// Recalcula o que passa no filtro e volta à primeira página.
    fn apply_filter(&mut self, ui: &mut Ui) {
        self.filter_samples(ui);
        self.data.page = 0;
        let pages = self.data.filtered.len().div_ceil(PAGE_SIZE).max(1);
        self.pgGaleria.set_length(ui, pages as i64);
        self.pgGaleria.set_page(ui, 1);
        // Com uma página só, as setas não levam a lugar nenhum.
        self.pgGaleria.set_visible(ui, pages > 1);
        self.data.selected = None;
        self.render(ui);
    }

    /// As imagens que passam no filtro escolhido.
    fn filter_samples(&mut self, ui: &mut Ui) {
        let Some(listing) = session::listing() else { return };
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
    }

    /// Mostra a página atual da galeria (só com a aba à vista: a largura decide as colunas).
    fn render(&mut self, ui: &mut Ui) {
        if !self.data.active {
            return;
        }
        let Some(listing) = session::listing() else { return };
        let total = self.data.filtered.len();
        let start = (self.data.page * PAGE_SIZE).min(total);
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
        self.data.cards = gallery::fill_grid(ui, self.form.id, self.flowGaleria, self.sbGaleria.id, &thumbs, move |ui, i| {
            ui.with_form(form, move |f: &mut FraGaleria, ui| f.preview(ui, Some(start + i)));
        });
        // A escolhida continua marcada se estiver nesta página.
        let selected = self.data.selected.and_then(|s| s.checked_sub(start)).filter(|i| *i < thumbs.len());
        gallery::mark_selected(ui, &self.data.cards, selected);
    }

    /// A imagem grande à direita da galeria (`index` em `filtered`), com as caixas.
    fn preview(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.selected = index;
        let start = self.data.page * PAGE_SIZE;
        let on_page = index.and_then(|i| i.checked_sub(start)).filter(|i| *i < self.data.cards.len());
        gallery::mark_selected(ui, &self.data.cards, on_page);
        let sample = index
            .and_then(|i| self.data.filtered.get(i).copied())
            .and_then(|i| session::listing().map(|l| l.samples[i].clone()));
        self.btnRotular.set_enabled(ui, sample.is_some());
        let Some(sample) = sample else {
            self.lblPrevia.set_text(ui, "Clique numa imagem");
            self.lblPreviaDetalhe.set_text(ui, "");
            frazoom::show(ui, self.frPrevia, None);
            return;
        };
        match labeling::mode(&session::project()) {
            Mode::Folders => {
                let classes = session::listing().map(|l| l.classes.clone()).unwrap_or_default();
                if let Some(i) = classes.iter().position(|c| *c == sample.label) {
                    self.cbCategoriaDestino.set_item_index(ui, i as i64);
                }
                self.show_new_category(ui, false);
            }
            Mode::Labels => {
                let text = if sample.label == gallery::NO_LABELS { String::new() } else { sample.label.replace(", ", "; ") };
                self.edtRotulos.set_text(ui, text);
            }
            Mode::Shapes => {}
        }
        self.lblPrevia.set_text(ui, file_name(&sample.path));
        let size = sample.size.or_else(|| gallery::image_size(&sample.path));
        let dims = size.map_or(String::new(), |(w, h)| format!("{w}×{h} · "));
        self.lblPreviaDetalhe.set_text(ui, format!("{dims}{}\n{}", sample.label, sample.path.display()));
        frazoom::show(ui, self.frPrevia, Some((sample.path, size, sample.boxes)));
    }

    pub fn cbFiltro_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.apply_filter(ui);
    }

    pub fn pgGaleria_change(&mut self, ui: &mut Ui, sender: crate::generated::Pagination, value: i64) {
        let _ = sender;
        self.data.page = usize::try_from(value - 1).unwrap_or(0);
        self.render(ui);
        self.sbGaleria.set_scroll_position(ui, 0.0);
    }

    /// A importação de vídeos rodando ou não: o botão e o Parar.
    fn update_import(&mut self, ui: &mut Ui) {
        let running = self.data.stop.is_some();
        self.btnImportarVideos.set_enabled(ui, !running);
        self.btnPararImportacao.set_visible(ui, running);
    }

    /// A categoria escolhida no cartão (vazio nas tarefas sem categoria).
    fn import_category(&self, ui: &Ui) -> String {
        if !self.lyCategoriaVideo.visible(ui) {
            return String::new();
        }
        let chosen = self.cbCategoriaVideo.value(ui);
        if chosen.is_empty() || chosen == NEW_CATEGORY { self.edtCategoriaVideo.text(ui).trim().to_string() } else { chosen }
    }

    /// A estimativa no cartão: quantos quadros e para onde vão.
    fn update_import_note(&mut self, ui: &mut Ui) {
        let every = self.nbIntervalo.value(ui).max(0.1);
        let seconds: f64 = self.data.videos.iter().filter_map(|(_, i)| i.as_ref().ok()).map(|i| i.seconds).sum();
        let frames: f64 = self.data.videos.iter().filter_map(|(_, i)| i.as_ref().ok()).map(|i| (i.seconds / every).ceil().max(1.0)).sum();
        let mut note = format!("Cerca de {frames:.0} quadros ({:.1} min de vídeo).", seconds / 60.0);
        let project = session::project();
        match video::destination(&project, &self.import_category(ui)) {
            Ok(dest) => {
                // O caminho a partir da pasta do projeto, que já aparece no alto da página.
                let base = [&project.data.dir, &project.data.images].into_iter().find(|d| !d.is_empty() && dest.starts_with(d.as_str()));
                let shown = match base.and_then(|b| dest.strip_prefix(b.as_str()).ok()) {
                    Some(rest) if !rest.as_os_str().is_empty() => rest.display().to_string(),
                    Some(_) => "a pasta das imagens".to_string(),
                    None => dest.display().to_string(),
                };
                note.push_str(&format!(" Vão para {shown}."));
            }
            Err(e) => note.push_str(&format!(" {e}")),
        }
        let bad: Vec<String> = self
            .data
            .videos
            .iter()
            .filter_map(|(p, i)| i.as_ref().err().map(|e| format!("{}: {e}", file_name(p))))
            .collect();
        if !bad.is_empty() {
            note.push_str(&format!(" Não deu para ler: {}", bad.join("; ")));
        }
        self.lblImportarNota.set_text(ui, note);
    }

    /// Os quadros de cada vídeo, numa thread: o andamento aparece no alto da galeria, e no fim
    /// as abas releem as imagens.
    fn start_import(&mut self, ui: &mut Ui) -> Result<(), String> {
        let project = session::project();
        let dest = video::destination(&project, &self.import_category(ui))?;
        let videos: Vec<PathBuf> = self.data.videos.iter().filter(|(_, i)| i.is_ok()).map(|(p, _)| p.clone()).collect();
        if videos.is_empty() {
            return Err("Nenhum dos vídeos escolhidos deu para ler.".into());
        }
        let options = video::Options { every: self.nbIntervalo.value(ui).max(0.1), max_side: self.nbLadoMax.value(ui).max(0.0) as u32, quality: 92 };
        let _ = self.popImportar.close(ui);
        let stop = Arc::new(AtomicBool::new(false));
        self.data.stop = Some(stop.clone());
        self.update_import(ui);
        let total = videos.len();
        self.lblGaleria.set_text(ui, format!("Importando {total} {}...", if total == 1 { "vídeo" } else { "vídeos" }));
        let poster = ui.poster();
        let form = self.form.id;
        let id = project.id.clone();
        std::thread::spawn(move || {
            let names: Vec<String> = videos.iter().map(|p| file_name(p)).collect();
            let mut last = std::time::Instant::now();
            let done = video::import(&videos, &dest, &options, &mut |index, fraction, frames| {
                if last.elapsed() >= std::time::Duration::from_millis(250) {
                    last = std::time::Instant::now();
                    let text = format!("Importando {} de {total} ({}): {:.0}% · {frames} quadros", index + 1, names[index], fraction * 100.0);
                    poster.post_to(form, move |ui| {
                        ui.with_form(form, move |f: &mut FraGaleria, ui| f.lblGaleria.set_text(ui, text));
                    });
                }
                !stop.load(Ordering::Relaxed)
            });
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraGaleria, ui| f.import_done(ui, &done));
                // A conferência, a galeria e a aba Anotar releem as imagens.
                crate::generated::principal::agent_annotations_changed(ui, &id);
            });
        });
        Ok(())
    }

    fn import_done(&mut self, ui: &mut Ui, done: &video::Imported) {
        self.data.stop = None;
        self.update_import(ui);
        let text = done.describe();
        self.lblGaleria.set_text(ui, text.clone());
        let kind = if done.videos.iter().any(|(_, r)| r.is_err()) { DlgKind::Warning } else { DlgKind::Information };
        let _ = message_dlg(ui, &text, kind, &[ModalResult::Ok], |_, _| {});
    }

    /// Importar vídeos: escolhe os arquivos (o cartão com o intervalo vem depois).
    pub fn btnImportarVideos_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        video::available()?;
        self.dlgVideos.execute(ui);
        Ok(())
    }

    pub fn btnPararImportacao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(stop) = &self.data.stop {
            stop.store(true, Ordering::Relaxed);
            self.lblGaleria.set_text(ui, "Parando...");
        }
    }

    /// Os vídeos escolhidos: o cartão com o intervalo, o tamanho e a categoria.
    pub fn dlgVideos_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) {
        let _ = sender;
        self.data.videos = value.into_iter().map(PathBuf::from).map(|p| {
            let info = video::info(&p);
            (p, info)
        }).collect();
        let count = self.data.videos.len();
        if count == 0 {
            return;
        }
        self.lblImportarTitulo.set_text(ui, if count == 1 { "Importar 1 vídeo".to_string() } else { format!("Importar {count} vídeos") });
        let mut names: Vec<String> = self.data.videos.iter().take(3).map(|(p, _)| file_name(p)).collect();
        if count > 3 {
            names.push(format!("e mais {}", count - 3));
        }
        self.lblImportarVideos.set_text(ui, names.join(", "));
        let project = session::project();
        let folders = project.task.data() == crate::store::DataKind::Folders;
        self.lyCategoriaVideo.set_visible(ui, folders);
        if folders {
            let mut items = video::categories(&project);
            items.push(NEW_CATEGORY.to_string());
            let refs: Vec<&str> = items.iter().map(String::as_str).collect();
            self.cbCategoriaVideo.set_items(ui, &refs);
            self.cbCategoriaVideo.set_item_index(ui, 0);
        }
        self.edtCategoriaVideo.set_visible(ui, folders && self.cbCategoriaVideo.value(ui) == NEW_CATEGORY);
        self.update_import_note(ui);
        let height = if folders { 340.0 } else { 290.0 };
        self.popImportar.set_height(ui, height + if self.edtCategoriaVideo.visible(ui) { 40.0 } else { 0.0 });
        let _ = self.popImportar.popup(ui, self.btnImportarVideos);
    }

    pub fn nbIntervalo_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        self.update_import_note(ui);
    }

    pub fn cbCategoriaVideo_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = sender;
        let new = value == NEW_CATEGORY;
        self.edtCategoriaVideo.set_visible(ui, new);
        if new {
            ui.set_focus(self.edtCategoriaVideo.id);
        }
        let height = 340.0 + if new { 40.0 } else { 0.0 };
        self.popImportar.set_height(ui, height);
        self.update_import_note(ui);
    }

    pub fn btnImportarOk_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.start_import(ui)
    }

    pub fn btnImportarCancelar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let _ = self.popImportar.close(ui);
    }

    pub fn edtCategoriaVideo_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = (sender, value);
        self.update_import_note(ui);
    }

    // ---- Rotular ----

    /// Arruma a linha de rotular: mover de pasta, os rótulos do CSV, ou nada (as formas vão
    /// pela aba Anotar).
    fn setup_labeling(&mut self, ui: &mut Ui, listing: &Listing) {
        let mode = labeling::mode(&session::project());
        self.lyRotular.set_visible(ui, mode != Mode::Shapes);
        self.btnRotular.set_enabled(ui, false);
        match mode {
            Mode::Folders => {
                self.lblRotular.set_text(ui, "Mover para a categoria");
                self.btnRotular.set_text(ui, "Mover");
                self.btnRotular.set_icon(ui, "fluent:folder-arrow-right");
                self.edtRotulos.set_visible(ui, false);
                let mut items = listing.classes.clone();
                items.push(NEW_TARGET.into());
                self.cbCategoriaDestino.set_items(ui, &items);
                self.cbCategoriaDestino.set_item_index(ui, 0);
                self.show_new_category(ui, false);
            }
            Mode::Labels => {
                self.lblRotular.set_text(ui, "Rótulos (separe com ;)");
                self.btnRotular.set_text(ui, "Gravar");
                self.btnRotular.set_icon(ui, "fluent:save");
                self.btnRotular.set_hint(ui, "Troca os rótulos desta imagem no CSV (Enter também) e passa para a próxima.");
                self.cbCategoriaDestino.set_visible(ui, false);
                self.edtCategoriaNova.set_visible(ui, false);
                self.edtRotulos.set_visible(ui, true);
                let known = listing.classes.join("; ");
                self.edtRotulos.set_hint(ui, format!("Os rótulos desta imagem, separados por ponto e vírgula. Os que o projeto já tem: {known}."));
            }
            Mode::Shapes => {}
        }
    }

    /// O campo do nome da categoria nova no lugar da lista (ou a lista de volta).
    fn show_new_category(&mut self, ui: &mut Ui, on: bool) {
        self.cbCategoriaDestino.set_visible(ui, !on);
        self.edtCategoriaNova.set_visible(ui, on);
        if on {
            self.edtCategoriaNova.set_text(ui, "");
            let _ = ui.set_focus(self.edtCategoriaNova.id);
        }
    }

    /// Aplica o rótulo à imagem escolhida e passa para a próxima.
    fn apply_label(&mut self, ui: &mut Ui) -> Result<(), String> {
        let Some(pos) = self.data.selected else { return Ok(()) };
        let Some(&index) = self.data.filtered.get(pos) else { return Ok(()) };
        let Some(listing) = session::listing() else { return Ok(()) };
        let project = session::project();
        let mut classes = listing.classes.clone();
        let mut samples = listing.samples.clone();
        let sample = &mut samples[index];
        match labeling::mode(&project) {
            Mode::Folders => {
                let category = if self.edtCategoriaNova.visible(ui) {
                    labeling::valid_category(&self.edtCategoriaNova.text(ui))?
                } else {
                    let i = usize::try_from(self.cbCategoriaDestino.item_index(ui)).map_err(|_| "Escolha a categoria.")?;
                    classes.get(i).cloned().ok_or("Escolha a categoria.")?
                };
                if category == sample.label {
                    self.preview(ui, Some((pos + 1).min(self.data.filtered.len().saturating_sub(1))));
                    return Ok(());
                }
                sample.path = labeling::move_to_category(&project, &sample.path, &category)?;
                sample.label = category.clone();
                if !classes.contains(&category) {
                    classes.push(category);
                }
            }
            Mode::Labels => {
                let labels = labeling::parse_labels(&self.edtRotulos.text(ui));
                labeling::set_labels(&project, &sample.path, &labels)?;
                sample.label = if labels.is_empty() { gallery::NO_LABELS.into() } else { labels.join(", ") };
                for l in labels {
                    if !classes.contains(&l) {
                        classes.push(l);
                    }
                }
                classes.sort();
            }
            Mode::Shapes => return Ok(()),
        }
        self.data.dirty = true;
        let listing = Listing { classes, samples };
        let filter = self.cbFiltro.item_index(ui);
        self.fill_filter(ui, &listing, filter);
        let same_classes = session::listing().is_some_and(|l| l.classes == listing.classes);
        if !same_classes {
            self.setup_labeling(ui, &listing);
        }
        session::set_listing(Some(Arc::new(listing)));
        // A imagem saiu do filtro: a mesma posição já é a próxima; senão, anda uma.
        let before = self.data.filtered.len();
        self.filter_samples(ui);
        let next = if self.data.filtered.len() < before { pos } else { pos + 1 };
        let next = next.min(self.data.filtered.len().saturating_sub(1));
        self.data.page = next / PAGE_SIZE;
        let pages = self.data.filtered.len().div_ceil(PAGE_SIZE).max(1);
        self.pgGaleria.set_length(ui, pages as i64);
        self.pgGaleria.set_page(ui, self.data.page as i64 + 1);
        self.pgGaleria.set_visible(ui, pages > 1);
        self.data.selected = Some(next);
        self.render(ui);
        self.preview(ui, (!self.data.filtered.is_empty()).then_some(next));
        Ok(())
    }

    pub fn btnRotular_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.apply_label(ui)
    }

    pub fn cbCategoriaDestino_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = sender;
        if value == NEW_TARGET {
            self.show_new_category(ui, true);
        }
    }

    /// `on_key_down`: Enter aplica; Esc no nome novo volta para a lista.
    pub fn edtRotulo_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        match value.key {
            Key::Enter => {
                ui.suppress_key();
                self.apply_label(ui)?;
            }
            Key::Escape if sender.id == self.edtCategoriaNova.id => {
                ui.suppress_key();
                self.show_new_category(ui, false);
            }
            _ => {}
        }
        Ok(())
    }
}

/// A imagem é da categoria `class` (índice `index`): pela legenda, ou pelas caixas na detecção.
fn matches_class(s: &gallery::Sample, class: &str, index: usize) -> bool {
    if s.boxes.is_empty() { s.label == class } else { s.boxes.iter().any(|b| b.class == index) }
}
