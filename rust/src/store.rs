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
/// ao lado do executável (quem quiser deixar os arquivos prontos; a release não traz) ou a do
/// repositório (o app compilado pela IDE). O modelo que não estiver lá é baixado (`weights.py`).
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

/// Os projetos de antes das cópias prontas passam a ter as cópias no lugar da variação padrão.
pub fn convert_old_projects() {
    for mut project in list() {
        if project.convert_default_augment() {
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

/// "23,4 ms" (com uma casa abaixo de 100 ms).
pub fn ms_text(ms: f64) -> String {
    decimal(ms, if ms < 100.0 { 1 } else { 0 }) + " ms"
}

/// "1 cópia", "3 cópias".
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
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
    /// O desempenho automático: o lote, os processos e onde as imagens ficam saem do que a
    /// máquina tem livre (`trainer/lerdo_trainer/perf.py`). Desligado, valem os campos abaixo.
    pub auto: bool,
    /// Os processos que leem as imagens (0: automático).
    pub workers: u32,
    /// Onde as imagens ficam no treino de classificação: `auto`, `gpu`, `ram` ou `disk`.
    pub cache: String,
    /// O lado da imagem no modelo, em pixels (0: o do modelo; veja [`IMAGE_SIZES`]).
    pub image_size: u32,
    /// Para depois de tantas épocas sem melhora (0: não para).
    pub patience: u32,
    /// Valida a cada tantas épocas.
    pub validate_every: u32,
    /// Os cálculos em 32 bits, e não em 16.
    pub full_precision: bool,
    /// Detecção: os lotes somados antes de cada ajuste.
    pub accumulate: u32,
    /// Detecção: menos memória da GPU, mais lento.
    pub save_memory: bool,
    /// Só nos projetos de antes das cópias prontas: a antiga variação padrão do treino, que o
    /// [`Project::convert_default_augment`] troca por cópias (faltando no arquivo, estava ligada).
    pub default_augment: bool,
}

/// Onde as imagens do treino ficam, na ordem do ComboBox.
pub const CACHES: &[&str] = &["auto", "gpu", "ram", "disk"];

/// Os tamanhos da imagem no modelo, na ordem do ComboBox (0: o do modelo). O RF-DETR pede múltiplos de 32.
pub const IMAGE_SIZES: &[u32] = &[0, 160, 192, 224, 256, 288, 320, 384, 448, 512, 576, 640, 704, 768];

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
                auto: true,
                workers: 0,
                cache: "auto".into(),
                image_size: 0,
                patience: 0,
                validate_every: 1,
                full_precision: false,
                accumulate: 4,
                save_memory: false,
                default_augment: false,
            },
            Task::Detection => Self {
                model: "medium".into(),
                epochs: 50,
                batch_size: 4,
                lr: 1e-4,
                device: "auto".into(),
                auto: true,
                workers: 0,
                cache: "auto".into(),
                image_size: 0,
                patience: 0,
                validate_every: 1,
                full_precision: false,
                accumulate: 4,
                save_memory: false,
                default_augment: false,
            },
        }
    }
}

impl Default for TrainSettings {
    fn default() -> Self {
        Self { default_augment: true, ..Self::defaults(Task::Classification) }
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

/// Uma receita da aba Cópias: os filtros que geram uma cópia de cada imagem de treino, com os
/// efeitos somados (quem aplica é o `trainer/lerdo_trainer/augment.py`, no treino, no teste e
/// na prévia). O valor neutro desliga o filtro.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Recipe {
    /// O recorte: o menor e o maior tamanho que sobra de cada lado, em % (100 nos dois desliga).
    pub crop_min: f64,
    pub crop_max: f64,
    /// De onde sai o pedaço (veja [`CROP_ANCHORS`]).
    pub crop_anchor: String,
    /// `livre` sorteia a largura e a altura separadas; `manter` usa a mesma fração nas duas.
    pub crop_aspect: String,
    /// Em graus, no sentido anti-horário: o quadro cresce para a imagem caber inteira.
    pub rotate: f64,
    /// A cor dos cantos que sobram do giro, em `#RRGGBB`.
    pub fill: String,
    /// O espelho: `none`, `h`, `v` ou `hv` (veja [`FLIPS`]).
    pub flip: String,
    /// Em %, de -100 a +100.
    pub brightness: f64,
    pub contrast: f64,
    pub saturation: f64,
    /// Em graus, de -180 a 180.
    pub hue: f64,
    /// 1 é neutro; acima de 1 clareia os tons médios.
    pub gamma: f64,
    pub gray: bool,
    /// O raio do desfoque, em pixels.
    pub blur: f64,
    /// A nitidez, em %.
    pub sharpen: f64,
    /// O ruído, em % de 255.
    pub noise: f64,
    /// A qualidade de uma compressão JPEG (0 desliga).
    pub jpeg: u32,
    /// O menor e o maior tamanho da imagem dentro do quadro, em % (100 nos dois desliga).
    pub size_min: f64,
    pub size_max: f64,
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            crop_min: 100.0,
            crop_max: 100.0,
            crop_anchor: "aleatorio".into(),
            crop_aspect: "livre".into(),
            rotate: 0.0,
            fill: "#000000".into(),
            flip: "none".into(),
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            hue: 0.0,
            gamma: 1.0,
            gray: false,
            blur: 0.0,
            sharpen: 0.0,
            noise: 0.0,
            jpeg: 0,
            size_min: 100.0,
            size_max: 100.0,
        }
    }
}

/// O espelho: o valor gravado e o texto da tela.
pub const FLIPS: &[(&str, &str)] = &[("none", "Não"), ("h", "Horizontal"), ("v", "Vertical"), ("hv", "Os dois")];

/// De onde sai o pedaço do recorte: o valor gravado e o texto da tela.
pub const CROP_ANCHORS: &[(&str, &str)] = &[
    ("aleatorio", "Aleatório"),
    ("centro", "Centro"),
    ("topo", "Topo"),
    ("base", "Base"),
    ("esquerda", "Esquerda"),
    ("direita", "Direita"),
];

fn num_text(value: f64) -> String {
    format!("{}", (value * 1000.0).round() / 1000.0).replace('.', ",")
}

/// De 10 a 100%, com o menor antes do maior; `None` se os dois são 100.
fn percent_range(a: f64, b: f64) -> Option<(f64, f64)> {
    let (a, b) = (a.clamp(10.0, 100.0), b.clamp(10.0, 100.0));
    (a.min(b) < 100.0).then(|| (a.min(b), a.max(b)))
}

/// "60%" ou "60–100%".
fn range_text((low, high): (f64, f64)) -> String {
    if low == high { format!("{}%", num_text(low)) } else { format!("{}–{}%", num_text(low), num_text(high)) }
}

fn signed_text(value: f64, unit: &str) -> String {
    format!("{}{}{unit}", if value > 0.0 { "+" } else { "" }, num_text(value))
}

impl Recipe {
    /// O giro entre 0 e 360.
    fn angle(&self) -> f64 {
        self.rotate.rem_euclid(360.0)
    }

    /// A receita muda alguma coisa (uma toda neutra só repetiria a imagem e fica fora do treino).
    pub fn is_active(&self) -> bool {
        // A cor dos cantos sozinha não muda nada (sem giro não há canto), nem o lugar do recorte.
        let neutral = Recipe::default();
        let rest = Recipe {
            rotate: self.angle(),
            fill: neutral.fill.clone(),
            crop_min: neutral.crop_min,
            crop_max: neutral.crop_max,
            crop_anchor: neutral.crop_anchor.clone(),
            crop_aspect: neutral.crop_aspect.clone(),
            size_min: neutral.size_min,
            size_max: neutral.size_max,
            ..self.clone()
        };
        self.crop().is_some() || self.size().is_some() || rest != neutral
    }

    /// O menor e o maior tamanho do recorte, em ordem; `None` sem recorte.
    fn crop(&self) -> Option<(f64, f64)> {
        percent_range(self.crop_min, self.crop_max)
    }

    /// O menor e o maior tamanho dentro do quadro, em ordem; `None` no tamanho inteiro.
    fn size(&self) -> Option<(f64, f64)> {
        percent_range(self.size_min, self.size_max)
    }

    /// O texto da receita ("45° · preto · preto e branco"), o mesmo do `label` do Python.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if let Some(range) = self.crop() {
            let anchor = CROP_ANCHORS.iter().find(|(key, _)| *key == self.crop_anchor).map_or("Aleatório", |(_, text)| *text);
            parts.push(format!("recorte {} · {}", range_text(range), anchor.to_lowercase()));
        }
        let angle = self.angle();
        if angle != 0.0 {
            if [90.0, 180.0, 270.0].contains(&angle) {
                parts.push(format!("{}°", num_text(angle)));
            } else {
                parts.push(format!("{}° · {}", num_text(angle), color_text(&self.fill)));
            }
        }
        match self.flip.as_str() {
            "h" => parts.push("espelho horizontal".into()),
            "v" => parts.push("espelho vertical".into()),
            "hv" => parts.push("espelho nos dois sentidos".into()),
            _ => {}
        }
        for (value, name) in [(self.brightness, "brilho"), (self.contrast, "contraste"), (self.saturation, "saturação")] {
            if value != 0.0 {
                parts.push(format!("{name} {}", signed_text(value, "%")));
            }
        }
        if self.hue != 0.0 {
            parts.push(format!("matiz {}", signed_text(self.hue, "°")));
        }
        if self.gamma != 1.0 {
            parts.push(format!("gama {}", num_text(self.gamma)));
        }
        if self.gray {
            parts.push("preto e branco".into());
        }
        if self.blur != 0.0 {
            parts.push(format!("desfoque {} px", num_text(self.blur)));
        }
        if self.sharpen != 0.0 {
            parts.push(format!("nitidez {}%", num_text(self.sharpen)));
        }
        if self.noise != 0.0 {
            parts.push(format!("ruído {}%", num_text(self.noise)));
        }
        if self.jpeg != 0 {
            parts.push(format!("JPEG {}", self.jpeg));
        }
        if let Some(range) = self.size() {
            parts.push(format!("tamanho {}", range_text(range)));
        }
        if parts.is_empty() { "sem filtro".into() } else { parts.join(" · ") }
    }
}

/// As cópias das imagens com filtros: cada receita gera uma cópia a mais de cada imagem de
/// treino (a validação fica com as imagens como são) e, se pedido, entra no teste.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Copies {
    /// Gerar as cópias no treino.
    pub enabled: bool,
    pub recipes: Vec<Recipe>,
}

impl Copies {
    /// As cópias de um projeto novo: o espelho e, na classificação, as cores para mais e para
    /// menos ou, na detecção, a imagem menor.
    pub fn defaults(task: Task) -> Self {
        let colors = |v: f64| Recipe { brightness: v, contrast: v, saturation: v, ..Recipe::default() };
        let mut recipes = vec![Recipe { flip: "h".into(), ..Recipe::default() }];
        match task {
            Task::Classification => recipes.extend([colors(20.0), colors(-20.0)]),
            Task::Detection => recipes.push(Recipe { size_min: 60.0, ..Recipe::default() }),
        }
        Self { enabled: true, recipes }
    }

    /// As receitas que mudam alguma coisa (as que o treino usa).
    pub fn active(&self) -> Vec<&Recipe> {
        self.recipes.iter().filter(|r| r.is_active()).collect()
    }
}

/// Os nomes de cor que a tela aceita (além do `#RRGGBB`).
pub const COLOR_NAMES: &[(&str, &str)] = &[
    ("preto", "#000000"),
    ("branco", "#FFFFFF"),
    ("cinza", "#808080"),
    ("vermelho", "#FF0000"),
    ("verde", "#00FF00"),
    ("azul", "#0000FF"),
    ("amarelo", "#FFFF00"),
];

/// "preto" ou "#FF8800" → a cor em `#RRGGBB`.
pub fn parse_color(text: &str) -> Result<String, String> {
    let lower = text.trim().to_lowercase();
    if let Some((_, hex)) = COLOR_NAMES.iter().find(|(name, _)| *name == lower) {
        return Ok((*hex).to_string());
    }
    let digits = lower.trim_start_matches('#');
    let full: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_string(),
        _ => String::new(),
    };
    if full.is_empty() || !full.chars().all(|c| c.is_ascii_hexdigit()) {
        let names: Vec<&str> = COLOR_NAMES.iter().map(|(n, _)| *n).collect();
        return Err(format!("Cor inválida: \"{}\" (use {} ou #RRGGBB).", text.trim(), names.join(", ")));
    }
    Ok(format!("#{}", full.to_uppercase()))
}

/// A cor como a tela mostra: pelo nome quando tem um.
pub fn color_text(hex: &str) -> String {
    COLOR_NAMES.iter().find(|(_, h)| h.eq_ignore_ascii_case(hex)).map_or_else(|| hex.to_uppercase(), |(n, _)| (*n).to_string())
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
    /// As cópias com filtros (treino e teste).
    pub copies: Copies,
    pub last_run: Option<LastRun>,
    /// A pasta onde o ONNX é salvo (vazio: a pasta `onnx` do projeto).
    pub onnx_dir: String,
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
            copies: Copies::defaults(task),
            last_run: None,
            onnx_dir: String::new(),
        }
    }

    /// Troca a antiga variação padrão pelas cópias prontas, se o projeto não tem cópias dele.
    /// `false`: já estava trocada.
    pub fn convert_default_augment(&mut self) -> bool {
        if !std::mem::take(&mut self.train.default_augment) {
            return false;
        }
        if self.copies.recipes.is_empty() {
            self.copies = Copies::defaults(self.task);
        }
        true
    }

    /// A pasta do ONNX: a escolhida ou a `onnx` do projeto.
    pub fn onnx_dir(&self) -> PathBuf {
        if self.onnx_dir.trim().is_empty() { self.dir().join("onnx") } else { PathBuf::from(self.onnx_dir.trim()) }
    }

    pub fn dir(&self) -> PathBuf {
        projects_dir().join(&self.id)
    }

    /// A pasta de um treino (`runs\<início>`).
    pub fn run_dir(&self, started: u64) -> PathBuf {
        self.dir().join("runs").join(started.to_string())
    }

    /// O ONNX do último treino concluído.
    pub fn trained_onnx(&self) -> Option<PathBuf> {
        let run = self.last_run.as_ref()?;
        let path = PathBuf::from(&run.onnx);
        (run.status == "done" && path.is_file()).then_some(path)
    }

    /// Onde o ONNX final fica (o `.json` com as classes e o pré-processamento vai ao lado).
    pub fn onnx_path(&self) -> PathBuf {
        self.onnx_dir().join(format!("{}.onnx", file_stem(&self.name)))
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
