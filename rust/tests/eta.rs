//! O tempo restante do treino.

use lerdo::eta::Eta;

#[test]
fn primeira_epoca_pelo_ritmo_dos_passos() {
    let mut eta = Eta::new(10.0);
    assert_eq!(eta.remaining(3.0), None);
    eta.progress(20.0, 1.0, 4.0, 0.0);
    assert_eq!(eta.remaining(21.0), None);
    // Metade da época em 50 s: 100 s por época.
    eta.progress(70.0, 1.0, 4.0, 0.5);
    assert_eq!(eta.remaining(70.0), Some(400.0 - 50.0 + 10.0));
}

#[test]
fn a_primeira_epoca_lenta_sai_da_media() {
    let mut eta = Eta::new(0.0);
    eta.progress(0.0, 1.0, 10.0, 0.0);
    eta.epoch_done(100.0, 1.0, 10.0);
    assert_eq!(eta.remaining(100.0), Some(900.0));
    eta.epoch_done(110.0, 2.0, 10.0);
    assert_eq!(eta.remaining(110.0), Some(80.0));
    // Conta para baixo dentro da época, e para nela se ela atrasar.
    assert_eq!(eta.remaining(114.0), Some(76.0));
    assert_eq!(eta.remaining(200.0), Some(70.0));
}

#[test]
fn o_aviso_atrasado_da_epoca_nao_muda_a_conta() {
    // Na detecção a métrica da época 1 chega durante a 2.
    let mut eta = Eta::new(0.0);
    eta.progress(0.0, 1.0, 3.0, 0.0);
    eta.progress(60.0, 2.0, 3.0, 0.0);
    eta.epoch_done(75.0, 1.0, 3.0);
    assert_eq!(eta.remaining(80.0), Some(100.0));
}

#[test]
fn no_fim_conta_so_o_onnx() {
    let mut eta = Eta::new(8.0);
    eta.progress(0.0, 1.0, 1.0, 0.0);
    eta.epoch_done(30.0, 1.0, 1.0);
    eta.finishing(30.0);
    assert_eq!(eta.remaining(33.0), Some(5.0));
    assert_eq!(eta.remaining(60.0), Some(0.0));
}

#[test]
fn retomado_conta_so_as_epocas_que_faltam() {
    let mut eta = Eta::new(0.0);
    eta.resumed(6.0);
    // A métrica atrasada de uma época de antes não entra.
    eta.epoch_done(101.0, 6.0, 10.0);
    eta.progress(105.0, 7.0, 10.0, 0.0);
    eta.progress(125.0, 8.0, 10.0, 0.0);
    assert_eq!(eta.remaining(125.0), Some(60.0));
}
