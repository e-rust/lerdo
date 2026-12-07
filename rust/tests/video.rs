//! A importação de vídeos: os quadros tirados pelo FFmpeg (as DLLs LGPL na pasta `runtime\`
//! do projeto), os nomes e a pasta de cada tarefa.

use std::path::{Path, PathBuf};

use lerdo::store::{DataSource, Project, Task};
use lerdo::video::{self, Options};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video").join(name)
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lerdo-video-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// As DLLs do FFmpeg não versionadas (`runtime\`): sem elas, os testes que decodificam avisam
/// e passam.
fn ffmpeg() -> bool {
    match video::available() {
        Ok(()) => true,
        Err(e) => {
            eprintln!("sem o FFmpeg, teste pulado: {e}");
            false
        }
    }
}

#[test]
fn nome_do_quadro_vai_e_volta() {
    let name = video::frame_name(Path::new(r"C:\v\Linha 3: turno*b.mp4"), 12.5);
    assert_eq!(name, "Linha 3_ turno_b__00012.500s.jpg");
    assert_eq!(video::parse_frame_name(&name), Some(("Linha 3_ turno_b", 12.5)));
    // O "__" do próprio nome não confunde o grupo.
    let name = video::frame_name(Path::new("a__b.mkv"), 0.0);
    assert_eq!(video::parse_frame_name(&name), Some(("a_b", 0.0)));
    assert_eq!(video::parse_frame_name("foto.jpg"), None);
    assert_eq!(video::parse_frame_name("x__abc.jpg"), None);
    assert!(video::is_video(Path::new("a.MP4")) && !video::is_video(Path::new("a.jpg")));
}

#[test]
fn tamanho_sem_cortar_nem_esticar() {
    assert_eq!(video::output_size(1920, 1080, (1, 1), 0), (1920, 1080));
    assert_eq!(video::output_size(1920, 1080, (1, 1), 1280), (1280, 720));
    assert_eq!(video::output_size(1080, 1920, (0, 1), 640), (360, 640));
    // Pixel não quadrado (DVD 720x480 em 16:9): a largura de exibição.
    assert_eq!(video::output_size(720, 480, (32, 27), 0), (854, 480));
}

#[test]
fn quadros_de_um_video() {
    if !ffmpeg() {
        return;
    }
    for name in ["h264.mp4", "hevc.mkv"] {
        let src = fixture(name);
        let info = video::info(&src).unwrap();
        assert!(info.width > 0 && info.height > 0 && info.seconds > 0.0, "{name}: {info:?}");
        let dest = temp(name);
        let mut calls = 0;
        let options = Options { every: 0.5, max_side: 0, quality: 90 };
        let files = video::extract(&src, &dest, &options, &mut |fraction, _| {
            calls += 1;
            (0.0..=1.0).contains(&fraction)
        })
        .unwrap();
        assert!(calls > 0);
        let expected = (info.seconds / 0.5).ceil() as usize;
        assert!(files.len().abs_diff(expected) <= 1, "{name}: {} quadros, esperava {expected} ({info:?})", files.len());
        let mut last = -1.0;
        for file in &files {
            let (video_name, seconds) = video::parse_frame_name(file.file_name().unwrap().to_str().unwrap()).unwrap();
            assert_eq!(video_name, Path::new(name).file_stem().unwrap().to_str().unwrap());
            assert!(seconds > last, "os quadros saem em ordem");
            last = seconds;
            let (w, h) = image::image_dimensions(file).unwrap();
            assert_eq!((w, h), (info.width, info.height), "{name}: tamanho do quadro");
        }
        let _ = std::fs::remove_dir_all(&dest);
    }
}

#[test]
fn parar_no_meio_guarda_o_que_saiu() {
    if !ffmpeg() {
        return;
    }
    let dest = temp("parar");
    let videos = vec![fixture("h264.mp4"), fixture("hevc.mkv")];
    let options = Options { every: 0.1, max_side: 64, quality: 80 };
    let done = video::import(&videos, &dest, &options, &mut |index, _, frames| index == 0 || frames < 2);
    assert_eq!(done.videos.len(), 2);
    assert!(done.videos[0].1.is_ok());
    assert!(done.videos[1].1.as_ref().is_err_and(|e| e.starts_with("Parado")));
    let saved = std::fs::read_dir(&dest).unwrap().count();
    assert!(saved > done.frames(), "o que saiu do vídeo parado fica na pasta");
    for entry in std::fs::read_dir(&dest).unwrap() {
        let (w, h) = image::image_dimensions(entry.unwrap().path()).unwrap();
        assert!(w.max(h) <= 64);
    }
    assert!(done.describe().contains("hevc.mkv: Parado"));
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
fn video_que_nao_existe_ou_nao_e_video() {
    if !ffmpeg() {
        return;
    }
    let dest = temp("erro");
    let missing = video::extract(Path::new("nao-existe.mp4"), &dest, &Options::default(), &mut |_, _| true);
    assert!(missing.is_err());
    let text = dest.join("texto.mp4");
    std::fs::write(&text, "isto não é vídeo").unwrap();
    assert!(video::extract(&text, &dest, &Options::default(), &mut |_, _| true).is_err());
    let zero = Options { every: 0.0, ..Options::default() };
    assert!(video::extract(&fixture("h264.mp4"), &dest, &zero, &mut |_, _| true).is_err());
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
fn pasta_de_cada_tarefa() {
    let root = temp("pasta");
    let images = root.join("imagens");
    std::fs::create_dir_all(&images).unwrap();
    let data = DataSource { dir: root.to_string_lossy().into(), images: images.to_string_lossy().into(), ..Default::default() };
    let detection = Project::new("d".into(), Task::Detection, data.clone());
    assert_eq!(video::destination(&detection, "").unwrap(), images);
    let classification = Project::new("c".into(), Task::Classification, data.clone());
    assert!(video::destination(&classification, " ").is_err());
    assert!(video::destination(&classification, "a/b").is_err());
    assert_eq!(video::destination(&classification, "gato").unwrap(), root.join("gato"));
    // Com train\ e val\ separados à mão, os quadros entram no treino.
    std::fs::create_dir_all(root.join("train")).unwrap();
    std::fs::create_dir_all(root.join("val")).unwrap();
    assert_eq!(video::destination(&classification, "gato").unwrap(), root.join("train").join("gato"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn rotacao_gravada_pelo_celular() {
    // A matriz de exibição: o vídeo em pé dos celulares vem com 90 graus.
    let one = 65536;
    assert_eq!(video::rotation_degrees(&[0, one, 0, -one, 0, 0, 0, 0, 1 << 30]), 90);
    assert_eq!(video::rotation_degrees(&[-one, 0, 0, 0, -one, 0, 0, 0, 1 << 30]), 180);
    assert_eq!(video::rotation_degrees(&[0, -one, 0, one, 0, 0, 0, 0, 1 << 30]), 270);
    assert_eq!(video::rotation_degrees(&[one, 0, 0, 0, one, 0, 0, 0, 1 << 30]), 0);
    assert_eq!(video::rotation_degrees(&[0; 9]), 0);
    // [A B; C D] girada no sentido horário: [C A; D B].
    let (a, b, c, d) = ([1u8; 3], [2u8; 3], [3u8; 3], [4u8; 3]);
    let rgb = [a, b, c, d].concat();
    assert_eq!(video::rotate_rgb(2, 2, &rgb, 90), (2, 2, [c, a, d, b].concat()));
    assert_eq!(video::rotate_rgb(2, 2, &rgb, 180), (2, 2, [d, c, b, a].concat()));
    assert_eq!(video::rotate_rgb(2, 2, &rgb, 270), (2, 2, [b, d, a, c].concat()));
    // Uma linha [A B] em pé: a largura e a altura trocam.
    assert_eq!(video::rotate_rgb(2, 1, &[a, b].concat(), 90), (1, 2, [a, b].concat()));
    assert_eq!(video::rotate_rgb(2, 1, &[a, b].concat(), 0), (2, 1, [a, b].concat()));

    // Um vídeo de verdade: a cópia do h264.mp4 com a matriz de 90 graus no `tkhd`.
    if !ffmpeg() {
        return;
    }
    let mut bytes = std::fs::read(fixture("h264.mp4")).unwrap();
    let matrix: [i32; 9] = [0, one, 0, -one, 0, 0, 0, 0, 1 << 30];
    let mut at = 0;
    while let Some(i) = bytes[at..].windows(4).position(|w| w == b"tkhd").map(|i| i + at) {
        if bytes[i + 4] == 0 {
            for (k, v) in matrix.iter().enumerate() {
                bytes[i + 44 + k * 4..i + 48 + k * 4].copy_from_slice(&v.to_be_bytes());
            }
        }
        at = i + 4;
    }
    let dir = temp("celular");
    let src = dir.join("celular.mp4");
    std::fs::write(&src, &bytes).unwrap();
    let plain = video::info(&fixture("h264.mp4")).unwrap();
    let info = video::info(&src).unwrap();
    assert_eq!((info.width, info.height), (plain.height, plain.width), "o vídeo girado fica em pé");
    let options = Options { every: 1.0, max_side: 0, quality: 90 };
    let files = video::extract(&src, &dir.join("quadros"), &options, &mut |_, _| true).unwrap();
    assert!(!files.is_empty());
    assert_eq!(image::image_dimensions(&files[0]).unwrap(), (info.width, info.height));
    let _ = std::fs::remove_dir_all(&dir);
}
