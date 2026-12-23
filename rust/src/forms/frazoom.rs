//! Os eventos do form fraZoom: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

//!
//! A imagem grande de uma prévia, com as caixas e o zoom: a roda (ou a pinça) amplia, o arrasto
//! move e os dois cliques voltam à imagem inteira.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::gallery::{self, NormBox};
use crate::generated::principal::with_embedded;
use crate::generated::{FraZoom, Frame};
use crate::store;
use crate::zoom::Zoom;

/// O lado maior da imagem pintada com contornos ou pontos (a foto inteira pesaria na memória).
const PAINTED_PX: u32 = 1600;

/// A imagem, o tamanho dela em pixels e as caixas.
pub type Picture = (PathBuf, Option<(u32, u32)>, Vec<NormBox>);

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os eventos da área já estão ligados.
    bound: bool,
    picture: Option<Picture>,
    view: Zoom,
    /// O ponto em que o mouse segura a imagem.
    grab: Option<PointF>,
}

/// Mostra `picture` no `frame` (`None`: nada). Outra imagem começa inteira; a mesma fica como está.
pub fn show(ui: &mut Ui, frame: Frame, picture: Option<Picture>) {
    with_embedded(ui, frame.id, move |f: &mut FraZoom, ui| {
        if f.data.picture.as_ref().map(|p| &p.0) != picture.as_ref().map(|p| &p.0) {
            f.data.view = Zoom::default();
        }
        f.set_picture(ui, picture);
    });
}

/// Troca a imagem sem mexer no zoom (a mesma foto com outros filtros).
pub fn replace(ui: &mut Ui, frame: Frame, picture: Option<Picture>) {
    with_embedded(ui, frame.id, move |f: &mut FraZoom, ui| f.set_picture(ui, picture));
}

/// De volta à imagem inteira.
pub fn reset(ui: &mut Ui, frame: Frame) {
    with_embedded(ui, frame.id, |f: &mut FraZoom, ui| f.reset(ui));
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraZoom {
    fn bind_events(&mut self, ui: &mut Ui) {
        if std::mem::replace(&mut self.data.bound, true) {
            return;
        }
        let form = self.form.id;
        // As caixas são postas pelo tamanho da área, que só existe com ela à vista.
        ui.on(self.lyArea.id, "on_resize", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraZoom, ui| f.place(ui, true));
        });
        for event in ["on_wheel", "on_gesture", "on_pointer_down", "on_pointer_move", "on_pointer_up", "on_dbl_click"] {
            ui.on(self.lyArea.id, event, move |ui, _, args| {
                let args = args.clone();
                ui.with_form(form, move |f: &mut FraZoom, ui| f.on_input(ui, event, &args));
            });
        }
    }

    fn set_picture(&mut self, ui: &mut Ui, picture: Option<Picture>) {
        self.bind_events(ui);
        self.imgFoto.set_visible(ui, picture.is_some());
        if let Some((path, _, boxes)) = &picture {
            // Com contornos ou pontos, a imagem vai pintada (o zoom amplia o desenho junto).
            let painted = boxes.iter().any(NormBox::has_shape).then(|| crate::overlay::picture(path, boxes, PAINTED_PX)).flatten();
            match painted {
                Some(image) => {
                    if let Some(view) = ui.get_mut::<aylis::prelude::ImageView>(self.imgFoto.id) {
                        view.set_picture(Some(image));
                    }
                    ui.damage(self.imgFoto.id);
                }
                None => {
                    let _ = self.imgFoto.set_image_file(ui, &path.display().to_string());
                }
            }
        }
        self.data.picture = picture;
        self.place(ui, true);
    }

    fn reset(&mut self, ui: &mut Ui) {
        self.data.grab = None;
        self.data.view = Zoom::default();
        self.place(ui, true);
    }

    /// Põe a folha (a imagem e as caixas) no lugar do zoom. `redraw`: o tamanho dela mudou.
    fn place(&mut self, ui: &mut Ui, redraw: bool) {
        let area = gallery::size_of(ui, self.lyArea.id);
        if area.0 <= 0.0 || area.1 <= 0.0 {
            return;
        }
        let size = self.data.picture.as_ref().and_then(|p| p.1);
        self.data.view.keep_inside(area, size);
        let view = self.data.view;
        self.lyFolha.set_left(ui, f64::from(view.x));
        self.lyFolha.set_top(ui, f64::from(view.y));
        if !redraw {
            return;
        }
        let sheet = (area.0 * view.scale, area.1 * view.scale);
        self.lyFolha.set_width(ui, f64::from(sheet.0));
        self.lyFolha.set_height(ui, f64::from(sheet.1));
        let boxes = self.data.picture.as_ref().map_or(&[][..], |p| &p.2);
        gallery::draw_boxes(ui, self.lyFolha.id, self.imgFoto.id, sheet, size, boxes);
        let zoomed = view.scale > 1.0;
        self.lyArea.set_cursor(ui, if zoomed { CursorShape::Grab } else { CursorShape::Default });
        let text = match (self.data.picture.is_some(), zoomed) {
            (false, _) => String::new(),
            (true, false) => "Use a roda do mouse para ampliar.".to_string(),
            (true, true) => {
                format!("{}x · arraste para mover; dois cliques mostram a imagem inteira.", store::decimal(f64::from(view.scale), 1))
            }
        };
        self.lblZoom.set_text(ui, text);
    }

    fn on_input(&mut self, ui: &mut Ui, event: &str, args: &EventArgs) {
        if self.data.picture.is_none() {
            return;
        }
        match (event, args) {
            ("on_wheel", EventArgs::Wheel(e)) => {
                // Um dente da roda vem com 100: cerca de 20%.
                self.data.view.around((e.position.x, e.position.y), 1.0018f32.powf(e.delta.y.clamp(-400.0, 400.0)));
                self.place(ui, true);
            }
            ("on_gesture", EventArgs::Gesture(e)) => {
                self.data.view.around((e.center.x, e.center.y), e.delta_scale);
                self.data.view.x += e.pan.x;
                self.data.view.y += e.pan.y;
                self.place(ui, true);
            }
            ("on_pointer_down", EventArgs::Pointer(e)) if e.button == PointerButton::Primary && self.data.view.scale > 1.0 => {
                self.data.grab = Some(e.position);
                self.lyArea.set_cursor(ui, CursorShape::Grabbing);
            }
            ("on_pointer_move", EventArgs::Pointer(e)) => {
                if let Some(from) = self.data.grab {
                    self.data.grab = Some(e.position);
                    self.data.view.x += e.position.x - from.x;
                    self.data.view.y += e.position.y - from.y;
                    self.place(ui, false);
                }
            }
            ("on_pointer_up", _) => {
                if self.data.grab.take().is_some() {
                    self.lyArea.set_cursor(ui, CursorShape::Grab);
                }
            }
            ("on_dbl_click", _) => self.reset(ui),
            _ => {}
        }
    }
}
