//! As caixas, o contorno (segmentação) e os pontos com o esqueleto (pontos-chave) desenhados por
//! cima de uma imagem, sem mexer nos pixels dela: o Aylis chama o desenho no espaço da imagem, e
//! ele acompanha o zoom com o traço e o texto sempre nítidos e do mesmo tamanho.

use aylis::controls::ImageSpace;
use aylis::core::{Brush, Canvas, Color, ComponentId, FontWeight, PaintCtx, Path, PointF, RectF, Stroke, TextStyle, Ui};
use aylis::prelude::ImageView;

use crate::gallery::{BOX_COLORS, NormBox};

/// Põe `boxes` por cima da imagem do componente `image` (sem nenhuma, tira o desenho).
pub fn set(ui: &mut Ui, image: ComponentId, boxes: Vec<NormBox>) {
    if boxes.is_empty() {
        ImageView::clear_overlay(ui, image);
    } else {
        ImageView::set_overlay(ui, image, move |canvas, ctx, space| paint(canvas, ctx, space, &boxes));
    }
}

fn disc(canvas: &mut dyn Canvas, center: PointF, radius: f32, color: Color) {
    canvas.fill_ellipse(RectF::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0), &Brush::from(color));
}

/// O canvas vem em pixels da imagem; o desenho usa pontos da tela, para o traço e o texto não
/// crescerem com o zoom.
fn paint(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>, space: &ImageSpace, boxes: &[NormBox]) {
    let (w, h) = (space.size.width * space.scale.x, space.size.height * space.scale.y);
    // Mais fino na miniatura do que na imagem grande.
    let shown = (space.visible.width * space.scale.x).max(space.visible.height * space.scale.y);
    let thick = (shown / 160.0).clamp(1.0, 3.0);
    canvas.save();
    canvas.scale(1.0 / space.scale.x, 1.0 / space.scale.y);
    for b in boxes {
        shape(canvas, ctx, b, (w, h), thick);
    }
    // As caixas e os nomes por cima dos contornos.
    for b in boxes {
        frame(canvas, ctx, b, (w, h));
    }
    canvas.restore();
}

fn color(ctx: &PaintCtx<'_>, class: usize) -> Color {
    ctx.theme.color(BOX_COLORS[class % BOX_COLORS.len()])
}

/// A caixa, com o nome da classe (e a confiança, numa previsão) no canto de cima.
fn frame(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>, b: &NormBox, (w, h): (f32, f32)) {
    let c = color(ctx, b.class);
    let r = RectF::new(b.x * w, b.y * h, (b.w * w).max(2.0), (b.h * h).max(2.0));
    canvas.stroke_rect(r.inflate(-1.0), 0.0, &Stroke::new(c, 2.0));
    let text = match b.score {
        Some(s) => format!("{} {:.0}%", b.label, s * 100.0),
        None => b.label.clone(),
    };
    let style = TextStyle { font: ctx.font(11.0).weight(FontWeight::Bold), color: c, ..TextStyle::default() };
    canvas.draw_text(&text, RectF::new(r.x + 3.0, r.y + 1.0, 160.0, 16.0), &style);
}

/// O contorno cheio e os pontos com o esqueleto.
fn shape(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>, b: &NormBox, (w, h): (f32, f32), thick: f32) {
    let c = color(ctx, b.class);
    if b.polygon.len() >= 3 {
        let points: Vec<PointF> = b.polygon.iter().map(|(x, y)| PointF::new(x * w, y * h)).collect();
        let mut path = Path::new();
        path.polygon(&points, true);
        canvas.fill_path(&path, &Brush::from(c.with_opacity(0.35)));
        canvas.stroke_path(&path, &Stroke::new(c, thick));
    }
    // Visibilidade 0 (fora da imagem ou não anotado) ou confiança baixa: o ponto não entra.
    let shown = |p: &&(f32, f32, f32)| p.2 > 0.0 && (b.score.is_none() || p.2 >= 0.3);
    let at = |p: &(f32, f32, f32)| PointF::new(p.0 * w, p.1 * h);
    for (i, j) in b.skeleton.iter() {
        if let (Some(p), Some(q)) = (b.points.get(*i).filter(shown), b.points.get(*j).filter(shown)) {
            canvas.draw_line(at(p), at(q), &Stroke::new(c, thick).round());
        }
    }
    for p in b.points.iter().filter(shown) {
        disc(canvas, at(p), thick * 2.2, Color::WHITE);
        disc(canvas, at(p), thick * 1.5, c);
    }
}
