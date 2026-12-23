//! As imagens de um projeto para a galeria e para os testes: cada uma com a categoria
//! (classificação, anomalia, semelhança), os rótulos (vários rótulos) ou as caixas (detecção, com
//! o contorno na segmentação e os pontos nos pontos-chave), lidas das mesmas pastas e arquivos do
//! treino.
//!
//! Também o desenho de uma grade de miniaturas (`fraMiniatura`) e das caixas (`fraCaixa`)
//! sobre uma imagem, usado pela galeria, pelos testes e pelas prévias.

use std::path::{Path, PathBuf};

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;

use crate::generated::{FlowLayout, FraCaixa, FraMiniatura, Panel};
use crate::scan::{anomaly_bases, images_in, is_normal, names_file, read_label_csv, subdirs, VAL_NAMES};
use crate::store::{AnnFormat, DataKind, Project, Task};

/// As ligações entre os pontos-chave (índices a partir de 0), para desenhar o esqueleto.
pub type Skeleton = std::sync::Arc<Vec<(usize, usize)>>;

/// Uma caixa normalizada (0..1, canto de cima à esquerda, largura e altura).
#[derive(Clone, Debug, Default)]
pub struct NormBox {
    pub label: String,
    /// O índice da classe (a cor da caixa).
    pub class: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// A confiança, nas caixas que o modelo previu.
    pub score: Option<f32>,
    /// Segmentação: o contorno do objeto (0..1 na imagem).
    pub polygon: Vec<(f32, f32)>,
    /// Pontos-chave: x, y (0..1) e a visibilidade (0: fora; anotado) ou a confiança (previsto).
    pub points: Vec<(f32, f32, f32)>,
    pub skeleton: Skeleton,
}

impl NormBox {
    /// Tem algo para desenhar além da caixa (um contorno ou pontos).
    pub fn has_shape(&self) -> bool {
        !self.polygon.is_empty() || !self.points.is_empty()
    }
}

/// Uma imagem do projeto (ou testada).
#[derive(Clone, Debug)]
pub struct Sample {
    pub path: PathBuf,
    /// A categoria (classificação) ou um resumo das caixas (detecção).
    pub label: String,
    pub boxes: Vec<NormBox>,
    /// O tamanho em pixels, quando já se sabe (o COCO traz; senão, lido do cabeçalho).
    pub size: Option<(u32, u32)>,
}

/// As categorias e as imagens do projeto.
pub struct Listing {
    pub classes: Vec<String>,
    pub samples: Vec<Sample>,
}

pub fn list(project: &Project) -> Result<Listing, String> {
    match (project.task, project.task.data(), project.data.format) {
        (Task::Anomaly, ..) => anomaly(Path::new(&project.data.dir)),
        (_, DataKind::Videos, _) => Err("O movimento usa vídeos: veja e marque na aba Trechos.".into()),
        (_, DataKind::Table, _) => Err("A tabela não tem imagens: veja as linhas na aba Dados.".into()),
        (_, DataKind::Folders, _) => classification(Path::new(&project.data.dir)),
        (_, DataKind::Csv, _) => multilabel(project),
        (_, DataKind::Annotated, AnnFormat::Yolo) => yolo(project),
        (_, DataKind::Annotated, AnnFormat::Coco) => coco(project),
    }
}

/// Anomalia: as boas viram "boa" e cada defeito, o nome da pasta dele.
fn anomaly(root: &Path) -> Result<Listing, String> {
    let mut classes = vec!["boa".to_string()];
    let mut samples = Vec::new();
    for base in anomaly_bases(root) {
        for name in subdirs(&base) {
            let label = if is_normal(&name) { "boa".to_string() } else { name.clone() };
            if !classes.contains(&label) {
                classes.push(label.clone());
            }
            let mut files = images_in(&base.join(&name));
            files.sort();
            samples.extend(files.into_iter().map(|path| Sample { path, label: label.clone(), boxes: Vec::new(), size: None }));
        }
    }
    if samples.is_empty() {
        return Err("A pasta não tem subpastas com imagens.".into());
    }
    Ok(Listing { classes, samples })
}

/// A legenda de uma imagem sem nenhum rótulo (vários rótulos).
pub const NO_LABELS: &str = "nenhum rótulo";

/// Vários rótulos: os rótulos de cada imagem, do CSV (a legenda é a lista deles).
fn multilabel(project: &Project) -> Result<Listing, String> {
    let images = PathBuf::from(&project.data.images);
    let rows = read_label_csv(Path::new(&project.data.annotations))?;
    let mut classes: Vec<String> = rows.iter().flat_map(|(_, l)| l.iter().cloned()).collect();
    classes.sort();
    classes.dedup();
    let samples = rows
        .into_iter()
        .map(|(file, labels)| Sample {
            path: images.join(file),
            label: if labels.is_empty() { NO_LABELS.into() } else { labels.join(", ") },
            boxes: Vec::new(),
            size: None,
        })
        .filter(|s| s.path.is_file())
        .collect();
    Ok(Listing { classes, samples })
}

/// `kpt_shape: [K, 3]` e `skeleton` de um `data.yaml` (pontos-chave no YOLO).
fn yolo_keypoints(yaml: Option<&Path>) -> (Option<usize>, Skeleton) {
    let Some(text) = yaml.and_then(|p| std::fs::read_to_string(p).ok()) else { return (None, Skeleton::default()) };
    let numbers = |line: &str| -> Vec<usize> {
        line.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
    };
    let mut dims = None;
    let mut skeleton = Vec::new();
    let mut in_skeleton = false;
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("kpt_shape:") {
            dims = numbers(rest).get(1).copied();
            in_skeleton = false;
        } else if let Some(rest) = t.strip_prefix("skeleton:") {
            let n = numbers(rest);
            skeleton.extend(n.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])));
            in_skeleton = true;
        } else if in_skeleton && t.starts_with('-') {
            let n = numbers(t);
            if n.len() == 2 {
                skeleton.push((n[0], n[1]));
            }
        } else if !t.is_empty() && !line.starts_with([' ', '\t']) {
            in_skeleton = false;
        }
    }
    (dims, std::sync::Arc::new(skeleton))
}

fn classification(root: &Path) -> Result<Listing, String> {
    let train = root.join("train");
    let val = VAL_NAMES.iter().map(|n| root.join(n)).find(|p| p.is_dir());
    let bases: Vec<PathBuf> = match (&val, train.is_dir()) {
        (Some(v), true) => vec![train.clone(), v.clone()],
        _ => vec![root.to_path_buf()],
    };
    let classes = subdirs(&bases[0]);
    if classes.is_empty() {
        return Err("A pasta não tem subpastas de categoria.".into());
    }
    let mut samples = Vec::new();
    for class in &classes {
        for base in &bases {
            let mut files = images_in(&base.join(class));
            files.sort();
            samples.extend(files.into_iter().map(|path| Sample { path, label: class.clone(), boxes: Vec::new(), size: None }));
        }
    }
    Ok(Listing { classes, samples })
}

/// Os nomes das classes de um `classes.txt`/`obj.names` (um por linha) ou de um `data.yaml`
/// (`names: [a, b]`, a lista com `- a` ou o mapa `0: a`).
pub fn read_names(path: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let yaml = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"));
    if !yaml {
        return text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
    }
    let clean = |s: &str| s.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
    let mut lines = text.lines().skip_while(|l| !l.trim_start().starts_with("names:"));
    let Some(first) = lines.next() else { return Vec::new() };
    let rest = first.trim_start().trim_start_matches("names:").trim();
    if let Some(inline) = rest.strip_prefix('[') {
        return inline.trim_end_matches(']').split(',').map(clean).filter(|s| !s.is_empty()).collect();
    }
    let mut names = Vec::new();
    for line in lines {
        let t = line.trim();
        if t.is_empty() || !line.starts_with([' ', '\t', '-']) {
            break;
        }
        if let Some(item) = t.strip_prefix('-') {
            names.push(clean(item));
        } else if let Some((_, value)) = t.split_once(':') {
            names.push(clean(value));
        }
    }
    names
}

fn yolo(project: &Project) -> Result<Listing, String> {
    let images = PathBuf::from(&project.data.images);
    if !images.is_dir() {
        return Err(format!("A pasta das imagens não existe: {}", images.display()));
    }
    let labels = if !project.data.labels.is_empty() {
        PathBuf::from(&project.data.labels)
    } else {
        images.parent().map(|p| p.join("labels")).filter(|p| p.is_dir()).unwrap_or_else(|| images.clone())
    };
    let names = names_file(project, &images, &labels);
    let mut classes = names.as_deref().map(read_names).unwrap_or_default();
    let yaml = names.as_deref().filter(|p| p.extension().is_some_and(|e| e == "yaml" || e == "yml"));
    let (dims, skeleton) = yolo_keypoints(yaml);
    let mut files = images_in(&images);
    files.sort();
    let mut samples = Vec::new();
    for path in files {
        let rel = path.strip_prefix(&images).unwrap_or(&path).with_extension("txt");
        let mut boxes = Vec::new();
        let read = std::fs::read_to_string(labels.join(rel));
        let seen = read.is_ok();
        if let Ok(text) = read {
            for line in text.lines() {
                let v: Vec<f32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                if v.len() < 5 {
                    continue;
                }
                let class = v[0] as usize;
                while classes.len() <= class {
                    classes.push(format!("classe_{}", classes.len()));
                }
                let mut b = NormBox { label: classes[class].clone(), class, ..NormBox::default() };
                match project.task {
                    // O contorno: x1 y1 x2 y2 ...; a caixa sai dele.
                    Task::Segmentation if v.len() >= 7 => {
                        b.polygon = v[1..].chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect();
                        let (xs, ys): (Vec<f32>, Vec<f32>) = b.polygon.iter().copied().unzip();
                        let (x0, x1) = (xs.iter().copied().fold(1.0, f32::min), xs.iter().copied().fold(0.0, f32::max));
                        let (y0, y1) = (ys.iter().copied().fold(1.0, f32::min), ys.iter().copied().fold(0.0, f32::max));
                        (b.x, b.y, b.w, b.h) = (x0, y0, x1 - x0, y1 - y0);
                    }
                    _ => (b.x, b.y, b.w, b.h) = (v[1] - v[3] / 2.0, v[2] - v[4] / 2.0, v[3], v[4]),
                }
                if project.task == Task::Keypoints && v.len() > 5 {
                    let rest = &v[5..];
                    let dims = dims.unwrap_or(if rest.len() % 3 == 0 { 3 } else { 2 });
                    b.points = rest.chunks(dims).filter(|c| c.len() >= 2).map(|c| (c[0], c[1], c.get(2).copied().unwrap_or(2.0))).collect();
                    b.skeleton = skeleton.clone();
                }
                boxes.push(b);
            }
        }
        let label = if seen { boxes_label(&boxes) } else { NOT_SEEN.to_string() };
        samples.push(Sample { label, path, boxes, size: None });
    }
    Ok(Listing { classes, samples })
}

/// A legenda de uma imagem sem `.txt` (ainda não vista na aba Anotar).
pub const NOT_SEEN: &str = "não anotada";

fn coco(project: &Project) -> Result<Listing, String> {
    let images = PathBuf::from(&project.data.images);
    let text = std::fs::read_to_string(&project.data.annotations).map_err(|e| format!("Não foi possível ler o COCO: {e}"))?;
    let coco: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("O COCO não é um JSON válido: {e}"))?;
    let arr = |k: &str| coco.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut categories: Vec<(i64, String)> = arr("categories")
        .iter()
        .filter_map(|c| Some((c.get("id")?.as_i64()?, c.get("name")?.as_str()?.to_string())))
        .collect();
    categories.sort();
    let classes: Vec<String> = categories.iter().map(|(_, n)| n.clone()).collect();
    let index = |id: i64| categories.iter().position(|(c, _)| *c == id);
    // O esqueleto da primeira categoria com pontos (o COCO numera os pontos a partir de 1).
    let skeleton: Skeleton = std::sync::Arc::new(
        arr("categories")
            .iter()
            .find_map(|c| c.get("skeleton")?.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|pair| {
                let p = pair.as_array()?;
                Some((p.first()?.as_u64()?.checked_sub(1)? as usize, p.get(1)?.as_u64()?.checked_sub(1)? as usize))
            })
            .collect(),
    );
    let numbers = |v: Option<&serde_json::Value>| -> Vec<f64> {
        v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default()
    };
    let mut by_image: std::collections::HashMap<i64, Vec<(usize, [f64; 4], Vec<f64>, Vec<f64>)>> = std::collections::HashMap::new();
    for ann in arr("annotations") {
        let (Some(img), Some(cat)) = (ann.get("image_id").and_then(|v| v.as_i64()), ann.get("category_id").and_then(|v| v.as_i64())) else { continue };
        let b = numbers(ann.get("bbox"));
        // O maior contorno do objeto (o RLE fica de fora: só a caixa).
        let polygon = ann
            .get("segmentation")
            .and_then(|s| s.as_array())
            .and_then(|parts| parts.iter().map(|p| numbers(Some(p))).max_by_key(Vec::len))
            .unwrap_or_default();
        let points = numbers(ann.get("keypoints"));
        if let (Some(class), 4) = (index(cat), b.len()) {
            by_image.entry(img).or_default().push((class, [b[0], b[1], b[2], b[3]], polygon, points));
        }
    }
    let mut samples = Vec::new();
    for img in arr("images") {
        let (Some(id), Some(name)) = (img.get("id").and_then(|v| v.as_i64()), img.get("file_name").and_then(|v| v.as_str())) else { continue };
        let mut path = images.join(name);
        if !path.is_file() {
            path = images.join(Path::new(name).file_name().unwrap_or_default());
        }
        let size = match (img.get("width").and_then(|v| v.as_u64()), img.get("height").and_then(|v| v.as_u64())) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some((w as u32, h as u32)),
            _ => image_size(&path),
        };
        let Some((w, h)) = size else { continue };
        let boxes: Vec<NormBox> = by_image
            .get(&id)
            .map(|list| {
                let (fw, fh) = (f64::from(w), f64::from(h));
                list.iter()
                    .map(|(class, b, polygon, points)| NormBox {
                        label: classes[*class].clone(),
                        class: *class,
                        x: (b[0] / fw) as f32,
                        y: (b[1] / fh) as f32,
                        w: (b[2] / fw) as f32,
                        h: (b[3] / fh) as f32,
                        polygon: polygon.chunks(2).filter(|c| c.len() == 2).map(|c| ((c[0] / fw) as f32, (c[1] / fh) as f32)).collect(),
                        points: points.chunks(3).filter(|c| c.len() == 3).map(|c| ((c[0] / fw) as f32, (c[1] / fh) as f32, c[2] as f32)).collect(),
                        skeleton: if points.is_empty() { Skeleton::default() } else { skeleton.clone() },
                        score: None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        samples.push(Sample { label: boxes_label(&boxes), path, boxes, size });
    }
    Ok(Listing { classes, samples })
}

/// "2 caixas: gato, cachorro" para a legenda da miniatura.
pub fn boxes_label(boxes: &[NormBox]) -> String {
    let mut names: Vec<&str> = boxes.iter().map(|b| b.label.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    match boxes.len() {
        0 => "sem caixas".into(),
        1 => format!("1 caixa: {}", names.join(", ")),
        n => format!("{n} caixas: {}", names.join(", ")),
    }
}

/// O tamanho em pixels, lido só do cabeçalho do arquivo.
pub fn image_size(path: &Path) -> Option<(u32, u32)> {
    imagesize::size(path).ok().map(|s| (s.width as u32, s.height as u32))
}

/// As cores das caixas, por classe: tokens do tema, não cores fixas.
pub const BOX_COLORS: &[&str] = &["primary", "success", "warning", "danger", "info", "accent"];

/// Desenha as caixas sobre uma imagem mostrada com `fit: contain` numa área `area` (o
/// tamanho do componente que tem a imagem e recebe as caixas). Apaga as caixas de antes
/// (todo filho de `layer` que não é `keep`).
pub fn draw_boxes(ui: &mut Ui, layer: ComponentId, keep: ComponentId, area: (f32, f32), size: Option<(u32, u32)>, boxes: &[NormBox]) {
    let old: Vec<ComponentId> = ui.children(layer).iter().copied().filter(|c| *c != keep).collect();
    ui.free_many(&old);
    let Some((iw, ih)) = size.filter(|(w, h)| *w > 0 && *h > 0) else { return };
    let (aw, ah) = area;
    if aw <= 0.0 || ah <= 0.0 {
        return;
    }
    // A imagem com `contain`: a escala que cabe e as faixas em volta.
    let scale = (aw / iw as f32).min(ah / ih as f32);
    let (dw, dh) = (iw as f32 * scale, ih as f32 * scale);
    let (ox, oy) = ((aw - dw) / 2.0, (ah - dh) / 2.0);
    for b in boxes {
        let Ok(frame) = FraCaixa::create_in(ui, layer) else { continue };
        frame.form.set_left(ui, f64::from(ox + b.x * dw));
        frame.form.set_top(ui, f64::from(oy + b.y * dh));
        frame.form.set_width(ui, f64::from((b.w * dw).max(2.0)));
        frame.form.set_height(ui, f64::from((b.h * dh).max(2.0)));
        let color = BOX_COLORS[b.class % BOX_COLORS.len()];
        let text = match b.score {
            Some(s) => format!("{} {:.0}%", b.label, s * 100.0),
            None => b.label.clone(),
        };
        frame.lblCaixa.set_text(ui, text);
        frame.rcCaixa.set_stroke(ui, ColorRef::token(color));
        frame.lblCaixa.set_text_color(ui, ColorRef::token(color));
    }
}

/// O tamanho de um componente já posto na tela (0 antes da primeira arrumação).
pub fn size_of(ui: &mut Ui, id: ComponentId) -> (f32, f32) {
    ui.bounds(id).map_or((0.0, 0.0), |b| (b.width, b.height))
}

/// Uma miniatura para a grade.
pub struct Thumb {
    pub path: PathBuf,
    pub title: String,
    pub detail: String,
    pub boxes: Vec<NormBox>,
    pub size: Option<(u32, u32)>,
}

/// O tamanho do `fraMiniatura` (três por linha na janela padrão, com a prévia ao lado).
pub const CARD_W: f32 = 164.0;
pub const CARD_H: f32 = 180.0;
pub const GAP: f32 = 12.0;
/// A área da imagem dentro do cartão (o cartão menos o enchimento e as legendas).
const PHOTO: (f32, f32) = (CARD_W - 12.0, CARD_H - 12.0 - 42.0);

/// Refaz a grade: uma miniatura por item, com as caixas; `on_click(i)` ao clicar na i-ésima.
/// A altura da grade é a das linhas, para o `ScrollBox` rolar até a última.
/// Marca a miniatura `selected` (o índice na grade) com a borda de destaque; as outras
/// voltam à borda fina do `fraMiniatura`.
pub fn mark_selected(ui: &mut Ui, cards: &[Panel], selected: Option<usize>) {
    for (i, card) in cards.iter().enumerate() {
        let on = selected == Some(i);
        card.set_stroke(ui, ColorRef::token(if on { "primary" } else { "text_muted/30" }));
        card.set_stroke_width(ui, if on { 2.5 } else { 1.0 });
    }
}

/// O lado maior da miniatura em pixels (a foto do cartão numa tela com escala 1,5).
const THUMB_PX: u32 = 240;
/// Miniaturas por thread: as de uma página saem em paralelo, e as primeiras aparecem logo.
const THUMB_BATCH: usize = 6;
/// Quantas miniaturas o cache guarda (cerca de 230 KB cada).
const CACHE_MAX: usize = 400;

/// Uma miniatura pronta, o tamanho da imagem original (para as caixas) e os pixels (para pintar
/// contornos e pontos por cima, sem ler o arquivo de novo).
type Ready = (aylis::core::Image, (u32, u32), std::sync::Arc<::image::RgbaImage>);
type CacheKey = (PathBuf, Option<std::time::SystemTime>);

/// As miniaturas já feitas: voltar a uma página não lê os arquivos de novo. A data do
/// arquivo entra na chave: uma imagem trocada é lida de novo.
static CACHE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<CacheKey, Ready>>> =
    std::sync::LazyLock::new(Default::default);

/// Lê e reduz uma imagem (numa thread: os arquivos no OneDrive e as fotos grandes demoram).
/// `None`: o formato não decodifica aqui (o cartão usa o arquivo como é).
fn cache_key(path: &Path) -> CacheKey {
    (path.to_path_buf(), std::fs::metadata(path).and_then(|m| m.modified()).ok())
}

fn cached(key: &CacheKey) -> Option<Ready> {
    CACHE.lock().ok().and_then(|c| c.get(key).cloned())
}

fn thumbnail(path: &Path) -> Option<Ready> {
    let key = cache_key(path);
    if let Some(hit) = cached(&key) {
        return Some(hit);
    }
    let bytes = std::fs::read(path).ok()?;
    let full = ::image::load_from_memory(&bytes).ok()?;
    let size = (full.width(), full.height());
    let small = if size.0 > THUMB_PX || size.1 > THUMB_PX { full.thumbnail(THUMB_PX, THUMB_PX) } else { full };
    let rgba = small.to_rgba8();
    let pixels = std::sync::Arc::new(rgba.clone());
    let ready = (aylis::core::Image::rgba(rgba.width(), rgba.height(), rgba.into_raw()), size, pixels);
    if let Ok(mut cache) = CACHE.lock() {
        if cache.len() >= CACHE_MAX {
            cache.clear();
        }
        cache.insert(key, ready.clone());
    }
    Some(ready)
}

/// Faz já a miniatura de um arquivo pequeno (a cópia da prévia, de até 800 px): o cartão dele
/// entra com a foto, sem passar vazio pela grade refeita.
pub fn preload(path: &Path) {
    let _ = thumbnail(path);
}

/// O que a miniatura pronta precisa do cartão.
struct Slot {
    path: PathBuf,
    card: Panel,
    image: ComponentId,
    layer: ComponentId,
    boxes: Vec<NormBox>,
    size: Option<(u32, u32)>,
}

/// Põe a miniatura no cartão, se ele ainda é o da mesma imagem (a página pode ter mudado).
fn show_thumb(ui: &mut Ui, slot: Slot, ready: Option<Ready>) {
    if slot.card.hint(ui) != slot.path.display().to_string() {
        return;
    }
    let size = match ready {
        Some((mut picture, size, pixels)) => {
            if slot.boxes.iter().any(NormBox::has_shape) {
                let mut painted = (*pixels).clone();
                crate::overlay::draw(&mut painted, &slot.boxes);
                picture = aylis::core::Image::rgba(painted.width(), painted.height(), painted.into_raw());
            }
            if let Some(view) = ui.get_mut::<aylis::prelude::ImageView>(slot.image) {
                view.set_picture(Some(picture));
            }
            ui.damage(slot.image);
            Some(size)
        }
        None => {
            let _ = aylis::prelude::ImageView::set_image_file(ui, slot.image, &slot.path.display().to_string());
            slot.size.or_else(|| image_size(&slot.path))
        }
    };
    if !slot.boxes.is_empty() {
        draw_boxes(ui, slot.layer, slot.image, PHOTO, slot.size.or(size), &slot.boxes);
    }
}

/// Devolve os cartões criados, na ordem de `items` (para marcar o selecionado). As fotos
/// chegam depois, de threads (`owner`: o form, para o fim só rodar se ele ainda existir).
pub fn fill_grid(ui: &mut Ui, owner: ComponentId, flow: FlowLayout, scroll: ComponentId, items: &[Thumb], on_click: impl Fn(&mut Ui, usize) + Clone + 'static) -> Vec<Panel> {
    let mut cards = Vec::with_capacity(items.len());
    let old = ui.children(flow.id).to_vec();
    ui.free_many(&old);
    let width = size_of(ui, scroll).0.max(CARD_W + GAP);
    // 16: a barra de rolagem vertical do ScrollBox.
    let cols = (((width - 16.0 + GAP) / (CARD_W + GAP)).floor() as usize).max(1);
    let rows = items.len().div_ceil(cols);
    let height = if rows == 0 { 0.0 } else { rows as f32 * (CARD_H + GAP) - GAP };
    flow.set_height(ui, f64::from(height));
    let mut slots = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let Ok(card) = FraMiniatura::create_in(ui, flow.id) else { continue };
        card.lblLegenda.set_text(ui, item.title.clone());
        card.lblDetalhe.set_text(ui, item.detail.clone());
        // O caminho na dica também diz, quando a foto chega, se o cartão ainda é o dela.
        card.pnlCard.set_hint(ui, item.path.display().to_string());
        let click = on_click.clone();
        ui.on(card.pnlCard.id, "on_click", move |ui, _, _| click(ui, i));
        cards.push(card.pnlCard);
        slots.push(Slot {
            path: item.path.clone(),
            card: card.pnlCard,
            image: card.imgFoto.id,
            layer: card.lyFoto.id,
            boxes: item.boxes.clone(),
            size: item.size,
        });
    }
    // As já no cache entram agora: a grade refeita a cada resultado do teste não pisca.
    let mut missing = Vec::new();
    for slot in slots {
        match cached(&cache_key(&slot.path)) {
            Some(ready) => show_thumb(ui, slot, Some(ready)),
            None => missing.push(slot),
        }
    }
    let mut slots = missing.into_iter().peekable();
    while slots.peek().is_some() {
        let batch: Vec<Slot> = slots.by_ref().take(THUMB_BATCH).collect();
        let paths: Vec<PathBuf> = batch.iter().map(|s| s.path.clone()).collect();
        ui.background(owner, move || paths.iter().map(|p| thumbnail(p)).collect::<Vec<_>>(), move |ui, ready| {
            for (slot, ready) in batch.into_iter().zip(ready) {
                show_thumb(ui, slot, ready);
            }
        });
    }
    cards
}

/// O nome do arquivo, para as legendas.
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}
