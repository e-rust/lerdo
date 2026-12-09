//! As chaves de acesso que o usuário grava na página Datasets prontos: o token do Hugging Face
//! (os datasets e os modelos fechados, como o SAM 3), a chave da API do Roboflow e a do Kaggle.
//!
//! Ficam só neste computador. O token do Hugging Face vai para `HF_HOME/token` (o lugar que a
//! biblioteca do Hugging Face lê sozinha no Python do ambiente); o Roboflow e o Kaggle, em
//! `%USERPROFILE%\.lerdo\keys\`. Também valem as variáveis de ambiente de sempre (`HF_TOKEN`,
//! `ROBOFLOW_API_KEY`, `KAGGLE_API_TOKEN`, `KAGGLE_USERNAME` + `KAGGLE_KEY`) e o
//! `%USERPROFILE%\.kaggle\kaggle.json` (ou `access_token`) do Kaggle.

use std::path::PathBuf;

/// O `HF_HOME` do ambiente de treino (o mesmo que o `pyenv::python` passa ao Python).
pub fn hf_home() -> PathBuf {
    crate::pyenv::env_dir().join("cache").join("huggingface")
}

fn keys_dir() -> PathBuf {
    crate::store::app_dir().join("keys")
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

fn read(path: PathBuf) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Grava (ou apaga, com o texto vazio) o arquivo de uma chave.
fn write(path: PathBuf, value: &str) -> Result<(), String> {
    let value = value.trim();
    if value.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Não foi possível apagar {}: {e}", path.display())),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    }
    std::fs::write(&path, value).map_err(|e| format!("Não foi possível gravar {}: {e}", path.display()))
}

/// O token do Hugging Face: o `HF_TOKEN`, o gravado pelo Lerdo ou o do `hf auth login`.
pub fn hf_token() -> Option<String> {
    env("HF_TOKEN").or_else(|| read(hf_home().join("token"))).or_else(|| home().and_then(|h| read(h.join(".cache").join("huggingface").join("token"))))
}

pub fn set_hf_token(token: &str) -> Result<(), String> {
    let token = token.trim();
    if !token.is_empty() && !token.starts_with("hf_") {
        return Err("O token do Hugging Face começa com hf_ (crie em huggingface.co → Settings → Access Tokens).".into());
    }
    write(hf_home().join("token"), token)
}

/// A chave da API do Roboflow.
pub fn roboflow_key() -> Option<String> {
    env("ROBOFLOW_API_KEY").or_else(|| read(keys_dir().join("roboflow.txt")))
}

pub fn set_roboflow_key(key: &str) -> Result<(), String> {
    if key.trim().contains(char::is_whitespace) {
        return Err("A chave do Roboflow não tem espaços: cole só a chave.".into());
    }
    write(keys_dir().join("roboflow.txt"), key)
}

/// A chave de um banco nas senhas gravadas: o tipo, o usuário, o servidor, a porta e o banco
/// (sem a senha que o endereço tiver): `postgres://ana@db.local:5432/vendas`.
pub fn db_key(url: &str) -> Option<String> {
    let kind = crate::store::server_kind(url)?;
    let (_, rest) = url.trim().split_once("://")?;
    let (auth, place) = match rest.rsplit_once('@') {
        Some((a, p)) => (a, p),
        None => ("", rest),
    };
    let user = auth.split(':').next().unwrap_or_default();
    let (hostport, database) = place.split_once('/').unwrap_or((place, ""));
    let database = database.split(['?', '#']).next().unwrap_or_default();
    let default_port = if kind == "postgres" { "5432" } else { "3306" };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() => (h, p),
        _ => (hostport, default_port),
    };
    Some(format!("{kind}://{user}@{}:{port}/{database}", host.to_ascii_lowercase()))
}

fn db_passwords() -> serde_json::Map<String, serde_json::Value> {
    read(keys_dir().join("bancos.json"))
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

/// A senha gravada de um banco (PostgreSQL, MySQL), pelo endereço.
pub fn db_password(url: &str) -> Option<String> {
    let key = db_key(url)?;
    db_passwords().get(&key).and_then(|v| v.as_str()).map(str::to_string).filter(|p| !p.is_empty())
}

/// Grava (ou apaga, com o texto vazio) a senha de um banco. Fica em `%USERPROFILE%\.lerdo\keys\`,
/// como as outras chaves; o projeto guarda só o endereço.
pub fn set_db_password(url: &str, password: &str) -> Result<(), String> {
    let key = db_key(url).ok_or("A senha vale para um endereço de banco (postgresql://... ou mysql://...).")?;
    let mut all = db_passwords();
    if password.is_empty() {
        all.remove(&key);
    } else {
        all.insert(key, password.into());
    }
    let path = keys_dir().join("bancos.json");
    if all.is_empty() {
        return write(path, "");
    }
    write(path, &serde_json::to_string_pretty(&serde_json::Value::Object(all)).map_err(|e| e.to_string())?)
}

/// Como entrar no Kaggle: o token novo (`KGAT_...`, Bearer) ou o usuário e a chave (Basic).
#[derive(Clone, Debug, PartialEq)]
pub enum Kaggle {
    Token(String),
    Basic { user: String, key: String },
}

impl Kaggle {
    /// O cabeçalho `Authorization`.
    pub fn header(&self) -> String {
        match self {
            Kaggle::Token(t) => format!("Bearer {t}"),
            Kaggle::Basic { user, key } => format!("Basic {}", base64(format!("{user}:{key}").as_bytes())),
        }
    }

    /// O texto que o usuário escreve (`usuario:chave` ou o token) → a forma de entrar.
    pub fn parse(text: &str) -> Option<Kaggle> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        // O kaggle.json colado inteiro também vale.
        if text.starts_with('{') {
            let v: serde_json::Value = serde_json::from_str(text).ok()?;
            let user = v.get("username")?.as_str()?.trim().to_string();
            let key = v.get("key")?.as_str()?.trim().to_string();
            return Some(Kaggle::Basic { user, key });
        }
        match text.split_once(':') {
            Some((user, key)) if !user.trim().is_empty() && !key.trim().is_empty() => {
                Some(Kaggle::Basic { user: user.trim().to_string(), key: key.trim().to_string() })
            }
            _ => Some(Kaggle::Token(text.to_string())),
        }
    }
}

/// O acesso ao Kaggle, pela ordem: o ambiente, o gravado pelo Lerdo e os arquivos do Kaggle.
pub fn kaggle() -> Option<Kaggle> {
    if let Some(t) = env("KAGGLE_API_TOKEN") {
        return Some(Kaggle::Token(t));
    }
    if let (Some(user), Some(key)) = (env("KAGGLE_USERNAME"), env("KAGGLE_KEY")) {
        return Some(Kaggle::Basic { user, key });
    }
    if let Some(k) = read(keys_dir().join("kaggle.txt")).and_then(|t| Kaggle::parse(&t)) {
        return Some(k);
    }
    let dir = home()?.join(".kaggle");
    read(dir.join("access_token")).map(Kaggle::Token).or_else(|| read(dir.join("kaggle.json")).and_then(|t| Kaggle::parse(&t)))
}

pub fn set_kaggle(text: &str) -> Result<(), String> {
    if !text.trim().is_empty() && Kaggle::parse(text).is_none() {
        return Err("Escreva usuario:chave (do kaggle.json) ou o token KGAT_...".into());
    }
    write(keys_dir().join("kaggle.txt"), text)
}

/// Quais chaves há, para a tela (sem mostrar as chaves).
pub fn status() -> String {
    let mark = |ok: bool| if ok { "✓" } else { "—" };
    format!(
        "{} Hugging Face{}\n{} Roboflow{}\n{} Kaggle{}",
        mark(hf_token().is_some()),
        if hf_token().is_some() { " (datasets e modelos fechados liberados na sua conta)" } else { " (sem token: só os abertos)" },
        mark(roboflow_key().is_some()),
        if roboflow_key().is_some() { " (a busca inclui o Roboflow Universe)" } else { "" },
        mark(kaggle().is_some()),
        if kaggle().is_some() { " (a busca inclui o Kaggle)" } else { "" },
    )
}

/// Base64 padrão (o `Basic` do Kaggle).
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}
