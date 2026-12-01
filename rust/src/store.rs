//! Os projetos de treino no disco: um `project.json` por pasta, em
//! `%USERPROFILE%\.lerdo\projects\<id>` (`LERDO_HOME` troca a pasta base). Na pasta do
//! projeto ficam também os treinos (`runs\`) e o ONNX final (`onnx\`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// A pasta de dados do app (projetos, Python, ambiente).
///
/// Fora do `AppData` de propósito, como o Aylis faz com o `%USERPROFILE%\.aylis`: um app aberto
/// por um pacote MSIX (o Claude Desktop, a IDE aberta pelo MCP) grava o `AppData` numa cópia
/// privada do pacote, e os GB do ambiente Python ficariam lá, invisíveis para o app aberto
/// normalmente.
pub fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LERDO_HOME") {
        return PathBuf::from(dir);
    }
    home().join(".lerdo")
}

/// A pasta dos pesos base (os pré-treinados de onde o treino parte), se existir: a `models/base`
/// ao lado do executável (o app publicado) ou a do repositório (o app compilado pela IDE). O
/// treino usa o arquivo dela no lugar de baixar; o modelo que não estiver lá é baixado como antes.
pub fn base_models_dir() -> Option<PathBuf> {
    let beside_exe = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("models").join("base")));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(|root| root.join("models").join("base"));
    beside_exe.into_iter().chain(repo).find(|dir| dir.is_dir())
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Ao abrir o app nada está treinando: um treino ainda marcado `running` foi cortado (o app
/// fechou ou caiu no meio) e passa a `stopped`.
pub fn close_interrupted_runs() {
    for mut project in list() {
        if let Some(run) = project.last_run.as_mut().filter(|r| r.status == "running") {
            run.status = "stopped".into();
            let _ = project.save();
        }
    }
}

/// O app se chamava PaddLearn e guardava tudo em `.paddlearn`. Na primeira abertura com o nome
/// novo, a pasta muda de nome (o ambiente Python, de alguns GB, vai junto, sem baixar de novo)
/// e os caminhos gravados nos projetos acompanham.
pub fn migrate_old_home() -> Result<(), String> {
    if std::env::var_os("LERDO_HOME").is_some() {
        return Ok(());
    }
    let (old, new) = (home().join(".paddlearn"), app_dir());
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    std::fs::rename(&old, &new)
        .map_err(|e| format!("Não foi possível mudar {} para {}: {e}", old.display(), new.display()))?;
    let (old_text, new_text) = (old.display().to_string(), new.display().to_string());
    for mut project in list() {
        let Some(run) = project.last_run.as_mut() else { continue };
        if run.onnx.starts_with(&old_text) {
            run.onnx = run.onnx.replacen(&old_text, &new_text, 1);
            project.save()?;
        }
    }
    Ok(())
}

pub fn projects_dir() -> PathBuf {
    app_dir().join("projects")
}

/// Segundos desde 1970 (a data de criação e de cada treino).
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// "agora", "há 5 min", "há 3 h", "há 2 dias": sem fuso horário nem calendário.
pub fn ago(secs: u64) -> String {
    let d = now().saturating_sub(secs);
    match d {
        0..60 => "agora".into(),
        60..3600 => format!("há {} min", d / 60),
        3600..86_400 => format!("há {} h", d / 3600),
        _ => format!("há {} dias", d / 86_400),
    }
}

/// Número com vírgula decimal, como se lê no Brasil.
pub fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    #[default]
    Classification,
    Detection,
}

impl Task {
    pub fn label(self) -> &'static str {
        match self {
            Task::Classification => "Classificação",
            Task::Detection => "Detecção",
        }
    }

    /// O nome da tarefa no job do worker Python.
    pub fn key(self) -> &'static str {
        match self {
            Task::Classification => "classification",
            Task::Detection => "detection",
        }
    }
}

/// O formato dos retângulos na detecção.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum AnnFormat {
    #[default]
    Yolo,
    Coco,
}

/// De onde vêm os dados. Na classificação só `dir`; na detecção, o resto.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct DataSource {
    /// Classificação: a pasta com uma subpasta por categoria.
    pub dir: String,
    pub format: AnnFormat,
    /// Detecção: a pasta das imagens.
    pub images: String,
    /// YOLO: a pasta dos `.txt` (vazio: procura junto das imagens ou em `labels`).
    pub labels: String,
    /// COCO: o arquivo `.json`.
    pub annotations: String,
    /// YOLO: o arquivo com os nomes das classes (vazio: procura sozinho).
    pub classes: String,
}

/// Um modelo que dá para escolher na tela.
pub struct ModelChoice {
    /// O nome no timm (classificação) ou o tamanho do RF-DETR (detecção).
    pub key: &'static str,
    pub label: &'static str,
}

/// Classificação: modelos do timm com pesos pré-treinados (veja a licença de cada um no README).
pub const CLASSIFICATION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "mobilenetv4_conv_small.e2400_r224_in1k", label: "MobileNetV4 Small (rápido)" },
    ModelChoice { key: "efficientnet_b0.ra_in1k", label: "EfficientNet-B0 (equilibrado)" },
    ModelChoice { key: "convnext_tiny.in12k_ft_in1k", label: "ConvNeXt Tiny (mais preciso)" },
];

/// Detecção: só os tamanhos do RF-DETR com licença Apache 2.0.
pub const DETECTION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "nano", label: "RF-DETR Nano (rápido)" },
    ModelChoice { key: "small", label: "RF-DETR Small" },
    ModelChoice { key: "medium", label: "RF-DETR Medium (equilibrado)" },
    ModelChoice { key: "large", label: "RF-DETR Large (mais preciso)" },
];

pub fn models(task: Task) -> &'static [ModelChoice] {
    match task {
        Task::Classification => CLASSIFICATION_MODELS,
        Task::Detection => DETECTION_MODELS,
    }
}

/// Os dispositivos da tela, na ordem do ComboBox.
pub const DEVICES: &[&str] = &["auto", "gpu", "cpu"];

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct TrainSettings {
    pub model: String,
    pub epochs: u32,
    pub batch_size: u32,
    pub lr: f64,
    /// `auto`, `gpu` ou `cpu`.
    pub device: String,
}

impl TrainSettings {
    /// Valores de partida que funcionam na maioria dos dados.
    pub fn defaults(task: Task) -> Self {
        match task {
            Task::Classification => Self {
                model: CLASSIFICATION_MODELS[1].key.into(),
                epochs: 30,
                batch_size: 32,
                lr: 5e-4,
                device: "auto".into(),
            },
            Task::Detection => Self {
                model: "medium".into(),
                epochs: 50,
                batch_size: 4,
                lr: 1e-4,
                device: "auto".into(),
            },
        }
    }
}

impl Default for TrainSettings {
    fn default() -> Self {
        Self::defaults(Task::Classification)
    }
}

/// O último treino, para a lista e para reabrir o projeto.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct LastRun {
    pub started: u64,
    /// `running`, `done`, `failed` ou `stopped`.
    pub status: String,
    pub onnx: String,
    /// A métrica final em texto ("acurácia 93,2%").
    pub summary: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub task: Task,
    pub created: u64,
    pub data: DataSource,
    pub train: TrainSettings,
    pub last_run: Option<LastRun>,
}

impl Project {
    pub fn new(name: String, task: Task, data: DataSource) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        Self {
            id: format!("{nanos:x}"),
            name,
            task,
            created: now(),
            data,
            train: TrainSettings::defaults(task),
            last_run: None,
        }
    }

    pub fn dir(&self) -> PathBuf {
        projects_dir().join(&self.id)
    }

    /// Onde o ONNX final fica (o `.json` com as classes e o pré-processamento vai ao lado).
    pub fn onnx_path(&self) -> PathBuf {
        self.dir().join("onnx").join(format!("{}.onnx", file_stem(&self.name)))
    }

    /// Grava por um arquivo temporário e troca: um desligamento no meio não estraga o projeto.
    pub fn save(&self) -> Result<(), String> {
        let dir = self.dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = dir.join("project.json.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("Não foi possível gravar o projeto: {e}"))?;
        std::fs::rename(&tmp, dir.join("project.json")).map_err(|e| format!("Não foi possível gravar o projeto: {e}"))
    }

    /// A linha de detalhe da lista de projetos.
    pub fn detail(&self) -> String {
        let run = match &self.last_run {
            None => "nunca treinado".to_string(),
            Some(r) => {
                let when = ago(r.started);
                match r.status.as_str() {
                    "done" if r.summary.is_empty() => format!("treinado {when}"),
                    "done" => format!("treinado {when}, {}", r.summary),
                    "failed" => format!("o treino {when} falhou"),
                    "stopped" => format!("treino parado {when}"),
                    _ => format!("treino começado {when}"),
                }
            }
        };
        format!("{} · {run}", self.task.label())
    }
}

/// Os projetos, do mais novo para o mais velho (os que não abrem ficam de fora).
pub fn list() -> Vec<Project> {
    let Ok(entries) = std::fs::read_dir(projects_dir()) else { return Vec::new() };
    let mut projects: Vec<Project> = entries
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("project.json")).ok())
        .filter_map(|text| serde_json::from_str::<Project>(&text).ok())
        .collect();
    projects.sort_by(|a, b| b.created.cmp(&a.created));
    projects
}

/// Apaga a pasta do projeto (treinos e ONNX inclusive; os dados de origem não são tocados).
pub fn delete(project: &Project) -> Result<(), String> {
    if project.id.is_empty() || project.id.contains(['/', '\\', '.']) {
        return Err("Projeto inválido.".into());
    }
    std::fs::remove_dir_all(project.dir()).map_err(|e| format!("Não foi possível apagar o projeto: {e}"))
}

/// Um nome de arquivo a partir do nome do projeto (só letras, números, `-` e `_`).
pub fn file_stem(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let stem = stem.trim_matches('_').to_string();
    if stem.is_empty() { "modelo".into() } else { stem }
}
