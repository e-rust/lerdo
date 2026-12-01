//! Confere os dados de um projeto antes do treino: quantas imagens, quais categorias e o que
//! está faltando. Roda numa thread (pastas grandes no OneDrive demoram).

use std::path::{Path, PathBuf};

use crate::store::{AnnFormat, Project, Task};

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff"];
pub const VAL_NAMES: &[&str] = &["val", "valid", "validation"];
/// Quantas categorias a tela lista uma por uma.
const SHOWN: usize = 12;

/// O resultado: `ok` diz se dá para treinar; `text` vai para a tela.
pub struct Summary {
    pub ok: bool,
    pub text: String,
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

/// As imagens da pasta e das subpastas.
pub fn images_in(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(path);
            } else if is_image(&path) {
                found.push(path);
            }
        }
    }
    found
}

pub fn subdirs(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    names
}

fn fail(text: impl Into<String>) -> Summary {
    Summary { ok: false, text: text.into() }
}

pub fn scan(project: &Project) -> Summary {
    match (project.task, project.data.format) {
        (Task::Classification, _) => classification(Path::new(&project.data.dir)),
        (Task::Detection, AnnFormat::Yolo) => yolo(project),
        (Task::Detection, AnnFormat::Coco) => coco(project),
    }
}

fn classification(root: &Path) -> Summary {
    if !root.is_dir() {
        return fail(format!("A pasta não existe:\n{}", root.display()));
    }
    let train = root.join("train");
    let val = VAL_NAMES.iter().map(|n| root.join(n)).find(|p| p.is_dir());
    let (base, split) = match (&val, train.is_dir()) {
        (Some(_), true) => (train.clone(), true),
        _ => (root.to_path_buf(), false),
    };
    let classes = subdirs(&base);
    if classes.len() < 2 {
        return fail("São precisas pelo menos duas subpastas (uma por categoria), com as imagens dentro.");
    }
    let mut counts: Vec<(String, usize)> = classes
        .iter()
        .map(|c| {
            let mut n = images_in(&base.join(c)).len();
            if let (true, Some(v)) = (split, &val) {
                n += images_in(&v.join(c)).len();
            }
            (c.clone(), n)
        })
        .collect();
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    let mut text = format!(
        "{} categorias, {} imagens.\n{}\n",
        classes.len(),
        total,
        if split { "Divisão train/val da pasta." } else { "Validação: 20% de cada categoria." }
    );
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    for (name, n) in counts.iter().take(SHOWN) {
        text.push_str(&format!("\n{name}: {n}"));
    }
    if counts.len() > SHOWN {
        text.push_str(&format!("\n... e mais {}", counts.len() - SHOWN));
    }
    let few: Vec<&str> = counts.iter().filter(|(_, n)| *n < 2).map(|(c, _)| c.as_str()).collect();
    if !few.is_empty() {
        return fail(format!("{text}\n\nCategorias com menos de 2 imagens: {}.", few.join(", ")));
    }
    Summary { ok: true, text }
}

pub fn names_file(project: &Project, images: &Path, labels: &Path) -> Option<PathBuf> {
    if !project.data.classes.is_empty() {
        return Some(PathBuf::from(&project.data.classes));
    }
    let parent = images.parent().unwrap_or(images);
    [labels, images, parent]
        .iter()
        .flat_map(|d| ["classes.txt", "obj.names", "data.yaml", "data.yml"].map(|n| d.join(n)))
        .find(|p| p.is_file())
}

fn yolo(project: &Project) -> Summary {
    let images = PathBuf::from(&project.data.images);
    if !images.is_dir() {
        return fail(format!("A pasta das imagens não existe:\n{}", images.display()));
    }
    let labels = if !project.data.labels.is_empty() {
        PathBuf::from(&project.data.labels)
    } else {
        let sibling = images.parent().map(|p| p.join("labels"));
        sibling.filter(|p| p.is_dir()).unwrap_or_else(|| images.clone())
    };
    let files = images_in(&images);
    if files.is_empty() {
        return fail("Nenhuma imagem na pasta.");
    }
    let (mut with_labels, mut boxes, mut max_class) = (0usize, 0usize, -1i64);
    for image in &files {
        let rel = image.strip_prefix(&images).unwrap_or(image).with_extension("txt");
        let Ok(text) = std::fs::read_to_string(labels.join(rel)) else { continue };
        with_labels += 1;
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            if let Some(cls) = parts.next().and_then(|c| c.parse::<f64>().ok()) {
                if parts.count() >= 4 {
                    boxes += 1;
                    max_class = max_class.max(cls as i64);
                }
            }
        }
    }
    let names = names_file(project, &images, &labels);
    let mut text = format!(
        "{} imagens, {} com anotação, {} retângulos.\nAnotações em: {}",
        files.len(),
        with_labels,
        boxes,
        labels.display()
    );
    match &names {
        Some(p) => text.push_str(&format!("\nNomes das classes: {}", p.display())),
        None => text.push_str(&format!("\nSem arquivo de nomes: as classes viram classe_0..classe_{max_class}.")),
    }
    if boxes == 0 {
        return fail(format!("{text}\n\nNenhum retângulo encontrado: confira a pasta dos .txt."));
    }
    Summary { ok: true, text }
}

fn coco(project: &Project) -> Summary {
    let images = PathBuf::from(&project.data.images);
    if !images.is_dir() {
        return fail(format!("A pasta das imagens não existe:\n{}", images.display()));
    }
    let json = match std::fs::read_to_string(&project.data.annotations) {
        Ok(text) => text,
        Err(e) => return fail(format!("Não foi possível ler o arquivo COCO: {e}")),
    };
    let coco: serde_json::Value = match serde_json::from_str(&json) {
        Ok(v) => v,
        Err(e) => return fail(format!("O arquivo COCO não é um JSON válido: {e}")),
    };
    let count = |key: &str| coco.get(key).and_then(|v| v.as_array()).map_or(0, Vec::len);
    let categories: Vec<String> = coco
        .get("categories")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|c| c.get("name")?.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let mut text = format!(
        "{} imagens, {} retângulos, {} classes.",
        count("images"),
        count("annotations"),
        categories.len()
    );
    for name in categories.iter().take(SHOWN) {
        text.push_str(&format!("\n{name}"));
    }
    if categories.len() > SHOWN {
        text.push_str(&format!("\n... e mais {}", categories.len() - SHOWN));
    }
    if count("annotations") == 0 || categories.is_empty() {
        return fail(format!("{text}\n\nO arquivo não tem retângulos ou categorias."));
    }
    Summary { ok: true, text }
}
