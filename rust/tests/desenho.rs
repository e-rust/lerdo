//! As caixas, os contornos e os pontos por cima da imagem: no lugar certo, e com o traço e o texto
//! do mesmo tamanho com a imagem ampliada.

use aylis::core::{Brush, Canvas, Image, Path, PointF, RectF, SizeF, Stroke, TextStyle};
use aylis::prelude::{Form, ImageView};
use lerdo::gallery::NormBox;

/// Guarda o que foi desenhado, em pontos da tela (só o deslocamento e a escala).
struct Probe {
    now: (f32, f32, f32, f32),
    stack: Vec<(f32, f32, f32, f32)>,
    boxes: Vec<(RectF, f32)>,
    texts: Vec<(String, f32)>,
    outlines: Vec<RectF>,
    discs: Vec<PointF>,
    lines: usize,
}

impl Probe {
    fn new() -> Self {
        Self { now: (0.0, 0.0, 1.0, 1.0), stack: vec![], boxes: vec![], texts: vec![], outlines: vec![], discs: vec![], lines: 0 }
    }

    fn at(&self, r: RectF) -> RectF {
        let (x, y, sx, sy) = self.now;
        let round = |v: f32| (v * 10.0).round() / 10.0;
        RectF::new(round(x + r.x * sx), round(y + r.y * sy), round(r.width * sx), round(r.height * sy))
    }
}

impl Canvas for Probe {
    fn save(&mut self) {
        self.stack.push(self.now);
    }
    fn restore(&mut self) {
        self.now = self.stack.pop().unwrap();
    }
    fn translate(&mut self, dx: f32, dy: f32) {
        self.now.0 += dx * self.now.2;
        self.now.1 += dy * self.now.3;
    }
    fn scale(&mut self, sx: f32, sy: f32) {
        self.now.2 *= sx;
        self.now.3 *= sy;
    }
    fn rotate(&mut self, _: f32) {}
    fn clip_rect(&mut self, _: RectF) {}
    fn save_layer(&mut self, _: f32) {
        self.save();
    }
    fn fill_rect(&mut self, _: RectF, _: f32, _: &Brush) {}
    fn stroke_rect(&mut self, r: RectF, _: f32, stroke: &Stroke) {
        self.boxes.push((self.at(r), (stroke.width * self.now.2 * 10.0).round() / 10.0));
    }
    fn fill_ellipse(&mut self, r: RectF, _: &Brush) {
        let r = self.at(r);
        self.discs.push(PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0));
    }
    fn stroke_ellipse(&mut self, _: RectF, _: &Stroke) {}
    fn draw_line(&mut self, _: PointF, _: PointF, _: &Stroke) {
        self.lines += 1;
    }
    fn draw_text(&mut self, text: &str, _: RectF, style: &TextStyle) {
        self.texts.push((text.to_string(), (style.font.size * self.now.2).round()));
    }
    fn measure_text(&mut self, text: &str, _: &TextStyle) -> SizeF {
        SizeF::new(text.chars().count() as f32 * 7.0, 16.0)
    }
    fn image_size(&mut self, image: &Image) -> Option<SizeF> {
        image.known_size()
    }
    fn fill_path(&mut self, path: &Path, _: &Brush) {
        self.outlines.push(self.at(path.bounds()));
    }
    // Sem isto, o traço do contorno contaria como linhas.
    fn stroke_path(&mut self, _: &Path, _: &Stroke) {}
}

/// Uma imagem de 100 x 50 inteira num controle de `w` x `h`, com `boxes` por cima.
fn painted(w: f32, h: f32, boxes: Vec<NormBox>) -> Probe {
    let mut app = lerdo::app().unwrap();
    let ui = &mut app.ui;
    let form = ui.add_root(Form::new("teste", w, h));
    let view = ui.add(ImageView::default(), form);
    ui.control_mut(view).unwrap().set_rect(0.0, 0.0, w, h);
    ui.get_mut::<ImageView>(view).unwrap().set_picture(Some(Image::rgba(100, 50, vec![0; 100 * 50 * 4])));
    lerdo::overlay::set(ui, view, boxes);
    ui.layout();
    let mut probe = Probe::new();
    ui.paint(form, &mut probe);
    probe
}

fn cat() -> NormBox {
    NormBox { label: "gato".into(), x: 0.1, y: 0.2, w: 0.5, h: 0.6, score: Some(0.87), ..NormBox::default() }
}

#[test]
fn a_caixa_fica_sobre_o_objeto_em_qualquer_tamanho() {
    // 200 x 200: a imagem ocupa 200 x 100, com 50 de faixa em cima. O traço de 2 fica por dentro.
    let small = painted(200.0, 200.0, vec![cat()]);
    assert_eq!(small.boxes, [(RectF::new(21.0, 71.0, 98.0, 58.0), 2.0)]);
    // Ampliada 8 vezes, a caixa cresce; o traço e o texto não.
    let big = painted(1600.0, 1600.0, vec![cat()]);
    assert_eq!(big.boxes, [(RectF::new(161.0, 561.0, 798.0, 478.0), 2.0)]);
    assert_eq!(small.texts, [("gato 87%".to_string(), 11.0)]);
    assert_eq!(big.texts, small.texts);
}

#[test]
fn contorno_e_pontos_por_cima_da_imagem() {
    let shape = NormBox {
        polygon: vec![(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)],
        // O segundo não foi anotado: nem ele nem a ligação aparecem.
        points: vec![(0.1, 0.9, 1.0), (0.9, 0.9, 0.0), (0.5, 0.5, 1.0)],
        skeleton: std::sync::Arc::new(vec![(0, 1), (0, 2)]),
        ..NormBox::default()
    };
    let probe = painted(200.0, 100.0, vec![shape]);
    assert_eq!(probe.outlines, [RectF::new(40.0, 20.0, 120.0, 60.0)]);
    assert_eq!(probe.lines, 1);
    // Cada ponto: o fundo branco e a cor.
    let near = |a: PointF, x: f32, y: f32| (a.x - x).abs() < 0.2 && (a.y - y).abs() < 0.2;
    assert_eq!(probe.discs.len(), 4);
    assert!(probe.discs[..2].iter().all(|p| near(*p, 20.0, 90.0)) && probe.discs[2..].iter().all(|p| near(*p, 100.0, 50.0)));
}

#[test]
fn sem_caixas_nada_por_cima() {
    let probe = painted(200.0, 100.0, vec![]);
    assert!(probe.boxes.is_empty() && probe.texts.is_empty());
}
