//! A prévia de um dataset na página Datasets prontos: algumas imagens de amostra, baixadas para
//! um cache e mostradas inteiras (sem cortar) na ficha.
//!
//! De onde vêm:
//! - Hugging Face: o visualizador do próprio site (`first-rows`: as primeiras 100 linhas, com o
//!   endereço de cada imagem); quando ele não serve o dataset, as primeiras imagens dos arquivos;
//! - Roboflow: a imagem que a busca devolve, se houver (`Dataset::preview`);
//! - as bases conhecidas e o Kaggle não têm: a ficha manda ver a página.
//!
//! A rede: rode fora da thread da tela.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;

use crate::datasets::{Dataset, encode};

/// Quantas imagens a ficha mostra.
pub const COUNT: usize = 6;
/// O maior arquivo de uma amostra (uma imagem enorme não trava a ficha).
const MAX_BYTES: u64 = 12 * 1024 * 1024;
const VIEWER: &str = "https://datasets-server.huggingface.co";
const HUB: &str = "https://huggingface.co";
const IMAGE_EXT: &[&str] = &["jpg", "jpeg", "png", "bmp", "webp", "gif"];

/// O texto quando não há prévia (as bases conhecidas, o Kaggle).
pub fn unavailable(dataset: &Dataset) -> Option<&'static str> {
    if !dataset.preview.is_empty() || dataset.source == "Hugging Face" {
        return None;
    }
    Some("Sem prévia aqui: veja as imagens na página do dataset.")
}

/// As imagens de amostra, já no disco (o cache), na ordem: no máximo [`COUNT`].
pub fn fetch(dataset: &Dataset) -> Result<Vec<PathBuf>, String> {
    let urls = urls(dataset)?;
    if urls.is_empty() {
        return Err("O dataset não tem imagens de amostra.".into());
    }
    let dir = crate::store::app_dir().join("cache").join("previews");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    let mut files = Vec::new();
    let mut last_error = String::new();
    for url in urls.iter().take(COUNT) {
        match download(url, &dir, &dataset.id) {
            Ok(path) => files.push(path),
            Err(e) => last_error = e,
        }
    }
    if files.is_empty() {
        return Err(format!("Não foi possível baixar a prévia: {last_error}"));
    }
    Ok(files)
}

/// Os endereços das amostras.
pub fn urls(dataset: &Dataset) -> Result<Vec<String>, String> {
    if !dataset.preview.is_empty() {
        return Ok(dataset.preview.clone());
    }
    if dataset.source != "Hugging Face" {
        return Err(unavailable(dataset).unwrap_or_default().to_string());
    }
    match viewer_urls(&dataset.id) {
        Ok(list) if !list.is_empty() => Ok(list),
        // O visualizador não serve todo dataset (os com script, os grandes demais): os arquivos.
        _ => file_urls(&dataset.id),
    }
}

fn get_json(url: &str) -> Result<Value, String> {
    let mut request = ureq::get(url).timeout(Duration::from_secs(20)).set("User-Agent", "lerdo-preview");
    if let Some(token) = hub_token(url) {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let response = request.call().map_err(|e| e.to_string())?;
    let text = response.into_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// O token só vai para o Hugging Face (os datasets com aceite de termos).
fn hub_token(url: &str) -> Option<String> {
    let host = url.split("://").nth(1)?.split(['/', '?']).next()?;
    (host == "huggingface.co" || host.ends_with(".huggingface.co")).then(crate::keys::hf_token).flatten()
}

/// Pelo visualizador: a primeira divisão, as primeiras linhas e a primeira coluna de imagem.
fn viewer_urls(id: &str) -> Result<Vec<String>, String> {
    let splits = get_json(&format!("{VIEWER}/splits?dataset={}", encode(id)))?;
    let first = splits.get("splits").and_then(Value::as_array).and_then(|l| l.first()).ok_or("sem divisões")?;
    let config = first.get("config").and_then(Value::as_str).unwrap_or("default");
    let split = first.get("split").and_then(Value::as_str).unwrap_or("train");
    let rows = get_json(&format!("{VIEWER}/first-rows?dataset={}&config={}&split={}", encode(id), encode(config), encode(split)))?;
    Ok(spread(&image_srcs(&rows), COUNT))
}

/// Os endereços das imagens das linhas do `first-rows` (a primeira coluna que tem imagem).
pub fn image_srcs(rows: &Value) -> Vec<String> {
    let column = rows
        .get("features")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|f| f.pointer("/type/_type").and_then(Value::as_str) == Some("Image"))
        .and_then(|f| f.get("name").and_then(Value::as_str))
        .map(str::to_string);
    let Some(column) = column else { return Vec::new() };
    rows.get("rows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| r.pointer("/row").and_then(|row| row.get(&column)).and_then(|img| img.get("src")).and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// Pelos arquivos do repositório (a primeira página da lista): as imagens.
fn file_urls(id: &str) -> Result<Vec<String>, String> {
    let tree = get_json(&format!("{HUB}/api/datasets/{id}/tree/main?recursive=true&expand=false"))
        .map_err(|e| format!("Sem prévia: o Hugging Face não mostrou as imagens ({e})."))?;
    let images: Vec<String> = tree
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f.get("type").and_then(Value::as_str) == Some("file"))
        .filter_map(|f| f.get("path").and_then(Value::as_str))
        .filter(|p| p.rsplit('.').next().is_some_and(|ext| IMAGE_EXT.contains(&ext.to_lowercase().as_str())))
        .map(|p| format!("{HUB}/datasets/{id}/resolve/main/{}", p.split('/').map(encode).collect::<Vec<_>>().join("/")))
        .collect();
    if images.is_empty() {
        return Err("Sem prévia: o dataset não tem imagens soltas nem o visualizador do Hugging Face.".into());
    }
    Ok(spread(&images, COUNT))
}

/// `count` itens espalhados pela lista (as linhas costumam vir em ordem de classe: assim
/// aparecem várias).
pub fn spread(list: &[String], count: usize) -> Vec<String> {
    if list.len() <= count {
        return list.to_vec();
    }
    (0..count).map(|i| list[i * list.len() / count].clone()).collect()
}

/// Baixa uma amostra para o cache (o mesmo endereço sem a assinatura não baixa de novo).
fn download(url: &str, dir: &std::path::Path, id: &str) -> Result<PathBuf, String> {
    let stable = url.split('?').next().unwrap_or(url);
    let ext = stable.rsplit('.').next().map(str::to_lowercase).filter(|e| IMAGE_EXT.contains(&e.as_str())).unwrap_or_else(|| "jpg".into());
    let mut hasher = DefaultHasher::new();
    (id, stable).hash(&mut hasher);
    let path = dir.join(format!("{:016x}.{ext}", hasher.finish()));
    if path.is_file() {
        return Ok(path);
    }
    let mut request = ureq::get(url).timeout(Duration::from_secs(30)).set("User-Agent", "lerdo-preview");
    if let Some(token) = hub_token(url) {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let response = request.call().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    response.into_reader().take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("imagem grande demais para a prévia".into());
    }
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, &bytes).and_then(|()| std::fs::rename(&tmp, &path)).map_err(|e| e.to_string())?;
    Ok(path)
}
