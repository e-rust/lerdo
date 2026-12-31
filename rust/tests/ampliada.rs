//! A imagem ampliada das prévias: a roda, o arrasto, os dois cliques e a troca de imagem, no form
//! de verdade.

use std::path::PathBuf;

use aylis::core::{ComponentId, PointF, PointerButton, PointerEvent, PointerKind, RectF, Ui, WheelEvent};
use aylis::prelude::ImageView;
use lerdo::generated::FraZoom;
use lerdo::gallery::NormBox;

fn picture(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("lerdo_ampliada_{name}_{}.png", std::process::id()));
    image::RgbImage::from_pixel(80, 40, image::Rgb([90, 120, 200])).save(&path).unwrap();
    path
}

fn mouse(at: PointF) -> PointerEvent {
    PointerEvent { position: at, button: PointerButton::Primary, kind: PointerKind::Mouse, ..Default::default() }
}

fn wheel(ui: &mut Ui, form: ComponentId, at: PointF, delta: f32) {
    ui.wheel(form, WheelEvent { position: at, delta: PointF::new(0.0, delta), ..Default::default() });
    ui.process_events();
}

#[test]
fn a_roda_amplia_o_arrasto_move_e_outra_imagem_comeca_inteira() {
    let mut app = lerdo::app().unwrap();
    let ui = &mut app.ui;
    let form = ui.add_root(aylis::prelude::Form::new("teste", 400.0, 460.0));
    let host = ui.add(aylis::prelude::Layout::default(), form);
    ui.control_mut(host).unwrap().set_rect(0.0, 0.0, 400.0, 460.0);
    let c = FraZoom::create_in(ui, host).unwrap();
    let frame = lerdo::generated::Frame { id: host };
    let (a, b) = (picture("a"), picture("b"));
    let show = |ui: &mut Ui, path: &PathBuf| {
        lerdo::generated::frazoom::show(ui, frame, Some((path.clone(), Vec::<NormBox>::new())));
        ui.layout();
        ui.process_events();
    };
    show(ui, &a);
    let zoom = |ui: &Ui| ImageView::view(ui, c.imgFoto.id).unwrap().zoom;
    let place = |ui: &Ui| -> RectF { ImageView::image_rect(ui, c.imgFoto.id).unwrap() };
    let whole = place(ui);
    assert!((whole.width / whole.height - 2.0).abs() < 0.01, "inteira, sem esticar: {whole:?}");
    assert!(c.lblZoom.text(ui).contains("roda do mouse"));

    let area = ui.absolute_rect(c.imgFoto.id).unwrap();
    let center = PointF::new(area.x + area.width / 2.0, area.y + area.height / 2.0);
    for _ in 0..4 {
        wheel(ui, form, center, 100.0);
    }
    assert!((zoom(ui) - 1.0018f32.powi(400)).abs() < 0.01, "{}", zoom(ui));
    assert!(c.lblZoom.text(ui).starts_with("2,1x"), "{}", c.lblZoom.text(ui));

    let before = place(ui);
    ui.pointer_down(form, mouse(center));
    ui.pointer_move(form, mouse(PointF::new(center.x - 40.0, center.y)));
    ui.pointer_up(form, mouse(PointF::new(center.x - 40.0, center.y)));
    ui.process_events();
    assert!((place(ui).x - (before.x - 40.0)).abs() < 0.1);

    // A mesma imagem fica como está; outra começa inteira.
    show(ui, &a);
    assert!(zoom(ui) > 2.0);
    show(ui, &b);
    assert_eq!(place(ui), whole);
    assert!(c.lblZoom.text(ui).contains("roda do mouse"));

    // O teto é 8x, e dois cliques voltam à imagem inteira.
    for _ in 0..30 {
        wheel(ui, form, center, 100.0);
    }
    assert_eq!(zoom(ui), 8.0);
    for time in [20.0, 20.1] {
        ui.set_time(time);
        ui.pointer_down(form, mouse(center));
        ui.pointer_up(form, mouse(center));
    }
    ui.process_events();
    assert_eq!(place(ui), whole);
    assert!(c.lblZoom.text(ui).contains("roda do mouse"));
    let _ = (std::fs::remove_file(a), std::fs::remove_file(b));
}
