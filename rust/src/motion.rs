//! A tarefa Movimento: os vídeos de uma pasta e os trechos marcados em cada um (a aba Trechos e o
//! MCP), e a parte do job que diz de onde vêm os pontos do corpo.
//!
//! Os trechos ficam no `trechos.json` (veja `trainer/lerdo_trainer/motion.py`): as classes e, por
//! vídeo (o caminho dentro da pasta, com `/`), os trechos com o começo, o fim, a classe e se é
//! uma referência (a comparação pelo DTW, sem treino). Um vídeo na lista foi revisto: o tempo fora
//! dos trechos é "nada".

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::store::{self, Project, Task};

/// A classe do tempo fora dos trechos.
pub const BACKGROUND: &str = "nada";

/// As fontes dos pontos do corpo (a opção `motion_pose`).
pub const POSE_SOURCES: &[(&str, &str)] = &[
    ("vitpose-base", "ViTPose base (344 MB)"),
    ("vitpose-plus-small", "ViTPose++ small (mais leve)"),
    ("vitpose-plus-large", "ViTPose++ large (mais preciso, pesado)"),
    ("project", "Um projeto de pontos-chave do Lerdo"),
];

/// Um trecho: de `start` a `end` segundos, a classe e se é uma referência.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub class: String,
    #[serde(default)]
    pub reference: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct VideoMarks {
    pub segments: Vec<Segment>,
}

/// O `trechos.json`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Segments {
    pub classes: Vec<String>,
    /// Por vídeo (o caminho dentro da pasta, com `/`).
    pub videos: BTreeMap<String, VideoMarks>,
}

impl Segments {
    pub fn load(project: &Project) -> Segments {
        std::fs::read_to_string(project.data.segments_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// Grava por um arquivo temporário e troca (um desligamento no meio não estraga a marcação).
    pub fn save(&self, project: &Project) -> Result<(), String> {
        let path = project.data.segments_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &path)).map_err(|e| format!("Não foi possível gravar os trechos: {e}"))
    }

    /// Junta um trecho (as pontas em ordem, a classe criada se for nova). Erro: curto demais ou
    /// sem classe.
    pub fn add(&mut self, video: &str, start: f64, end: f64, class: &str, reference: bool) -> Result<(), String> {
        let class = class.trim();
        if class.is_empty() {
            return Err("Escolha a classe do movimento (ou escreva uma nova).".into());
        }
        if class.eq_ignore_ascii_case(BACKGROUND) {
            return Err(format!("\"{BACKGROUND}\" é o tempo fora dos trechos: dê outro nome ao movimento."));
        }
        let (start, end) = if start <= end { (start, end) } else { (end, start) };
        if end - start < 0.2 {
            return Err("O trecho precisa de pelo menos 0,2 s: marque o começo e o fim em pontos diferentes.".into());
        }
        if !self.classes.iter().any(|c| c == class) {
            self.classes.push(class.to_string());
        }
        let marks = self.videos.entry(video.to_string()).or_default();
        marks.segments.push(Segment { start: round(start), end: round(end), class: class.to_string(), reference });
        marks.segments.sort_by(|a, b| a.start.total_cmp(&b.start));
        Ok(())
    }

    /// Apaga o trecho `index` do vídeo; a classe que fica sem nenhum trecho sai da lista.
    pub fn remove(&mut self, video: &str, index: usize) -> Result<Segment, String> {
        let list = &mut self.videos.get_mut(video).ok_or("Este vídeo não tem trechos.")?.segments;
        if index >= list.len() {
            return Err(format!("Este vídeo tem {} trecho(s): escolha um da lista.", list.len()));
        }
        let gone = list.remove(index);
        let used = |c: &String| self.videos.values().any(|m| m.segments.iter().any(|s| s.class == *c));
        let classes: Vec<String> = self.classes.iter().filter(|c| used(c)).cloned().collect();
        self.classes = classes;
        Ok(gone)
    }

    /// Marca o vídeo como revisto (sem trechos: tudo "nada").
    pub fn mark_seen(&mut self, video: &str) {
        self.videos.entry(video.to_string()).or_default();
    }

    /// As contas: (vídeos revistos, trechos, trechos por classe, referências).
    pub fn counts(&self) -> (usize, usize, BTreeMap<String, usize>, usize) {
        let mut per = BTreeMap::new();
        let mut total = 0;
        let mut refs = 0;
        for marks in self.videos.values() {
            for s in &marks.segments {
                *per.entry(s.class.clone()).or_insert(0) += 1;
                total += 1;
                refs += usize::from(s.reference);
            }
        }
        (self.videos.len(), total, per, refs)
    }

    /// As referências para o teste: o vídeo, as pontas e a classe.
    pub fn references(&self) -> Vec<Value> {
        let mut list = Vec::new();
        for (video, marks) in &self.videos {
            for s in marks.segments.iter().filter(|s| s.reference) {
                list.push(json!({ "video": video, "start": s.start, "end": s.end, "class": s.class }));
            }
        }
        list
    }
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Os segundos como na tela: 75.5 → "01:15,5".
pub fn time_text(seconds: f64) -> String {
    let s = seconds.max(0.0);
    let whole = s.floor() as u64;
    let tenth = ((s - whole as f64) * 10.0).floor() as u64;
    format!("{:02}:{:02},{tenth}", whole / 60, whole % 60)
}

/// Os vídeos da pasta (e das subpastas), pelo caminho dentro dela (com `/`), em ordem.
pub fn videos(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    walk(dir, dir, &mut found, 0);
    found.sort_by_key(|v| v.to_lowercase());
    found
}

fn walk(root: &Path, dir: &Path, found: &mut Vec<String>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < 6 {
                walk(root, &path, found, depth + 1);
            }
        } else if crate::video::is_video(&path)
            && let Ok(rel) = path.strip_prefix(root)
        {
            found.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// O caminho completo de um vídeo da lista.
pub fn video_path(project: &Project, rel: &str) -> PathBuf {
    Path::new(&project.data.dir).join(rel)
}

/// A conferência dos dados de um projeto de movimento: o texto e se dá para treinar.
pub fn summary(project: &Project) -> (bool, String) {
    let dir = Path::new(&project.data.dir);
    if !dir.is_dir() {
        return (false, format!("A pasta dos vídeos não existe: {}", project.data.dir));
    }
    let all = videos(dir);
    if all.is_empty() {
        return (false, "Nenhum vídeo na pasta (mp4, mkv, mov, avi, webm...).".into());
    }
    let marks = Segments::load(project);
    let (seen, total, per, refs) = marks.counts();
    let missing: Vec<&String> = marks.videos.keys().filter(|v| !all.contains(v)).collect();
    let mut text = format!(
        "{} · {} revistos · {}",
        store::plural(all.len(), "vídeo", "vídeos"),
        seen,
        store::plural(total, "trecho", "trechos")
    );
    if !per.is_empty() {
        let parts: Vec<String> = per.iter().map(|(c, n)| format!("{c}: {n}")).collect();
        text.push_str(&format!("\nPor classe: {}", parts.join(", ")));
    }
    if refs > 0 {
        text.push_str(&format!("\n{} (a comparação pelo DTW, sem treino)", store::plural(refs, "referência", "referências")));
    }
    if !missing.is_empty() {
        text.push_str(&format!("\nTrechos de vídeos que não estão mais na pasta: {}", missing.len()));
    }
    if total == 0 {
        text.push_str("\nMarque o começo e o fim de cada movimento na aba Trechos para treinar.");
        return (false, text);
    }
    (true, text)
}

/// A fonte dos pontos do job (`job["pose"]`): o ViTPose ou o ONNX do projeto de pontos-chave.
pub fn pose_job(project: &Project) -> Result<Value, String> {
    let source = project.train.advanced.motion_pose.as_str();
    if source != "project" {
        return Ok(json!({ "source": source }));
    }
    let id = project.motion.pose_project.trim();
    if id.is_empty() {
        return Err("Escolha na aba Trechos o projeto de pontos-chave que dá os pontos do corpo.".into());
    }
    let other = store::list().into_iter().find(|p| p.id == id).ok_or("O projeto de pontos-chave escolhido não existe mais.")?;
    if other.task != Task::Keypoints {
        return Err(format!("{} não é de pontos-chave.", other.name));
    }
    let onnx = other.trained_onnx().ok_or_else(|| format!("{} ainda não tem um modelo treinado.", other.name))?;
    Ok(json!({ "source": "project", "onnx": onnx, "threshold": 0.5 }))
}

/// Os projetos de pontos-chave treinados (a fonte "projeto").
pub fn pose_projects() -> Vec<Project> {
    let mut list: Vec<Project> = store::list().into_iter().filter(|p| p.task == Task::Keypoints && p.trained_onnx().is_some()).collect();
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

/// O cache dos pontos do corpo (um arquivo por vídeo e fonte), no projeto.
pub fn pose_cache(project: &Project) -> PathBuf {
    project.dir().join("pose_cache")
}
