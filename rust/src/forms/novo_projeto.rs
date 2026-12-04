//! Os eventos do form frmNovoProjeto: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FrmNovoProjeto, FrmPrincipal};
use crate::store::{AnnFormat, DataSource, Project, Task};

/// Qual campo o diálogo aberto vai preencher.
#[derive(Clone, Copy, Default)]
enum Target {
    #[default]
    BaseDir,
    Images,
    Labels,
    Annotations,
    Classes,
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O form principal, avisado quando o projeto é criado.
    owner: Option<ComponentId>,
    target: Target,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmNovoProjeto {
    /// Limpa os campos para um projeto novo (o form é reaproveitado entre aberturas).
    pub fn reset(&mut self, ui: &mut Ui, owner: ComponentId) {
        self.data.owner = Some(owner);
        for edit in [self.edtNome, self.edtPastaBase, self.edtImagens, self.edtAnotacoes, self.edtClasses] {
            edit.set_text(ui, "");
        }
        self.rgTipo.set_item_index(ui, 0);
        self.rgFormato.set_item_index(ui, 0);
        self.show_task(ui);
        self.show_format(ui);
    }

    fn task(&self, ui: &Ui) -> Task {
        if self.rgTipo.item_index(ui) == 1 { Task::Detection } else { Task::Classification }
    }

    fn format(&self, ui: &Ui) -> AnnFormat {
        if self.rgFormato.item_index(ui) == 1 { AnnFormat::Coco } else { AnnFormat::Yolo }
    }

    fn show_task(&mut self, ui: &mut Ui) {
        let detection = self.task(ui) == Task::Detection;
        self.lyClassificacao.set_visible(ui, !detection);
        self.lyDeteccao.set_visible(ui, detection);
        self.pnlCartao.set_height(ui, if detection { 520.0 } else { 360.0 });
    }

    /// YOLO pede a pasta dos .txt e o arquivo de nomes; COCO, só o .json.
    fn show_format(&mut self, ui: &mut Ui) {
        let coco = self.format(ui) == AnnFormat::Coco;
        self.lblAnotacoes.set_text(
            ui,
            if coco { "Arquivo COCO (.json) com os retângulos" } else { "Pasta dos .txt (vazio: junto das imagens ou na pasta labels ao lado)" },
        );
        self.edtAnotacoes.set_placeholder(ui, if coco { "C:\\dados\\anotacoes.json" } else { "Opcional" });
        self.lblClasses.set_visible(ui, !coco);
        self.lyClasses.set_visible(ui, !coco);
    }

    fn pick_folder(&mut self, ui: &mut Ui, target: Target) {
        self.data.target = target;
        self.dlgPasta.execute(ui);
    }

    fn pick_file(&mut self, ui: &mut Ui, target: Target) {
        self.data.target = target;
        self.dlgArquivo.execute(ui);
    }

    pub fn btnCriar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let name = self.edtNome.text(ui).trim().to_string();
        if name.is_empty() {
            return Err("Dê um nome ao projeto.".into());
        }
        let task = self.task(ui);
        let text = |e: crate::generated::Edit, ui: &Ui| e.text(ui).trim().trim_matches('"').to_string();
        let mut data = DataSource::default();
        match task {
            Task::Classification => {
                data.dir = text(self.edtPastaBase, ui);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err("Escolha a pasta base com as categorias.".into());
                }
            }
            Task::Detection => {
                data.format = self.format(ui);
                data.images = text(self.edtImagens, ui);
                if !std::path::Path::new(&data.images).is_dir() {
                    return Err("Escolha a pasta das imagens.".into());
                }
                let annotations = text(self.edtAnotacoes, ui);
                match data.format {
                    AnnFormat::Coco => {
                        if !std::path::Path::new(&annotations).is_file() {
                            return Err("Escolha o arquivo COCO (.json).".into());
                        }
                        data.annotations = annotations;
                    }
                    AnnFormat::Yolo => {
                        data.labels = annotations;
                        data.classes = text(self.edtClasses, ui);
                    }
                }
            }
        }
        let project = Project::new(name, task, data);
        project.save()?;
        if let Some(owner) = self.data.owner {
            let created = project.clone();
            ui.with_form(owner, move |f: &mut FrmPrincipal, ui| f.project_created(ui, created));
        }
        Ok(())
    }

    pub fn rgTipo_change(&mut self, ui: &mut Ui, sender: crate::generated::RadioGroup, value: String) {
        let _ = (sender, value);
        self.show_task(ui);
    }

    pub fn btnPastaBase_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_folder(ui, Target::BaseDir);
    }

    pub fn rgFormato_change(&mut self, ui: &mut Ui, sender: crate::generated::RadioGroup, value: String) {
        let _ = (sender, value);
        self.show_format(ui);
    }

    pub fn btnImagens_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_folder(ui, Target::Images);
    }

    pub fn btnAnotacoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.format(ui) == AnnFormat::Coco {
            self.pick_file(ui, Target::Annotations);
        } else {
            self.pick_folder(ui, Target::Labels);
        }
    }

    pub fn btnClasses_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_file(ui, Target::Classes);
    }

    fn fill(&mut self, ui: &mut Ui, value: Vec<String>) {
        let Some(path) = value.into_iter().next() else { return };
        let edit = match self.data.target {
            Target::BaseDir => self.edtPastaBase,
            Target::Images => self.edtImagens,
            Target::Labels | Target::Annotations => self.edtAnotacoes,
            Target::Classes => self.edtClasses,
        };
        edit.set_text(ui, path.clone());
        // Sem nome ainda: o da pasta escolhida serve de sugestão.
        if self.edtNome.text(ui).trim().is_empty() && matches!(self.data.target, Target::BaseDir | Target::Images) {
            if let Some(name) = std::path::Path::new(&path).file_name().and_then(|n| n.to_str()) {
                self.edtNome.set_text(ui, name);
            }
        }
    }

    pub fn dlgPasta_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) {
        let _ = sender;
        self.fill(ui, value);
    }

    pub fn dlgArquivo_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) {
        let _ = sender;
        self.fill(ui, value);
    }

    pub fn btnCancelar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(owner) = self.data.owner {
            ui.with_form(owner, |f: &mut FrmPrincipal, ui| f.cancel_new(ui));
        }
    }
}
