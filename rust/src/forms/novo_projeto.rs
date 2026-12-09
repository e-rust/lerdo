//! Os eventos do form frmNovoProjeto: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FrmNovoProjeto, FrmPrincipal};
use crate::store::{AnnFormat, DataKind, DataSource, Project, Task};

/// Qual campo o diálogo aberto vai preencher.
#[derive(Clone, Copy, Default)]
enum Target {
    #[default]
    BaseDir,
    Images,
    Labels,
    Annotations,
    Classes,
    /// O arquivo da tabela (CSV, Excel, Parquet ou SQLite).
    TableFile,
}

/// O filtro do diálogo de arquivo das anotações e o das tabelas.
const ANNOTATION_FILTER: &str = "Anotações e nomes|*.json;*.txt;*.names;*.yaml;*.yml|Todos os arquivos|*.*";
const TABLE_FILTER: &str =
    "Tabelas|*.csv;*.tsv;*.txt;*.xlsx;*.xlsm;*.parquet;*.pq;*.sqlite;*.sqlite3;*.db;*.duckdb|Todos os arquivos|*.*";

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

    /// A tarefa escolhida (os itens do `rgTipo` estão na ordem de `Task::ALL`).
    fn task(&self, ui: &Ui) -> Task {
        usize::try_from(self.rgTipo.item_index(ui)).ok().and_then(|i| Task::ALL.get(i).copied()).unwrap_or(Task::Classification)
    }

    fn format(&self, ui: &Ui) -> AnnFormat {
        if self.rgFormato.item_index(ui) == 1 { AnnFormat::Coco } else { AnnFormat::Yolo }
    }

    /// "Anotar no Lerdo": só a pasta das imagens; as caixas e as classes nascem na aba Anotar.
    fn annotate_here(&self, ui: &Ui) -> bool {
        self.rgFormato.item_index(ui) == 2
    }

    fn show_task(&mut self, ui: &mut Ui) {
        let task = self.task(ui);
        self.lblTipoDescricao.set_text(ui, task.describe());
        let kind = task.data();
        let folder = matches!(kind, DataKind::Folders | DataKind::Videos);
        self.lyClassificacao.set_visible(ui, folder);
        self.lyDeteccao.set_visible(ui, !folder);
        let (base, tip) = task.folder_texts();
        self.lblPastaBase.set_text(ui, base);
        self.lblDicaClassificacao.set_text(ui, tip);
        // Com o CSV, a linha do formato e a dos nomes das classes somem.
        self.show_format(ui);
    }

    /// YOLO pede a pasta dos .txt e o arquivo de nomes; COCO, só o .json.
    /// Com "Anotar no Lerdo", a linha das anotações vira um aviso e a dos nomes some.
    fn show_format(&mut self, ui: &mut Ui) {
        let task = self.task(ui);
        let kind = task.data();
        let table = kind == DataKind::Table;
        self.btnAnotacoes.set_visible(ui, !table);
        self.btnClasses.set_visible(ui, !table);
        if table {
            self.show_table_rows(ui);
            return;
        }
        self.lblImagens.set_text(ui, "Pasta das imagens");
        self.edtImagens.set_placeholder(ui, "C:\\dados\\imagens");
        self.edtClasses.set_placeholder(ui, "Procurado sozinho se ficar vazio");
        self.lblClasses.set_text(ui, "Nomes das classes (opcional: classes.txt, obj.names ou data.yaml)");
        let csv = kind == DataKind::Csv;
        let coco = self.format(ui) == AnnFormat::Coco;
        let here = !csv && self.annotate_here(ui);
        self.rgFormato.set_visible(ui, !csv);
        let (label, placeholder) = task.annotation_texts(coco);
        if here {
            let text = match task {
                Task::Detection => "As caixas e as classes ficam na pasta do projeto: a aba Anotar abre ao criar.",
                Task::Segmentation => "Os contornos e as classes ficam na pasta do projeto: a aba Anotar abre ao criar.",
                Task::Keypoints => "Os objetos, os pontos e as classes ficam na pasta do projeto (os pontos no data.yaml): a aba Anotar abre ao criar.",
                _ => "A anotação dentro do Lerdo vale para a detecção, a segmentação e os pontos-chave.",
            };
            self.lblAnotacoes.set_text(ui, text);
        } else {
            self.lblAnotacoes.set_text(ui, label);
        }
        self.edtAnotacoes.set_placeholder(ui, placeholder);
        self.lyAnotacoes.set_visible(ui, !here);
        self.lblClasses.set_visible(ui, !coco && !csv && !here);
        self.lyClasses.set_visible(ui, !coco && !csv && !here);
        // As alturas seguem as linhas à vista (cada linha: o rótulo e o campo, 68).
        let detection = match (kind, here) {
            (DataKind::Csv, _) => 150.0,
            (_, true) => 170.0,
            _ => 270.0,
        };
        self.lyDeteccao.set_height(ui, detection);
        self.pnlCartao.set_height(
            ui,
            match kind {
                DataKind::Folders | DataKind::Videos => 446.0,
                _ => 336.0 + detection,
            },
        );
    }

    /// A tabela: o arquivo, a tabela (ou a aba, ou a consulta) e a coluna a prever, nas três
    /// linhas da detecção (sem o formato e sem os botões das duas de baixo).
    fn show_table_rows(&mut self, ui: &mut Ui) {
        self.rgFormato.set_visible(ui, false);
        self.lblImagens.set_text(ui, "A tabela: CSV, Excel, Parquet, SQLite, DuckDB ou o endereço de um PostgreSQL ou MySQL");
        self.edtImagens.set_placeholder(ui, "C:\\dados\\clientes.csv ou postgresql://usuario@servidor:5432/banco");
        self.lblAnotacoes.set_text(ui, "A aba do Excel, a tabela do banco ou uma consulta (SELECT ... JOIN ...); a senha do banco, na aba Dados");
        self.edtAnotacoes.set_placeholder(ui, "Opcional: vazio, a primeira (ou a única)");
        self.lyAnotacoes.set_visible(ui, true);
        if self.task(ui) == Task::Forecast {
            // A data e a série (uma por loja) se escolhem na aba Dados, com a tabela à vista.
            self.lblClasses.set_text(ui, "A coluna do valor a prever (a data e a série se escolhem na aba Dados)");
            self.edtClasses.set_placeholder(ui, "Opcional: vazio, a última coluna de números");
        } else if self.task(ui) == Task::Patterns {
            // Sem resposta: a coluna aqui só mede (as linhas estranhas já conhecidas).
            self.lblClasses.set_text(ui, "A coluna só para medir: as linhas estranhas já conhecidas (fica fora do treino)");
            self.edtClasses.set_placeholder(ui, "Opcional: vazio, nenhuma");
        } else {
            self.lblClasses.set_text(ui, "A coluna a prever (dá para trocar depois, na aba Dados)");
            self.edtClasses.set_placeholder(ui, "Opcional: vazio, a última que dá para prever");
        }
        self.lblClasses.set_visible(ui, true);
        self.lyClasses.set_visible(ui, true);
        let rows = 210.0;
        self.lyDeteccao.set_height(ui, rows);
        self.pnlCartao.set_height(ui, 336.0 + rows);
    }

    fn pick_folder(&mut self, ui: &mut Ui, target: Target) {
        self.data.target = target;
        self.dlgPasta.execute(ui);
    }

    fn pick_file(&mut self, ui: &mut Ui, target: Target) {
        self.data.target = target;
        let filter = if matches!(target, Target::TableFile) { TABLE_FILTER } else { ANNOTATION_FILTER };
        self.dlgArquivo.set_filter(ui, filter);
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
        match task.data() {
            DataKind::Folders => {
                data.dir = text(self.edtPastaBase, ui);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err("Escolha a pasta base com as categorias.".into());
                }
            }
            DataKind::Videos => {
                data.dir = text(self.edtPastaBase, ui);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err("Escolha a pasta dos vídeos.".into());
                }
            }
            DataKind::Csv => {
                data.images = text(self.edtImagens, ui);
                data.annotations = text(self.edtAnotacoes, ui);
                data.check(task)?;
            }
            DataKind::Table => {
                data.file = text(self.edtImagens, ui);
                data.set_table_or_query(self.edtAnotacoes.text(ui).trim());
                data.target = text(self.edtClasses, ui);
                data.check(task)?;
                crate::pyenv::tables_ready()?;
            }
            DataKind::Annotated => {
                data.format = self.format(ui);
                data.images = text(self.edtImagens, ui);
                if !std::path::Path::new(&data.images).is_dir() {
                    return Err("Escolha a pasta das imagens.".into());
                }
                if self.annotate_here(ui) {
                    if crate::annotate::kind_of(task).is_none() {
                        return Err("A anotação dentro do Lerdo vale para a detecção, a segmentação e os pontos-chave.".into());
                    }
                    let mut project = Project::new(name, task, data);
                    crate::annotate::prepare_new(&mut project)?;
                    return self.created(ui, project);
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
        self.created(ui, Project::new(name, task, data))
    }

    /// Grava o projeto novo e avisa a janela principal (que o abre).
    fn created(&mut self, ui: &mut Ui, project: Project) -> Result<(), String> {
        project.save()?;
        if let Some(owner) = self.data.owner {
            ui.with_form(owner, move |f: &mut FrmPrincipal, ui| f.project_created(ui, project));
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
        if self.task(ui).table() {
            self.pick_file(ui, Target::TableFile);
        } else {
            self.pick_folder(ui, Target::Images);
        }
    }

    pub fn btnAnotacoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.format(ui) == AnnFormat::Coco || self.task(ui).data() == DataKind::Csv {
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
            Target::Images | Target::TableFile => self.edtImagens,
            Target::Labels | Target::Annotations => self.edtAnotacoes,
            Target::Classes => self.edtClasses,
        };
        edit.set_text(ui, path.clone());
        // Sem nome ainda: o da pasta (ou o do arquivo da tabela, sem a extensão) serve de sugestão.
        if self.edtNome.text(ui).trim().is_empty() {
            let path = std::path::Path::new(&path);
            let name = match self.data.target {
                Target::BaseDir | Target::Images => path.file_name(),
                Target::TableFile => path.file_stem(),
                _ => None,
            };
            if let Some(name) = name.and_then(|n| n.to_str()) {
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

