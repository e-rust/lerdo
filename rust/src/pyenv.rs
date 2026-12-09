//! O ambiente de treino: um Python portátil (python-build-standalone) na pasta do app, com o
//! PyTorch da placa escolhida, o timm e o RF-DETR. Nada é instalado no sistema.
//!
//! As versões ficam fixas aqui: o Python com SHA-256 conferido, o PyTorch da AMD pelos
//! arquivos da versão (a página da AMD para Windows: ROCm 7.2.1, PyTorch 2.9.1, Python 3.12,
//! driver Adrenalin 26.2.2 ou mais novo), e as bibliotecas com versão exata.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::store;
use crate::worker::{self, Output};

const PYTHON_ASSET: &str = "cpython-3.12.16+20261124-x86_64-pc-windows-msvc-install_only.tar.gz";
const PYTHON_URL: &str = "https://github.com/astral-sh/python-build-standalone/releases/download/20261124/cpython-3.12.16%2B20261124-x86_64-pc-windows-msvc-install_only.tar.gz";
const PYTHON_SHA256: &str = "8152ff5b6c6c044ddbbaa3531dda59cb9ce5bd6cb670d4c9ac2e3ab91afa8778";

const ROCM_BASE: &str = "https://repo.radeon.com/rocm/windows/rocm-rel-7.2.1/";
const ROCM_SDK: &[&str] = &[
    "rocm_sdk_core-7.2.1-py3-none-win_amd64.whl",
    "rocm_sdk_devel-7.2.1-py3-none-win_amd64.whl",
    "rocm_sdk_libraries_custom-7.2.1-py3-none-win_amd64.whl",
    "rocm-7.2.1.tar.gz",
];
const ROCM_TORCH: &[&str] = &[
    "torch-2.9.1%2Brocm7.2.1-cp312-cp312-win_amd64.whl",
    "torchvision-0.24.1%2Brocm7.2.1-cp312-cp312-win_amd64.whl",
];
/// NVIDIA: o índice do PyTorch para CUDA 12.8 (não conferido nesta máquina, que é AMD).
const CUDA_INDEX: &str = "https://download.pytorch.org/whl/cu128";
const CPU_INDEX: &str = "https://download.pytorch.org/whl/cpu";
/// O `onnxscript` é o exportador de ONNX que o PyTorch 2.9 usa por padrão.
/// O transformers vem com o RF-DETR; fica preso porque as sugestões da aba Anotar (OWLv2,
/// Grounding DINO) usam as classes dele, que mudam entre as versões.
const LIBRARIES: &[&str] = &[
    "rfdetr[train,onnx]==1.12.1",
    "timm==1.0.31",
    "transformers==5.24.1",
    "onnxscript",
    "pyyaml",
    // As tabelas (docs/TABELAS.md): as versões testadas na etapa 1.
    "scikit-learn==1.9.1",
    "lightgbm==4.7.0",
    "xgboost==3.4.1",
    "pandas==3.1.2",
    "openpyxl==3.1.5",
    "skl2onnx==1.20.0",
    "onnxmltools==1.16.0",
    // A série no tempo: o Chronos-Bolt (Amazon, Apache 2.0) prevê sem treinar.
    "chronos-forecasting==3.0.0",
    "einops==0.8.2",
    // Os bancos além do SQLite: o DuckDB (um arquivo), o PostgreSQL e o MySQL (servidores).
    "duckdb==2.0.1",
    "psycopg[binary]==3.3.10",
    "pymysql==1.2.4",
];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Accel {
    Amd,
    Nvidia,
    #[default]
    Cpu,
}

impl Accel {
    /// Na ordem do ComboBox da tela do ambiente.
    pub const ALL: [Accel; 3] = [Accel::Amd, Accel::Nvidia, Accel::Cpu];

    pub fn index(self) -> i64 {
        Self::ALL.iter().position(|a| *a == self).unwrap_or(2) as i64
    }

    pub fn from_index(i: i64) -> Self {
        Self::ALL.get(i.max(0) as usize).copied().unwrap_or_default()
    }
}

/// O que ficou gravado da última preparação (`env.json`).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct EnvStatus {
    pub accel: Accel,
    pub ready: bool,
    pub python: String,
    pub torch: String,
    /// `gpu` ou `cpu`: onde o PyTorch vai treinar.
    pub device: String,
    pub gpu: String,
    /// `rocm` ou `cuda`.
    pub backend: String,
    pub gpu_error: String,
    pub checked: u64,
    /// As bibliotecas das tabelas (scikit-learn, LightGBM, XGBoost, pandas, skl2onnx...) estão
    /// instaladas. Quem preparou antes da 0.8 tem as imagens prontas e as tabelas não.
    pub tables: bool,
}

impl EnvStatus {
    /// A linha da barra de baixo da tela principal.
    pub fn describe(&self) -> String {
        if !self.ready {
            return "Ambiente de treino não preparado: clique em Ambiente.".into();
        }
        if self.device == "gpu" {
            format!("Pronto: {} ({}), PyTorch {}.", self.gpu, self.backend.to_uppercase(), self.torch)
        } else if self.gpu_error.is_empty() {
            format!("Pronto, só CPU (PyTorch {}).", self.torch)
        } else {
            format!("Pronto, mas a GPU falhou e o treino vai na CPU: {}", self.gpu_error)
        }
    }

    /// A descrição com o aviso das tabelas, para a tela do ambiente.
    pub fn describe_all(&self) -> String {
        let text = self.describe();
        if self.ready && !self.tables {
            format!("{text} As tabelas pedem o Preparar de novo.")
        } else {
            text
        }
    }
}

/// As chaves do evento `env` que precisam vir preenchidas para as tarefas de tabela.
const TABLE_PACKAGES: [&str; 7] = ["sklearn", "lightgbm", "xgboost", "pandas", "skl2onnx", "onnxmltools", "chronos"];

/// O ambiente pronto para as tabelas; senão, a mensagem para o usuário.
pub fn tables_ready() -> Result<(), String> {
    match status() {
        Some(s) if s.ready && s.tables => Ok(()),
        Some(s) if s.ready => {
            Err("As bibliotecas das tabelas ainda não estão no ambiente de treino: clique em Ambiente e em Preparar de novo.".into())
        }
        _ => Err("Ambiente de treino não preparado: clique em Ambiente.".into()),
    }
}

/// O andamento da preparação, para a tela.
pub enum Msg {
    Step(String),
    /// 0..1, a barra.
    Progress(f64),
    Line(String),
}

/// A pasta do ambiente de treino: `python` ao lado do executável, com o Python (`runtime`), o
/// worker (`trainer`), os pesos baixados (`cache`), os downloads e o `env.json`. Apagar o
/// app com a pasta leva o ambiente junto.
///
/// Se a pasta do executável não aceita gravar (o app em `Arquivos de Programas`), fica em
/// `<app>\python-env`; `LERDO_PYTHON` escolhe outra.
pub fn env_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(dir) = std::env::var_os("LERDO_PYTHON") {
            return PathBuf::from(dir);
        }
        let beside = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("python")));
        beside.filter(|dir| writable(dir)).unwrap_or_else(|| store::app_dir().join("python-env"))
    })
    .clone()
}

/// Dá para criar a pasta e gravar nela.
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".lerdo-write-test");
    let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// O Python portátil.
pub fn python_dir() -> PathBuf {
    env_dir().join("runtime")
}

pub fn python_exe() -> PathBuf {
    python_dir().join("python.exe")
}

fn status_path() -> PathBuf {
    env_dir().join("env.json")
}

/// O ambiente ficava em `%USERPROFILE%\.lerdo` (o Python em `python`, o resto ao lado): na
/// primeira abertura ele muda para a pasta nova, sem baixar de novo. Só muda de nome (no
/// mesmo disco); em outro disco fica onde está, e o Ambiente pede para preparar de novo.
pub fn migrate_old_env() -> Result<(), String> {
    let old = store::app_dir();
    let old_python = old.join("python");
    if python_exe().is_file() || !old_python.join("python.exe").is_file() || env_dir() == old_python {
        return Ok(());
    }
    std::fs::create_dir_all(env_dir()).map_err(|e| e.to_string())?;
    std::fs::rename(&old_python, python_dir()).map_err(|e| {
        format!(
            "O ambiente de treino de {} não pôde mudar para {} ({e}). Prepare o ambiente de novo, ou mova a pasta python para lá como runtime.",
            old.display(),
            env_dir().display()
        )
    })?;
    for name in ["env.json", "constraints.txt", "cache", "downloads", "trainer"] {
        let _ = std::fs::rename(old.join(name), env_dir().join(name));
    }
    Ok(())
}

pub fn status() -> Option<EnvStatus> {
    serde_json::from_str(&std::fs::read_to_string(status_path()).ok()?).ok()
}

fn save_status(status: &EnvStatus) -> Result<(), String> {
    let text = serde_json::to_string_pretty(status).map_err(|e| e.to_string())?;
    std::fs::write(status_path(), text).map_err(|e| format!("Não foi possível gravar o env.json: {e}"))
}

/// O Python do ambiente, isolado (`-I`: sem `PYTHONPATH` nem pacotes do usuário), sem buffer
/// (`-u`: o progresso chega na hora) e em UTF-8 (`-X utf8`: acentos no log).
pub fn python() -> Command {
    let mut cmd = Command::new(python_exe());
    cmd.args(["-I", "-u", "-X", "utf8"]);
    // Os pesos pré-treinados (Hugging Face, PyTorch) também na pasta do app, não em ~\.cache;
    // sem symlink no Windows, o Hugging Face copia e avisaria a cada download.
    let cache = env_dir().join("cache");
    cmd.env("HF_HOME", cache.join("huggingface"))
        .env("TORCH_HOME", cache.join("torch"))
        .env("HF_HUB_DISABLE_SYMLINKS_WARNING", "1");
    cmd
}

/// As placas de vídeo do Windows (para sugerir AMD, NVIDIA ou CPU).
pub fn detect_gpus() -> Vec<String> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", "(Get-CimInstance Win32_VideoController).Name"]);
    worker::hide_window(&mut cmd);
    let Ok(out) = cmd.output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout).lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

pub fn suggest(gpus: &[String]) -> Accel {
    let has = |word: &str| gpus.iter().any(|g| g.to_uppercase().contains(word));
    if has("NVIDIA") {
        Accel::Nvidia
    } else if has("AMD") || has("RADEON") {
        Accel::Amd
    } else {
        Accel::Cpu
    }
}

/// Roda um comando até o fim, repassando a saída; `stop` derruba o processo.
fn run(cmd: Command, report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<Vec<String>, String> {
    let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    let mut lines = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Output::Line(line)) => {
                report(Msg::Line(line.clone()));
                lines.push(line);
            }
            Ok(Output::Event(event)) => lines.push(event.to_string()),
            Ok(Output::Exit(Some(0))) => return Ok(lines),
            Ok(Output::Exit(code)) => {
                return Err(if stop.load(Ordering::Relaxed) {
                    "Interrompido.".into()
                } else {
                    format!("O comando terminou com erro (código {}).", code.map_or("?".into(), |c| c.to_string()))
                });
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if stop.load(Ordering::Relaxed) {
                    process.kill();
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Err("O processo sumiu.".into()),
        }
    }
}

fn pip_install(args: &[&str], report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<(), String> {
    let mut cmd = python();
    cmd.args(["-m", "pip", "install", "--disable-pip-version-check", "--no-input", "--progress-bar", "off"]);
    cmd.args(args);
    run(cmd, report, stop).map(|_| ())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Baixa conferindo o SHA-256 (o arquivo só fica com o nome final se bater).
fn download(url: &str, dest: &Path, sha256: &str, report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<(), String> {
    if let Ok(mut f) = std::fs::File::open(dest) {
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        while let Ok(n) = f.read(&mut buf) {
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        if hex(&hasher.finalize()) == sha256 {
            return Ok(());
        }
    }
    let response = ureq::get(url).call().map_err(|e| format!("Não foi possível baixar {url}: {e}"))?;
    let total: Option<u64> = response.header("Content-Length").and_then(|s| s.parse().ok());
    let mut reader = response.into_reader();
    let tmp = dest.with_extension("part");
    let mut file = std::fs::File::create(&tmp).map_err(|e| format!("Não foi possível gravar {}: {e}", tmp.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let (mut done, mut shown) = (0u64, 0u64);
    loop {
        if stop.load(Ordering::Relaxed) {
            drop(file);
            let _ = std::fs::remove_file(&tmp);
            return Err("Interrompido.".into());
        }
        let n = reader.read(&mut buf).map_err(|e| format!("O download caiu: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Não foi possível gravar: {e}"))?;
        hasher.update(&buf[..n]);
        done += n as u64;
        if done - shown >= 1 << 20 {
            shown = done;
            if let Some(total) = total.filter(|t| *t > 0) {
                report(Msg::Progress(0.12 * done as f64 / total as f64));
            }
        }
    }
    drop(file);
    let got = hex(&hasher.finalize());
    if got != sha256 {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("O arquivo baixado não confere (SHA-256 {got}). Tente de novo."));
    }
    std::fs::rename(&tmp, dest).map_err(|e| format!("Não foi possível gravar {}: {e}", dest.display()))
}

/// O Python portátil em `python\runtime` (pula se já é desta versão).
fn ensure_python(report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<(), String> {
    let marker = python_dir().join(".lerdo-python");
    // A marca do nome antigo do app (PaddLearn) vale: o Python instalado continua o mesmo.
    let old = python_dir().join(".paddlearn-python");
    if std::fs::read_to_string(&old).ok().as_deref() == Some(PYTHON_ASSET) && std::fs::rename(&old, &marker).is_err() {
        let _ = std::fs::write(&marker, PYTHON_ASSET);
    }
    if python_exe().is_file() && std::fs::read_to_string(&marker).ok().as_deref() == Some(PYTHON_ASSET) {
        report(Msg::Line(format!("Python já instalado ({PYTHON_ASSET}).")));
        return Ok(());
    }
    let downloads = env_dir().join("downloads");
    std::fs::create_dir_all(&downloads).map_err(|e| e.to_string())?;
    let archive = downloads.join(PYTHON_ASSET);
    report(Msg::Line(format!("Baixando {PYTHON_ASSET}...")));
    download(PYTHON_URL, &archive, PYTHON_SHA256, report, stop)?;

    report(Msg::Line("Abrindo o Python...".into()));
    let staging = env_dir().join("runtime.new");
    let _ = std::fs::remove_dir_all(&staging);
    let file = std::fs::File::open(&archive).map_err(|e| e.to_string())?;
    tar::Archive::new(flate2::read::GzDecoder::new(file))
        .unpack(&staging)
        .map_err(|e| format!("Não foi possível abrir o Python: {e}"))?;
    let root = if staging.join("python").join("python.exe").is_file() { staging.join("python") } else { staging.clone() };
    if !root.join("python.exe").is_file() {
        return Err("O pacote do Python não tem o python.exe onde se esperava.".into());
    }
    let _ = std::fs::remove_dir_all(python_dir());
    std::fs::rename(&root, python_dir()).map_err(|e| format!("Não foi possível instalar o Python: {e}"))?;
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::write(&marker, PYTHON_ASSET).map_err(|e| e.to_string())?;
    Ok(())
}

/// A versão do PyTorch das wheels da AMD ("2.9.1+rocm7.2.1"), tirada do nome do arquivo.
fn rocm_torch_version() -> String {
    ROCM_TORCH[0].trim_start_matches("torch-").split('-').next().unwrap_or_default().replace("%2B", "+")
}

/// O PyTorch e o torchvision já instalados ("2.9.1+rocm7.2.1"), se houver.
fn installed_torch(report: &dyn Fn(Msg), stop: &AtomicBool) -> Option<String> {
    let mut cmd = python();
    cmd.args(["-c", "import torch, torchvision; print(torch.__version__)"]);
    run(cmd, report, stop).ok()?.into_iter().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string())
}

fn install_torch(accel: Accel, report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<(), String> {
    match accel {
        Accel::Amd => {
            // As wheels vêm por endereço, e o pip baixa tudo de novo (uns GB) mesmo com a versão
            // instalada: o Preparar de novo (o das bibliotecas das tabelas) pula o PyTorch igual.
            let wanted = rocm_torch_version();
            if installed_torch(report, stop).is_some_and(|v| v == wanted) {
                report(Msg::Line(format!("PyTorch {wanted} já instalado.")));
                return Ok(());
            }
            let sdk: Vec<String> = ROCM_SDK.iter().map(|f| format!("{ROCM_BASE}{f}")).collect();
            let torch: Vec<String> = ROCM_TORCH.iter().map(|f| format!("{ROCM_BASE}{f}")).collect();
            let mut args = vec!["--no-cache-dir"];
            args.extend(sdk.iter().map(String::as_str));
            pip_install(&args, report, stop)?;
            report(Msg::Progress(0.4));
            let mut args = vec!["--no-cache-dir"];
            args.extend(torch.iter().map(String::as_str));
            pip_install(&args, report, stop)
        }
        Accel::Nvidia => pip_install(&["torch", "torchvision", "--index-url", CUDA_INDEX], report, stop),
        Accel::Cpu => pip_install(&["torch", "torchvision", "--index-url", CPU_INDEX], report, stop),
    }
}

/// Prepara tudo e confere: Python, PyTorch, bibliotecas, o worker e a GPU.
pub fn prepare(accel: Accel, report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<EnvStatus, String> {
    std::fs::create_dir_all(env_dir()).map_err(|e| e.to_string())?;

    report(Msg::Step("Instalando o Python portátil".into()));
    ensure_python(report, stop)?;
    let mut pip = python();
    pip.args(["-m", "pip", "--version"]);
    if run(pip, report, stop).is_err() {
        let mut ensure = python();
        ensure.args(["-m", "ensurepip", "--upgrade"]);
        run(ensure, report, stop)?;
    }
    crate::trainer::install()?;
    report(Msg::Progress(0.15));

    report(Msg::Step("Instalando o PyTorch (o download é grande)".into()));
    install_torch(accel, report, stop)?;
    report(Msg::Progress(0.7));

    // O resto não pode trocar o PyTorch da placa por outro do PyPI.
    report(Msg::Step("Instalando o timm, o RF-DETR e as bibliotecas das tabelas".into()));
    let mut versions = python();
    versions.args(["-c", "import torch, torchvision; print(torch.__version__); print(torchvision.__version__)"]);
    let lines = run(versions, report, stop)?;
    let [torch, vision] = [lines.first(), lines.get(1)].map(|l| l.cloned().unwrap_or_default());
    let constraints = env_dir().join("constraints.txt");
    std::fs::write(&constraints, format!("torch=={torch}\ntorchvision=={vision}\n")).map_err(|e| e.to_string())?;
    let constraints = constraints.display().to_string();
    let mut args = vec!["-c", constraints.as_str()];
    args.extend(LIBRARIES);
    pip_install(&args, report, stop)?;
    report(Msg::Progress(0.95));

    report(Msg::Step("Conferindo a GPU".into()));
    let status = check(accel, report, stop)?;
    report(Msg::Progress(1.0));
    Ok(status)
}

/// Roda o `env` do worker e grava o resultado.
pub fn check(accel: Accel, report: &dyn Fn(Msg), stop: &AtomicBool) -> Result<EnvStatus, String> {
    crate::trainer::install()?;
    let mut cmd = python();
    cmd.args(["-m", crate::trainer::PACKAGE, "env"]);
    let lines = run(cmd, report, stop)?;
    let event = lines
        .iter()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|v| v.get("type").and_then(|t| t.as_str()) == Some("env"))
        .ok_or("O worker não respondeu ao teste do ambiente.")?;
    let text = |k: &str| event.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let status = EnvStatus {
        accel,
        ready: !text("torch").is_empty() && !text("timm").is_empty() && !text("rfdetr").is_empty(),
        python: text("python"),
        torch: text("torch"),
        device: text("device"),
        gpu: text("gpu"),
        backend: text("backend"),
        gpu_error: text("gpu_error"),
        checked: store::now(),
        tables: TABLE_PACKAGES.iter().all(|k| !text(*k).is_empty()),
    };
    save_status(&status)?;
    Ok(status)
}
