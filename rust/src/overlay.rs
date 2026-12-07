//! O contorno (segmentação) e os pontos com o esqueleto (pontos-chave) pintados nos pixels da
//! imagem: as caixas são componentes por cima da foto (`gallery::draw_boxes`), mas um contorno
//! cheio e os pontos ficam melhores desenhados na própria imagem, que o zoom amplia junto.

use std::path::Path;

use image::RgbaImage;

use crate::gallery::NormBox;

/// As cores por classe (próximas dos tokens do tema das caixas: primary, success, warning...).
const COLORS: &[[u8; 3]] = &[[147, 51, 234], [22, 163, 74], [234, 140, 0], [220, 38, 38], [14, 116, 228], [219, 39, 119]];

fn color(class: usize) -> [u8; 3] {
    COLORS[class % COLORS.len()]
}

fn blend(img: &mut RgbaImage, x: i64, y: i64, c: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= i64::from(img.width()) || y >= i64::from(img.height()) {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    for k in 0..3 {
        p.0[k] = (f32::from(p.0[k]) * (1.0 - alpha) + f32::from(c[k]) * alpha).round() as u8;
    }
}

/// Preenche o polígono (pontos em pixels) pela regra par-ímpar, linha a linha.
fn fill_polygon(img: &mut RgbaImage, points: &[(f32, f32)], c: [u8; 3], alpha: f32) {
    if points.len() < 3 {
        return;
    }
    let (y0, y1) = points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let (y0, y1) = (y0.floor().max(0.0) as i64, y1.ceil().min(img.height() as f32 - 1.0) as i64);
    let mut xs = Vec::new();
    for y in y0..=y1 {
        let fy = y as f32 + 0.5;
        xs.clear();
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            if (a.1 <= fy) != (b.1 <= fy) {
                xs.push(a.0 + (fy - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        xs.sort_by(f32::total_cmp);
        for pair in xs.chunks(2) {
            if let [from, to] = pair {
                for x in from.round() as i64..to.round() as i64 {
                    blend(img, x, y, c, alpha);
                }
            }
        }
    }
}

/// Uma linha com `width` pixels de espessura.
fn line(img: &mut RgbaImage, a: (f32, f32), b: (f32, f32), c: [u8; 3], width: f32) {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i64;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        disc(img, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), width / 2.0, c, 1.0);
    }
}

fn disc(img: &mut RgbaImage, center: (f32, f32), radius: f32, c: [u8; 3], alpha: f32) {
    let r = radius.max(0.5);
    for y in (center.1 - r).floor() as i64..=(center.1 + r).ceil() as i64 {
        for x in (center.0 - r).floor() as i64..=(center.0 + r).ceil() as i64 {
            let (dx, dy) = (x as f32 + 0.5 - center.0, y as f32 + 0.5 - center.1);
            if dx * dx + dy * dy <= r * r {
                blend(img, x, y, c, alpha);
            }
        }
    }
}

/// Pinta os contornos e os pontos de `boxes` (0..1) em `img`. A espessura acompanha o tamanho
/// da imagem (uma miniatura de 240 px e uma foto de 4000 px ficam com o mesmo jeito).
pub fn draw(img: &mut RgbaImage, boxes: &[NormBox]) {
    let (w, h) = (img.width() as f32, img.height() as f32);
    let thick = (w.max(h) / 240.0).max(1.0) * 1.5;
    for b in boxes {
        let c = color(b.class);
        if b.polygon.len() >= 3 {
            let pts: Vec<(f32, f32)> = b.polygon.iter().map(|(x, y)| (x * w, y * h)).collect();
            fill_polygon(img, &pts, c, 0.35);
            for i in 0..pts.len() {
                line(img, pts[i], pts[(i + 1) % pts.len()], c, thick);
            }
        }
        if !b.points.is_empty() {
            // Visibilidade 0 (fora da imagem ou não anotado) ou confiança baixa: o ponto não entra.
            let shown = |p: &(f32, f32, f32)| p.2 > 0.0 && (b.score.is_none() || p.2 >= 0.3);
            for (i, j) in b.skeleton.iter() {
                if let (Some(p), Some(q)) = (b.points.get(*i), b.points.get(*j)) {
                    if shown(p) && shown(q) {
                        line(img, (p.0 * w, p.1 * h), (q.0 * w, q.1 * h), c, thick);
                    }
                }
            }
            for p in b.points.iter().filter(|p| shown(p)) {
                disc(img, (p.0 * w, p.1 * h), thick * 2.2, [255, 255, 255], 1.0);
                disc(img, (p.0 * w, p.1 * h), thick * 1.5, c, 1.0);
            }
        }
    }
}

/// A imagem do arquivo (reduzida a `max_px` no lado maior) com os contornos e os pontos: a
/// prévia grande da galeria e dos testes. `None` se o arquivo não abre.
pub fn picture(path: &Path, boxes: &[NormBox], max_px: u32) -> Option<aylis::core::Image> {
    let full = image::open(path).ok()?;
    let small = if full.width() > max_px || full.height() > max_px { full.thumbnail(max_px, max_px) } else { full };
    let mut rgba = small.to_rgba8();
    draw(&mut rgba, boxes);
    Some(aylis::core::Image::rgba(rgba.width(), rgba.height(), rgba.into_raw()))
}
