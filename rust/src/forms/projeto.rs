//! Os eventos do form frmProjeto: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A página do projeto só coordena: cada aba é um frame, com o código no arquivo dele
//! (`fradados.rs`, `fragaleria.rs`, `fracopias.rs`, `fratreino.rs`, `fratestar.rs`,
//! `fracomparar.rs`), e o que elas dividem fica em `crate::session`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::principal::with_embedded;
use crate::generated::{FraComparar, FraCopias, FraDados, FraGaleria, FraTestar, FraTreino, Frame, FrmPrincipal, FrmProjeto};
use crate::store::{Project, Task};
use crate::{scan, session};

/// As abas que só desenham à vista, na ordem do TabControl.
const TAB_GALLERY: i64 = 1;
const TAB_COPIES: i64 = 2;
const TAB_TEST: i64 = 4;
const TAB_COMPARE: i64 = 5;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

/// Roda `job` na aba que está no `frame`.
fn tab<T: 'static>(ui: &mut Ui, frame: Frame, job: impl FnOnce(&mut T, &mut Ui) + 'static) {
    with_embedded(ui, frame.id, job);
}

/// A pasta dos dados, no fim da linha de baixo do título.
fn source(project: &Project) -> &str {
    match project.task {
        Task::Classification => &project.data.dir,
        Task::Detection => &project.data.images,
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmProjeto {
    /// Mostra o projeto (a página é reaproveitada entre projetos).
    pub fn load(&mut self, ui: &mut Ui, project: Project) {
        session::open(project);
        self.show_title(ui);
        tab(ui, self.frDados, |f: &mut FraDados, ui| f.load(ui));
        tab(ui, self.frCopias, |f: &mut FraCopias, ui| f.load(ui));
        tab(ui, self.frTreino, |f: &mut FraTreino, ui| f.load(ui));
        tab(ui, self.frTestar, |f: &mut FraTestar, ui| f.load(ui));
        tab(ui, self.frGaleria, |f: &mut FraGaleria, ui| f.load(ui));
        tab(ui, self.frComparar, |f: &mut FraComparar, ui| f.refresh(ui));
        self.rescan(ui);
    }

    fn show_title(&mut self, ui: &mut Ui) {
        let name = session::project().name;
        self.form.set_caption(ui, format!("{name} - Lerdo"));
        self.lblTitulo.set_text(ui, name);
    }

    /// Roda `job` na aba Treino e devolve o que ele deu (o servidor MCP, pela janela principal).
    pub fn with_training<R: 'static>(&mut self, ui: &mut Ui, job: impl FnOnce(&mut FraTreino, &mut Ui) -> R + 'static) -> Option<R> {
        with_embedded(ui, self.frTreino.id, job)
    }

    /// Outra aba: a que aparece se arruma na largura de agora.
    pub fn tcProjeto_change(&mut self, ui: &mut Ui, sender: crate::generated::TabControl, value: i64) {
        let _ = sender;
        tab(ui, self.frGaleria, move |f: &mut FraGaleria, ui| f.set_active(ui, value == TAB_GALLERY));
        tab(ui, self.frCopias, move |f: &mut FraCopias, ui| f.set_active(ui, value == TAB_COPIES));
        tab(ui, self.frTestar, move |f: &mut FraTestar, ui| f.set_active(ui, value == TAB_TEST));
        tab(ui, self.frComparar, move |f: &mut FraComparar, ui| f.set_active(ui, value == TAB_COMPARE));
    }

    // ---- A conferência dos dados ----

    /// Confere os dados numa thread (pastas grandes demoram).
    pub fn rescan(&mut self, ui: &mut Ui) {
        let project = session::project();
        self.lblTipo.set_text(ui, format!("{} · verificando os dados... · {}", project.task.label(), source(&project)));
        self.lblTipo.set_hint(ui, "");
        session::set_data_ok(false);
        tab(ui, self.frDados, |f: &mut FraDados, ui| f.show_summary(ui, "Verificando os dados...".into()));
        self.update_tabs(ui);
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
        let project = session::project();
        self.lblTipo.set_text(ui, format!("{} · {short} · {}", project.task.label(), source(&project)));
        self.lblTipo.set_hint(ui, summary.text.clone());
        let mark = if summary.ok { "" } else { "⚠ " };
        let text = format!("{mark}Os dados: {}", summary.text);
        tab(ui, self.frDados, move |f: &mut FraDados, ui| f.show_summary(ui, text));
        if !summary.ok {
            let _ = message_dlg(ui, &format!("Os dados do projeto têm um problema:\n\n{}", summary.text), DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
        }
        session::set_data_ok(summary.ok);
        self.update_tabs(ui);
    }

    /// Os botões das abas seguem a conferência dos dados e o treino em andamento.
    fn update_tabs(&mut self, ui: &mut Ui) {
        tab(ui, self.frDados, |f: &mut FraDados, ui| f.update_buttons(ui));
        tab(ui, self.frCopias, |f: &mut FraCopias, ui| f.update_buttons(ui));
        tab(ui, self.frTreino, |f: &mut FraTreino, ui| f.update_buttons(ui));
    }

    // ---- O que as abas avisam ----

    /// A aba Projeto gravou: com outros dados, confere de novo e relê a galeria.
    pub fn project_saved(&mut self, ui: &mut Ui, data_changed: bool) {
        self.show_title(ui);
        if data_changed {
            self.rescan(ui);
            tab(ui, self.frGaleria, |f: &mut FraGaleria, ui| f.load(ui));
        }
        ui.with_form(self.form.id, |f: &mut FrmPrincipal, ui| f.refresh(ui));
    }

    /// A Galeria leu as imagens: a prévia das cópias esperava por elas.
    pub fn images_loaded(&mut self, ui: &mut Ui) {
        tab(ui, self.frCopias, |f: &mut FraCopias, ui| f.refresh_preview(ui));
    }

    /// Um treino começou ou terminou.
    pub fn training_changed(&mut self, ui: &mut Ui) {
        self.update_tabs(ui);
        if !session::training() {
            tab(ui, self.frComparar, |f: &mut FraComparar, ui| f.refresh(ui));
        }
        ui.with_form(self.form.id, |f: &mut FrmPrincipal, ui| f.refresh(ui));
    }
}
