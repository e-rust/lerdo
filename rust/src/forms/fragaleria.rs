//! Os eventos do form fraGaleria: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Galeria: as imagens do projeto em páginas, com a escolhida em tamanho grande.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::sync::Arc;

use crate::gallery::{self, Listing, Thumb, file_name};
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
}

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
        self.data.active = active;
        self.render(ui);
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
        session::set_listing(Some(Arc::new(listing)));
        self.apply_filter(ui);
        // A prévia das cópias esperava as imagens.
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.images_loaded(ui));
    }

    /// Recalcula o que passa no filtro e volta à primeira página.
    fn apply_filter(&mut self, ui: &mut Ui) {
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
        self.data.page = 0;
        let pages = self.data.filtered.len().div_ceil(PAGE_SIZE).max(1);
        self.pgGaleria.set_length(ui, pages as i64);
        self.pgGaleria.set_page(ui, 1);
        // Com uma página só, as setas não levam a lugar nenhum.
        self.pgGaleria.set_visible(ui, pages > 1);
        self.data.selected = None;
        self.render(ui);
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
        let Some(sample) = sample else {
            self.lblPrevia.set_text(ui, "Clique numa imagem");
            self.lblPreviaDetalhe.set_text(ui, "");
            frazoom::show(ui, self.frPrevia, None);
            return;
        };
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
}
