//! A aba Trechos (projetos de movimento): os vídeos da pasta, o vídeo escolhido tocando e a
//! marcação dos trechos (o começo, o fim, a classe e se é uma referência), gravados no
//! `trechos.json` (veja `crate::motion`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FraTrechos, FrmProjeto};
use crate::motion::{self, Segments};
use crate::session;
use crate::store::Task;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os vídeos da pasta (o caminho dentro dela), na ordem da lista.
    videos: Vec<String>,
    /// O vídeo aberto.
    video: Option<String>,
    /// O começo e o fim marcados (segundos).
    start: Option<f64>,
    end: Option<f64>,
    /// Os ids dos projetos de pontos-chave da lista (o primeiro: nenhum).
    pose_ids: Vec<String>,
    /// A posição de agora (o `on_frame`).
    position: f64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraTrechos {
    /// Relê os vídeos, os trechos e os projetos de pontos (ao abrir o projeto e ao mudar a pasta).
    pub fn load(&mut self, ui: &mut Ui) {
        let project = session::project();
        if project.task != Task::Motion {
            return;
        }
        self.data.videos = motion::videos(std::path::Path::new(&project.data.dir));
        self.show_videos(ui);
        self.show_poses(ui);
        let keep = self.data.video.clone().filter(|v| self.data.videos.contains(v));
        match keep.or_else(|| self.data.videos.first().cloned()) {
            Some(video) => self.open(ui, &video),
            None => {
                self.data.video = None;
                self.vpTreVideo.set_file(ui, "");
                self.show_segments(ui);
            }
        }
    }

    /// A aba saiu de vista: o vídeo para.
    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        if active && session::project().task == Task::Motion {
            // O MCP pode ter marcado trechos com a aba fora de vista.
            self.show_videos(ui);
            self.show_segments(ui);
        }
        if !active && self.vpTreVideo.playing(ui) {
            self.vpTreVideo.pause(ui);
            self.btnTreTocar.set_text(ui, "Tocar");
        }
    }

    fn show_videos(&mut self, ui: &mut Ui) {
        let marks = Segments::load(&session::project());
        let lines: Vec<String> = self
            .data
            .videos
            .iter()
            .map(|v| match marks.videos.get(v) {
                Some(m) if m.segments.is_empty() => format!("✓ {v} (sem movimento)"),
                Some(m) => format!("✓ {v} ({})", m.segments.len()),
                None => v.clone(),
            })
            .collect();
        let index = self.data.video.as_ref().and_then(|v| self.data.videos.iter().position(|x| x == v));
        self.lbTreVideos.set_items(ui, &lines);
        self.lbTreVideos.set_item_index(ui, index.map_or(-1, |i| i as i64));
        let (ok, text) = motion::summary(&session::project());
        let text = if self.data.videos.is_empty() { "Nenhum vídeo na pasta do projeto (aba Projeto).".to_string() } else { text };
        self.lblTreResumo.set_text(ui, text.lines().take(3).collect::<Vec<_>>().join("\n"));
        self.lblTreResumo.set_hint(ui, if ok { text } else { format!("Falta para treinar:\n{text}") });
        let classes = marks.classes.clone();
        let current = self.cbTreClasse.item_index(ui);
        self.cbTreClasse.set_items(ui, &classes);
        if !classes.is_empty() {
            self.cbTreClasse.set_item_index(ui, current.clamp(0, classes.len() as i64 - 1));
        }
    }

    fn show_poses(&mut self, ui: &mut Ui) {
        let project = session::project();
        let list = motion::pose_projects();
        let mut names = vec!["(nenhum: o ViTPose)".to_string()];
        self.data.pose_ids = vec![String::new()];
        for p in &list {
            names.push(p.name.clone());
            self.data.pose_ids.push(p.id.clone());
        }
        let index = self.data.pose_ids.iter().position(|id| *id == project.motion.pose_project).unwrap_or(0);
        self.cbTrePose.set_items(ui, &names);
        self.cbTrePose.set_item_index(ui, index as i64);
    }

    /// Abre um vídeo da lista.
    fn open(&mut self, ui: &mut Ui, video: &str) {
        let project = session::project();
        self.data.video = Some(video.to_string());
        self.data.start = None;
        self.data.end = None;
        self.data.position = 0.0;
        self.vpTreVideo.set_file(ui, motion::video_path(&project, video).to_string_lossy().to_string());
        self.btnTreTocar.set_text(ui, "Tocar");
        self.sbTreTempo.set_position(ui, 0.0);
        self.sbTreTempo.set_duration(ui, 0.0);
        if let Some(i) = self.data.videos.iter().position(|v| v == video) {
            self.lbTreVideos.set_item_index(ui, i as i64);
        }
        self.show_mark(ui);
        self.show_segments(ui);
    }

    /// Os trechos do vídeo aberto, na lista e como marcas na barra de tempo.
    fn show_segments(&mut self, ui: &mut Ui) {
        let marks = Segments::load(&session::project());
        let segments = self.data.video.as_ref().and_then(|v| marks.videos.get(v)).map(|m| m.segments.clone()).unwrap_or_default();
        let lines: Vec<String> = segments
            .iter()
            .map(|s| {
                let reference = if s.reference { " · referência" } else { "" };
                format!("{} – {}  {}{reference}", motion::time_text(s.start), motion::time_text(s.end), s.class)
            })
            .collect();
        self.lbTreTrechos.set_items(ui, &lines);
        let markers: Vec<f64> = segments.iter().flat_map(|s| [s.start, s.end]).collect();
        self.sbTreTempo.set_markers(ui, &markers);
        let seen = self.data.video.as_ref().is_some_and(|v| marks.videos.contains_key(v));
        self.lblTreTrechos.set_text(
            ui,
            match (segments.len(), seen) {
                (0, true) => "Trechos deste vídeo: nenhum (revisto: tudo \"nada\")".to_string(),
                (0, false) => "Trechos deste vídeo: nenhum".to_string(),
                (n, _) => format!("Trechos deste vídeo: {n}"),
            },
        );
    }

    fn show_mark(&mut self, ui: &mut Ui) {
        let text = match (self.data.start, self.data.end) {
            (None, None) => "—".to_string(),
            (Some(a), None) => format!("{} – ?", motion::time_text(a)),
            (None, Some(b)) => format!("? – {}", motion::time_text(b)),
            (Some(a), Some(b)) => format!("{} – {}", motion::time_text(a.min(b)), motion::time_text(a.max(b))),
        };
        self.lblTreTrecho.set_text(ui, text);
    }

    /// O tempo de agora no vídeo.
    fn now(&mut self, ui: &mut Ui) -> f64 {
        let p = self.vpTreVideo.position(ui);
        if p.is_finite() && p > 0.0 { p } else { self.data.position }
    }

    fn seek_by(&mut self, ui: &mut Ui, delta: f64) {
        let duration = self.vpTreVideo.duration(ui);
        let mut target = (self.now(ui) + delta).max(0.0);
        if duration > 0.0 {
            target = target.min(duration);
        }
        self.vpTreVideo.seek(ui, target);
        self.data.position = target;
        self.sbTreTempo.set_position(ui, target);
    }

    /// Avisa a página (o resumo dos dados no título) que os trechos mudaram.
    fn changed(&mut self, ui: &mut Ui) {
        self.show_videos(ui);
        self.show_segments(ui);
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.rescan(ui));
    }

    pub fn lbTreVideos_change(&mut self, ui: &mut Ui, sender: crate::generated::ListBox, value: String) {
        let _ = (sender, value);
        let index = self.lbTreVideos.item_index(ui);
        if let Some(video) = usize::try_from(index).ok().and_then(|i| self.data.videos.get(i)).cloned()
            && self.data.video.as_deref() != Some(video.as_str())
        {
            self.open(ui, &video);
        }
    }

    pub fn cbTrePose_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        let index = self.cbTrePose.item_index(ui);
        let id = usize::try_from(index).ok().and_then(|i| self.data.pose_ids.get(i)).cloned().unwrap_or_default();
        if session::project().motion.pose_project != id {
            session::change(move |p| p.motion.pose_project = id);
        }
    }

    pub fn btnTreIr_click(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let _ = (sender, args);
        let Some(video) = self.data.video.clone() else { return };
        let marks = Segments::load(&session::project());
        let index = self.lbTreTrechos.item_index(ui);
        if let Some(s) = marks.videos.get(&video).and_then(|m| usize::try_from(index).ok().and_then(|i| m.segments.get(i))) {
            let (start, end) = (s.start, s.end);
            self.vpTreVideo.seek(ui, start);
            self.data.position = start;
            self.sbTreTempo.set_position(ui, start);
            self.data.start = Some(start);
            self.data.end = Some(end);
            self.show_mark(ui);
        }
    }

    pub fn btnTreApagar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let video = self.data.video.clone().ok_or("Escolha um vídeo.")?;
        let index = usize::try_from(self.lbTreTrechos.item_index(ui)).map_err(|_| "Escolha o trecho na lista.".to_string())?;
        let project = session::project();
        let mut marks = Segments::load(&project);
        marks.remove(&video, index)?;
        marks.save(&project)?;
        self.changed(ui);
        Ok(())
    }

    pub fn btnTreInicio_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let now = self.now(ui);
        self.data.start = Some(now);
        if self.data.end.is_some_and(|e| e <= now) {
            self.data.end = None;
        }
        self.show_mark(ui);
    }

    pub fn btnTreFim_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let now = self.now(ui);
        self.data.end = Some(now);
        self.show_mark(ui);
    }

    pub fn btnTreAdicionar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let video = self.data.video.clone().ok_or("Escolha um vídeo na lista.")?;
        let (Some(start), Some(end)) = (self.data.start, self.data.end) else {
            return Err("Marque o começo e o fim do movimento (os botões Começo e Fim, no tempo do vídeo).".into());
        };
        let typed = self.edtTreClasse.text(ui).trim().to_string();
        let class = if typed.is_empty() { self.cbTreClasse.value(ui) } else { typed.clone() };
        let reference = self.chkTreReferencia.checked(ui);
        let project = session::project();
        let mut marks = Segments::load(&project);
        marks.add(&video, start, end, &class, reference)?;
        marks.save(&project)?;
        self.data.start = None;
        self.data.end = None;
        self.show_mark(ui);
        if !typed.is_empty() {
            self.edtTreClasse.set_text(ui, "");
        }
        self.changed(ui);
        if let Some(i) = marks.classes.iter().position(|c| *c == class) {
            self.cbTreClasse.set_item_index(ui, i as i64);
        }
        Ok(())
    }

    pub fn btnTreRevisto_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let video = self.data.video.clone().ok_or("Escolha um vídeo na lista.")?;
        let project = session::project();
        let mut marks = Segments::load(&project);
        marks.mark_seen(&video);
        marks.save(&project)?;
        self.changed(ui);
        // Segue para o próximo vídeo ainda não revisto.
        let next = self.data.videos.iter().find(|v| !marks.videos.contains_key(*v)).cloned();
        if let Some(next) = next {
            self.open(ui, &next);
        }
        Ok(())
    }

    pub fn btnTreTocar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        if self.data.video.is_none() {
            return;
        }
        if self.vpTreVideo.playing(ui) {
            self.vpTreVideo.pause(ui);
            self.btnTreTocar.set_text(ui, "Tocar");
        } else {
            self.vpTreVideo.play(ui);
            self.btnTreTocar.set_text(ui, "Pausar");
        }
    }

    pub fn btnTreVoltar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.seek_by(ui, -1.0);
    }

    pub fn btnTreAvancar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.seek_by(ui, 1.0);
    }

    pub fn sbTreTempo_seek(&mut self, ui: &mut Ui, sender: crate::generated::SeekBar, value: f64) {
        let _ = sender;
        self.vpTreVideo.seek(ui, value);
        self.data.position = value;
    }

    pub fn vpTreVideo_ready(&mut self, ui: &mut Ui, sender: crate::generated::VideoPlayer) {
        let _ = sender;
        self.update_duration(ui, 0.0);
        self.show_segments(ui);
    }

    pub fn vpTreVideo_end(&mut self, ui: &mut Ui, sender: crate::generated::VideoPlayer) {
        let _ = sender;
        self.btnTreTocar.set_text(ui, "Tocar");
    }

    pub fn vpTreVideo_error(&mut self, ui: &mut Ui, sender: crate::generated::VideoPlayer, value: String) {
        let _ = sender;
        self.lblTreTrechos.set_text(ui, format!("O vídeo não abriu: {value}"));
    }

    pub fn vpTreVideo_frame(&mut self, ui: &mut Ui, sender: crate::generated::VideoPlayer, value: f64) {
        let _ = sender;
        self.data.position = value;
        self.update_duration(ui, value);
        self.sbTreTempo.set_position(ui, value);
    }

    /// A duração da barra de tempo: a do vídeo; se o arquivo não diz (alguns mp4 só sabem no
    /// fim), o maior entre o tempo já visto e o fim dos trechos, até o vídeo saber.
    fn update_duration(&mut self, ui: &mut Ui, now: f64) {
        let known = self.vpTreVideo.duration(ui);
        let duration = if known.is_finite() && known > 0.0 {
            known
        } else {
            let marks = Segments::load(&session::project());
            let last = self.data.video.as_ref().and_then(|v| marks.videos.get(v)).map_or(0.0, |m| m.segments.iter().map(|s| s.end).fold(0.0, f64::max));
            self.sbTreTempo.duration(ui).max(now).max(last)
        };
        if (duration - self.sbTreTempo.duration(ui)).abs() > 1e-3 {
            self.sbTreTempo.set_duration(ui, duration);
        }
    }
}
