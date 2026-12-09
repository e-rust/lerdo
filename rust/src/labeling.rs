//! Rotular pela Galeria: mover uma imagem para outra categoria (a pasta dela, na classificação,
//! na anomalia e na semelhança) e trocar os rótulos de uma imagem no CSV dos vários rótulos.

use std::path::{Path, PathBuf};

use crate::scan;
use crate::store::{DataKind, Project, Task};

/// O que a Galeria deixa mudar numa imagem do projeto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Mover entre as pastas das categorias.
    Folders,
    /// Os rótulos no CSV.
    Labels,
    /// As formas (caixas, contornos, pontos): pela aba Anotar.
    Shapes,
}

pub fn mode(project: &Project) -> Mode {
    match project.task.data() {
        // O movimento não anota imagens (a aba Trechos marca os vídeos): a aba Anotar fica escondida.
        // A tabela também não anota imagens (as colunas mudam na aba Dados).
        DataKind::Folders | DataKind::Videos | DataKind::Table => Mode::Folders,
        DataKind::Csv => Mode::Labels,
        DataKind::Annotated => Mode::Shapes,
    }
}

/// O nome de uma categoria nova: vira o nome de uma pasta.
pub fn valid_category(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Dê um nome à categoria.".into());
    }
    if name == "." || name == ".." || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) || name.ends_with('.') {
        return Err("O nome da categoria vira uma pasta: sem / \\ : * ? \" < > | e sem ponto no fim.".into());
    }
    Ok(name.to_string())
}

/// Um nome livre na pasta: `foto.jpg`, senão `foto-2.jpg`, `foto-3.jpg`...
fn free_name(dir: &Path, file: &Path) -> PathBuf {
    let name = file.file_name().unwrap_or_default();
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let ext = file.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..).map(|n| dir.join(format!("{stem}-{n}{ext}"))).find(|p| !p.exists()).expect("um nome livre")
}

/// Move a imagem para a categoria `category`, na mesma base dela (o `train` continua `train`, o
/// `val` continua `val`). Na anomalia, "boa" é a pasta das boas daquela base (`good`, se não há).
/// Devolve o caminho novo.
pub fn move_to_category(project: &Project, image: &Path, category: &str) -> Result<PathBuf, String> {
    if mode(project) != Mode::Folders {
        return Err("Só as tarefas com uma pasta por categoria movem imagens entre categorias.".into());
    }
    let category = valid_category(category)?;
    let from_dir = image.parent().ok_or("A imagem não está numa pasta de categoria.")?;
    let base = from_dir.parent().ok_or("A imagem não está numa pasta de categoria.")?;
    let root = Path::new(&project.data.dir);
    if !base.starts_with(root) {
        return Err(format!("A imagem não está na pasta do projeto ({}).", root.display()));
    }
    let folder = if project.task == Task::Anomaly && category == "boa" {
        scan::subdirs(base).into_iter().find(|n| scan::is_normal(n)).unwrap_or_else(|| "good".into())
    } else {
        category
    };
    let to_dir = base.join(&folder);
    if to_dir == from_dir {
        return Ok(image.to_path_buf());
    }
    std::fs::create_dir_all(&to_dir).map_err(|e| format!("Não foi possível criar {}: {e}", to_dir.display()))?;
    let target = free_name(&to_dir, image);
    if std::fs::rename(image, &target).is_err() {
        // Outro disco: copia e apaga a de antes.
        std::fs::copy(image, &target).map_err(|e| format!("Não foi possível mover {}: {e}", image.display()))?;
        std::fs::remove_file(image).map_err(|e| format!("A cópia foi feita, mas {} não saiu: {e}", image.display()))?;
    }
    Ok(target)
}

/// Os rótulos digitados: separados por `;`, `,` ou `|`, sem repetir.
pub fn parse_labels(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for label in text.split([';', ',', '|']).map(str::trim).filter(|l| !l.is_empty()) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(label)) {
            out.push(label.to_string());
        }
    }
    out
}

/// O caminho da imagem como o CSV guarda (relativo à pasta das imagens, com `/`).
fn csv_name(project: &Project, image: &Path) -> String {
    let images = Path::new(&project.data.images);
    image.strip_prefix(images).unwrap_or(image).to_string_lossy().replace('\\', "/")
}

/// Troca os rótulos da imagem no CSV (a linha dela; sem linha, uma no fim). O resto do arquivo
/// fica como está.
pub fn set_labels(project: &Project, image: &Path, labels: &[String]) -> Result<(), String> {
    if mode(project) != Mode::Labels {
        return Err("Só os vários rótulos guardam os rótulos num CSV.".into());
    }
    if labels.iter().any(|l| l.contains(['\n', '\r', '"', '\t'])) {
        return Err("Um rótulo é uma linha só, sem aspas nem tabulação.".into());
    }
    let path = Path::new(&project.data.annotations);
    let text = std::fs::read_to_string(path).map_err(|e| format!("Não foi possível ler o CSV: {e}"))?;
    let bom = text.starts_with('\u{feff}');
    let body = text.trim_start_matches('\u{feff}');
    let wanted = csv_name(project, image).to_lowercase();
    let line_of = |file: &str| format!("{file},{}", labels.join(";"));
    let mut found = false;
    let mut lines: Vec<String> = body
        .lines()
        .map(|line| {
            let separator = if line.contains('\t') { '\t' } else { ',' };
            let file = line.split(separator).next().unwrap_or("").trim().trim_matches('"');
            if !found && file.replace('\\', "/").to_lowercase() == wanted {
                found = true;
                line_of(file)
            } else {
                line.to_string()
            }
        })
        .collect();
    if !found {
        lines.push(line_of(&csv_name(project, image)));
    }
    let mut out = if bom { "\u{feff}".to_string() } else { String::new() };
    out.push_str(&lines.join("\n"));
    out.push('\n');
    let part = path.with_extension("part");
    std::fs::write(&part, out).map_err(|e| format!("Não foi possível gravar o CSV: {e}"))?;
    std::fs::rename(&part, path).map_err(|e| format!("Não foi possível gravar o CSV: {e}"))
}
