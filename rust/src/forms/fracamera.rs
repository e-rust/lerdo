//! Os eventos do form fraCamera: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Câmera: o teste do modelo do projeto num vídeo gravado ou numa câmera (RTSP), com o
//! rastreamento, a regra dos alertas e a revisão de cada alerta por uma pessoa
//! (o trabalho fica em `crate::watch` e no worker `watch`).

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::generated::frazoom;
use crate::gallery::{self, NormBox};
use crate::generated::FraCamera;
use crate::session;
use crate::store::{self, Watch};
use crate::watch::{self, Alert, Event};
use crate::worker::{Output, Process};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os campos estão sendo preenchidos (as mudanças não gravam).
    loading: bool,
    /// A análise em andamento.
    process: Option<Process>,
    /// O nome da análise em andamento (a pasta das fotos).
    run: String,
    /// O projeto da análise (outro projeto aberto derruba a análise).
    project: String,
    live: bool,
    /// Os alertas do projeto, do mais novo para o mais velho.
    alerts: Vec<Alert>,
    selected: Option<usize>,
    /// A última linha de andamento.
    status: String,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraCamera {
    /// Mostra o projeto aberto (a página é reaproveitada entre projetos).
    pub fn load(&mut self, ui: &mut Ui) {
        let project = session::project();
        if self.data.project != project.id {
            self.stop();
        }
        self.data.loading = true;
        let w = &project.watch;
        self.edtCamFonte.set_text(ui, w.source.clone());
        self.edtCamClasses.set_text(ui, w.classes.clone());
        self.edtCamCadeia.set_text(ui, w.chain_labels.clone());
        self.nbCamMin.set_value(ui, w.min_seconds);
        self.nbCamIntervalo.set_value(ui, w.cooldown);
        self.nbCamCada.set_value(ui, w.every);
        self.nbCamLimiar.set_value(ui, w.threshold);
        self.data.loading = false;
        // O movimento lê os quadros na taxa do treino e usa a confiança da aba Avançado: os campos
        // de intervalo, de confiança, de tempo em cena e da cadeia são dos modelos de caixas.
        let motion = project.task == store::Task::Motion;
        let chain = !motion && !project.chain.project.is_empty();
        self.lblCamCadeia.set_visible(ui, chain);
        self.edtCamCadeia.set_visible(ui, chain);
        for label in [self.lblCamMin, self.lblCamCada, self.lblCamLimiar] {
            label.set_visible(ui, !motion);
        }
        for number in [self.nbCamMin, self.nbCamCada, self.nbCamLimiar] {
            number.set_visible(ui, !motion);
        }
        self.data.alerts = watch::alerts(&project);
        self.data.selected = None;
        self.fill_alerts(ui);
        self.show_alert(ui);
        if self.data.process.is_none() {
            self.data.status = idle_text(&project);
        }
        self.update_controls(ui);
    }

    /// A linha de andamento e os botões.
    fn update_controls(&mut self, ui: &mut Ui) {
        let running = self.data.process.is_some();
        self.btnCamAnalisar.set_text(ui, if running { "Parar" } else { "Analisar" });
        self.btnCamAnalisar.set_icon(ui, if running { "fluent:stop" } else { "fluent:play" });
        self.edtCamFonte.set_enabled(ui, !running);
        self.btnCamVideo.set_enabled(ui, !running);
        self.pbCam.set_visible(ui, running && !self.data.live);
        let (ok, wrong, open) = watch::review_counts(&self.data.alerts);
        let reviewed = if self.data.alerts.is_empty() {
            String::new()
        } else {
            format!(" · confirmados: {ok} · descartados: {wrong} · por revisar: {open}")
        };
        self.lblCamAlertas.set_text(ui, format!("Alertas ({}){reviewed}", self.data.alerts.len()));
        self.lblCamStatus.set_text(ui, self.data.status.clone());
    }

    fn fill_alerts(&mut self, ui: &mut Ui) {
        let items: Vec<String> = self.data.alerts.iter().map(Alert::line).collect();
        self.lbCamAlertas.set_items(ui, &items);
        self.lbCamAlertas.set_item_index(ui, self.data.selected.map_or(-1, |i| i as i64));
    }

    /// A foto do alerta escolhido, com a caixa, e a revisão.
    fn show_alert(&mut self, ui: &mut Ui) {
        let alert = self.data.selected.and_then(|i| self.data.alerts.get(i)).cloned();
        self.btnCamConfirmar.set_enabled(ui, alert.is_some());
        self.btnCamDescartar.set_enabled(ui, alert.is_some());
        let Some(a) = alert else {
            self.lblCamAlerta.set_text(ui, "Clique num alerta");
            self.lblCamAlertaDetalhe.set_text(ui, "Todo alerta é para uma pessoa revisar: o modelo erra.");
            frazoom::show(ui, self.frCamFoto, None);
            return;
        };
        let chain = if a.chain.is_empty() { String::new() } else { format!(" → {}", a.chain) };
        self.lblCamAlerta.set_text(ui, format!("#{} {}{chain}", a.track, a.label));
        let verdict = match a.verdict.as_str() {
            watch::CONFIRMED => "Confirmado.",
            watch::DISCARDED => "Descartado (alarme falso).",
            _ => "Falta revisar.",
        };
        let when = if a.clock.is_empty() { String::new() } else { format!(" · {}", a.clock.replace('T', " ")) };
        self.lblCamAlertaDetalhe.set_text(
            ui,
            format!("Em {} do vídeo{when} · confiança {}% · {verdict}", watch::time_text(a.time), store::decimal(a.score * 100.0, 1)),
        );
        // A foto já tem a caixa desenhada: a prévia mostra só a foto.
        let picture = a.snapshot.as_ref().map(PathBuf::from).filter(|p| p.is_file()).map(|path| {
            let size = gallery::image_size(&path);
            (path, size, Vec::<NormBox>::new())
        });
        frazoom::show(ui, self.frCamFoto, picture);
    }

    /// Grava a configuração da aba no projeto.
    fn save(&mut self, ui: &mut Ui) -> Result<(), String> {
        let watch = Watch {
            source: self.edtCamFonte.text(ui).trim().to_string(),
            every: self.nbCamCada.value(ui),
            threshold: self.nbCamLimiar.value(ui),
            classes: self.edtCamClasses.text(ui),
            chain_labels: self.edtCamCadeia.text(ui),
            min_seconds: self.nbCamMin.value(ui),
            cooldown: self.nbCamIntervalo.value(ui),
        };
        session::change(move |p| p.watch = watch);
        session::project().save()
    }

    fn stop(&mut self) {
        if let Some(process) = self.data.process.take() {
            process.kill();
        }
    }

    fn start(&mut self, ui: &mut Ui) -> Result<(), String> {
        if session::training() {
            return Err("Espere o treino terminar: o vídeo usa o mesmo computador.".into());
        }
        self.save(ui)?;
        let project = session::project();
        let (process, rx, run) = watch::start(&project)?;
        self.data.live = watch::is_live(&project.watch.source);
        self.data.process = Some(process);
        self.data.run = run.clone();
        self.data.project = project.id.clone();
        self.data.status = "Abrindo o vídeo e carregando o modelo...".into();
        self.pbCam.set_value(ui, 0.0);
        let poster = ui.poster();
        let form = self.form.id;
        crate::worker::forward(rx, move |batch| {
            let run = run.clone();
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraCamera, ui| f.on_output(ui, &run, batch));
            });
        });
        self.update_controls(ui);
        Ok(())
    }

    fn on_output(&mut self, ui: &mut Ui, run: &str, batch: Vec<Output>) {
        if run != self.data.run {
            return; // de uma análise já parada
        }
        let project = session::project();
        let mut new_alerts = false;
        let mut error: Option<String> = None;
        let mut last_line = String::new();
        for out in batch {
            match out {
                Output::Event(v) => match watch::parse(&v, run) {
                    Some(Event::Opened { width, height, fps, seconds, live }) => {
                        self.data.live = live;
                        let length = if live { "ao vivo".to_string() } else { watch::time_text(seconds) };
                        self.data.status = format!("Aberto: {width}×{height}, {} quadros/s, {length}. Analisando...", store::decimal(fps, 1));
                    }
                    Some(Event::Stage(text)) => self.data.status = text,
                    Some(Event::Progress { fraction, time, tracks, objects, alerts, avg_ms }) => {
                        self.pbCam.set_value(ui, fraction.clamp(0.0, 1.0));
                        self.data.status = format!(
                            "{} · {tracks} em cena, {objects} objetos vistos · {alerts} alertas · {} ms por quadro",
                            watch::time_text(time),
                            store::decimal(avg_ms, 0)
                        );
                    }
                    Some(Event::Alert(alert)) => {
                        if project.id == self.data.project {
                            if let Err(e) = watch::record(&project, &alert) {
                                error = Some(e);
                            }
                            self.data.alerts.insert(0, alert);
                            self.data.selected = self.data.selected.map(|i| i + 1);
                            new_alerts = true;
                        }
                    }
                    Some(Event::Done { seconds, frames, alerts, per_hour, objects, avg_ms }) => {
                        self.data.status = format!(
                            "Pronto: {} de vídeo, {frames} quadros analisados, {objects} objetos, {alerts} alertas ({} por hora), {} ms por quadro.",
                            watch::time_text(seconds),
                            store::decimal(per_hour, 1),
                            store::decimal(avg_ms, 0)
                        );
                    }
                    Some(Event::Error(text)) => error = Some(text),
                    None => {}
                },
                Output::Line(line) => last_line = line,
                Output::Exit(code) => {
                    self.data.process = None;
                    self.data.run.clear();
                    if error.is_none() && code != Some(0) && !self.data.status.starts_with("Pronto") {
                        if code.is_none() || self.data.live {
                            self.data.status = "Parado.".into();
                        } else {
                            error = Some(if last_line.is_empty() { format!("O Python saiu com o código {code:?}.") } else { last_line.clone() });
                        }
                    }
                }
            }
        }
        if new_alerts {
            self.fill_alerts(ui);
        }
        if let Some(e) = error {
            self.data.status = format!("⚠ {e}");
        }
        self.update_controls(ui);
    }

    /// Marca o alerta escolhido e passa para o próximo por revisar.
    fn review(&mut self, ui: &mut Ui, verdict: &str) -> Result<(), String> {
        let Some(i) = self.data.selected else { return Ok(()) };
        let project = session::project();
        let Some(alert) = self.data.alerts.get_mut(i) else { return Ok(()) };
        // O mesmo botão de novo desfaz.
        let verdict = if alert.verdict == verdict { "" } else { verdict };
        watch::review(&project, &alert.key(), verdict)?;
        alert.verdict = verdict.to_string();
        if !verdict.is_empty()
            && let Some(next) = self.data.alerts.iter().enumerate().skip(i + 1).find(|(_, a)| a.verdict.is_empty()).map(|(n, _)| n)
        {
            self.data.selected = Some(next);
        }
        self.fill_alerts(ui);
        self.show_alert(ui);
        self.update_controls(ui);
        Ok(())
    }

    pub fn btnCamVideo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.dlgCamVideo.execute(ui);
    }

    pub fn btnCamAnalisar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        if self.data.process.is_some() {
            self.stop();
            self.data.run.clear();
            self.data.status = "Parado.".into();
            self.update_controls(ui);
            return Ok(());
        }
        self.start(ui)
    }

    pub fn opcao_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let _ = (sender, args);
        if self.data.loading {
            return Ok(());
        }
        self.save(ui)?;
        if self.data.process.is_none() {
            self.data.status = idle_text(&session::project());
            self.update_controls(ui);
        }
        Ok(())
    }

    pub fn btnCamConfirmar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.review(ui, watch::CONFIRMED)
    }

    pub fn btnCamDescartar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        self.review(ui, watch::DISCARDED)
    }

    pub fn lbCamAlertas_change(&mut self, ui: &mut Ui, sender: crate::generated::ListBox, value: String) {
        let _ = value;
        self.data.selected = usize::try_from(sender.item_index(ui)).ok().filter(|&i| i < self.data.alerts.len());
        self.show_alert(ui);
    }

    pub fn dlgCamVideo_select(&mut self, ui: &mut Ui, sender: crate::generated::OpenDialog, value: Vec<String>) -> Result<(), String> {
        let _ = sender;
        let Some(path) = value.into_iter().next() else { return Ok(()) };
        self.data.loading = true;
        self.edtCamFonte.set_text(ui, path);
        self.data.loading = false;
        self.save(ui)?;
        self.data.status = idle_text(&session::project());
        self.update_controls(ui);
        Ok(())
    }
}

/// A linha de andamento parada: o que falta para analisar.
fn idle_text(project: &store::Project) -> String {
    if project.task == store::Task::Motion {
        let refs = crate::motion::Segments::load(project).references().len();
        if project.trained_onnx().is_none() && refs == 0 {
            return "Treine o modelo ou marque um trecho como referência na aba Trechos.".into();
        }
    } else if !project.task.boxes() {
        return format!("A câmera usa um modelo que acha caixas; este projeto é de {}.", project.task.label());
    }
    if project.task != store::Task::Motion && project.trained_onnx().is_none() {
        return "Treine o modelo antes de analisar um vídeo.".into();
    }
    let source = project.watch.source.trim();
    if source.is_empty() {
        "Escolha um vídeo ou escreva o endereço da câmera.".into()
    } else if watch::is_live(source) {
        "Câmera ao vivo: Analisar roda até Parar; a câmera que cai é reaberta.".into()
    } else {
        "Pronto para analisar o vídeo.".into()
    }
}
