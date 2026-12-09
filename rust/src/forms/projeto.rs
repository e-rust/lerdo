//! Os eventos do form frmProjeto: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A página do projeto só coordena: cada aba é um frame, com o código no arquivo dele
//! (`fradados.rs`, `fragaleria.rs`, `fraanotar.rs`, `fracopias.rs`, `fratreino.rs`,
//! `fraavancado.rs`, `fratestar.rs`, `fracomparar.rs`, `fracamera.rs`), e o que elas dividem fica em `crate::session`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::principal::with_embedded;
use crate::generated::{
    FraAnotar, FraAvancado, FraCamera, FraComparar, FraCopias, FraDados, FraGaleria, FraTabela, FraTestar, FraTesteTabela, FraTreino, FraTrechos, Frame, FrmPrincipal,
    FrmProjeto, TabItem,
};
use crate::store::{Project, Task};
use crate::{scan, session};

/// As abas, na ordem do TabControl (a barra só mostra as que servem à tarefa: veja `load`).
const TAB_PROJECT: i64 = 0;
const TAB_SEGMENTS: i64 = 1;
const TAB_GALLERY: i64 = 2;
/// A aba Dados das tabelas (no lugar da Galeria).
const TAB_TABLE: i64 = 3;
const TAB_ANNOTATE: i64 = 4;
const TAB_COPIES: i64 = 5;
/// O Avançado vem antes do Treino: as opções são escolhidas antes de treinar.
const TAB_ADVANCED: i64 = 6;
const TAB_TEST: i64 = 8;
/// O Testar das tabelas (no lugar do Testar das imagens).
const TAB_TABLE_TEST: i64 = 9;
const TAB_COMPARE: i64 = 10;
const TAB_CAMERA: i64 = 11;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O MCP mudou as anotações: a galeria e a conferência releem na próxima troca de aba.
    stale: bool,
}

/// Roda `job` na aba que está no `frame`.
fn tab<T: 'static>(ui: &mut Ui, frame: Frame, job: impl FnOnce(&mut T, &mut Ui) + 'static) {
    with_embedded(ui, frame.id, job);
}

/// A aba que não serve à tarefa e a que vale no lugar dela: o movimento usa vídeos (a aba
/// Trechos no lugar da galeria, da anotação, das cópias e do teste de uma imagem; o teste dele é
/// na aba Câmera), e a Trechos só serve ao movimento.
fn redirect(task: Task, tab: i64) -> Option<i64> {
    let motion = task == Task::Motion;
    let table = task.table();
    match tab {
        // A tabela não tem imagens: a aba Dados no lugar da galeria, da anotação, das cópias,
        // dos trechos e da câmera, e o Testar dela no lugar do das imagens.
        TAB_SEGMENTS | TAB_GALLERY | TAB_ANNOTATE | TAB_COPIES | TAB_CAMERA if table => Some(TAB_TABLE),
        TAB_TEST if table => Some(TAB_TABLE_TEST),
        TAB_TABLE if !table => Some(TAB_GALLERY),
        TAB_TABLE_TEST if !table => Some(TAB_TEST),
        TAB_GALLERY | TAB_ANNOTATE | TAB_COPIES | TAB_TEST if motion => Some(TAB_SEGMENTS),
        // A Anotar só serve às caixas, aos contornos e aos pontos (na classificação, na
        // anomalia e na semelhança, as categorias mudam pela Galeria).
        TAB_ANNOTATE if crate::annotate::kind_of(task).is_none() => Some(TAB_GALLERY),
        TAB_SEGMENTS if !motion => Some(TAB_GALLERY),
        _ => None,
    }
}

/// A pasta dos dados, no fim da linha de baixo do título.
fn source(project: &Project) -> &str {
    project.data.folder(project.task)
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmProjeto {
    /// Mostra o projeto (a página é reaproveitada entre projetos).
    pub fn load(&mut self, ui: &mut Ui, project: Project) {
        session::open(project);
        self.show_title(ui);
        let annotate = crate::annotate::kind_of(session::task()).is_some();
        let motion = session::task() == Task::Motion;
        // A aba escolhida continua (se servir ao projeto novo; se não, a Projeto). Refazer a
        // escolha também faz só ela aparecer (mostrar um TabItem mostra o conteúdo dele).
        let task = session::task();
        let current = self.tcProjeto.tab_index(ui);
        let current = if redirect(task, current).is_some() { TAB_PROJECT } else { current };
        self.tcProjeto.set_tab_index(ui, current);
        // As abas que não servem à tarefa saem da barra.
        for (page, item) in self.all_tabs().into_iter().enumerate() {
            item.set_tab_visible(ui, redirect(task, page as i64).is_none());
        }
        tab(ui, self.frDados, |f: &mut FraDados, ui| f.load(ui));
        tab(ui, self.frCopias, |f: &mut FraCopias, ui| f.load(ui));
        tab(ui, self.frTreino, |f: &mut FraTreino, ui| f.load(ui));
        tab(ui, self.frAvancado, |f: &mut FraAvancado, ui| f.load(ui));
        tab(ui, self.frTestar, |f: &mut FraTestar, ui| f.load(ui));
        tab(ui, self.frTesteTabela, |f: &mut FraTesteTabela, ui| f.load(ui));
        // A tabela não tem imagens: a galeria fica sem ler (a aba Dados lê na conferência).
        if !session::task().table() {
            tab(ui, self.frGaleria, |f: &mut FraGaleria, ui| f.load(ui));
        }
        if annotate {
            tab(ui, self.frAnotar, |f: &mut FraAnotar, ui| f.load(ui));
        }
        tab(ui, self.frComparar, |f: &mut FraComparar, ui| f.refresh(ui));
        tab(ui, self.frCamera, |f: &mut FraCamera, ui| f.load(ui));
        if motion {
            tab(ui, self.frTrechos, |f: &mut FraTrechos, ui| f.load(ui));
        }
        self.rescan(ui);
    }

    /// Todas as abas, na ordem do form (o índice é a constante `TAB_*`).
    fn all_tabs(&self) -> [TabItem; 12] {
        [
            self.tabProjeto,
            self.tabTrechos,
            self.tabGaleria,
            self.tabTabela,
            self.tabAnotar,
            self.tabCopias,
            self.tabAvancado,
            self.tabTreino,
            self.tabTestar,
            self.tabTesteTabela,
            self.tabComparar,
            self.tabCamera,
        ]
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
        // A barra não mostra as abas que não servem; se uma for escolhida mesmo assim (pelo
        // código), vale a que serve.
        if let Some(other) = redirect(session::task(), value) {
            self.tcProjeto.set_tab_index(ui, other);
            return self.tcProjeto_change(ui, sender, other);
        }
        if value != TAB_ANNOTATE && std::mem::take(&mut self.data.stale) {
            self.annotations_changed(ui);
        }
        tab(ui, self.frGaleria, move |f: &mut FraGaleria, ui| f.set_active(ui, value == TAB_GALLERY));
        tab(ui, self.frAnotar, move |f: &mut FraAnotar, ui| f.set_active(ui, value == TAB_ANNOTATE));
        tab(ui, self.frCopias, move |f: &mut FraCopias, ui| f.set_active(ui, value == TAB_COPIES));
        tab(ui, self.frAvancado, move |f: &mut FraAvancado, ui| f.set_active(ui, value == TAB_ADVANCED));
        tab(ui, self.frTestar, move |f: &mut FraTestar, ui| f.set_active(ui, value == TAB_TEST));
        tab(ui, self.frTesteTabela, move |f: &mut FraTesteTabela, ui| f.set_active(ui, value == TAB_TABLE_TEST));
        tab(ui, self.frComparar, move |f: &mut FraComparar, ui| f.set_active(ui, value == TAB_COMPARE));
        tab(ui, self.frTrechos, move |f: &mut FraTrechos, ui| f.set_active(ui, value == TAB_SEGMENTS));
        if value == TAB_CAMERA {
            // O treino ou a cadeia podem ter mudado desde a última vez.
            tab(ui, self.frCamera, |f: &mut FraCamera, ui| f.load(ui));
        }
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
        if project.task.table() {
            // O `inspect` da conferência fica guardado: a aba Dados mostra sem ler de novo.
            tab(ui, self.frTabela, |f: &mut FraTabela, ui| f.load(ui));
        }
        // Um projeto anotado no Lerdo começa sem caixas, e um de movimento sem trechos (marcados
        // na aba Trechos): o aviso fica na linha de cima, sem diálogo.
        let annotating = (project.data.skip_unseen && crate::annotate::kind_of(project.task).is_some()) || project.task == Task::Motion;
        if !summary.ok && !annotating {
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
        tab(ui, self.frAvancado, |f: &mut FraAvancado, ui| f.update_buttons(ui));
    }

    // ---- O que as abas avisam ----

    /// A aba Projeto gravou: com outros dados, confere de novo e relê a galeria.
    pub fn project_saved(&mut self, ui: &mut Ui, data_changed: bool) {
        self.show_title(ui);
        if data_changed {
            self.rescan(ui);
            if !session::task().table() {
                tab(ui, self.frGaleria, |f: &mut FraGaleria, ui| f.load(ui));
            }
            if crate::annotate::kind_of(session::task()).is_some() {
                tab(ui, self.frAnotar, |f: &mut FraAnotar, ui| f.load(ui));
            }
            if session::task() == Task::Motion {
                tab(ui, self.frTrechos, |f: &mut FraTrechos, ui| f.load(ui));
            }
        }
        ui.with_form(self.form.id, |f: &mut FrmPrincipal, ui| f.refresh(ui));
    }

    /// Um projeto novo para anotar no Lerdo abre direto na aba Anotar.
    pub fn start_annotating(&mut self, ui: &mut Ui) {
        self.tcProjeto.set_tab_index(ui, TAB_ANNOTATE);
        self.tcProjeto_change(ui, self.tcProjeto, TAB_ANNOTATE);
    }

    /// A ordem das mais duvidosas (o MCP) para a aba Anotar.
    pub fn doubt_order(&mut self, ui: &mut Ui, order: Vec<std::path::PathBuf>) {
        tab(ui, self.frAnotar, move |f: &mut FraAnotar, ui| f.set_doubt_order(ui, order));
    }

    /// O MCP mudou as anotações do projeto aberto.
    pub fn annotations_external(&mut self, ui: &mut Ui) {
        self.data.stale = true;
        tab(ui, self.frAnotar, |f: &mut FraAnotar, ui| f.external_change(ui));
        if self.tcProjeto.tab_index(ui) != TAB_ANNOTATE {
            self.data.stale = false;
            self.annotations_changed(ui);
        }
    }

    /// A aba Anotar mudou caixas ou classes: a conferência e a galeria releem.
    pub fn annotations_changed(&mut self, ui: &mut Ui) {
        self.rescan(ui);
        tab(ui, self.frGaleria, |f: &mut FraGaleria, ui| f.load(ui));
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
