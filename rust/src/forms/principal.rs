//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FraTreino, FrmAmbiente, FrmDatasets, FrmNovoProjeto, FrmPrincipal, FrmProjeto, ListViewItem};
use crate::{pyenv, session, store};

/// A página mostrada à direita da barra lateral (a ordem das abas do `tcPaginas`, que não
/// mostra a barra): tudo fica nesta janela.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    #[default]
    Empty,
    New,
    Project,
    Env,
    Datasets,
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

/// Roda `job` no form embutido no `frame` e devolve o que ele deu (`None` também se um handler
/// daquele form está rodando: aí o `job` roda logo depois dele).
pub fn with_embedded<T: 'static, R: 'static>(ui: &mut Ui, frame: ComponentId, job: impl FnOnce(&mut T, &mut Ui) -> R + 'static) -> Option<R> {
    let page = embedded(ui, frame)?;
    let out = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot = out.clone();
    ui.with_form(page, move |f: &mut T, ui| {
        let result = job(f, ui);
        *slot.borrow_mut() = Some(result);
    });
    out.take()
}

// ---- O que o servidor MCP (`crate::mcp`) pede à tela: roda na thread da tela ----

/// Roda `job` na janela principal e devolve o que ele deu.
fn with_main<R: 'static>(ui: &mut Ui, job: impl FnOnce(&mut FrmPrincipal, &mut Ui) -> R + 'static) -> Option<R> {
    let main = ui.find_path("frmPrincipal")?;
    let out = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot = out.clone();
    ui.with_form(main, move |f: &mut FrmPrincipal, ui| *slot.borrow_mut() = Some(job(f, ui)));
    out.take()
}

/// MCP: abre o projeto `id` na tela, grava as opções de treino `train` e começa o treino.
pub fn agent_train(ui: &mut Ui, id: &str, train: store::TrainSettings) -> Result<serde_json::Value, String> {
    let id = id.to_string();
    with_main(ui, move |f, ui| f.agent_train(ui, &id, train)).unwrap_or_else(|| Err("A janela principal do Lerdo não está pronta.".into()))
}

/// MCP: para o treino em andamento.
pub fn agent_stop(ui: &mut Ui) -> Result<serde_json::Value, String> {
    with_main(ui, |f, ui| f.with_training(ui, |p, ui| p.agent_stop(ui)))
        .flatten()
        .unwrap_or_else(|| Err("Nenhum treino em andamento.".into()))
}

/// MCP: a etapa, a barra e o fim do log do projeto `id`, se ele está aberto na tela.
pub fn agent_progress(ui: &mut Ui, id: &str) -> serde_json::Value {
    let id = id.to_string();
    with_main(ui, move |f, ui| f.with_training(ui, move |p, ui| p.agent_progress(ui, &id))).flatten().unwrap_or(serde_json::Value::Null)
}

/// MCP: um projeto foi criado ou mudou: a lista se atualiza e, se ele está aberto (e sem treino),
/// a página recarrega com o que foi gravado.
pub fn agent_project_changed(ui: &mut Ui, id: &str) {
    let id = id.to_string();
    with_main(ui, move |f, ui| f.project_changed(ui, &id));
}

/// Datasets prontos (e o MCP): o projeto criado de um dataset baixado entra na lista e abre.
pub fn open_new_project(ui: &mut Ui, project: store::Project) {
    with_main(ui, move |f, ui| f.project_created(ui, project));
}

/// MCP: as caixas ou as classes de um projeto mudaram. Aberto, a aba Anotar relê e a galeria e a
/// conferência releem quando outra aba aparecer (sem recarregar a página a cada imagem).
pub fn agent_annotations_changed(ui: &mut Ui, id: &str) {
    let id = id.to_string();
    with_main(ui, move |f, ui| {
        if f.data.current.as_deref() == Some(id.as_str()) {
            with_embedded(ui, f.frProjeto.id, |p: &mut FrmProjeto, ui| p.annotations_external(ui));
        }
    });
}

/// O MCP achou as mais duvidosas do projeto: a aba Anotar passa a seguir essa ordem.
pub fn agent_doubt_order(ui: &mut Ui, id: &str, order: Vec<std::path::PathBuf>) {
    let id = id.to_string();
    with_main(ui, move |f, ui| {
        if f.data.current.as_deref() == Some(id.as_str()) {
            with_embedded(ui, f.frProjeto.id, move |p: &mut FrmProjeto, ui| p.doubt_order(ui, order));
        }
    });
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    pub fn form_show(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        if let Err(e) = store::migrate_old_home().and_then(|()| pyenv::migrate_old_env()).and_then(|()| crate::trainer::install()) {
            self.lblAmbiente.set_text(ui, e);
        }
        store::close_interrupted_runs();
        store::convert_old_projects();
        // O servidor MCP, se estiver ligado (página Ambiente).
        crate::mcp::mark_app_open();
        if let Err(e) = crate::mcp::apply(ui.poster()) {
            self.lblAmbiente.set_text(ui, format!("Servidor MCP: {e}"));
        }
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
            vec![ListViewItem { title: "Nenhum projeto ainda".into(), detail: "Clique em Novo projeto para começar.".into(), ..Default::default() }]
        } else {
            self.data.projects.iter().map(|p| ListViewItem { title: p.name.clone(), detail: p.detail(), ..Default::default() }).collect()
        };
        self.lvProjetos.set_items(ui, &items);
        // O projeto aberto continua marcado na lista.
        let open = self.data.current.as_deref().and_then(|id| self.data.projects.iter().position(|p| p.id == id));
        self.lvProjetos.set_item_index(ui, open.map_or(-1, |i| i as i64));
    }

    /// A linha do ambiente, embaixo.
    pub fn update_env(&mut self, ui: &mut Ui) {
        let text = pyenv::status().map_or_else(
            || "Ambiente de treino não preparado: clique em Ambiente.".to_string(),
            |s| s.describe_all(),
        );
        self.lblAmbiente.set_text(ui, text);
    }

    /// Mostra uma página na área da direita (as outras ficam escondidas, com o estado delas).
    pub fn show_page(&mut self, ui: &mut Ui, page: Page) {
        self.tcPaginas.set_tab_index(ui, page as i64);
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
        let busy = session::running_project();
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
        self.data.current = Some(project.id.clone());
        if let Some(i) = self.data.projects.iter().position(|p| p.id == project.id) {
            self.lvProjetos.set_item_index(ui, i as i64);
        }
        self.show_page(ui, Page::Project);
        // O treino deste projeto em andamento: a página já está com ele (sem recarregar).
        if busy.is_none() {
            with_embedded(ui, self.frProjeto.id, move |f: &mut FrmProjeto, ui| f.load(ui, project));
        }
    }

    /// Roda `job` na aba Treino da página do projeto.
    fn with_training<R: 'static>(&mut self, ui: &mut Ui, job: impl FnOnce(&mut FraTreino, &mut Ui) -> R + 'static) -> Option<R> {
        with_embedded(ui, self.frProjeto.id, move |p: &mut FrmProjeto, ui| p.with_training(ui, job)).flatten()
    }

    /// O treino pedido pelo MCP: o projeto vai para a tela (como um clique na lista) e treina.
    fn agent_train(&mut self, ui: &mut Ui, id: &str, train: store::TrainSettings) -> Result<serde_json::Value, String> {
        if let Some(busy) = session::running_project() {
            let name = store::list().into_iter().find(|p| p.id == busy).map_or(busy, |p| p.name);
            return Err(format!("Já há um treino em andamento ({name}): espere terminar ou chame stop_training."));
        }
        if crate::generated::ambiente::preparing() {
            return Err("A preparação do ambiente está em andamento.".into());
        }
        let mut project = store::list().into_iter().find(|p| p.id == id).ok_or("O projeto não existe mais.")?;
        project.train = train;
        project.save()?;
        self.refresh(ui);
        self.open_project(ui, project);
        self.with_training(ui, |p, ui| p.agent_start(ui)).unwrap_or_else(|| Err("A página do projeto não abriu.".into()))
    }

    fn project_changed(&mut self, ui: &mut Ui, id: &str) {
        self.refresh(ui);
        if self.data.current.as_deref() != Some(id) || session::running_project().is_some() {
            return;
        }
        if let Some(project) = store::list().into_iter().find(|p| p.id == id) {
            with_embedded(ui, self.frProjeto.id, move |f: &mut FrmProjeto, ui| f.load(ui, project));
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
        let annotate = project.data.skip_unseen && crate::annotate::kind_of(project.task).is_some();
        self.open_project(ui, project);
        if annotate {
            with_embedded(ui, self.frProjeto.id, |f: &mut FrmProjeto, ui| f.start_annotating(ui));
        }
    }

    pub fn btnNovo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.new_project(ui);
    }

    /// Pergunta e exclui o projeto (o botão Excluir da página do projeto chama).
    pub fn delete_project(&mut self, ui: &mut Ui, project: store::Project) {
        if session::running_project().as_deref() == Some(project.id.as_str()) {
            let _ = message_dlg(ui, "Pare o treino antes de excluir o projeto.", DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
            return;
        }
        let main = self.form.id;
        let text = format!(
            "Excluir o projeto \"{}\"?\n\nOs treinos e o ONNX gerado ({}) vão para a Lixeira. As pastas de imagens não são tocadas.",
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

    pub fn lvProjetos_item_click(&mut self, ui: &mut Ui, sender: crate::generated::ListView, value: i64) {
        let _ = sender;
        if let Some(project) = usize::try_from(value).ok().and_then(|i| self.data.projects.get(i)).cloned() {
            self.open_project(ui, project);
        }
    }

    /// `on_close_query`: `Err(mensagem)` recusa (o `?` repassa).
    pub fn form_close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (ui, sender, args);
        if session::running_project().is_some() {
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

    /// As páginas só trocam pelo `show_page`: as setas e o Ctrl+Tab que uma página não usou não
    /// chegam ao TabControl.
    pub fn tcPaginas_key_down(&mut self, ui: &mut Ui, sender: crate::generated::TabControl, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if value.key == Key::F(1) {
            crate::help::set_mode(ui, true);
            ui.suppress_key();
            return Ok(());
        }
        let arrow = matches!(value.key, Key::Left | Key::Right);
        if arrow || (value.key == Key::Tab && value.modifiers.ctrl) {
            ui.suppress_key();
        }
        Ok(())
    }

    /// O "?" da barra lateral: liga (ou desliga) o modo de ajuda.
    pub fn btnAjuda_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let on = !crate::help::in_mode(ui);
        crate::help::set_mode(ui, on);
    }

    /// O clique no modo de ajuda: o cartão do campo sob o mouse (o campo não recebe o clique).
    pub fn pnlModoAjuda_click(&mut self, ui: &mut Ui, sender: crate::generated::Panel) {
        let _ = sender;
        match ui.click_pointer() {
            Some(p) if p.button == PointerButton::Primary => crate::help::pick(ui, p.form_position),
            _ => crate::help::set_mode(ui, false),
        }
    }

    /// O mouse no modo de ajuda: destaca o campo que tem ajuda.
    pub fn pnlModoAjuda_pointer_move(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::PointerEvent) {
        let _ = sender;
        crate::help::hover(ui, value.position);
    }

    /// Esc (ou o F1 de novo) sai do modo de ajuda.
    pub fn pnlModoAjuda_key_down(&mut self, ui: &mut Ui, sender: crate::generated::Panel, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        let _ = sender;
        if matches!(value.key, Key::Escape | Key::F(1)) {
            crate::help::set_mode(ui, false);
            ui.suppress_key();
        }
        Ok(())
    }

    /// Datasets prontos: a busca de bases de imagens, com a licença de cada uma.
    pub fn btnDatasets_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.show_page(ui, Page::Datasets);
        with_embedded(ui, self.frDatasets.id, |f: &mut FrmDatasets, ui| f.enter(ui));
    }
}
