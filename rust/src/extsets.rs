//! A busca de datasets fora do Hugging Face: o Roboflow Universe e o Kaggle. Os dois pedem uma
//! chave (a página Datasets prontos grava; veja [`crate::keys`]). Sem a chave, a fonte fica de
//! fora da busca, sem erro.
//!
//! O download é do worker (`trainer/lerdo_trainer/extdata.py`): o Roboflow exporta a versão do
//! dataset no formato YOLO (ou na pasta por classe, na classificação) e o Kaggle manda o zip
//! do dataset; o worker abre o zip e acha o que tem dentro.

use std::time::Duration;

use serde_json::Value;

use crate::datasets::{Dataset, Query, license};
use crate::keys;
use crate::store::Task;

pub const ROBOFLOW: &str = "Roboflow";
pub const KAGGLE: &str = "Kaggle";

/// A licença escrita por extenso ("CC BY 4.0", "Attribution-NonCommercial 4.0", "Public
/// Domain") → o identificador do Hugging Face que [`license`] entende.
pub fn license_id(text: &str) -> String {
    let t = text.trim().to_lowercase().replace(['(', ')', ',', '_'], " ");
    if t.is_empty() {
        return String::new();
    }
    let version = ["4.0", "3.0", "2.5", "2.0"].into_iter().find(|v| t.contains(v)).unwrap_or("4.0");
    let has = |w: &str| t.contains(w);
    let nc = has("nc") && (has("by-nc") || has("nc-") || has(" nc ") || has("noncommercial") || has("non-commercial")) || has("noncommercial") || has("non-commercial");
    let sa = has("by-sa") || has("-sa") || has("sharealike") || has("share alike");
    let nd = has("-nd") || has("noderiv") || has("no deriv");
    if has("cc0") || has("public domain") || has("domínio público") {
        "cc0-1.0".into()
    } else if nc && sa {
        format!("cc-by-nc-sa-{version}")
    } else if nc && nd {
        format!("cc-by-nc-nd-{version}")
    } else if nc {
        format!("cc-by-nc-{version}")
    } else if has("odbl") || has("open database") {
        "odbl".into()
    } else if sa {
        format!("cc-by-sa-{version}")
    } else if nd {
        format!("cc-by-nd-{version}")
    } else if has("cc by") || has("cc-by") || has("attribution") || t.starts_with("by ") {
        format!("cc-by-{version}")
    } else if has("apache") {
        "apache-2.0".into()
    } else if t == "mit" || has("mit license") || t.starts_with("mit ") {
        "mit".into()
    } else if has("agpl") {
        "agpl-3.0".into()
    } else if has("lgpl") {
        "lgpl-3.0".into()
    } else if has("gpl") {
        if has("2") { "gpl-2.0".into() } else { "gpl-3.0".into() }
    } else if has("bsd") {
        "bsd-3-clause".into()
    } else if has("unknown") || has("desconhec") {
        "unknown".into()
    } else {
        "other".into()
    }
}

fn text<'a>(v: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter().find_map(|k| v.get(*k).and_then(Value::as_str)).unwrap_or_default()
}

fn number(v: &Value, keys: &[&str]) -> u64 {
    keys.iter().find_map(|k| v.get(*k).and_then(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f as u64)))).unwrap_or(0)
}

/// O tipo do projeto do Roboflow → a tarefa no vocabulário do Hugging Face (o da ficha).
fn roboflow_task(kind: &str) -> Option<&'static str> {
    match kind {
        "object-detection" => Some("object-detection"),
        "instance-segmentation" | "semantic-segmentation" => Some("image-segmentation"),
        "classification" | "single-label-classification" => Some("image-classification"),
        "multi-label-classification" => Some("image-classification"),
        "keypoint-detection" => Some("keypoint-detection"),
        _ => None,
    }
}

/// A tarefa do Lerdo → o filtro de tipo do Roboflow.
fn roboflow_type(task: Task) -> Option<&'static str> {
    match task {
        Task::Detection => Some("object-detection"),
        Task::Segmentation => Some("instance-segmentation"),
        Task::Keypoints => Some("keypoint-detection"),
        Task::Classification => Some("classification"),
        Task::MultiLabel => Some("multi-label-classification"),
        _ => None,
    }
}

/// Um projeto da resposta da busca do Roboflow Universe.
pub fn from_roboflow(item: &Value) -> Option<Dataset> {
    let mut workspace = text(item, &["workspace", "workspaceId", "workspace_id"]).to_string();
    let mut project = text(item, &["projectId", "project", "slug", "id"]).to_string();
    // Às vezes o id vem inteiro: "workspace/projeto".
    if let Some((w, p)) = project.clone().split_once('/') {
        workspace = w.to_string();
        project = p.to_string();
    }
    if workspace.is_empty() || project.is_empty() {
        return None;
    }
    let version = number(item, &["latestVersion", "latest_version", "version", "versions"]).max(1);
    let kind = text(item, &["type", "projectType", "project_type"]);
    let license_text = text(item, &["license", "licenseName"]);
    let classes: Vec<String> = match item.get("classes") {
        Some(Value::Array(list)) => list.iter().filter_map(|c| c.as_str().map(str::to_string).or_else(|| c.get("name")?.as_str().map(str::to_string))).collect(),
        Some(Value::Object(map)) => map.keys().cloned().collect(),
        _ => Vec::new(),
    };
    let mut description = text(item, &["description", "name", "title"]).to_string();
    if !classes.is_empty() {
        let shown: Vec<&str> = classes.iter().take(12).map(String::as_str).collect();
        description = format!("{description}\nClasses: {}{}", shown.join(", "), if classes.len() > 12 { ", ..." } else { "" }).trim().to_string();
    }
    let url = match text(item, &["url", "link"]) {
        u if u.starts_with("http") => u.to_string(),
        _ => format!("https://universe.roboflow.com/{workspace}/{project}"),
    };
    let images = number(item, &["images", "imageCount", "image_count"]);
    Some(Dataset {
        id: format!("roboflow:{workspace}/{project}/{version}"),
        source: ROBOFLOW,
        description,
        license: license(&license_id(license_text)),
        license_extra: "A licença é a que o autor declarou no Roboflow Universe; imagens coletadas da internet podem ter direitos próprios.".into(),
        downloads: number(item, &["downloads", "download_count"]),
        likes: number(item, &["stars", "likes"]),
        size: if images > 0 { format!("{images} imagens") } else { String::new() },
        tasks: roboflow_task(kind).map(|t| vec![t.to_string()]).unwrap_or_default(),
        formats: vec!["roboflow".into()],
        gated: false,
        updated: String::new(),
        url,
        preview: preview_of(item),
        fetch: String::new(),
    })
}

/// As imagens de amostra que a busca do Roboflow traz (os nomes dos campos variam).
fn preview_of(item: &Value) -> Vec<String> {
    let mut list = Vec::new();
    for key in ["images", "thumbnails", "examples"] {
        if let Some(arr) = item.get(key).and_then(Value::as_array) {
            list.extend(arr.iter().filter_map(|v| v.as_str().map(str::to_string).or_else(|| text(v, &["url", "src", "thumbnail"]).to_string().into())));
        }
    }
    for key in ["image", "thumbnail", "icon", "imageUrl", "image_url", "cover"] {
        if let Some(url) = item.get(key).and_then(Value::as_str) {
            list.push(url.to_string());
        }
    }
    list.retain(|u| u.starts_with("http"));
    list.dedup();
    list
}

fn items(v: &Value) -> Vec<Value> {
    if let Some(list) = v.as_array() {
        return list.clone();
    }
    for key in ["results", "projects", "data", "items", "datasets"] {
        if let Some(list) = v.get(key).and_then(Value::as_array) {
            return list.clone();
        }
    }
    Vec::new()
}

/// A busca no Roboflow Universe (`None`: sem a chave).
pub fn search_roboflow(query: &Query) -> Option<Result<Vec<Dataset>, String>> {
    let key = keys::roboflow_key()?;
    let mut request = ureq::get("https://api.roboflow.com/universe/search")
        .timeout(Duration::from_secs(20))
        .set("Authorization", &format!("Bearer {key}"))
        .query("q", if query.text.trim().is_empty() { "images" } else { query.text.trim() })
        .query("limit", "12")
        .query("page", "1")
        .query("api_key", &key);
    if let Some(kind) = query.task.and_then(roboflow_type) {
        request = request.query("projectType", kind);
    }
    Some(match request.call() {
        Ok(response) => response
            .into_string()
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
            .map_err(|e| format!("Roboflow: resposta ilegível ({e})."))
            .map(|v| items(&v).iter().filter_map(from_roboflow).filter(|d| !query.commercial_only || d.license.commercial.allowed()).collect()),
        Err(ureq::Error::Status(401 | 403, _)) => Err("Roboflow: a chave da API foi recusada (confira em Chaves de acesso).".into()),
        Err(e) => Err(format!("Roboflow: {e}")),
    })
}

/// Um dataset da resposta da busca do Kaggle.
pub fn from_kaggle(item: &Value) -> Option<Dataset> {
    let reference = text(item, &["ref", "id"]).to_string();
    if !reference.contains('/') {
        return None;
    }
    let license_text = text(item, &["licenseName", "license_name"]);
    let title = text(item, &["title"]);
    let subtitle = text(item, &["subtitle"]);
    let bytes = number(item, &["totalBytes", "total_bytes"]);
    let updated = text(item, &["lastUpdated", "last_updated"]);
    let mut lic = license(&license_id(license_text));
    if !license_text.is_empty() && lic.id == "other" {
        lic.name = license_text.to_string();
    }
    Some(Dataset {
        preview: Vec::new(),
        fetch: String::new(),
        url: match text(item, &["url"]) {
            u if u.starts_with("http") => u.to_string(),
            _ => format!("https://www.kaggle.com/datasets/{reference}"),
        },
        id: format!("kaggle:{reference}"),
        source: KAGGLE,
        description: format!("{title}\n{subtitle}").trim().to_string(),
        license: lic,
        license_extra: "A licença é a que o autor declarou no Kaggle; muitos datasets juntam imagens de terceiros, que podem ter direitos próprios.".into(),
        downloads: number(item, &["downloadCount", "download_count"]),
        likes: number(item, &["voteCount", "vote_count"]),
        size: if bytes > 0 { crate::datasets::size_text(bytes) } else { String::new() },
        tasks: Vec::new(),
        formats: vec!["zip".into()],
        gated: false,
        updated: updated.get(..10).map(|d| {
            let p: Vec<&str> = d.split('-').collect();
            if p.len() == 3 { format!("{}/{}/{}", p[2], p[1], p[0]) } else { d.to_string() }
        }).unwrap_or_default(),
    })
}

/// As palavras que a tarefa soma à busca do Kaggle (ele não tem o filtro por tarefa).
fn kaggle_words(task: Option<Task>) -> &'static str {
    match task {
        Some(Task::Detection) => "object detection",
        Some(Task::Segmentation) => "segmentation",
        Some(Task::Keypoints) => "keypoints",
        Some(Task::Classification | Task::MultiLabel) => "image classification",
        Some(Task::Anomaly) => "anomaly detection images",
        Some(Task::Similarity) => "images",
        Some(Task::Motion) => "action recognition video",
        Some(Task::Tabular) => "tabular csv",
        Some(Task::Forecast) => "time series forecasting",
        Some(Task::Patterns) => "clustering outlier csv",
        None => "images",
    }
}

/// A busca no Kaggle (`None`: sem a chave).
pub fn search_kaggle(query: &Query) -> Option<Result<Vec<Dataset>, String>> {
    let auth = keys::kaggle()?;
    let words = format!("{} {}", query.text.trim(), kaggle_words(query.task)).trim().to_string();
    let request = ureq::get("https://www.kaggle.com/api/v1/datasets/list")
        .timeout(Duration::from_secs(20))
        .set("Authorization", &auth.header())
        .query("search", &words)
        .query("sortBy", "hottest")
        .query("page", "1");
    Some(match request.call() {
        Ok(response) => response
            .into_string()
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
            .map_err(|e| format!("Kaggle: resposta ilegível ({e})."))
            .map(|v| items(&v).iter().filter_map(from_kaggle).filter(|d| !query.commercial_only || d.license.commercial.allowed()).collect()),
        Err(ureq::Error::Status(401 | 403, _)) => Err("Kaggle: o acesso foi recusado (confira em Chaves de acesso).".into()),
        Err(e) => Err(format!("Kaggle: {e}")),
    })
}

/// É de uma fonte de fora (o download vai pelo `extdata.py`).
pub fn is_external(id: &str) -> bool {
    id.starts_with("roboflow:") || id.starts_with("kaggle:")
}

/// Se a chave da fonte está gravada (o download precisa dela).
pub fn key_for(id: &str) -> Result<(), String> {
    if id.starts_with("roboflow:") && keys::roboflow_key().is_none() {
        return Err("Grave a chave da API do Roboflow em Chaves de acesso para baixar.".into());
    }
    if id.starts_with("kaggle:") && keys::kaggle().is_none() {
        return Err("Grave o acesso ao Kaggle em Chaves de acesso para baixar.".into());
    }
    Ok(())
}

/// As chaves para o worker, pelo ambiente do processo (não vão para o job gravado em disco).
pub fn worker_env(cmd: &mut std::process::Command) {
    if let Some(key) = keys::roboflow_key() {
        cmd.env("LERDO_ROBOFLOW_KEY", key);
    }
    if let Some(auth) = keys::kaggle() {
        cmd.env("LERDO_KAGGLE_AUTH", auth.header());
    }
    if let Some(token) = keys::hf_token() {
        cmd.env("HF_TOKEN", token);
    }
}
