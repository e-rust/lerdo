//! Os eventos do form fraZoom: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

//!
//! A imagem grande de uma prévia, com as caixas. O zoom é o do `Image` do Aylis: a roda (ou a
//! pinça) amplia, o arrasto move e os dois cliques voltam à imagem inteira.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::gallery::NormBox;
use crate::generated::principal::with_embedded;
use crate::generated::{FraZoom, Frame};
use crate::store;

/// A imagem e as caixas.
pub type Picture = (PathBuf, Vec<NormBox>);

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A imagem à vista.
    path: Option<PathBuf>,
}

/// Mostra `picture` no `frame` (`None`: nada). Outra imagem começa inteira; a mesma fica como está.
pub fn show(ui: &mut Ui, frame: Frame, picture: Option<Picture>) {
    with_embedded(ui, frame.id, move |f: &mut FraZoom, ui| {
        // O Aylis mantém o zoom ao trocar a imagem.
        if f.data.path.as_ref() != picture.as_ref().map(|p| &p.0) {
            f.reset(ui);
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
    fn set_picture(&mut self, ui: &mut Ui, picture: Option<Picture>) {
        self.imgFoto.set_visible(ui, picture.is_some());
        self.data.path = picture.map(|(path, boxes)| {
            let _ = self.imgFoto.set_image_file(ui, &path.display().to_string());
            crate::overlay::set(ui, self.imgFoto.id, boxes);
            path
        });
        self.update_label(ui);
    }

    fn reset(&mut self, ui: &mut Ui) {
        ImageView::set_view(ui, self.imgFoto.id, 1.0, PointF::ZERO);
        self.update_label(ui);
    }

    /// A ampliação de agora e o que o mouse faz.
    fn update_label(&mut self, ui: &mut Ui) {
        let zoom = ImageView::view(ui, self.imgFoto.id).map_or(1.0, |v| v.zoom);
        let text = match (self.data.path.is_some(), zoom > 1.0) {
            (false, _) => String::new(),
            (true, false) => "Use a roda do mouse para ampliar.".to_string(),
            (true, true) => {
                format!("{}x · arraste para mover; dois cliques mostram a imagem inteira.", store::decimal(f64::from(zoom), 1))
            }
        };
        self.lblZoom.set_text(ui, text);
    }

    pub fn imgFoto_transform(&mut self, ui: &mut Ui, sender: crate::generated::Image) {
        let _ = sender;
        self.update_label(ui);
    }
}
