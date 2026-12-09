//! Os eventos do form frmDatasets: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A página "Datasets prontos": a busca no Hugging Face e nas bases conhecidas
//! ([`crate::datasets`]), a lista e a ficha do escolhido, com a licença e se ela deixa usar
//! num produto comercial.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::datasets::{self, Commercial, Dataset, Download, Plan, Query};
use crate::generated::{BadgeStyle, FrmDatasets, ListViewItem};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os datasets da última busca, na ordem da lista.
    found: Vec<Dataset>,
    /// O escolhido na lista.
    selected: Option<usize>,
    /// Quantas buscas já saíram: a resposta de uma busca velha é ignorada.
    searches: u64,
    /// Já buscou uma vez (a primeira entrada na página busca sozinha).
    started: bool,
    /// O plano e o pedido do dataset escolhido para baixar (o cartão de confirmação).
    pending: Option<(Plan, Download)>,
    /// O plano ou o download em andamento: ligar para parar.
    stop: Option<Arc<AtomicBool>>,
    /// Quantas prévias já foram pedidas: a de um dataset que já não está na ficha é ignorada.
    previews: u64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDatasets {
    /// A página foi mostrada pela janela principal: na primeira vez, já mostra as bases.
    pub fn enter(&mut self, ui: &mut Ui) {
        if !self.data.started {
            self.data.started = true;
            // Os painéis flutuantes começam fechados (o designer grava o que está aberto nele).
            let _ = self.popChaves.close(ui);
            let _ = self.popBaixar.close(ui);
            self.search(ui);
        }
        ui.set_focus(self.edtBusca.id);
    }

    fn query(&self, ui: &Ui) -> Query {
        let index = usize::try_from(self.cbTarefa.item_index(ui)).unwrap_or(0);
        Query {
            text: self.edtBusca.text(ui).trim().to_string(),
            task: datasets::TASKS.get(index).and_then(|(task, _)| *task),
            commercial_only: self.chkComercial.checked(ui),
        }
    }

    /// Busca numa thread (a rede) e mostra quando voltar.
    fn search(&mut self, ui: &mut Ui) {
        let query = self.query(ui);
        self.data.searches += 1;
        let id = self.data.searches;
        self.lblResultado.set_text(ui, "Procurando...");
        self.btnBuscar.set_enabled(ui, false);
        let form = self.form.id;
        ui.background(form, move || datasets::search(&query), move |ui, (found, error)| {
            ui.with_form(form, move |f: &mut FrmDatasets, ui| f.show_results(ui, id, found, error));
        });
    }

    fn show_results(&mut self, ui: &mut Ui, id: u64, found: Vec<Dataset>, error: Option<String>) {
        if id != self.data.searches {
            return;
        }
        self.btnBuscar.set_enabled(ui, true);
        let items: Vec<ListViewItem> = found.iter().map(|d| ListViewItem { title: d.id.clone(), detail: d.detail() }).collect();
        self.lvDatasets.set_items(ui, &items);
        let allowed = found.iter().filter(|d| d.license.commercial.allowed()).count();
        let mut text = match found.len() {
            0 => "Nada encontrado: tente outras palavras (em inglês acha mais) ou outra tarefa.".to_string(),
            1 => format!("1 dataset ({allowed} com uso comercial)."),
            n => format!("{n} datasets ({allowed} com uso comercial), os mais baixados primeiro."),
        };
        if let Some(e) = error {
            text = format!("{text} Hugging Face: {e}");
        }
        self.lblResultado.set_text(ui, text);
        self.data.found = found;
        let first = if self.data.found.is_empty() { None } else { Some(0) };
        self.select(ui, first);
    }

    /// A ficha do dataset escolhido (ou a ficha vazia).
    fn select(&mut self, ui: &mut Ui, index: Option<usize>) {
        self.data.selected = index;
        self.lvDatasets.set_item_index(ui, index.map_or(-1, |i| i as i64));
        let Some(d) = index.and_then(|i| self.data.found.get(i)).cloned() else {
            self.lblDetNome.set_text(ui, "Escolha um dataset na lista");
            for label in [self.lblDetFonte, self.lblDetLicenca, self.lblDetLicencaNota, self.lblDetAviso, self.lblDetInfo, self.lblDetDescricao] {
                label.set_text(ui, "");
            }
            self.bdgComercial.set_visible(ui, false);
            self.btnAbrir.set_enabled(ui, false);
            self.data.previews += 1;
            self.show_preview(ui, &[], "");
            return;
        };
        self.lblDetNome.set_text(ui, d.id.clone());
        self.lblDetFonte.set_text(ui, d.url.clone());
        let style = match d.license.commercial {
            Commercial::Yes => BadgeStyle::Success,
            Commercial::Conditions => BadgeStyle::Warning,
            Commercial::No => BadgeStyle::Danger,
            Commercial::Unknown => BadgeStyle::Outline,
        };
        self.bdgComercial.set_style(ui, style);
        self.bdgComercial.set_text(ui, d.license.commercial.short());
        self.bdgComercial.set_visible(ui, true);
        self.lblDetLicenca.set_text(ui, format!("Licença: {}", d.license.name));
        self.lblDetLicencaNota.set_text(ui, d.license.note.clone());
        self.lblDetAviso.set_text(ui, d.license_extra.clone());
        self.lblDetInfo.set_text(ui, d.info());
        let description = if d.description.is_empty() { "Sem descrição: veja a página.".to_string() } else { d.description.clone() };
        self.lblDetDescricao.set_text(ui, description);
        self.btnAbrir.set_enabled(ui, true);
        self.update_download_button(ui);
        self.load_preview(ui, d);
    }

    /// As imagens de amostra do dataset (numa thread: a rede), na faixa da ficha.
    fn load_preview(&mut self, ui: &mut Ui, dataset: Dataset) {
        self.data.previews += 1;
        let id = self.data.previews;
        if dataset.is_table() || self.query(ui).task.is_some_and(crate::store::Task::table) {
            self.show_preview(ui, &[], "Uma tabela: as colunas aparecem na aba Dados depois de baixar.");
            return;
        }
        if let Some(text) = crate::preview::unavailable(&dataset) {
            self.show_preview(ui, &[], text);
            return;
        }
        self.show_preview(ui, &[], "Prévia: carregando as imagens...");
        let form = self.form.id;
        ui.background(form, move || crate::preview::fetch(&dataset), move |ui, result| {
            ui.with_form(form, move |f: &mut FrmDatasets, ui| {
                if id != f.data.previews {
                    return;
                }
                match result {
                    Ok(files) => f.show_preview(ui, &files, "Prévia (algumas imagens do dataset)"),
                    Err(e) => f.show_preview(ui, &[], &e),
                }
            });
        });
    }

    /// Mostra as imagens (inteiras, sem cortar) e o texto acima delas; as que sobram somem.
    fn show_preview(&mut self, ui: &mut Ui, files: &[std::path::PathBuf], text: &str) {
        self.lblDetPrevia.set_text(ui, text);
        let slots = [self.imgPrevia1, self.imgPrevia2, self.imgPrevia3, self.imgPrevia4, self.imgPrevia5, self.imgPrevia6];
        for (i, slot) in slots.into_iter().enumerate() {
            match files.get(i) {
                Some(path) => {
                    let _ = slot.set_image_file(ui, &path.display().to_string());
                    slot.set_visible(ui, true);
                }
                None => slot.set_visible(ui, false),
            }
        }
    }

    /// O Baixar: só nos datasets que o Lerdo baixa sozinho, e um de cada vez.
    fn update_download_button(&mut self, ui: &mut Ui) {
        let selected = self.data.selected.and_then(|i| self.data.found.get(i));
        let allowed = selected.map(datasets::can_download);
        self.btnBaixar.set_enabled(ui, self.data.stop.is_none() && matches!(allowed, Some(Ok(()))));
        let hint = match allowed {
            Some(Err(e)) => e,
            _ => "Baixa o dataset (ou uma amostra) e cria um projeto do Lerdo com ele.".to_string(),
        };
        self.btnBaixar.set_hint(ui, hint);
    }

    /// A linha do andamento (o plano ou o download).
    fn show_busy(&mut self, ui: &mut Ui, text: &str, fraction: Option<f64>) {
        self.lyBaixar.set_visible(ui, true);
        self.lblBaixar.set_text(ui, text);
        if let Some(fraction) = fraction {
            self.pbBaixar.set_value(ui, fraction.clamp(0.0, 1.0));
        }
    }

    fn end_busy(&mut self, ui: &mut Ui) {
        self.data.stop = None;
        self.lyBaixar.set_visible(ui, false);
        self.update_download_button(ui);
    }

    /// O plano voltou: o cartão com o que vai baixar.
    fn plan_ready(&mut self, ui: &mut Ui, download: Download, result: Result<serde_json::Value, String>) {
        self.end_busy(ui);
        let plan = match result.and_then(|v| datasets::parse_plan(&v).ok_or_else(|| "Resposta inesperada do conversor.".to_string())) {
            Ok(plan) => plan,
            Err(e) if e == "Parado." => return,
            Err(e) => {
                let _ = message_dlg(ui, &format!("Não dá para baixar {}.\n\n{e}", download.repo), DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
                return;
            }
        };
        self.lblBaixarTitulo.set_text(ui, format!("Baixar {}", download.name));
        self.lblPlano.set_text(ui, plan.describe());
        // Um dataset pequeno vem inteiro; um grande começa com uma amostra.
        let small = plan.images > 0 && plan.images <= 2000 && plan.bytes <= 300_000_000;
        let table = plan.source == "table";
        let limit = if small || table { 0.0 } else { 1000.0 };
        self.nbLimite.set_value(ui, limit);
        // A tabela vem inteira: o limite é de imagens.
        self.lyLimite.set_visible(ui, !table);
        self.lblLimiteNota.set_visible(ui, !table);
        self.lblPlanoNotas.set_text(ui, plan.notes.join(" "));
        let license = self.data.selected.and_then(|i| self.data.found.get(i)).map(|d| format!("Licença: {} · {}. {}", d.license.name, d.license.commercial.short(), d.license.note));
        self.lblBaixarLicenca.set_text(ui, license.unwrap_or_default());
        self.data.pending = Some((plan, download));
        self.update_size(ui);
        let _ = self.popBaixar.popup(ui, self.btnBaixar);
    }

    /// Quanto vai baixar com o limite escolhido.
    fn update_size(&mut self, ui: &mut Ui) {
        let Some((plan, download)) = &self.data.pending else { return };
        let limit = self.nbLimite.value(ui).max(0.0) as usize;
        let images = if limit == 0 || (plan.images > 0 && limit as u64 > plan.images) { plan.images } else { limit as u64 };
        let count = if images > 0 { format!("{images} imagens, ") } else { String::new() };
        let bytes = plan.bytes_for(limit);
        let text = if bytes == 0 {
            format!("Vai baixar para {} (o servidor não diz o tamanho antes).", download.dest.display())
        } else {
            format!("Vai baixar cerca de {}{} para {}", count, datasets::size_text(bytes), download.dest.display())
        };
        self.lblBaixarTamanho.set_text(ui, text);
    }

    /// Baixa numa thread: o andamento na ficha e, no fim, o projeto aberto.
    fn start_download(&mut self, ui: &mut Ui) {
        let Some((_, mut download)) = self.data.pending.take() else { return };
        download.max_images = self.nbLimite.value(ui).max(0.0) as usize;
        let _ = self.popBaixar.close(ui);
        let stop = Arc::new(AtomicBool::new(false));
        self.data.stop = Some(stop.clone());
        self.update_download_button(ui);
        self.show_busy(ui, &format!("Baixando {}...", download.repo), Some(0.0));
        let poster = ui.poster();
        let form = self.form.id;
        std::thread::spawn(move || {
            let progress_poster = poster.clone();
            let mut on_progress = move |fraction: f64, message: &str| {
                let message = message.to_string();
                progress_poster.post_to(form, move |ui| {
                    ui.with_form(form, move |f: &mut FrmDatasets, ui| {
                        let fraction = (fraction >= 0.0).then_some(fraction);
                        f.show_busy(ui, &message, fraction);
                    });
                });
            };
            let result = datasets::run_worker(&download, false, &stop, &mut on_progress)
                .and_then(|done| datasets::create_project(&download.name, &done).map(|project| (project, done)));
            poster.post_to(form, move |ui| {
                let created = result.as_ref().ok().map(|(project, _)| project.clone());
                ui.with_form(form, move |f: &mut FrmDatasets, ui| f.download_done(ui, &download, result));
                // O projeto novo entra na lista e abre (fora do form desta página).
                if let Some(project) = created {
                    crate::generated::principal::open_new_project(ui, project);
                }
            });
        });
    }

    fn download_done(&mut self, ui: &mut Ui, download: &Download, result: Result<(crate::store::Project, serde_json::Value), String>) {
        self.end_busy(ui);
        match result {
            Ok((project, done)) => {
                let images = done.get("images").and_then(serde_json::Value::as_u64).unwrap_or(0);
                let classes = done.get("class_count").and_then(serde_json::Value::as_u64).unwrap_or(0);
                let notes: Vec<&str> = done.get("notes").and_then(serde_json::Value::as_array).map(|l| l.iter().filter_map(|n| n.as_str()).collect()).unwrap_or_default();
                let what = if project.task.table() {
                    let rows = done.get("rows").and_then(serde_json::Value::as_u64).unwrap_or(0);
                    let columns = done.get("columns").and_then(serde_json::Value::as_u64).unwrap_or(0);
                    format!("{} linhas, {columns} colunas; confira a coluna a prever na aba Dados", crate::tables::thousands(rows))
                } else {
                    format!("{images} imagens, {classes} classes")
                };
                let mut text = format!(
                    "Projeto \"{}\" criado: {} ({what}).\n\nOs arquivos estão em {}, com a página e a licença no FONTE.txt.",
                    project.name,
                    project.task.label(),
                    download.dest.display()
                );
                if !notes.is_empty() {
                    text.push_str(&format!("\n\n{}", notes.join("\n")));
                }
                let _ = message_dlg(ui, &text, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
            }
            Err(e) if e == "Parado." => {
                let text = format!("Download parado. O que já saiu ficou em {}.", download.dest.display());
                let _ = message_dlg(ui, &text, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
            }
            Err(e) => {
                let _ = message_dlg(ui, &format!("Não deu para baixar {}.\n\n{e}", download.repo), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            }
        }
    }

    pub fn form_show(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = (ui, sender);
    }

    pub fn btnBuscar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.search(ui);
    }

    pub fn cbTarefa_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.search(ui);
    }

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    pub fn edtBusca_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if value.key == Key::Enter {
            ui.suppress_key();
            self.search(ui);
        }
        Ok(())
    }

    pub fn chkComercial_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = (sender, value);
        self.search(ui);
    }

    /// Abre a página do dataset no navegador padrão.
    pub fn btnAbrir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = (ui, sender);
        let Some(d) = self.data.selected.and_then(|i| self.data.found.get(i)) else { return Ok(()) };
        // O Explorer abre o endereço no navegador padrão.
        std::process::Command::new("explorer.exe")
            .arg(&d.url)
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o navegador: {e}"))?;
        Ok(())
    }

    pub fn lvDatasets_item_click(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = sender;
        let index = usize::try_from(value).ok().filter(|i| *i < self.data.found.len());
        self.select(ui, index);
    }

    /// Baixar e criar projeto: primeiro confere o que o dataset tem (o cartão vem depois).
    pub fn btnBaixar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let dataset = self.data.selected.and_then(|i| self.data.found.get(i)).cloned().ok_or("Escolha um dataset na lista.")?;
        datasets::can_download(&dataset)?;
        if self.data.stop.is_some() {
            return Ok(());
        }
        let download = Download {
            repo: dataset.repo().to_string(),
            name: datasets::project_name(&dataset.id),
            dest: datasets::default_dest(&datasets::project_name(&dataset.id)),
            task: self.query(ui).task,
            max_images: 0,
            source_text: datasets::source_text(&dataset),
        };
        let stop = Arc::new(AtomicBool::new(false));
        self.data.stop = Some(stop.clone());
        self.update_download_button(ui);
        self.show_busy(ui, "Conferindo o que o dataset tem...", Some(0.0));
        let form = self.form.id;
        let job = download.clone();
        ui.background(
            form,
            move || datasets::run_worker(&job, true, &stop, &mut |_, _| {}),
            move |ui, result| {
                ui.with_form(form, move |f: &mut FrmDatasets, ui| f.plan_ready(ui, download, result));
            },
        );
        Ok(())
    }

    pub fn btnPararBaixar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(stop) = &self.data.stop {
            stop.store(true, Ordering::Relaxed);
            self.lblBaixar.set_text(ui, "Parando...");
        }
    }

    pub fn nbLimite_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        self.update_size(ui);
    }

    pub fn btnBaixarOk_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.start_download(ui);
    }

    pub fn btnBaixarCancelar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.data.pending = None;
        let _ = self.popBaixar.close(ui);
    }

    /// As chaves nunca aparecem: os campos abrem vazios e o rótulo diz quais há.
    pub fn btnChaves_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        for edit in [self.edtChaveHf, self.edtChaveRoboflow, self.edtChaveKaggle] {
            edit.set_text(ui, "");
        }
        self.lblChavesStatus.set_text(ui, crate::keys::status());
        let _ = self.popChaves.popup(ui, self.btnChaves);
    }

    /// Grava o que foi escrito (em branco: fica como está; "-": tira a chave) e busca de novo.
    pub fn btnChavesGravar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let fields: [(crate::generated::Edit, fn(&str) -> Result<(), String>); 3] = [
            (self.edtChaveHf, crate::keys::set_hf_token),
            (self.edtChaveRoboflow, crate::keys::set_roboflow_key),
            (self.edtChaveKaggle, crate::keys::set_kaggle),
        ];
        let mut changed = false;
        for (edit, set) in fields {
            let text = edit.text(ui);
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            // O erro fica no próprio painel (a caixa de erro ficaria atrás dele).
            if let Err(e) = set(if text == "-" { "" } else { text }) {
                self.lblChavesStatus.set_text(ui, format!("⚠ {e}\n\n{}", crate::keys::status()));
                return Ok(());
            }
            edit.set_text(ui, "");
            changed = true;
        }
        self.lblChavesStatus.set_text(ui, crate::keys::status());
        if changed {
            let _ = self.popChaves.close(ui);
            self.search(ui);
        }
        Ok(())
    }

    pub fn btnChavesFechar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let _ = self.popChaves.close(ui);
    }

    /// O "?" do painel Baixar: a ajuda embaixo do campo (o modo de ajuda fecharia o painel).
    pub fn btnBaixarAjuda_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let on = self.btnBaixarAjuda.checked(ui);
        Self::show_help(ui, &[self.lblLimiteAjuda], on);
        self.popBaixar.set_height(ui, if on { 500.0 } else { 400.0 });
    }

    /// O "?" das Chaves de acesso: a ajuda embaixo de cada campo.
    pub fn btnChavesAjuda_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let on = self.btnChavesAjuda.checked(ui);
        Self::show_help(ui, &[self.lblChaveHfAjuda, self.lblChaveRoboflowAjuda, self.lblChaveKaggleAjuda], on);
        // A lista de quais chaves há some enquanto a ajuda aparece: o painel cabe na janela.
        self.lblChavesStatus.set_visible(ui, !on);
        self.popChaves.set_height(ui, if on { 610.0 } else { 470.0 });
    }

    /// Mostra (ou esconde) os rótulos de ajuda, com o texto do cartão da chave de cada um.
    fn show_help(ui: &mut Ui, labels: &[crate::generated::Label], on: bool) {
        for label in labels {
            if on {
                let key = label.tag_string(ui);
                label.set_text(ui, crate::help::inline_text(&key));
            }
            label.set_visible(ui, on);
        }
    }
}
