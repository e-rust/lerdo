//! Os eventos do form frmAmbiente: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::generated::{FrmAmbiente, FrmPrincipal};
use crate::mcp;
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
    /// A caixa do MCP está sendo preenchida pelo código: os `on_change` não gravam.
    mcp_loading: bool,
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
        self.show_mcp(ui);
        if self.data.stop.is_some() {
            return;
        }
        let saved = pyenv::status();
        self.lblExplica.set_text(
            ui,
            format!(
                "O Lerdo treina com um Python próprio, em {}: nada é instalado no sistema. Escolha a placa que vai treinar e clique em Preparar (o download tem alguns GB).",
                pyenv::env_dir().display()
            ),
        );
        self.lblEstado.set_text(ui, saved.as_ref().map_or_else(|| "Ainda não preparado.".to_string(), EnvStatus::describe_all));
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
        self.memLog.set_text(ui, text.join("
"));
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
        self.btnPreparar.set_icon(ui, "fluent:arrow-download");
        self.btnPreparar.set_enabled(ui, true);
        self.cbAcelerador.set_enabled(ui, true);
        match result {
            Ok(status) => {
                self.lblEstado.set_text(ui, status.describe_all());
                self.pbAmbiente.set_value(ui, 1.0);
                if status.device != "gpu" && status.accel != Accel::Cpu {
                    let _ = message_dlg(
                        ui,
                        &format!("O ambiente ficou pronto, mas o PyTorch não usa a GPU: o treino vai na CPU.

{}", status.gpu_error),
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

    /// Preparar, ou Parar com a preparação em andamento (com a pergunta: um segundo clique sem
    /// querer não joga fora o download).
    pub fn btnPreparar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if let Some(stop) = &self.data.stop {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let form = self.form.id;
            let question = "A preparação está baixando e instalando o ambiente.\n\nParar agora? O que já terminou fica pronto; a etapa interrompida recomeça no próximo Preparar.";
            let _ = message_dlg(ui, question, DlgKind::Confirmation, &[ModalResult::Yes, ModalResult::No], move |ui, answer| {
                if answer == ModalResult::Yes {
                    ui.with_form(form, |f: &mut FrmAmbiente, ui| f.stop_preparing(ui));
                }
            });
            return;
        }
        let accel = Accel::from_index(self.cbAcelerador.item_index(ui));
        let stop = Arc::new(AtomicBool::new(false));
        self.data.stop = Some(stop.clone());
        PREPARING.store(true, Ordering::Relaxed);
        self.data.log.clear();
        self.btnPreparar.set_text(ui, "Parar");
        self.btnPreparar.set_icon(ui, "fluent:stop");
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

    /// Pede para parar (a resposta chega no `on_done`); o botão fica desligado até lá.
    fn stop_preparing(&mut self, ui: &mut Ui) {
        if let Some(stop) = &self.data.stop {
            stop.store(true, Ordering::Relaxed);
            self.lblEstado.set_text(ui, "Parando...");
            self.btnPreparar.set_text(ui, "Parando...");
            self.btnPreparar.set_enabled(ui, false);
        }
    }

    // ---- O servidor MCP ----

    /// A caixa do servidor MCP com o que está gravado e o estado de agora.
    fn show_mcp(&mut self, ui: &mut Ui) {
        let settings = mcp::settings();
        self.data.mcp_loading = true;
        self.chkMcp.set_checked(ui, settings.enabled);
        self.chkMcpFora.set_checked(ui, settings.external);
        self.nbPortaMcp.set_value(ui, f64::from(settings.port));
        self.data.mcp_loading = false;
        self.update_mcp_status(ui, None);
    }

    fn update_mcp_status(&mut self, ui: &mut Ui, error: Option<&str>) {
        let in_desktop = mcp::claude_config_paths().iter().any(|path| {
            std::fs::read_to_string(path)
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .is_some_and(|c| c.pointer(&format!("/mcpServers/{}", mcp::SERVER_NAME)).is_some())
        });
        let desktop = if in_desktop { " Já está no Claude Desktop." } else { "" };
        let settings = mcp::settings();
        let command = mcp::claude_code_command(&settings);
        let text = match (error, mcp::running_port()) {
            (Some(e), _) => format!("⚠ {e}"),
            (None, Some(port)) if mcp::running_external() => {
                let ip = mcp::local_ip().map_or_else(|| "<IP desta máquina>".to_string(), |ip| ip.to_string());
                format!(
                    "Ligado em http://127.0.0.1:{port}/mcp e, de outras máquinas da rede, em http://{ip}:{port}/mcp.{desktop}
No Claude Code da outra máquina: {command}
Se o Windows perguntar, permita o Lerdo no firewall."
                )
            }
            (None, Some(port)) => format!(
                "Ligado em http://127.0.0.1:{port}/mcp (só esta máquina conecta).{desktop}
No Claude Code: {command}"
            ),
            (None, None) => format!("Desligado. \"Adicionar ao Claude Desktop\" liga o servidor e grava o Lerdo na configuração dele.{desktop}"),
        };
        self.lblMcp.set_text(ui, text);
    }

    /// Grava a escolha da tela e liga, religa ou desliga o servidor.
    fn apply_mcp(&mut self, ui: &mut Ui) -> Result<(), String> {
        let settings = mcp::Settings {
            enabled: self.chkMcp.checked(ui),
            port: self.nbPortaMcp.value(ui).round().clamp(1024.0, 65535.0) as u16,
            external: self.chkMcpFora.checked(ui),
            ..mcp::settings()
        };
        mcp::save_settings(&settings)?;
        let result = mcp::apply(ui.poster());
        self.update_mcp_status(ui, result.as_ref().err().map(String::as_str));
        result
    }

    pub fn chkMcp_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = (sender, value);
        if !self.data.mcp_loading {
            let _ = self.apply_mcp(ui);
        }
    }

    pub fn nbPortaMcp_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        if !self.data.mcp_loading {
            let _ = self.apply_mcp(ui);
        }
    }

    /// Liga o servidor e põe o Lerdo no `claude_desktop_config.json` (a ponte stdio deste executável).
    pub fn btnClaudeDesktop_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.data.mcp_loading = true;
        self.chkMcp.set_checked(ui, true);
        self.data.mcp_loading = false;
        self.apply_mcp(ui)?;
        let port = mcp::running_port().unwrap_or(mcp::DEFAULT_PORT);
        let files = mcp::add_to_claude_desktop(port)?;
        let list: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        self.update_mcp_status(ui, None);
        let text = format!(
            "O Lerdo foi adicionado ao Claude Desktop ({}).

Feche o Claude Desktop (também pelo ícone da bandeja) e abra de novo para ele carregar o servidor. Com o Lerdo fechado, o Claude abre o Lerdo quando precisar.",
            list.join("; ")
        );
        let _ = message_dlg(ui, &text, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
        Ok(())
    }

    pub fn chkMcpFora_change(&mut self, ui: &mut Ui, sender: crate::generated::CheckBox, value: bool) {
        let _ = (sender, value);
        if !self.data.mcp_loading {
            let _ = self.apply_mcp(ui);
        }
    }

    /// Copia o comando do Claude Code (com o IP desta máquina, se aceita outras).
    pub fn btnCopiarMcp_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let command = mcp::claude_code_command(&mcp::settings());
        aylis::core::clipboard::set_text(ui, &command);
        let _ = message_dlg(ui, &format!("Copiado:

{command}"), DlgKind::Information, &[ModalResult::Ok], |_, _| {});
    }
}
