//! O zoom da imagem ampliada das cópias.

use lerdo::zoom::{MAX, Zoom};

const AREA: (f32, f32) = (300.0, 300.0);

#[test]
fn o_ponto_do_mouse_fica_no_lugar() {
    let mut zoom = Zoom::default();
    zoom.around((100.0, 200.0), 2.0);
    zoom.keep_inside(AREA, None);
    assert_eq!(zoom, Zoom { scale: 2.0, x: -100.0, y: -200.0 });
}

#[test]
fn a_imagem_nao_sai_da_area() {
    // 2:1 numa área quadrada: 300 x 150, com 75 de faixa em cima.
    let image = Some((800, 400));
    let mut zoom = Zoom { scale: 4.0, x: 999.0, y: 999.0 };
    zoom.keep_inside(AREA, image);
    assert_eq!((zoom.x, zoom.y), (0.0, -300.0));
    // Com 1,5x a altura ainda cabe: fica no meio.
    let mut zoom = Zoom { scale: 1.5, x: -50.0, y: 999.0 };
    zoom.keep_inside(AREA, image);
    assert_eq!((zoom.x, zoom.y), (-50.0, -75.0));
}

#[test]
fn de_volta_a_imagem_inteira() {
    let mut zoom = Zoom::default();
    zoom.around((10.0, 10.0), 100.0);
    assert_eq!(zoom.scale, MAX);
    zoom.around((250.0, 40.0), 0.001);
    zoom.keep_inside(AREA, Some((640, 480)));
    assert_eq!(zoom, Zoom::default());
}
