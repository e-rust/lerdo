//! Datasets prontos: a busca no Hugging Face (a API pública, sem chave nem conta) e uma lista
//! curta de bases conhecidas, cada uma com a licença e se ela deixa usar num produto comercial.
//!
//! A resposta sobre o uso comercial vem da licença que o autor declarou: [`Commercial::Yes`] e
//! [`Commercial::Conditions`] deixam, [`Commercial::No`] não, e [`Commercial::Unknown`] (sem
//! licença, ou "other") pede para ler a página. Mesmo com uma licença livre, as imagens
//! coletadas da internet podem ter direitos próprios: a tela avisa.

use std::time::Duration;

use serde_json::{Value, json};

use crate::store::Task;

/// O endereço da busca do Hugging Face.
const HF_API: &str = "https://huggingface.co/api/datasets";
/// Quantos resultados a busca pede (o filtro de uso comercial é feito aqui, depois).
const HF_LIMIT: usize = 100;

/// Se a licença deixa usar os dados num produto comercial.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Commercial {
    /// Deixa (no máximo pede o crédito ao autor).
    Yes,
    /// Deixa, com condições (a mesma licença no que for derivado, restrições de uso...).
    Conditions,
    /// Só pesquisa ou uso não comercial.
    No,
    /// Sem licença declarada (ou "other"): confira na página.
    Unknown,
}

impl Commercial {
    /// A resposta em poucas palavras (a lista e o selo).
    pub fn short(self) -> &'static str {
        match self {
            Commercial::Yes => "Comercial: sim",
            Commercial::Conditions => "Comercial: com condições",
            Commercial::No => "Comercial: não",
            Commercial::Unknown => "Comercial: confira",
        }
    }

    /// A chave para o MCP.
    pub fn key(self) -> &'static str {
        match self {
            Commercial::Yes => "yes",
            Commercial::Conditions => "conditions",
            Commercial::No => "no",
            Commercial::Unknown => "unknown",
        }
    }

    /// Deixa usar num produto comercial (com ou sem condições).
    pub fn allowed(self) -> bool {
        matches!(self, Commercial::Yes | Commercial::Conditions)
    }
}

/// A licença de um dataset.
#[derive(Clone, Debug, PartialEq)]
pub struct License {
    /// O identificador (o do Hugging Face, como `cc-by-4.0`); vazio se não há.
    pub id: String,
    /// O nome para mostrar ("CC BY 4.0").
    pub name: String,
    pub commercial: Commercial,
    /// O que a licença pede ou proíbe, numa frase.
    pub note: String,
}

/// Licenças que deixam o uso comercial, no máximo com o crédito ao autor.
const PERMISSIVE: &[&str] = &[
    "apache-2.0", "mit", "bsd", "bsd-2-clause", "bsd-3-clause", "bsd-3-clause-clear", "isc", "zlib", "bsl-1.0", "afl-3.0",
    "ecl-2.0", "ms-pl", "postgresql", "artistic-2.0", "wtfpl", "cc-by-2.0", "cc-by-2.5", "cc-by-3.0", "cc-by-4.0", "odc-by",
    "cdla-permissive-1.0", "cdla-permissive-2.0",
];
/// Domínio público: sem condições.
const PUBLIC_DOMAIN: &[&str] = &["cc0-1.0", "unlicense", "pddl", "cc-pdm-1.0"];
/// Compartilhar igual: o que for derivado dos dados sai com a mesma licença.
const SHARE_ALIKE: &[&str] = &["cc-by-sa-3.0", "cc-by-sa-4.0", "odbl", "cdla-sharing-1.0"];
/// Licenças de software usadas em dados: deixam, com as condições de cópia delas.
const COPYLEFT: &[&str] = &["gpl", "gpl-2.0", "gpl-3.0", "lgpl", "lgpl-2.1", "lgpl-3.0", "lgpl-lr", "agpl-3.0", "mpl-2.0", "epl-1.0", "epl-2.0", "eupl-1.1", "osl-3.0"];

/// O nome de uma licença para mostrar.
fn license_name(id: &str) -> String {
    let known = [
        ("apache-2.0", "Apache 2.0"),
        ("mit", "MIT"),
        ("cc0-1.0", "CC0 (domínio público)"),
        ("unlicense", "Unlicense (domínio público)"),
        ("pddl", "PDDL (domínio público)"),
        ("odbl", "ODbL"),
        ("odc-by", "ODC-By"),
        ("openrail", "OpenRAIL"),
        ("other", "Outra (veja a página)"),
        ("unknown", "Desconhecida"),
    ];
    if let Some((_, name)) = known.iter().find(|(k, _)| *k == id) {
        return (*name).to_string();
    }
    // As Creative Commons: cc-by-nc-sa-4.0 → CC BY-NC-SA 4.0.
    if let Some(rest) = id.strip_prefix("cc-") {
        let (kind, version) = match rest.rsplit_once('-') {
            Some((kind, version)) if version.chars().next().is_some_and(|c| c.is_ascii_digit()) => (kind, version),
            _ => (rest, ""),
        };
        let kind = kind.to_uppercase();
        return format!("CC {kind} {version}").trim().to_string();
    }
    id.to_uppercase()
}

/// A licença pelo identificador do Hugging Face (`mit`, `cc-by-nc-4.0`...).
pub fn license(id: &str) -> License {
    let id = id.trim().to_lowercase();
    let (commercial, note) = if id.is_empty() || id == "other" || id == "unknown" {
        (Commercial::Unknown, "O autor não declarou uma licença padrão: leia a página antes de usar. Sem licença, o padrão é não poder usar.")
    } else if id.contains("-nc") || id.contains("noncommercial") || id.contains("non-commercial") || id.contains("research") || id.contains("academic") {
        (Commercial::No, "Só pesquisa ou uso não comercial: não serve para um produto vendido ou usado numa empresa.")
    } else if PUBLIC_DOMAIN.contains(&id.as_str()) {
        (Commercial::Yes, "Domínio público: pode usar para qualquer fim, sem condições.")
    } else if PERMISSIVE.contains(&id.as_str()) {
        (Commercial::Yes, "Pode usar para qualquer fim, inclusive comercial; dê o crédito ao autor onde a licença pede.")
    } else if SHARE_ALIKE.contains(&id.as_str()) {
        (Commercial::Conditions, "Pode usar comercialmente; dê o crédito, e uma base derivada destes dados tem de sair com a mesma licença.")
    } else if id.contains("-nd") {
        (Commercial::Conditions, "Pode usar comercialmente sem modificar os dados; confira se treinar um modelo conta como obra derivada para o seu caso.")
    } else if id.contains("openrail") || id.starts_with("llama") || id.starts_with("gemma") {
        (Commercial::Conditions, "Pode usar comercialmente, com as restrições de uso que a licença lista.")
    } else if COPYLEFT.contains(&id.as_str()) {
        (Commercial::Conditions, "Licença de software usada em dados: pode usar comercialmente, com as condições de cópia dela.")
    } else {
        (Commercial::Unknown, "Licença pouco comum: leia os termos na página antes de usar.")
    };
    License { name: if id.is_empty() { "Não informada".into() } else { license_name(&id) }, id, commercial, note: note.into() }
}

/// Um dataset achado.
#[derive(Clone, Debug, PartialEq)]
pub struct Dataset {
    /// O identificador (`autor/nome` no Hugging Face).
    pub id: String,
    /// De onde vem: "Hugging Face" ou "Base conhecida".
    pub source: &'static str,
    pub description: String,
    pub license: License,
    /// Um aviso a mais sobre a licença (as imagens de terceiros, o aceite na página).
    pub license_extra: String,
    pub downloads: u64,
    pub likes: u64,
    /// O tamanho declarado ("1K–10K"), se há.
    pub size: String,
    /// As tarefas declaradas (as do Hugging Face, como `object-detection`).
    pub tasks: Vec<String>,
    /// Os formatos e marcas úteis (imagefolder, parquet, coco, yolo).
    pub formats: Vec<String>,
    /// Pede aceite dos termos na página antes de baixar.
    pub gated: bool,
    pub updated: String,
    pub url: String,
    /// Imagens de amostra que a própria busca deu (o Roboflow); vazio: a prévia procura.
    pub preview: Vec<String>,
}

impl Dataset {
    /// A linha de detalhe da lista.
    pub fn detail(&self) -> String {
        let mut parts = vec![self.license.name.clone(), self.license.commercial.short().to_string()];
        if self.downloads > 0 {
            parts.push(format!("{} downloads", thousands(self.downloads)));
        }
        if !self.size.is_empty() {
            parts.push(format!("{} itens", self.size));
        }
        if self.source != "Hugging Face" {
            parts.push(self.source.to_string());
        }
        parts.join(" · ")
    }

    /// As informações da ficha (fonte, tamanho, tarefas, formatos, data).
    pub fn info(&self) -> String {
        let mut lines = vec![format!("Fonte: {}", self.source)];
        if !self.size.is_empty() {
            lines.push(format!("Tamanho: {} itens", self.size));
        }
        if self.downloads > 0 || self.likes > 0 {
            lines.push(format!("{} downloads no último mês · {} curtidas", thousands(self.downloads), thousands(self.likes)));
        }
        if !self.tasks.is_empty() {
            lines.push(format!("Tarefas: {}", self.tasks.iter().map(|t| task_label(t)).collect::<Vec<_>>().join(", ")));
        }
        if !self.formats.is_empty() {
            lines.push(format!("Formato: {}", self.formats.join(", ")));
        }
        if !self.updated.is_empty() {
            lines.push(format!("Atualizado em {}", self.updated));
        }
        lines.join("\n")
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "source": self.source,
            "url": self.url,
            "license": self.license.id,
            "license_name": self.license.name,
            "commercial": self.license.commercial.key(),
            "license_note": self.license.note,
            "license_extra": self.license_extra,
            "gated": self.gated,
            "downloads": self.downloads,
            "likes": self.likes,
            "size": self.size,
            "tasks": self.tasks,
            "formats": self.formats,
            "updated": self.updated,
            "description": self.description,
        })
    }
}

/// 12345 → "12.345".
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// O nome de uma tarefa do Hugging Face em português (as outras ficam como vêm).
fn task_label(task: &str) -> String {
    match task {
        "image-classification" => "classificação".into(),
        "object-detection" => "detecção".into(),
        "image-segmentation" => "segmentação".into(),
        "keypoint-detection" => "pontos-chave".into(),
        "image-feature-extraction" => "semelhança (vetores)".into(),
        "zero-shot-image-classification" => "classificação sem treino".into(),
        "image-to-text" => "imagem para texto".into(),
        "depth-estimation" => "profundidade".into(),
        other => other.replace('-', " "),
    }
}

/// O que procurar.
#[derive(Clone, Debug, Default)]
pub struct Query {
    /// O texto (o nome do que o modelo vai reconhecer; em inglês acha mais).
    pub text: String,
    /// Só os datasets desta tarefa (`None`: qualquer uma de imagem).
    pub task: Option<Task>,
    /// Só os que deixam o uso comercial (com ou sem condições).
    pub commercial_only: bool,
}

/// A categoria do Hugging Face de cada tarefa do Lerdo (a anomalia não tem: vai pelo texto).
pub fn hf_task(task: Task) -> Option<&'static str> {
    match task {
        Task::Classification | Task::MultiLabel => Some("image-classification"),
        Task::Detection => Some("object-detection"),
        Task::Segmentation => Some("image-segmentation"),
        Task::Keypoints => Some("keypoint-detection"),
        Task::Similarity => Some("image-feature-extraction"),
        Task::Motion => Some("video-classification"),
        Task::Tabular => Some("tabular-classification"),
        Task::Forecast => Some("time-series-forecasting"),
        Task::Anomaly | Task::Patterns => None,
    }
}

/// O endereço da busca no Hugging Face.
pub fn hf_url(query: &Query) -> String {
    let mut text = query.text.trim().to_string();
    if query.task == Some(Task::Anomaly) && !text.to_lowercase().contains("anomal") {
        text = format!("{text} anomaly").trim().to_string();
    }
    let filter = match query.task.and_then(hf_task) {
        Some(task) => format!("task_categories:{task}"),
        None => "modality:image".to_string(),
    };
    let mut url = format!("{HF_API}?filter={}&sort=downloads&direction=-1&limit={HF_LIMIT}&full=true", encode(&filter));
    if !text.is_empty() {
        url.push_str(&format!("&search={}", encode(&text)));
    }
    url
}

/// Codifica um pedaço do endereço (o que não é letra, número ou `-_.~` vira `%XX`).
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Um item da resposta do Hugging Face.
pub fn from_hf(item: &Value) -> Option<Dataset> {
    let id = item.get("id")?.as_str()?.to_string();
    let tags: Vec<&str> = item.get("tags").and_then(Value::as_array).map(|t| t.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let tag = |prefix: &str| tags.iter().filter_map(|t| t.strip_prefix(prefix)).map(str::to_string).collect::<Vec<_>>();
    // A licença: a do cartão (pode ser uma lista), senão a das marcas.
    let card = item.get("cardData").and_then(|c| c.get("license"));
    let license_id = match card {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "),
        _ => tag("license:").join(", "),
    };
    // Várias licenças: vale a mais restrita.
    let license = license_id
        .split(',')
        .map(license)
        .min_by_key(|l| match l.commercial {
            Commercial::No => 0,
            Commercial::Unknown => 1,
            Commercial::Conditions => 2,
            Commercial::Yes => 3,
        })
        .unwrap_or_else(|| license(""));
    let size = tag("size_categories:").first().map(|s| s.replace("<n<", "–").replace("n<", "até ").replace("n>", "mais de ")).unwrap_or_default();
    let mut formats = tag("format:");
    for mark in ["coco", "yolo", "pascal-voc", "voc"] {
        if tags.iter().any(|t| t.eq_ignore_ascii_case(mark)) && !formats.iter().any(|f| f == mark) {
            formats.push(mark.to_string());
        }
    }
    let gated = item.get("gated").is_some_and(|g| g.as_bool().map_or(true, |b| b) && !g.is_null());
    let description = item.get("description").and_then(Value::as_str).map(clean_text).unwrap_or_default();
    let updated = item.get("lastModified").and_then(Value::as_str).and_then(|d| d.get(..10)).map(br_date).unwrap_or_default();
    let mut extra = "A licença é a que o autor declarou; imagens coletadas da internet podem ter direitos próprios.".to_string();
    if gated {
        extra.push_str(" Para baixar, é preciso entrar no Hugging Face e aceitar os termos na página.");
    }
    Some(Dataset {
        url: format!("https://huggingface.co/datasets/{id}"),
        preview: Vec::new(),
        id,
        source: "Hugging Face",
        description,
        license,
        license_extra: extra,
        downloads: item.get("downloads").and_then(Value::as_u64).unwrap_or(0),
        likes: item.get("likes").and_then(Value::as_u64).unwrap_or(0),
        size,
        tasks: tag("task_categories:"),
        formats,
        gated,
        updated,
    })
}

/// 2025-11-19 → 19/11/2025.
fn br_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => iso.to_string(),
    }
}

/// O texto da descrição sem os espaços e tabs do cartão em markdown.
fn clean_text(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
    }
    out
}

/// Os datasets da resposta do Hugging Face, já filtrados pelo uso comercial.
pub fn parse_hf(body: &str, commercial_only: bool) -> Result<Vec<Dataset>, String> {
    let value: Value = serde_json::from_str(body).map_err(|e| format!("Resposta inesperada do Hugging Face: {e}"))?;
    let list = value.as_array().ok_or("Resposta inesperada do Hugging Face.")?;
    Ok(list.iter().filter_map(from_hf).filter(|d| !commercial_only || d.license.commercial.allowed()).collect())
}

/// As tarefas do Hugging Face que servem a algum tipo de projeto do Lerdo.
const IMAGE_TASKS: &[&str] = &[
    "image-classification", "object-detection", "image-segmentation", "keypoint-detection", "image-feature-extraction",
    "zero-shot-image-classification", "zero-shot-object-detection", "mask-generation",
];

/// O dataset declara uma tarefa de visão que o Lerdo treina (sem a tarefa escolhida, a busca
/// pelas imagens traria também bases de robótica, de documentos e de texto com imagens).
pub fn is_vision(dataset: &Dataset) -> bool {
    dataset.tasks.iter().any(|t| IMAGE_TASKS.contains(&t.as_str()))
}

/// A busca no Hugging Face (a rede: rode fora da thread da tela).
pub fn search_hf(query: &Query) -> Result<Vec<Dataset>, String> {
    let url = hf_url(query);
    let response = ureq::get(&url)
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|e| format!("Não foi possível falar com o Hugging Face (sem internet?): {e}"))?;
    let body = response.into_string().map_err(|e| format!("Não foi possível ler a resposta do Hugging Face: {e}"))?;
    let found = parse_hf(&body, query.commercial_only)?;
    Ok(if query.task.is_none() { found.into_iter().filter(is_vision).collect() } else { found })
}

/// Uma base conhecida (fora do Hugging Face, ou a fonte oficial dela).
struct Known {
    id: &'static str,
    tasks: &'static [Task],
    words: &'static str,
    license: &'static str,
    license_name: &'static str,
    commercial: Commercial,
    note: &'static str,
    description: &'static str,
    size: &'static str,
    url: &'static str,
}

const KNOWN: &[Known] = &[
    Known {
        id: "Open Images V7",
        tasks: &[Task::Classification, Task::MultiLabel, Task::Detection, Task::Segmentation],
        words: "google objects people car animal",
        license: "cc-by-4.0",
        license_name: "CC BY 4.0 (anotações) e CC BY 2.0 (imagens)",
        commercial: Commercial::Yes,
        note: "Pode usar comercialmente com o crédito. O Google marca as imagens como CC BY 2.0, mas não conferiu a licença de cada uma.",
        description: "Cerca de 9 milhões de imagens do Google com rótulos de imagem, 16 milhões de caixas em 600 classes e máscaras de segmentação.",
        size: "1M–10M",
        url: "https://storage.googleapis.com/openimages/web/index.html",
    },
    Known {
        id: "COCO 2017",
        tasks: &[Task::Detection, Task::Segmentation, Task::Keypoints, Task::MultiLabel],
        words: "objects people pose keypoints car animal",
        license: "cc-by-4.0",
        license_name: "CC BY 4.0 (anotações); imagens do Flickr com licenças variadas",
        commercial: Commercial::Unknown,
        note: "As anotações deixam o uso comercial, mas cada imagem tem a licença do Flickr dela (algumas não comerciais): confira antes de usar num produto.",
        description: "Cerca de 330 mil imagens com caixas e contornos de 80 classes e os pontos-chave das pessoas.",
        size: "100K–1M",
        url: "https://cocodataset.org",
    },
    Known {
        id: "Oxford-IIIT Pet",
        tasks: &[Task::Classification, Task::Detection, Task::Segmentation],
        words: "pet cat dog breed",
        license: "cc-by-sa-4.0",
        license_name: "CC BY-SA 4.0",
        commercial: Commercial::Conditions,
        note: "Pode usar comercialmente com o crédito; uma base derivada sai com a mesma licença.",
        description: "37 raças de cães e gatos, cerca de 7.400 imagens, com a caixa da cabeça e a máscara de cada animal.",
        size: "1K–10K",
        url: "https://www.robots.ox.ac.uk/~vgg/data/pets/",
    },
    Known {
        id: "VisA (Visual Anomaly)",
        tasks: &[Task::Anomaly, Task::Segmentation],
        words: "anomaly defect industrial pcb",
        license: "cc-by-4.0",
        license_name: "CC BY 4.0",
        commercial: Commercial::Yes,
        note: "Pode usar comercialmente com o crédito.",
        description: "Peças industriais (placas, cápsulas, castanhas...) boas e com defeito, cerca de 10.800 imagens, com a máscara de cada defeito.",
        size: "10K–100K",
        url: "https://github.com/amazon-science/spot-diff",
    },
    Known {
        id: "MVTec AD",
        tasks: &[Task::Anomaly, Task::Segmentation],
        words: "anomaly defect industrial texture",
        license: "cc-by-nc-sa-4.0",
        license_name: "CC BY-NC-SA 4.0",
        commercial: Commercial::No,
        note: "Só uso não comercial: bom para testar o Lerdo, não para um produto.",
        description: "15 tipos de objetos e texturas industriais, mais de 5.000 imagens boas e com defeito, com a máscara de cada defeito.",
        size: "1K–10K",
        url: "https://www.mvtec.com/company/research/datasets/mvtec-ad",
    },
    Known {
        id: "ImageNet (ILSVRC)",
        tasks: &[Task::Classification],
        words: "objects animal classes",
        license: "research",
        license_name: "Termos de uso do ImageNet (pesquisa, não comercial)",
        commercial: Commercial::No,
        note: "Só pesquisa não comercial, e pede cadastro.",
        description: "1,2 milhão de imagens em 1.000 classes: a base dos modelos pré-treinados.",
        size: "1M–10M",
        url: "https://www.image-net.org",
    },
    Known {
        id: "Pascal VOC",
        tasks: &[Task::Classification, Task::MultiLabel, Task::Detection, Task::Segmentation],
        words: "objects people car animal",
        license: "other",
        license_name: "Imagens do Flickr (termos do Flickr)",
        commercial: Commercial::Unknown,
        note: "As imagens seguem os termos do Flickr: confira antes de usar num produto.",
        description: "Cerca de 11.500 imagens com caixas de 20 classes e contornos de parte delas.",
        size: "10K–100K",
        url: "http://host.robots.ox.ac.uk/pascal/VOC/",
    },
    Known {
        id: "CIFAR-10 e CIFAR-100",
        tasks: &[Task::Classification],
        words: "small objects animal",
        license: "",
        license_name: "Não declarada",
        commercial: Commercial::Unknown,
        note: "Os autores não declaram uma licença: use para testes; para um produto, confira.",
        description: "60 mil imagens pequenas (32x32) em 10 ou 100 classes.",
        size: "10K–100K",
        url: "https://www.cs.toronto.edu/~kriz/cifar.html",
    },
];

/// As bases conhecidas que servem para a busca (sem texto: todas as da tarefa).
pub fn search_known(query: &Query) -> Vec<Dataset> {
    let words: Vec<String> = query.text.split_whitespace().map(str::to_lowercase).collect();
    KNOWN
        .iter()
        .filter(|k| query.task.is_none_or(|t| k.tasks.contains(&t)))
        .filter(|k| !query.commercial_only || k.commercial.allowed())
        .filter(|k| {
            let hay = format!("{} {} {}", k.id, k.words, k.description).to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|k| Dataset {
            id: k.id.to_string(),
            source: "Base conhecida",
            description: k.description.to_string(),
            license: License { id: k.license.to_string(), name: k.license_name.to_string(), commercial: k.commercial, note: k.note.to_string() },
            license_extra: "Baixe pela página oficial, que tem os termos completos.".to_string(),
            downloads: 0,
            likes: 0,
            size: k.size.to_string(),
            tasks: k.tasks.iter().filter_map(|t| hf_task(*t)).map(str::to_string).collect::<std::collections::BTreeSet<_>>().into_iter().collect(),
            formats: Vec::new(),
            gated: false,
            updated: String::new(),
            url: k.url.to_string(),
            preview: Vec::new(),
        })
        .collect()
}

/// A busca inteira: as bases conhecidas primeiro, depois o Hugging Face. Sem internet, as
/// conhecidas ainda aparecem, com o erro ao lado.
/// O Roboflow Universe e o Kaggle entram quando há a chave deles (Chaves de acesso).
pub fn search(query: &Query) -> (Vec<Dataset>, Option<String>) {
    let mut found = search_known(query);
    let mut errors = Vec::new();
    match search_hf(query) {
        Ok(list) => found.extend(list),
        Err(e) => errors.push(e),
    }
    for result in [crate::extsets::search_roboflow(query), crate::extsets::search_kaggle(query)].into_iter().flatten() {
        match result {
            Ok(list) => found.extend(list),
            Err(e) => errors.push(e),
        }
    }
    (found, if errors.is_empty() { None } else { Some(errors.join(" · ")) })
}

/// A tarefa da lista da tela (0: qualquer; depois a ordem de [`TASKS`]).
pub const TASKS: &[(Option<Task>, &str)] = &[
    (None, "Qualquer tarefa"),
    (Some(Task::Classification), "Classificação"),
    (Some(Task::MultiLabel), "Vários rótulos"),
    (Some(Task::Detection), "Detecção"),
    (Some(Task::Segmentation), "Segmentação"),
    (Some(Task::Keypoints), "Pontos-chave"),
    (Some(Task::Anomaly), "Anomalia"),
    (Some(Task::Similarity), "Semelhança"),
];

// ---- Baixar e criar o projeto (o comando `dataset` do worker, `hubdata.py`) ----

/// O que baixar.
#[derive(Clone, Debug)]
pub struct Download {
    /// O dataset no Hugging Face (`autor/nome`).
    pub repo: String,
    /// A pasta onde ele fica.
    pub dest: std::path::PathBuf,
    /// A tarefa pedida (`None`: a que os dados permitem).
    pub task: Option<Task>,
    /// No máximo quantas imagens (0: todas).
    pub max_images: usize,
    /// O texto do `FONTE.txt` gravado junto (a página e a licença).
    pub source_text: String,
}

/// O que o dataset tem, antes de baixar.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// `parquet`, `coco`, `yolo`, `folders` ou, no Roboflow e no Kaggle, `zip-*` e `zip`.
    pub source: String,
    pub task: Task,
    /// O tamanho do que vai ser baixado (com `max_images` 0: tudo).
    pub bytes: u64,
    pub images: u64,
    pub classes: Vec<String>,
    pub class_count: u64,
    pub notes: Vec<String>,
    /// O parquet é lido por grupos de linhas: o tamanho de um grupo (0: não se sabe).
    pub chunk_bytes: u64,
}

impl Plan {
    /// Quanto baixa com um limite de imagens (proporcional; o parquet é lido aos pedaços).
    pub fn bytes_for(&self, max_images: usize) -> u64 {
        if max_images == 0 || self.images == 0 || max_images as u64 >= self.images {
            return self.bytes;
        }
        let share = (self.bytes as f64 * max_images as f64 / self.images as f64).ceil() as u64;
        // Uma amostra pequena ainda baixa pelo menos um grupo de linhas inteiro.
        share.max(self.chunk_bytes).min(self.bytes)
    }

    /// A descrição para a tela e o MCP.
    pub fn describe(&self) -> String {
        let format = match self.source.as_str() {
            "coco" => "anotações COCO",
            "yolo" => "anotações YOLO",
            "folders" => "uma pasta por classe",
            "zip-coco" => "zip com anotações COCO",
            "zip-yolo" => "zip com anotações YOLO",
            "zip-folders" => "zip com uma pasta por classe",
            "zip" => "zip; o formato é visto ao extrair",
            _ => "parquet do Hugging Face",
        };
        let mut text = format!("{} ({format})", self.task.label());
        if self.class_count > 0 {
            let mut names = self.classes.iter().take(8).cloned().collect::<Vec<_>>().join(", ");
            if self.class_count as usize > self.classes.len().min(8) {
                names.push_str(", ...");
            }
            text.push_str(&format!(" · {} classes: {names}", self.class_count));
        }
        if self.images > 0 {
            text.push_str(&format!("\n{} imagens no dataset ({})", thousands(self.images), size_text(self.bytes)));
        }
        text
    }
}

/// 1234567 → "1,2 MB".
pub fn size_text(bytes: u64) -> String {
    let (value, unit) = if bytes >= 1_000_000_000 {
        (bytes as f64 / 1e9, "GB")
    } else if bytes >= 1_000_000 {
        (bytes as f64 / 1e6, "MB")
    } else {
        (bytes as f64 / 1e3, "KB")
    };
    format!("{value:.1} {unit}").replace('.', ",")
}

/// A tarefa pela chave do worker.
fn task_of(key: &str) -> Option<Task> {
    Task::ALL.iter().copied().find(|t| t.key() == key)
}

pub fn parse_plan(v: &Value) -> Option<Plan> {
    let strings = |key: &str| -> Vec<String> {
        v.get(key).and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
    };
    Some(Plan {
        source: v.get("source")?.as_str()?.to_string(),
        task: task_of(v.get("task")?.as_str()?)?,
        bytes: v.get("bytes").and_then(Value::as_u64).unwrap_or(0),
        images: v.get("images").and_then(Value::as_u64).unwrap_or(0),
        classes: strings("classes"),
        class_count: v.get("class_count").and_then(Value::as_u64).unwrap_or(0),
        notes: strings("notes"),
        chunk_bytes: v.get("chunk_bytes").and_then(Value::as_u64).unwrap_or(0),
    })
}

/// A pasta padrão de um dataset baixado: `%USERPROFILE%\.lerdo\datasets\<autor>__<nome>`, com um
/// número no fim se já existir.
pub fn default_dest(repo: &str) -> std::path::PathBuf {
    let clean: String = repo.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
    let clean = clean.replacen('_', "__", 1);
    let base = crate::store::app_dir().join("datasets");
    let mut dest = base.join(&clean);
    let mut n = 2;
    while dest.exists() {
        dest = base.join(format!("{clean}-{n}"));
        n += 1;
    }
    dest
}

/// O texto do `FONTE.txt`: de onde veio e a licença (para o crédito que a licença pede).
pub fn source_text(dataset: &Dataset) -> String {
    format!(
        "Dataset: {}\nPágina: {}\nLicença: {} ({})\n{}\n{}\nBaixado pelo Lerdo.\n",
        dataset.id,
        dataset.url,
        dataset.license.name,
        dataset.license.commercial.short(),
        dataset.license.note,
        dataset.license_extra
    )
}

/// Se o Lerdo baixa este dataset sozinho (`Err`: o motivo).
pub fn can_download(dataset: &Dataset) -> Result<(), String> {
    if crate::extsets::is_external(&dataset.id) {
        return crate::extsets::key_for(&dataset.id);
    }
    if dataset.source != "Hugging Face" {
        return Err("Esta base se baixa pela página oficial (os termos e o tamanho pedem): use Abrir a página.".into());
    }
    if dataset.gated && crate::keys::hf_token().is_none() {
        return Err("Este dataset pede login e o aceite dos termos no Hugging Face: aceite na página e grave o token em Chaves de acesso.".into());
    }
    Ok(())
}

/// Roda o comando `dataset` do worker até o fim. `on_progress` recebe a fração e o texto; `stop`
/// ligado derruba o processo. Devolve o evento final (`plan` ou `done`).
pub fn run_worker(
    download: &Download,
    plan: bool,
    stop: &std::sync::atomic::AtomicBool,
    on_progress: &mut dyn FnMut(f64, &str),
) -> Result<Value, String> {
    use crate::worker::{self, Output};
    use std::sync::atomic::Ordering;
    use std::sync::mpsc::RecvTimeoutError;

    if !crate::pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente): o Lerdo usa o Python dele para converter os datasets.".into());
    }
    crate::trainer::install()?;
    let jobs = crate::store::app_dir().join("datasets");
    std::fs::create_dir_all(&jobs).map_err(|e| format!("Não foi possível criar {}: {e}", jobs.display()))?;
    let job_path = jobs.join(format!("job-{}.json", std::process::id()));
    let job = json!({
        "repo": download.repo,
        "dest": download.dest.display().to_string(),
        "task": download.task.map(Task::key).unwrap_or_default(),
        "max_images": download.max_images,
        "plan": plan,
        "source_text": download.source_text,
    });
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    let mut cmd = crate::pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "dataset", "--job"]).arg(&job_path);
    crate::extsets::worker_env(&mut cmd);
    let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    let wanted = if plan { "plan" } else { "done" };
    let mut result = None;
    let mut error = None;
    let mut last_lines: Vec<String> = Vec::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            process.kill();
            let _ = std::fs::remove_file(&job_path);
            return Err("Parado.".into());
        }
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Output::Event(v)) => match v.get("type").and_then(Value::as_str).unwrap_or_default() {
                "progress" => on_progress(v.get("fraction").and_then(Value::as_f64).unwrap_or(0.0), v.get("message").and_then(Value::as_str).unwrap_or_default()),
                "stage" => on_progress(-1.0, v.get("message").and_then(Value::as_str).unwrap_or_default()),
                "error" => error = v.get("message").and_then(Value::as_str).map(str::to_string),
                kind if kind == wanted => result = Some(v),
                _ => {}
            },
            Ok(Output::Line(line)) => {
                last_lines.push(line);
                if last_lines.len() > 5 {
                    last_lines.remove(0);
                }
            }
            Ok(Output::Exit(_)) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    let _ = std::fs::remove_file(&job_path);
    match (result, error) {
        (Some(v), _) => Ok(v),
        (None, Some(e)) => Err(e),
        (None, None) => Err(format!("O Python parou sem terminar. {}", last_lines.join(" | "))),
    }
}

/// O projeto do dataset baixado (o evento `done` do worker), já gravado.
pub fn create_project(name: &str, done: &Value) -> Result<crate::store::Project, String> {
    use crate::store::{AnnFormat, DataSource, Project};

    let task = done.get("task").and_then(Value::as_str).and_then(task_of).ok_or("O worker não disse a tarefa do dataset.")?;
    let data = done.get("data").cloned().unwrap_or(Value::Null);
    let text = |key: &str| data.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let source = DataSource {
        dir: text("dir"),
        format: if text("format") == "coco" { AnnFormat::Coco } else { AnnFormat::Yolo },
        images: text("images"),
        labels: text("labels"),
        annotations: text("annotations"),
        classes: text("classes"),
        skip_unseen: false,
        ..DataSource::default()
    };
    source.check(task)?;
    let project = Project::new(name.to_string(), task, source);
    project.save()?;
    Ok(project)
}

/// O nome do projeto: o do dataset sem o autor.
pub fn project_name(repo: &str) -> String {
    // roboflow:espaco/projeto/3 → projeto; kaggle:autor/nome → nome.
    let repo = repo.strip_prefix("kaggle:").unwrap_or(repo);
    let repo = match repo.strip_prefix("roboflow:") {
        Some(rest) => rest.rsplit_once('/').map_or(rest, |(head, _)| head),
        None => repo,
    };
    repo.rsplit('/').next().unwrap_or(repo).replace(['_', '-'], " ").trim().to_string()
}
