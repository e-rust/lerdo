//! Os eventos do form fraOpcao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Uma opção da aba Avançado: o nome com o padrão, a dica e o controle do tipo dela (só um
//! fica visível). Cada mudança é conferida (`options::check`) e gravada no projeto na hora.

#[allow(unused_imports)]
use aylis::prelude::*;

use serde_json::{Map, Value, json};

use crate::generated::FraOpcao;
use crate::options::{self, Kind, Spec};
use crate::{runs, session};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    spec: Option<&'static Spec>,
    /// A tarefa do projeto (dá o padrão da opção).
    task: Option<crate::store::Task>,
    /// As escolhas do ComboBox (o valor gravado de cada item).
    choices: Vec<String>,
}

/// O passo das setas de um número com `decimals` casas (0,1 com duas casas; 0,0001 com cinco).
fn increment(decimals: u32) -> f64 {
    10f64.powi(-(decimals.saturating_sub(1) as i32))
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraOpcao {
    /// Mostra a opção `spec` com o valor `value` (a tarefa dá o padrão do rótulo).
    pub fn setup(&mut self, ui: &mut Ui, spec: &'static Spec, task: crate::store::Task, value: &Value) {
        self.data.spec = Some(spec);
        self.data.task = Some(task);
        self.lblOpcao.set_text(ui, options::label_with_default(spec, task));
        self.mark(ui, value);
        // A chave da ajuda: o modo de ajuda acha a opção por qualquer ponto do frame.
        self.form.set_tag_string(ui, format!("option:{}", spec.key));
        self.lblOpcao.set_hint(ui, spec.hint);
        match &spec.kind {
            Kind::Bool => {
                self.chkValor.set_visible(ui, true);
                self.chkValor.set_hint(ui, spec.hint);
                self.chkValor.set_checked(ui, value.as_bool().unwrap_or(false));
            }
            Kind::Int { min, max } => {
                self.show_number(ui, spec, *min as f64, *max as f64, 0, 1.0);
                self.nbValor.set_value(ui, value.as_f64().unwrap_or(0.0));
            }
            Kind::Float { min, max, decimals } => {
                self.show_number(ui, spec, *min, *max, *decimals, increment(*decimals));
                self.nbValor.set_value(ui, value.as_f64().unwrap_or(0.0));
            }
            Kind::Choice(list) => {
                let labels: Vec<&str> = list.iter().map(|(_, t)| *t).collect();
                self.data.choices = list.iter().map(|(k, _)| (*k).to_string()).collect();
                self.show_choices(ui, spec, &labels, value);
            }
            Kind::Run => {
                // Os treinos do projeto que terminaram (o professor da destilação).
                let project = session::project();
                let mut labels = vec!["Nenhum".to_string()];
                self.data.choices = vec![String::new()];
                for run in runs::list(&project).into_iter().filter(|r| r.status == "done") {
                    labels.push(format!("Treino {} · {}", run.number, run.model));
                    self.data.choices.push(run.started.to_string());
                }
                let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
                self.show_choices(ui, spec, &labels, value);
            }
            Kind::Folder | Kind::Text => {
                self.edtValor.set_visible(ui, true);
                self.edtValor.set_hint(ui, spec.hint);
                self.edtValor.set_text(ui, value.as_str().unwrap_or_default());
                let folder = matches!(spec.kind, Kind::Folder);
                self.btnPastaOpcao.set_visible(ui, folder);
                self.edtValor.set_placeholder(ui, if folder { "Vazio: desligado" } else { "" });
            }
        }
    }

    fn show_number(&mut self, ui: &mut Ui, spec: &Spec, min: f64, max: f64, decimals: u32, step: f64) {
        self.nbValor.set_visible(ui, true);
        let number = |x: f64| x.to_string().replace('.', ",");
        self.nbValor.set_hint(ui, format!("{}\nDe {} a {}.", spec.hint, number(min), number(max)));
        self.nbValor.set_min(ui, min);
        self.nbValor.set_max(ui, max);
        self.nbValor.set_decimals(ui, i64::from(decimals));
        self.nbValor.set_increment(ui, step);
    }

    fn show_choices(&mut self, ui: &mut Ui, spec: &Spec, labels: &[&str], value: &Value) {
        self.cbValor.set_visible(ui, true);
        self.cbValor.set_hint(ui, spec.hint);
        self.cbValor.set_items(ui, labels);
        let current = value.as_str().unwrap_or_default();
        let index = self.data.choices.iter().position(|c| c == current).unwrap_or(0);
        self.cbValor.set_item_index(ui, index as i64);
    }

    /// Marca a opção fora do padrão: o nome em destaque e o botão de voltar ao padrão.
    fn mark(&mut self, ui: &mut Ui, value: &Value) {
        let (Some(spec), Some(task)) = (self.data.spec, self.data.task) else { return };
        let changed = options::is_changed(spec, task, value);
        self.lblOpcao.set_text_color(ui, handles::ColorRef::token(if changed { "primary" } else { "text" }));
        self.lblOpcao.set_font_weight(ui, changed.then_some(FontWeight::SemiBold));
        self.btnOpcaoPadrao.set_visible(ui, changed);
        let default = options::get(&crate::store::Advanced::defaults(task), spec.key);
        self.btnOpcaoPadrao.set_hint(ui, format!("Voltar ao padrão: {}", options::text(spec, &default)));
    }

    /// Grava o valor e acerta a marca dele e o Restaurar os padrões da aba.
    fn save(&mut self, ui: &mut Ui, value: Value) -> Result<(), String> {
        let result = self.store(value);
        let current = self.data.spec.map(|s| options::get(&session::project().train.advanced, s.key));
        if let Some(current) = current {
            self.mark(ui, &current);
        }
        if let Some(page) = crate::generated::FraAvancado::components(ui).map(|c| c.form.id) {
            ui.with_form(page, |f: &mut crate::generated::FraAvancado, ui| f.update_buttons(ui));
        }
        result
    }

    /// Confere e grava o valor novo (igual ao gravado: nada a fazer).
    fn store(&mut self, value: Value) -> Result<(), String> {
        let Some(spec) = self.data.spec else { return Ok(()) };
        let value = options::check(spec, &value)?;
        let project = session::project();
        if options::get(&project.train.advanced, spec.key) == value {
            return Ok(());
        }
        if session::training() {
            return Err("Espere o treino terminar para mudar as opções (elas valem no próximo).".into());
        }
        let mut changes = Map::new();
        changes.insert(spec.key.to_string(), value);
        let mut project = project;
        options::apply(&mut project.train.advanced, project.task, &changes)?;
        project.save()?;
        session::change(|p| p.train.advanced = project.train.advanced);
        Ok(())
    }

    pub fn dlgPastaOpcao_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(path) = value.into_iter().next() else { return Ok(()) };
        self.edtValor.set_text(ui, path.clone());
        self.save(ui, json!(path))
    }

    pub fn btnPastaOpcao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.dlgPastaOpcao.execute(ui);
    }

    pub fn chkValor_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) -> Result<(), String> {
        let _ = sender;
        self.save(ui, json!(value))
    }

    pub fn cbValor_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) -> Result<(), String> {
        let _ = (sender, value);
        let index = usize::try_from(self.cbValor.item_index(ui)).unwrap_or(0);
        let Some(choice) = self.data.choices.get(index).cloned() else { return Ok(()) };
        self.save(ui, json!(choice))
    }

    /// Um texto ou uma pasta: gravado só quando vale (enquanto digita, a pasta pode não existir).
    pub fn edtValor_change(&mut self, ui: &mut Ui, sender: crate::generated::Edit, value: String) {
        let _ = sender;
        let hint = self.data.spec.map_or("", |s| s.hint);
        match self.save(ui, json!(value)) {
            Ok(()) => self.edtValor.set_hint(ui, hint),
            Err(e) => self.edtValor.set_hint(ui, format!("{e}\n\n{hint}")),
        }
    }

    pub fn nbValor_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) -> Result<(), String> {
        let _ = sender;
        self.save(ui, json!(value))
    }

    /// Volta a opção ao padrão da tarefa: grava e mostra o valor no controle.
    pub fn btnOpcaoPadrao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let (Some(spec), Some(task)) = (self.data.spec, self.data.task) else { return Ok(()) };
        let default = options::get(&crate::store::Advanced::defaults(task), spec.key);
        self.save(ui, default.clone())?;
        self.setup(ui, spec, task, &default);
        Ok(())
    }
}
