//! Confere os dados de um projeto antes do treino: quantas imagens, quais categorias e o que
//! está faltando. Roda numa thread (pastas grandes no OneDrive demoram).

use std::path::{Path, PathBuf};

use crate::store::{AnnFormat, DataKind, Project, Task};

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff"];
pub const VAL_NAMES: &[&str] = &["val", "valid", "validation"];
/// Quantas categorias a tela lista uma por uma.
const SHOWN: usize = 12;

/// O resultado: `ok` diz se dá para treinar; `text` vai para a tela.
pub struct Summary {
    pub ok: bool,
    pub text: String,
}

/// As imagens de uma pasta e das subpastas, em ordem (até `limit`).
pub fn image_files(dir: &Path, limit: usize) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<std::path::PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
        entries.sort();
        // As subpastas depois dos arquivos desta, na ordem do nome.
        for path in entries.iter().rev().filter(|p| p.is_dir()) {
            pending.push(path.clone());
        }
        for path in entries.into_iter().filter(|p| is_image(p)) {
            found.push(path);
            if found.len() >= limit {
                return found;
            }
        }
    }
    found
}

pub fn is_image(path: &Path) -> bool {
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
    match (project.task, project.task.data(), project.data.format) {
        (Task::Anomaly, ..) => anomaly(Path::new(&project.data.dir)),
        (_, DataKind::Videos, _) => {
            let (ok, text) = crate::motion::summary(project);
            Summary { ok, text }
        }
        (_, DataKind::Folders, _) => classification(Path::new(&project.data.dir)),
        (_, DataKind::Csv, _) => multilabel(project),
        (_, DataKind::Annotated, AnnFormat::Yolo) => yolo(project),
        (_, DataKind::Annotated, AnnFormat::Coco) => coco(project),
        (_, DataKind::Table, _) => {
            let (ok, text) = crate::tables::summary(project);
            Summary { ok, text }
        }
    }
}

/// O nome das pastas de peças boas na anomalia (sem diferença de maiúsculas).
pub const NORMAL_NAMES: &[&str] = &["good", "normal", "ok", "bom", "boa", "boas", "bons"];

pub fn is_normal(name: &str) -> bool {
    NORMAL_NAMES.contains(&name.to_lowercase().as_str())
}

/// As pastas de uma anomalia: as bases (a raiz, ou `train/` e `test/` no jeito do MVTec AD).
pub fn anomaly_bases(root: &Path) -> Vec<PathBuf> {
    let (train, test) = (root.join("train"), root.join("test"));
    if train.is_dir() && test.is_dir() { vec![train, test] } else { vec![root.to_path_buf()] }
}

/// Anomalia: as subpastas de peças boas (good, normal, ok...) e as de defeitos; com `train/` e
/// `test/` (o jeito do MVTec AD), o treino é `train/good` e a validação, o `test/`.
fn anomaly(root: &Path) -> Summary {
    if !root.is_dir() {
        return fail(format!("A pasta não existe:\n{}", root.display()));
    }
    let bases = anomaly_bases(root);
    let mvtec = bases.len() == 2;
    let mut normal = 0usize;
    let mut defects: Vec<(String, usize)> = Vec::new();
    for base in &bases {
        for name in subdirs(base) {
            let n = images_in(&base.join(&name)).len();
            if is_normal(&name) {
                normal += n;
            } else if let Some(d) = defects.iter_mut().find(|(d, _)| *d == name) {
                d.1 += n;
            } else {
                defects.push((name, n));
            }
        }
    }
    if normal == 0 {
        return fail(format!(
            "Nenhuma imagem de peça boa: ponha as boas numa subpasta chamada {} (e os defeitos noutras).",
            NORMAL_NAMES[..5].join(", ")
        ));
    }
    let bad: usize = defects.iter().map(|(_, n)| n).sum();
    let mut text = format!(
        "{normal} imagens boas, {bad} com defeito ({} tipos).\n{}",
        defects.len(),
        if mvtec { "Divisão train/test da pasta (o treino usa só train/good)." } else { "Treino: 80% das boas. Validação: 20% das boas e os defeitos." }
    );
    for (name, n) in defects.iter().take(SHOWN) {
        text.push_str(&format!("\n{name}: {n}"));
    }
    if bad == 0 {
        text.push_str("\n\nSem fotos de defeito, o limite sai só das peças boas (o percentil da aba Avançado).");
    }
    if normal < 5 {
        return fail(format!("{text}\n\nSão precisas pelo menos 5 imagens boas."));
    }
    Summary { ok: true, text }
}

/// Vários rótulos: a pasta das imagens e o CSV (`arquivo,rotulos`, os rótulos separados por `;`).
fn multilabel(project: &Project) -> Summary {
    let images = PathBuf::from(&project.data.images);
    if !images.is_dir() {
        return fail(format!("A pasta das imagens não existe:\n{}", images.display()));
    }
    let rows = match read_label_csv(Path::new(&project.data.annotations)) {
        Ok(rows) => rows,
        Err(e) => return fail(e),
    };
    let found = rows.iter().filter(|(file, _)| images.join(file).is_file()).count();
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (_, labels) in &rows {
        for label in labels {
            match counts.iter_mut().find(|(l, _)| l == label) {
                Some(c) => c.1 += 1,
                None => counts.push((label.clone(), 1)),
            }
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    let mut text =
        format!("{} imagens no CSV ({found} encontradas na pasta), {} rótulos.\nValidação: 20% das imagens.\n", rows.len(), counts.len());
    for (name, n) in counts.iter().take(SHOWN) {
        text.push_str(&format!("\n{name}: {n}"));
    }
    if counts.len() > SHOWN {
        text.push_str(&format!("\n... e mais {}", counts.len() - SHOWN));
    }
    if found < 4 || counts.is_empty() {
        return fail(format!("{text}\n\nO CSV precisa de imagens que existam na pasta e de rótulos."));
    }
    Summary { ok: true, text }
}

/// As linhas do CSV dos vários rótulos: o arquivo (relativo à pasta das imagens) e os rótulos. A
/// primeira coluna é o arquivo; o resto, os rótulos, separados por `;` ou `|` (ou em colunas).
/// Um cabeçalho (`arquivo`, `file`, `image`...) fica de fora.
pub fn read_label_csv(path: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Não foi possível ler o CSV: {e}"))?;
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let separator = if line.contains('\t') { '\t' } else { ',' };
        let mut cells = line.split(separator).map(|c| c.trim().trim_matches('"'));
        let Some(file) = cells.next().filter(|f| !f.is_empty()) else { continue };
        if i == 0 && ["arquivo", "file", "filename", "image", "imagem"].contains(&file.to_lowercase().as_str()) {
            continue;
        }
        let labels: Vec<String> =
            cells.flat_map(|c| c.split([';', '|'])).map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
        rows.push((file.to_string(), labels));
    }
    Ok(rows)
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
    // Os números depois da classe: 4 na caixa; o contorno tem 3 pontos ou mais (6 números); os
    // pontos-chave vêm depois da caixa (4 + 2 ou 3 por ponto).
    let (min_values, noun) = match project.task {
        Task::Segmentation => (6, "contornos"),
        Task::Keypoints => (6, "objetos com pontos"),
        _ => (4, "retângulos"),
    };
    for image in &files {
        let rel = image.strip_prefix(&images).unwrap_or(image).with_extension("txt");
        let Ok(text) = std::fs::read_to_string(labels.join(rel)) else { continue };
        with_labels += 1;
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            if let Some(cls) = parts.next().and_then(|c| c.parse::<f64>().ok()) {
                if parts.count() >= min_values {
                    boxes += 1;
                    max_class = max_class.max(cls as i64);
                }
            }
        }
    }
    let names = names_file(project, &images, &labels);
    let unseen = if project.data.skip_unseen && with_labels < files.len() {
        format!(" (as {} não anotadas ficam fora do treino)", files.len() - with_labels)
    } else {
        String::new()
    };
    let mut text = format!(
        "{} imagens, {} com anotação{unseen}, {} {noun}.\nAnotações em: {}",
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
        if project.data.skip_unseen {
            return fail(format!("{text}\n\nAinda não há {noun}: desenhe-os na aba Anotar."));
        }
        return fail(format!("{text}\n\nNenhuma anotação ({noun}) encontrada: confira a pasta dos .txt."));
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
    let annotations = coco.get("annotations").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let has = |key: &str| annotations.iter().filter(|a| a.get(key).is_some_and(|v| v.as_array().is_some_and(|x| !x.is_empty()))).count();
    let (objects, noun) = match project.task {
        Task::Segmentation => (has("segmentation"), "contornos"),
        Task::Keypoints => (has("keypoints"), "objetos com pontos"),
        _ => (annotations.len(), "retângulos"),
    };
    let mut text = format!("{} imagens, {objects} {noun}, {} classes.", count("images"), categories.len());
    for name in categories.iter().take(SHOWN) {
        text.push_str(&format!("\n{name}"));
    }
    if categories.len() > SHOWN {
        text.push_str(&format!("\n... e mais {}", categories.len() - SHOWN));
    }
    if objects == 0 || categories.is_empty() {
        return fail(format!("{text}\n\nO arquivo não tem {noun} ou categorias."));
    }
    Summary { ok: true, text }
}
