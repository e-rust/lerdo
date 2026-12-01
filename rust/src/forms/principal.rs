//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FrmAmbiente, FrmNovoProjeto, FrmPrincipal, FrmProjeto, ListViewItem};
use crate::{pyenv, store};

/// A página mostrada à direita da barra lateral: tudo fica nesta janela.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    #[default]
    Empty,
    New,
    Project,
    Env,
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os projetos na ordem da lista.
    projects: Vec<store::Project>,
    /// O projeto mostrado na página do projeto.
    current: Option<String>,
    page: Page,
}

/// O form embutido num `Frame` (o primeiro filho dele): é por ele que se chega à instância.
fn embedded(ui: &Ui, frame: ComponentId) -> Option<ComponentId> {
    ui.children(frame).first().copied()
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    pub fn form_show(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        if let Err(e) = store::migrate_old_home().and_then(|()| crate::trainer::install()) {
            self.lblAmbiente.set_text(ui, e);
        }
        store::close_interrupted_runs();
        self.refresh(ui);
        self.update_env(ui);
        if !pyenv::status().is_some_and(|s| s.ready) {
            self.open_env(ui);
        }
    }

    /// Relê os projetos do disco e refaz a lista.
    pub fn refresh(&mut self, ui: &mut Ui) {
        self.data.projects = store::list();
        let items: Vec<ListViewItem> = if self.data.projects.is_empty() {
            vec![ListViewItem { title: "Nenhum projeto ainda".into(), detail: "Clique em Novo projeto para começar.".into() }]
        } else {
            self.data.projects.iter().map(|p| ListViewItem { title: p.name.clone(), detail: p.detail() }).collect()
        };
        self.lvProjetos.set_items(ui, &items);
        self.lvProjetos.set_item_index(ui, -1);
        self.update_buttons(ui);
    }

    /// A linha do ambiente, embaixo.
    pub fn update_env(&mut self, ui: &mut Ui) {
        let text = pyenv::status().map_or_else(
            || "Ambiente de treino não preparado: clique em Ambiente.".to_string(),
            |s| s.describe(),
        );
        self.lblAmbiente.set_text(ui, text);
    }

    fn selected(&self, ui: &Ui) -> Option<store::Project> {
        let index = self.lvProjetos.item_index(ui);
        usize::try_from(index).ok().and_then(|i| self.data.projects.get(i)).cloned()
    }

    fn update_buttons(&mut self, ui: &mut Ui) {
        let has = self.selected(ui).is_some();
        self.btnExcluir.set_enabled(ui, has);
    }

    /// Mostra uma página na área da direita (as outras ficam escondidas, com o estado delas).
    pub fn show_page(&mut self, ui: &mut Ui, page: Page) {
        self.esVazio.set_visible(ui, page == Page::Empty);
        self.frNovo.set_visible(ui, page == Page::New);
        self.frProjeto.set_visible(ui, page == Page::Project);
        self.frAmbiente.set_visible(ui, page == Page::Env);
        self.data.page = page;
    }

    fn open_env(&mut self, ui: &mut Ui) {
        let main = self.form.id;
        self.show_page(ui, Page::Env);
        if let Some(page) = embedded(ui, self.frAmbiente.id) {
            ui.with_form(page, move |f: &mut FrmAmbiente, ui| f.enter(ui, main));
        }
    }

    /// Mostra o projeto na página do projeto (com um treino rodando, outro projeto espera).
    pub fn open_project(&mut self, ui: &mut Ui, project: store::Project) {
        let busy = crate::generated::projeto::running_project();
        if busy.as_ref().is_some_and(|id| *id != project.id) {
            let _ = message_dlg(
                ui,
                "Há um treino em andamento em outro projeto. Espere terminar ou pare o treino antes de abrir outro.",
                DlgKind::Warning,
                &[ModalResult::Ok],
                |_, _| {},
            );
            return;
        }
        let main = self.form.id;
        self.data.current = Some(project.id.clone());
        if let Some(i) = self.data.projects.iter().position(|p| p.id == project.id) {
            self.lvProjetos.set_item_index(ui, i as i64);
        }
        self.show_page(ui, Page::Project);
        // O treino deste projeto em andamento: a página já está com ele (sem recarregar).
        if busy.is_none() {
            if let Some(page) = embedded(ui, self.frProjeto.id) {
                ui.with_form(page, move |f: &mut FrmProjeto, ui| f.load(ui, project, main));
            }
        }
    }

    /// O "Cancelar" do novo projeto: volta ao projeto que estava aberto (ou à página vazia).
    pub fn cancel_new(&mut self, ui: &mut Ui) {
        let page = if self.data.current.is_some() { Page::Project } else { Page::Empty };
        self.show_page(ui, page);
    }

    fn new_project(&mut self, ui: &mut Ui) {
        let main = self.form.id;
        self.show_page(ui, Page::New);
        if let Some(page) = embedded(ui, self.frNovo.id) {
            ui.with_form(page, move |f: &mut FrmNovoProjeto, ui| f.reset(ui, main));
        }
    }

    /// O frmNovoProjeto criou um projeto: atualiza a lista e abre ele.
    pub fn project_created(&mut self, ui: &mut Ui, project: store::Project) {
        self.refresh(ui);
        self.open_project(ui, project);
    }

    pub fn btnNovo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.new_project(ui);
    }

    pub fn btnExcluir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let Some(project) = self.selected(ui) else { return };
        if crate::generated::projeto::running_project().as_deref() == Some(project.id.as_str()) {
            let _ = message_dlg(ui, "Pare o treino antes de excluir o projeto.", DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
            return;
        }
        let main = self.form.id;
        let text = format!(
            "Excluir o projeto \"{}\"?\n\nApaga os treinos e o ONNX gerado ({}), sem volta. As pastas de imagens não são tocadas.",
            project.name,
            project.dir().display()
        );
        confirm(ui, "Excluir projeto", &text, "Excluir", true, move |ui, ok| {
            if !ok {
                return;
            }
            if let Err(e) = store::delete(&project) {
                let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            }
            ui.with_form(main, move |f: &mut FrmPrincipal, ui| {
                if f.data.current.as_deref() == Some(project.id.as_str()) {
                    f.data.current = None;
                    if f.data.page == Page::Project {
                        f.show_page(ui, Page::Empty);
                    }
                }
                f.refresh(ui);
            });
        });
    }

    pub fn btnAmbiente_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.open_env(ui);
    }

    pub fn lvProjetos_change(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = (sender, value);
        self.update_buttons(ui);
    }

    pub fn lvProjetos_item_click(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = sender;
        if let Some(project) = usize::try_from(value).ok().and_then(|i| self.data.projects.get(i)).cloned() {
            self.open_project(ui, project);
        }
    }

    /// `on_close_query`: `Err(mensagem)` recusa (o `?` repassa).
    pub fn form_close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (ui, sender, args);
        if crate::generated::projeto::running_project().is_some() {
            return Err("Há um treino em andamento: pare o treino antes de fechar o Lerdo.".into());
        }
        if crate::generated::ambiente::preparing() {
            return Err("A preparação do ambiente está em andamento: clique em Parar antes de fechar.".into());
        }
        Ok(())
    }

    pub fn esVazio_action(&mut self, ui: &mut Ui, sender: crate::generated::EmptyState) {
        let _ = sender;
        self.new_project(ui);
    }
}
