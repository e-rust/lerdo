//! Os eventos do form frmAmbiente: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::generated::{FrmAmbiente, FrmPrincipal};
use crate::pyenv::{self, Accel, EnvStatus, Msg};

/// Quantas linhas de log a tela guarda.
const LOG_LINES: usize = 500;

/// A preparação em andamento (a janela principal não fecha no meio dela).
static PREPARING: AtomicBool = AtomicBool::new(false);

pub fn preparing() -> bool {
    PREPARING.load(Ordering::Relaxed)
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O form principal (atualiza a linha do ambiente no fim).
    pub owner: Option<ComponentId>,
    /// A preparação em andamento (o sinal de parar).
    stop: Option<Arc<AtomicBool>>,
    log: VecDeque<String>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAmbiente {
    pub fn form_show(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let _ = sender;
        self.refresh(ui);
    }

    /// A página do ambiente foi mostrada pela janela principal (`owner`).
    pub fn enter(&mut self, ui: &mut Ui, owner: ComponentId) {
        self.data.owner = Some(owner);
        self.refresh(ui);
    }

    /// O estado gravado e a placa de vídeo (não mexe numa preparação em andamento).
    fn refresh(&mut self, ui: &mut Ui) {
        if self.data.stop.is_some() {
            return;
        }
        let saved = pyenv::status();
        self.lblExplica.set_text(
            ui,
            format!(
                "O Lerdo treina com um Python próprio, em {}: nada é instalado no sistema. Escolha a placa que vai treinar e clique em Preparar (o download tem alguns GB).",
                crate::store::app_dir().display()
            ),
        );
        self.lblEstado.set_text(ui, saved.as_ref().map_or_else(|| "Ainda não preparado.".to_string(), EnvStatus::describe));
        self.pbAmbiente.set_value(ui, if saved.as_ref().is_some_and(|s| s.ready) { 1.0 } else { 0.0 });
        self.lblPlaca.set_text(ui, "Procurando a placa de vídeo...");
        let form = self.form.id;
        ui.background(form, pyenv::detect_gpus, move |ui, gpus| {
            ui.with_form(form, move |f: &mut FrmAmbiente, ui| f.gpus_found(ui, gpus, saved));
        });
    }

    fn gpus_found(&mut self, ui: &mut Ui, gpus: Vec<String>, saved: Option<EnvStatus>) {
        let text = if gpus.is_empty() { "Nenhuma placa de vídeo encontrada.".to_string() } else { format!("Placa: {}", gpus.join(", ")) };
        self.lblPlaca.set_text(ui, text);
        let accel = saved.map_or_else(|| pyenv::suggest(&gpus), |s| s.accel);
        self.cbAcelerador.set_item_index(ui, accel.index());
    }

    fn push_log(&mut self, line: String) {
        self.data.log.push_back(line);
        while self.data.log.len() > LOG_LINES {
            self.data.log.pop_front();
        }
    }

    fn show_log(&mut self, ui: &mut Ui) {
        let text: Vec<&str> = self.data.log.iter().map(String::as_str).collect();
        self.memLog.set_text(ui, text.join("\n"));
        // O fim do log à vista: o `go_to_line` rola mesmo sem o foco (o `caret_line` não rola).
        let last = self.data.log.len().saturating_sub(1);
        if let Some(memo) = ui.get_mut::<aylis::prelude::Memo>(self.memLog.id) {
            memo.go_to_line(last);
        }
    }

    fn on_msg(&mut self, ui: &mut Ui, msg: Msg) {
        match msg {
            Msg::Step(step) => {
                self.lblEstado.set_text(ui, format!("{step}..."));
                self.push_log(format!("== {step}"));
                self.show_log(ui);
            }
            Msg::Progress(p) => self.pbAmbiente.set_value(ui, p.clamp(0.0, 1.0)),
            Msg::Line(line) => {
                self.push_log(line);
                self.show_log(ui);
            }
        }
    }

    fn on_done(&mut self, ui: &mut Ui, result: Result<EnvStatus, String>) {
        self.data.stop = None;
        PREPARING.store(false, Ordering::Relaxed);
        self.btnPreparar.set_text(ui, "Preparar");
        self.cbAcelerador.set_enabled(ui, true);
        match result {
            Ok(status) => {
                self.lblEstado.set_text(ui, status.describe());
                self.pbAmbiente.set_value(ui, 1.0);
                if status.device != "gpu" && status.accel != Accel::Cpu {
                    let _ = message_dlg(
                        ui,
                        &format!("O ambiente ficou pronto, mas o PyTorch não usa a GPU: o treino vai na CPU.\n\n{}", status.gpu_error),
                        DlgKind::Warning,
                        &[ModalResult::Ok],
                        |_, _| {},
                    );
                }
            }
            Err(e) => {
                self.lblEstado.set_text(ui, format!("Falhou: {e}"));
                self.push_log(format!("== Falhou: {e}"));
                self.show_log(ui);
            }
        }
        if let Some(owner) = self.data.owner {
            ui.with_form(owner, |f: &mut FrmPrincipal, ui| f.update_env(ui));
        }
    }

    /// `on_close_query`: `Err(mensagem)` recusa (o `?` repassa).
    pub fn form_close_query(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (ui, sender, args);
        if self.data.stop.is_some() {
            return Err("A preparação está em andamento: clique em Parar antes de fechar.".into());
        }
        Ok(())
    }

    /// Preparar, ou Parar com a preparação em andamento.
    pub fn btnPreparar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(stop) = &self.data.stop {
            stop.store(true, Ordering::Relaxed);
            self.lblEstado.set_text(ui, "Parando...");
            return;
        }
        let accel = Accel::from_index(self.cbAcelerador.item_index(ui));
        let stop = Arc::new(AtomicBool::new(false));
        self.data.stop = Some(stop.clone());
        PREPARING.store(true, Ordering::Relaxed);
        self.data.log.clear();
        self.btnPreparar.set_text(ui, "Parar");
        self.cbAcelerador.set_enabled(ui, false);
        self.pbAmbiente.set_value(ui, 0.0);
        let poster = ui.poster();
        let form = self.form.id;
        std::thread::spawn(move || {
            let report = |msg: Msg| {
                poster.post_to(form, move |ui| {
                    ui.with_form(form, move |f: &mut FrmAmbiente, ui| f.on_msg(ui, msg));
                });
            };
            let result = pyenv::prepare(accel, &report, &stop);
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FrmAmbiente, ui| f.on_done(ui, result));
            });
        });
    }
}
