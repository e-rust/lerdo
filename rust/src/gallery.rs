//! As imagens de um projeto para a galeria e para os testes: cada uma com a categoria
//! (classificação) ou as caixas (detecção), lidas das mesmas pastas e arquivos do treino.
//!
//! Também o desenho de uma grade de miniaturas (`fraMiniatura`) e das caixas (`fraCaixa`)
//! sobre uma imagem, usado pela galeria, pelos testes e pelas prévias.

use std::path::{Path, PathBuf};

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;

use crate::generated::{FlowLayout, FraCaixa, FraMiniatura, Panel};
use crate::scan::{images_in, names_file, subdirs, VAL_NAMES};
use crate::store::{AnnFormat, Project, Task};

/// Uma caixa normalizada (0..1, canto de cima à esquerda, largura e altura).
#[derive(Clone, Debug)]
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
    match (project.task, project.data.format) {
        (Task::Classification, _) => classification(Path::new(&project.data.dir)),
        (Task::Detection, AnnFormat::Yolo) => yolo(project),
        (Task::Detection, AnnFormat::Coco) => coco(project),
    }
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
    let mut classes = names_file(project, &images, &labels).map(|p| read_names(&p)).unwrap_or_default();
    let mut files = images_in(&images);
    files.sort();
    let mut samples = Vec::new();
    for path in files {
        let rel = path.strip_prefix(&images).unwrap_or(&path).with_extension("txt");
        let mut boxes = Vec::new();
        if let Ok(text) = std::fs::read_to_string(labels.join(rel)) {
            for line in text.lines() {
                let v: Vec<f32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                if v.len() < 5 {
                    continue;
                }
                let class = v[0] as usize;
                while classes.len() <= class {
                    classes.push(format!("classe_{}", classes.len()));
                }
                boxes.push(NormBox {
                    label: classes[class].clone(),
                    class,
                    x: v[1] - v[3] / 2.0,
                    y: v[2] - v[4] / 2.0,
                    w: v[3],
                    h: v[4],
                    score: None,
                });
            }
        }
        samples.push(Sample { label: boxes_label(&boxes), path, boxes, size: None });
    }
    Ok(Listing { classes, samples })
}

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
    let mut by_image: std::collections::HashMap<i64, Vec<(usize, [f64; 4])>> = std::collections::HashMap::new();
    for ann in arr("annotations") {
        let (Some(img), Some(cat), Some(b)) = (ann.get("image_id").and_then(|v| v.as_i64()), ann.get("category_id").and_then(|v| v.as_i64()), ann.get("bbox").and_then(|v| v.as_array())) else { continue };
        let b: Vec<f64> = b.iter().filter_map(|x| x.as_f64()).collect();
        if let (Some(class), 4) = (index(cat), b.len()) {
            by_image.entry(img).or_default().push((class, [b[0], b[1], b[2], b[3]]));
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
                list.iter()
                    .map(|(class, b)| NormBox {
                        label: classes[*class].clone(),
                        class: *class,
                        x: (b[0] / f64::from(w)) as f32,
                        y: (b[1] / f64::from(h)) as f32,
                        w: (b[2] / f64::from(w)) as f32,
                        h: (b[3] / f64::from(h)) as f32,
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
const BOX_COLORS: &[&str] = &["primary", "success", "warning", "danger", "info", "accent"];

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

pub const CARD_W: f32 = 180.0;
pub const CARD_H: f32 = 196.0;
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

/// Devolve os cartões criados, na ordem de `items` (para marcar o selecionado).
pub fn fill_grid(ui: &mut Ui, flow: FlowLayout, scroll: ComponentId, items: &[Thumb], on_click: impl Fn(&mut Ui, usize) + Clone + 'static) -> Vec<Panel> {
    let mut cards = Vec::with_capacity(items.len());
    let old = ui.children(flow.id).to_vec();
    ui.free_many(&old);
    let width = size_of(ui, scroll).0.max(CARD_W + GAP);
    // 16: a barra de rolagem vertical do ScrollBox.
    let cols = (((width - 16.0 + GAP) / (CARD_W + GAP)).floor() as usize).max(1);
    let rows = items.len().div_ceil(cols);
    let height = if rows == 0 { 0.0 } else { rows as f32 * (CARD_H + GAP) - GAP };
    flow.set_height(ui, f64::from(height));
    for (i, item) in items.iter().enumerate() {
        let Ok(card) = FraMiniatura::create_in(ui, flow.id) else { continue };
        card.lblLegenda.set_text(ui, item.title.clone());
        card.lblDetalhe.set_text(ui, item.detail.clone());
        card.pnlCard.set_hint(ui, item.path.display().to_string());
        let _ = card.imgFoto.set_image_file(ui, &item.path.display().to_string());
        if !item.boxes.is_empty() {
            let size = item.size.or_else(|| image_size(&item.path));
            draw_boxes(ui, card.lyFoto.id, card.imgFoto.id, PHOTO, size, &item.boxes);
        }
        let click = on_click.clone();
        ui.on(card.pnlCard.id, "on_click", move |ui, _, _| click(ui, i));
        cards.push(card.pnlCard);
    }
    cards
}
