//! Os eventos do form fraDados: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Projeto: o nome, os dados e a pasta do ONNX.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::generated::{FraDados, FrmPrincipal, FrmProjeto};
use crate::session;
use crate::store::{self, AnnFormat, DataKind, Task};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O campo que o diálogo de pasta ou arquivo aberto vai preencher.
    pick: Option<crate::generated::Edit>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraDados {
    /// O resultado da conferência dos dados, embaixo dos campos.
    pub fn show_summary(&mut self, ui: &mut Ui, text: String) {
        self.lblDadosProj.set_text(ui, text);
    }

    /// Com um treino em andamento, o projeto não muda.
    pub fn update_buttons(&mut self, ui: &mut Ui) {
        let running = session::training();
        self.btnVerificar.set_enabled(ui, !running);
        self.btnSalvarProjeto.set_enabled(ui, !running);
        self.btnExcluir.set_enabled(ui, !running);
    }

    /// Os campos com o que está gravado no projeto aberto.
    pub fn load(&mut self, ui: &mut Ui) {
        let p = session::project();
        self.edtNome.set_text(ui, p.name.clone());
        self.lblTipoProj.set_text(ui, format!("Tipo: {} (não muda depois de criado)", p.task.label()));
        self.edtPastaBase.set_text(ui, p.data.dir.clone());
        self.edtImagens.set_text(ui, p.data.images.clone());
        let coco = p.data.format == AnnFormat::Coco;
        self.rgFormato.set_item_index(ui, i64::from(coco));
        let file = coco || p.task.data() == DataKind::Csv;
        self.edtAnotacoes.set_text(ui, if file { p.data.annotations.clone() } else { p.data.labels.clone() });
        self.edtClasses.set_text(ui, p.data.classes.clone());
        self.chkSoAnotadas.set_checked(ui, p.data.skip_unseen);
        if p.task.table() {
            // A tabela usa as três linhas das imagens: o arquivo, a tabela (ou a consulta) e a coluna.
            self.edtImagens.set_text(ui, p.data.file.clone());
            self.edtAnotacoes.set_text(ui, p.data.table_or_query().to_string());
            self.edtClasses.set_text(ui, p.data.target.clone());
        }
        self.edtOnnxDir.set_text(ui, p.onnx_dir.clone());
        self.show_rows(ui);
    }

    fn format(&self, ui: &Ui) -> AnnFormat {
        if self.rgFormato.item_index(ui) == 1 { AnnFormat::Coco } else { AnnFormat::Yolo }
    }

    /// Classificação: a pasta base. Detecção: as imagens e os labels (YOLO: a pasta dos .txt e os
    /// nomes; COCO: o .json).
    fn show_rows(&mut self, ui: &mut Ui) {
        let task = session::task();
        let kind = task.data();
        let annotated = kind == DataKind::Annotated;
        let coco = self.format(ui) == AnnFormat::Coco;
        let folder = matches!(kind, DataKind::Folders | DataKind::Videos);
        self.lyBaseProj.set_visible(ui, folder);
        self.lblPastaBase.set_text(ui, task.folder_texts().0);
        self.rgFormato.set_visible(ui, annotated);
        self.lyImagensProj.set_visible(ui, !folder);
        self.lyAnotacoesProj.set_visible(ui, !folder);
        self.lyClassesProj.set_visible(ui, annotated && !coco);
        self.chkSoAnotadas.set_visible(ui, annotated && !coco);
        let (label, placeholder) = task.annotation_texts(coco);
        self.lblAnotacoes.set_text(ui, label);
        self.edtAnotacoes.set_placeholder(ui, placeholder);
        let table = kind == DataKind::Table;
        self.btnAnotacoes.set_visible(ui, !table);
        self.btnClasses.set_visible(ui, !table);
        self.btnAbrirClasses.set_visible(ui, !table);
        if table {
            self.rgFormato.set_visible(ui, false);
            self.lyClassesProj.set_visible(ui, true);
            self.chkSoAnotadas.set_visible(ui, false);
            self.lblImagens.set_text(ui, "A tabela: CSV, Excel, Parquet, SQLite, DuckDB ou o endereço de um PostgreSQL ou MySQL");
            self.edtImagens.set_placeholder(ui, "C:\\dados\\clientes.csv");
            self.lblAnotacoes.set_text(ui, "A aba do Excel, a tabela do banco ou uma consulta (SELECT ... JOIN ...); a senha do banco, na aba Dados");
            self.edtAnotacoes.set_placeholder(ui, "Vazio: a primeira (ou a única)");
            if session::task() == Task::Patterns {
                self.lblClasses.set_text(ui, "A coluna só para medir: as linhas estranhas já conhecidas (fica fora do treino)");
                self.edtClasses.set_placeholder(ui, "Vazio: nenhuma (só os grupos e a nota)");
            } else {
                self.lblClasses.set_text(ui, "A coluna a prever");
                self.edtClasses.set_placeholder(ui, "Vazio: a última que dá para prever");
            }
        } else {
            self.lblImagens.set_text(ui, "Pasta das imagens");
            self.edtImagens.set_placeholder(ui, "C:\\dados\\imagens");
            self.lblClasses.set_text(ui, "Nomes das classes (classes.txt, obj.names ou data.yaml)");
            self.edtClasses.set_placeholder(ui, "Vazio: procurado sozinho");
        }
        self.update_onnx_target(ui);
    }

    /// Onde o próximo treino grava o ONNX (o nome sai do nome do projeto).
    fn update_onnx_target(&mut self, ui: &mut Ui) {
        let path = session::project().onnx_path();
        self.lblOnnxArquivo.set_text(ui, format!("O próximo treino grava {} (e o .json ao lado).", path.display()));
        self.lblOnnxArquivo.set_hint(ui, path.display().to_string());
    }

    /// O nome, os dados e a pasta do ONNX da tela, conferidos.
    fn read(&self, ui: &Ui) -> Result<(String, store::DataSource, String), String> {
        let name = self.edtNome.text(ui).trim().to_string();
        if name.is_empty() {
            return Err("Dê um nome ao projeto.".into());
        }
        let text = |e: crate::generated::Edit| e.text(ui).trim().trim_matches('"').to_string();
        let mut data = store::DataSource::default();
        let task = session::task();
        match task.data() {
            DataKind::Folders => {
                data.dir = text(self.edtPastaBase);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err(format!("A pasta base não existe: {}", data.dir));
                }
            }
            DataKind::Videos => {
                data.dir = text(self.edtPastaBase);
                if !std::path::Path::new(&data.dir).is_dir() {
                    return Err(format!("A pasta dos vídeos não existe: {}", data.dir));
                }
                // O arquivo dos trechos não aparece aqui: fica o que era.
                data.annotations = session::project().data.annotations.clone();
            }
            DataKind::Csv => {
                data.images = text(self.edtImagens);
                data.annotations = text(self.edtAnotacoes);
                data.check(task)?;
            }
            DataKind::Table => {
                // O que se ajusta na aba Dados continua: os tipos, as colunas tiradas, o formato
                // das datas, as colunas calculadas, os filtros, as junções, as repetidas e a data
                // e a série das séries no tempo.
                data = session::project().data;
                data.file = text(self.edtImagens);
                data.set_table_or_query(self.edtAnotacoes.text(ui).trim());
                data.target = text(self.edtClasses);
                data.check(task)?;
            }
            DataKind::Annotated => {
                data.format = self.format(ui);
                data.images = text(self.edtImagens);
                if !std::path::Path::new(&data.images).is_dir() {
                    return Err(format!("A pasta das imagens não existe: {}", data.images));
                }
                let annotations = text(self.edtAnotacoes);
                match data.format {
                    AnnFormat::Coco => {
                        if !std::path::Path::new(&annotations).is_file() {
                            return Err("Escolha o arquivo COCO (.json).".into());
                        }
                        data.annotations = annotations;
                    }
                    AnnFormat::Yolo => {
                        if !annotations.is_empty() && !std::path::Path::new(&annotations).is_dir() {
                            return Err(format!("A pasta dos labels não existe: {annotations}"));
                        }
                        data.labels = annotations;
                        data.classes = text(self.edtClasses);
                        data.skip_unseen = self.chkSoAnotadas.checked(ui);
                        if !data.classes.is_empty() && !std::path::Path::new(&data.classes).is_file() {
                            return Err(format!("O arquivo dos nomes das classes não existe: {}", data.classes));
                        }
                    }
                }
            }
        }
        Ok((name, data, text(self.edtOnnxDir)))
    }

    /// Escolher um caminho para o campo `edit` (o diálogo devolve em `dlgProjeto_select`).
    fn pick_path(&mut self, ui: &mut Ui, edit: crate::generated::Edit, folder: bool) {
        self.data.pick = Some(edit);
        if folder {
            self.dlgPastaProj.execute(ui);
        } else {
            let filter = if session::task().table() {
                "Tabelas|*.csv;*.tsv;*.txt;*.xlsx;*.xlsm;*.parquet;*.pq;*.sqlite;*.sqlite3;*.db;*.duckdb|Todos os arquivos|*.*"
            } else {
                "Anotações e nomes|*.json;*.txt;*.names;*.yaml;*.yml|Todos os arquivos|*.*"
            };
            self.dlgArquivoProj.set_filter(ui, filter);
            self.dlgArquivoProj.execute(ui);
        }
    }

    /// Grava o nome, as pastas e a pasta do ONNX. Com outros dados, confere de novo e relê a galeria.
    pub fn btnSalvarProjeto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        if session::training() {
            return Err("Espere o treino terminar para mudar o projeto.".into());
        }
        let (name, data, onnx_dir) = self.read(ui)?;
        if !onnx_dir.is_empty() {
            std::fs::create_dir_all(&onnx_dir).map_err(|e| format!("Não foi possível usar a pasta do ONNX {onnx_dir}: {e}"))?;
        }
        let data_changed = serde_json::to_value(&data).ok() != serde_json::to_value(&session::project().data).ok();
        let mut project = session::project();
        project.name = name;
        project.data = data;
        project.onnx_dir = onnx_dir;
        project.save()?;
        session::change(|p| *p = project);
        self.load(ui);
        ui.with_form(self.form.id, move |f: &mut FrmProjeto, ui| f.project_saved(ui, data_changed));
        Ok(())
    }

    pub fn btnDesfazerProjeto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.load(ui);
    }

    pub fn btnVerificar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.rescan(ui));
    }

    pub fn btnExcluir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let project = session::project();
        ui.with_form(self.form.id, move |f: &mut FrmPrincipal, ui| f.delete_project(ui, project));
    }

    /// Abre no Explorer o caminho do campo ao lado do botão (um arquivo fica selecionado).
    pub fn btnAbrirCaminho_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let edit = [
            (self.btnAbrirBase.id, self.edtPastaBase),
            (self.btnAbrirImagens.id, self.edtImagens),
            (self.btnAbrirAnotacoes.id, self.edtAnotacoes),
            (self.btnAbrirClasses.id, self.edtClasses),
            (self.btnAbrirOnnxDir.id, self.edtOnnxDir),
        ]
        .into_iter()
        .find(|(id, _)| *id == sender.id)
        .map(|(_, edit)| edit)
        .ok_or("Botão desconhecido.")?;
        let text = edit.text(ui).trim().trim_matches('"').to_string();
        let path = if text.is_empty() && edit.id == self.edtOnnxDir.id {
            // A pasta padrão do ONNX pode ainda não existir (nenhum treino terminou).
            let dir = session::project().onnx_dir();
            let _ = std::fs::create_dir_all(&dir);
            dir
        } else if text.is_empty() && edit.id == self.edtAnotacoes.id {
            // Os labels sem pasta escolhida ficam junto das imagens.
            PathBuf::from(self.edtImagens.text(ui).trim())
        } else {
            PathBuf::from(&text)
        };
        let mut cmd = std::process::Command::new("explorer.exe");
        if path.is_file() {
            cmd.arg(format!("/select,{}", path.display()));
        } else if path.is_dir() {
            cmd.arg(&path);
        } else {
            return Err(format!("O caminho não existe: {}", path.display()));
        }
        cmd.spawn().map_err(|e| format!("Não foi possível abrir o Explorer: {e}"))?;
        Ok(())
    }

    pub fn btnPastaBase_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_path(ui, self.edtPastaBase, true);
    }

    pub fn rgFormato_change(&mut self, ui: &mut Ui, sender: crate::generated::RadioGroup, value: String) {
        let _ = (sender, value);
        self.show_rows(ui);
    }

    pub fn btnImagens_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let table = session::task().table();
        self.pick_path(ui, self.edtImagens, !table);
    }

    pub fn btnAnotacoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let coco = self.format(ui) == AnnFormat::Coco;
        self.pick_path(ui, self.edtAnotacoes, !coco);
    }

    pub fn btnClasses_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_path(ui, self.edtClasses, false);
    }

    pub fn btnOnnxDir_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.pick_path(ui, self.edtOnnxDir, true);
    }

    pub fn dlgProjeto_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) {
        let _ = sender;
        if let (Some(edit), Some(path)) = (self.data.pick.take(), value.into_iter().next()) {
            edit.set_text(ui, path);
        }
    }
}
