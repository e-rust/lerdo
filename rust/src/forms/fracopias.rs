//! Os eventos do form fraCopias: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Cópias: as receitas de filtros que viram cópias das imagens no treino, com a prévia.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::gallery::{self, NormBox, Sample, Thumb, file_name};
use crate::generated::{FraCopias, ListViewItem, frazoom};
use crate::store::{self, plural};
use crate::worker::{self, Output, Process, num, text};
use crate::{pyenv, session};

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

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A aba está à vista (a largura decide as colunas: só então a grade é desenhada).
    active: bool,
    /// O evento de redimensionar já está ligado.
    resize_bound: bool,
    /// A cópia escolhida (índice em `copies.recipes` do projeto).
    selected: Option<usize>,
    /// A tela está sendo preenchida pelo código: os `on_change` não gravam.
    loading: bool,
    /// Qual imagem do projeto a prévia usa (índice em `Listing::samples`).
    pick: usize,
    /// A prévia em andamento, e se algo mudou no meio dela (refeita quando ela acabar).
    process: Option<Process>,
    dirty: bool,
    /// A prévia está desatualizada (refeita quando a aba aparecer).
    stale: bool,
    /// A rodada da prévia (a pasta de cada uma, para a miniatura não confundir arquivos).
    run: u64,
    /// A imagem da prévia e o que cada receita deu (na ordem da lista).
    sample: Option<Sample>,
    results: Vec<Option<CopyResult>>,
    /// As receitas da prévia em andamento (a de cada evento `copy`, pelo índice).
    job: Vec<store::Recipe>,
    /// Os cartões da prévia e a receita de cada um (`None`: a original).
    cards: Vec<crate::generated::Panel>,
    card_recipes: Vec<Option<usize>>,
    /// A imagem da aba Ampliada (`None`: a original).
    zoom: Option<usize>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCopias {
    /// Refaz a grade quando a área muda de tamanho (o número de colunas muda).
    fn bind_resize(&mut self, ui: &mut Ui) {
        if self.data.resize_bound {
            return;
        }
        self.data.resize_bound = true;
        let form = self.form.id;
        ui.on(self.sbPreviaCopias.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraCopias, ui| f.render_preview(ui));
        });
    }

    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        self.data.active = active;
        if active && self.data.stale {
            self.refresh_preview(ui);
        }
    }

    /// O projeto recém-aberto: a lista, a primeira receita e a prévia de novo.
    pub fn load(&mut self, ui: &mut Ui) {
        self.bind_resize(ui);
        if let Some(process) = self.data.process.take() {
            process.kill();
        }
        self.data.run += 1;
        self.data.dirty = false;
        self.data.pick = 0;
        self.data.sample = None;
        self.data.results.clear();
        self.data.zoom = None;
        frazoom::reset(ui, self.frAmpliada);
        self.tcPreviaCopias.set_tab_index(ui, 0);
        self.data.loading = true;
        self.chkCopias.set_checked(ui, session::project().copies.enabled);
        self.data.loading = false;
        let first = (!session::project().copies.recipes.is_empty()).then_some(0);
        self.fill_list(ui, first);
        self.lblPreviaCopias.set_text(ui, "Prévia");
        self.lblPreviaCopiasInfo.set_text(ui, "Lendo as imagens do projeto...");
        let old = ui.children(self.flowPreviaCopias.id).to_vec();
        ui.free_many(&old);
        self.data.cards.clear();
        self.data.card_recipes.clear();
        self.data.stale = true;
    }

    /// O texto das linhas da lista e o resumo, sem mexer no editor (que pode estar sendo usado).
    fn refresh_items(&mut self, ui: &mut Ui) {
        let items: Vec<ListViewItem> = session::project()
            .copies
            .recipes
            .iter()
            .enumerate()
            .map(|(i, r)| ListViewItem {
                title: format!("Cópia {}", i + 1),
                detail: if r.is_active() { r.label() } else { "sem filtro (fica fora do treino)".into() },
            })
            .collect();
        self.data.loading = true;
        self.lvCopias.set_items(ui, &items);
        self.lvCopias.set_item_index(ui, self.data.selected.map_or(-1, |i| i as i64));
        self.data.loading = false;
        self.update_summary(ui);
    }

    /// Refaz a lista e põe a receita `selected` no editor.
    fn fill_list(&mut self, ui: &mut Ui, selected: Option<usize>) {
        self.data.selected = selected;
        self.refresh_items(ui);
        self.show_copy(ui, selected);
    }

    fn update_summary(&mut self, ui: &mut Ui) {
        let copies = &session::project().copies;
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

    /// Com um treino em andamento, as cópias não mudam.
    pub fn update_buttons(&mut self, ui: &mut Ui) {
        let running = session::training();
        let has = self.data.selected.is_some();
        self.chkCopias.set_enabled(ui, !running);
        self.btnNovaCopia.set_enabled(ui, !running);
        self.btnDuplicarCopia.set_enabled(ui, !running && has);
        self.btnRemoverCopia.set_enabled(ui, !running && has);
        self.pnlFiltros.set_enabled(ui, !running && has);
    }

    /// Põe a receita `index` no editor (sem gravar: os `on_change` esperam o `loading`).
    fn show_copy(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.selected = index;
        let recipe = index.and_then(|i| session::project().copies.recipes.get(i).cloned()).unwrap_or_default();
        self.data.loading = true;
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
        self.nbTamanhoMin.set_value(ui, recipe.size_min);
        self.nbTamanhoMax.set_value(ui, recipe.size_max);
        self.data.loading = false;
        self.update_buttons(ui);
        self.mark_card(ui);
        self.data.zoom = index;
        self.render_zoom(ui);
    }

    /// A receita escolhida também escolhida na lista e no editor (o clique num cartão da prévia).
    fn select_copy(&mut self, ui: &mut Ui, index: usize) {
        self.data.loading = true;
        self.lvCopias.set_item_index(ui, index as i64);
        self.data.loading = false;
        self.show_copy(ui, Some(index));
    }

    fn mark_card(&mut self, ui: &mut Ui) {
        let selected = self.data.selected;
        let card = self.data.card_recipes.iter().position(|r| r.is_some() && *r == selected);
        gallery::mark_selected(ui, &self.data.cards, card);
    }

    /// O editor mudou: a receita escolhida passa a ser o que está nele. Uma cor ainda pela
    /// metade (no meio da digitação) fica com a de antes até ficar válida.
    fn edited(&mut self, ui: &mut Ui) {
        if self.data.loading {
            return;
        }
        let Some(index) = self.data.selected else { return };
        let Some(old) = session::project().copies.recipes.get(index).cloned() else { return };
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
            size_min: self.nbTamanhoMin.value(ui).clamp(10.0, 100.0),
            size_max: self.nbTamanhoMax.value(ui).clamp(10.0, 100.0),
        };
        if recipe == old {
            return;
        }
        session::change(|p| p.copies.recipes[index] = recipe);
        self.save(ui);
        self.refresh_items(ui);
        self.refresh_preview(ui);
    }

    fn save(&mut self, ui: &mut Ui) {
        if let Err(e) = session::project().save() {
            let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
        }
    }

    /// A lista mudou (uma receita a mais ou a menos): grava, refaz a lista e a prévia.
    fn changed(&mut self, ui: &mut Ui, selected: Option<usize>) {
        self.save(ui);
        self.fill_list(ui, selected);
        self.refresh_preview(ui);
    }

    /// Refaz a prévia: uma imagem do projeto passada por cada receita da lista, pelo mesmo
    /// código do treino (`augment.py`). Uma prévia por vez: o que muda no meio espera ela.
    pub fn refresh_preview(&mut self, ui: &mut Ui) {
        if !self.data.active {
            self.data.stale = true;
            return;
        }
        if self.data.process.is_some() {
            self.data.dirty = true;
            return;
        }
        self.data.stale = false;
        self.data.dirty = false;
        let Some(listing) = session::listing() else {
            // A Galeria avisa quando as imagens chegarem (o `images_loaded` da página).
            self.lblPreviaCopiasInfo.set_text(ui, "Lendo as imagens do projeto...");
            self.data.stale = true;
            return;
        };
        if listing.samples.is_empty() {
            self.lblPreviaCopiasInfo.set_text(ui, "O projeto não tem imagens.");
            return;
        }
        let sample = listing.samples[self.data.pick % listing.samples.len()].clone();
        let recipes = session::project().copies.recipes.clone();
        self.lblPreviaCopias.set_text(ui, format!("Prévia: {}", file_name(&sample.path)));
        // As cópias de antes ficam à vista até as novas chegarem (a grade não pisca): na mesma
        // imagem, pela posição quando a lista tem o mesmo tamanho (uma receita editada) e, senão,
        // pela receita igual (uma linha a mais ou a menos desloca as outras).
        let same_image = self.data.sample.as_ref().is_some_and(|s| s.path == sample.path);
        let old = std::mem::take(&mut self.data.results);
        self.data.results = if !same_image {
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
        self.data.sample = Some(sample.clone());
        if !same_image {
            frazoom::reset(ui, self.frAmpliada);
        }
        self.render_preview(ui);
        let info = if recipes.is_empty() {
            "A imagem como é. Clique em Nova cópia: cada cópia aparece aqui ao lado dela.".to_string()
        } else if !pyenv::python_exe().is_file() {
            "Prepare o ambiente de treino (Ambiente, na barra lateral) para ver a prévia: ela usa o mesmo código do treino.".to_string()
        } else {
            match self.start_preview(ui, &sample, &recipes) {
                Ok(()) => format!("Gerando {}...", plural(recipes.len(), "cópia", "cópias")),
                Err(e) => e,
            }
        };
        self.lblPreviaCopiasInfo.set_text(ui, info);
    }

    fn start_preview(&mut self, ui: &mut Ui, sample: &Sample, recipes: &[store::Recipe]) -> Result<(), String> {
        // Uma pasta por rodada: a miniatura não confunde o arquivo novo com o de antes. A pasta da
        // rodada anterior fica: os cartões à vista mostram os arquivos dela até os novos chegarem.
        let parent = session::project().dir().join("copies_preview");
        let previous = self.data.run.to_string();
        if let Ok(entries) = std::fs::read_dir(&parent) {
            for entry in entries.flatten().filter(|e| e.path().is_dir() && e.file_name().to_string_lossy() != previous.as_str()) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
        std::fs::create_dir_all(&parent).map_err(|e| format!("Não foi possível criar a pasta da prévia: {e}"))?;
        self.data.run += 1;
        let run = self.data.run;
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
        self.data.process = Some(process);
        self.data.job = recipes.to_vec();
        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraCopias, ui| f.on_output(ui, run, batch));
            });
        });
        Ok(())
    }

    fn on_output(&mut self, ui: &mut Ui, run: u64, batch: Vec<Output>) {
        // A saída de uma prévia que já não vale (o projeto mudou no meio).
        if run != self.data.run {
            return;
        }
        let classes = session::listing().map(|l| l.classes.clone()).unwrap_or_default();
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
                                        ..NormBox::default()
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let size = match (num(&v, "width"), num(&v, "height")) {
                        (Some(w), Some(h)) => Some((w as u32, h as u32)),
                        _ => None,
                    };
                    let recipe = self.data.job.get(index).cloned().unwrap_or_default();
                    if v.get("error").is_none() {
                        gallery::preload(std::path::Path::new(&text(&v, "image")));
                    }
                    if let Some(slot) = self.data.results.get_mut(index) {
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
            self.render_preview(ui);
        }
        if ended {
            self.data.process = None;
            if self.data.dirty {
                self.refresh_preview(ui);
            } else if self.data.results.iter().all(Option::is_some) {
                let n = self.data.results.len();
                self.lblPreviaCopiasInfo.set_text(
                    ui,
                    format!("A original e {}, como no treino. Clique numa cópia para editá-la; dois cliques ampliam.", plural(n, "cópia", "cópias")),
                );
            }
        }
    }

    /// A grade da prévia: a original e as cópias que já chegaram, na ordem da lista.
    fn render_preview(&mut self, ui: &mut Ui) {
        let Some(sample) = self.data.sample.clone() else { return };
        let mut thumbs = vec![Thumb {
            path: sample.path.clone(),
            title: "Original".into(),
            detail: file_name(&sample.path),
            boxes: sample.boxes.clone(),
            size: sample.size,
        }];
        let mut recipes = vec![None];
        for (i, result) in self.data.results.iter().enumerate() {
            let Some(r) = result else { continue };
            let label = session::project().copies.recipes.get(i).map(store::Recipe::label).unwrap_or_default();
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
        self.data.cards = gallery::fill_grid(ui, form, self.flowPreviaCopias, self.sbPreviaCopias.id, &thumbs, move |ui, k| {
            if let Some(Some(i)) = map.get(k).copied() {
                ui.with_form(form, move |f: &mut FraCopias, ui| f.select_copy(ui, i));
            }
        });
        for (card, recipe) in self.data.cards.iter().zip(recipes.iter().copied()) {
            ui.on(card.id, "on_dbl_click", move |ui, _, _| {
                ui.with_form(form, move |f: &mut FraCopias, ui| f.open_zoom(ui, recipe));
            });
        }
        self.data.card_recipes = recipes;
        self.mark_card(ui);
        self.render_zoom(ui);
    }

    /// Os dois cliques numa imagem da prévia: ela grande, na aba Ampliada.
    fn open_zoom(&mut self, ui: &mut Ui, recipe: Option<usize>) {
        self.data.zoom = recipe;
        frazoom::reset(ui, self.frAmpliada);
        self.tcPreviaCopias.set_tab_index(ui, 1);
        self.render_zoom(ui);
    }

    /// A aba Ampliada: a original ou a cópia escolhida, refeita a cada mudança nos filtros.
    fn render_zoom(&mut self, ui: &mut Ui) {
        let (title, info, image) = match (self.data.sample.clone(), self.data.zoom) {
            (None, _) => (String::new(), String::new(), None),
            (Some(s), None) => {
                let size = s.size.or_else(|| gallery::image_size(&s.path));
                ("Original".to_string(), file_name(&s.path), Some((s.path, size, s.boxes)))
            }
            (Some(_), Some(index)) => {
                let copy = self.data.results.get(index).cloned().flatten();
                let info = match &copy {
                    Some(CopyResult { error: Some(e), .. }) => format!("erro: {e}"),
                    Some(_) => session::project().copies.recipes.get(index).map(store::Recipe::label).unwrap_or_default(),
                    None => "Gerando a cópia...".to_string(),
                };
                let image = copy.filter(|c| c.error.is_none()).map(|c| (c.path, c.size, c.boxes));
                (format!("Cópia {}", index + 1), info, image)
            }
        };
        self.lblAmpliada.set_text(ui, title);
        self.lblAmpliadaInfo.set_text(ui, info);
        frazoom::replace(ui, self.frAmpliada, image);
    }

    /// Ligar ou desligar as cópias no treino já fica gravado no projeto.
    pub fn chkCopias_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = sender;
        if self.data.loading || value == session::project().copies.enabled {
            return;
        }
        session::change(|p| p.copies.enabled = value);
        self.save(ui);
        self.update_summary(ui);
    }

    pub fn btnNovaCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let last = session::project().copies.recipes.len();
        session::change(|p| p.copies.recipes.push(store::Recipe::default()));
        self.changed(ui, Some(last));
    }

    pub fn btnDuplicarCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(index) = self.data.selected else { return };
        let Some(recipe) = session::project().copies.recipes.get(index).cloned() else { return };
        session::change(|p| p.copies.recipes.insert(index + 1, recipe));
        self.changed(ui, Some(index + 1));
    }

    pub fn btnRemoverCopia_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(index) = self.data.selected else { return };
        let count = session::project().copies.recipes.len();
        if index >= count {
            return;
        }
        session::change(|p| {
            p.copies.recipes.remove(index);
        });
        let selected = (count > 1).then(|| index.min(count - 2));
        self.changed(ui, selected);
    }

    pub fn lvCopias_change(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = sender;
        let index = usize::try_from(value).ok();
        if self.data.loading || index == self.data.selected {
            return;
        }
        self.show_copy(ui, index);
    }

    pub fn nbFiltro_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        self.edited(ui);
    }

    pub fn edtCantos_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = (sender, value);
        self.edited(ui);
    }

    pub fn cbEspelhar_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.edited(ui);
    }

    pub fn chkPretoBranco_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = (sender, value);
        self.edited(ui);
    }

    /// Sorteia outra imagem do projeto para a prévia.
    pub fn btnOutraImagem_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let total = session::listing().map_or(0, |l| l.samples.len());
        if total > 1 {
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as usize);
            self.data.pick = (self.data.pick + 1 + nanos % (total - 1)) % total;
        }
        self.refresh_preview(ui);
    }
}
