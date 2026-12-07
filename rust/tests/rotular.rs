//! Rotular pela Galeria: mover entre as pastas das categorias e trocar os rótulos no CSV.

use std::path::{Path, PathBuf};

use lerdo::labeling;
use lerdo::store::{DataSource, Project, Task};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lerdo_rotular_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn file(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"x").unwrap();
}

#[test]
fn mover_entre_categorias() {
    let root = temp("pastas");
    let (gato, cao) = (root.join("train").join("gato").join("a.jpg"), root.join("train").join("cao").join("a.jpg"));
    file(&gato);
    file(&cao);
    file(&root.join("val").join("gato").join("b.jpg"));
    let p = Project::new("x".into(), Task::Classification, DataSource { dir: root.display().to_string(), ..Default::default() });
    assert_eq!(labeling::mode(&p), labeling::Mode::Folders);
    // Mesmo nome na outra pasta: ganha um número, e continua no train.
    let moved = labeling::move_to_category(&p, &gato, "cao").unwrap();
    assert_eq!(moved, root.join("train").join("cao").join("a-2.jpg"));
    assert!(!gato.exists() && moved.is_file());
    // Uma categoria nova vira pasta; a imagem do val fica no val.
    let moved = labeling::move_to_category(&p, &root.join("val").join("gato").join("b.jpg"), " passaro ").unwrap();
    assert_eq!(moved, root.join("val").join("passaro").join("b.jpg"));
    assert!(labeling::move_to_category(&p, &moved, "a/b").is_err());
    assert!(labeling::move_to_category(&p, &moved, "  ").is_err());
    // Para a mesma categoria: nada muda.
    assert_eq!(labeling::move_to_category(&p, &moved, "passaro").unwrap(), moved);
    // Anomalia: "boa" é a pasta das boas daquela base.
    let anomaly = temp("anomalia");
    let bad = anomaly.join("test").join("risco").join("c.png");
    file(&bad);
    file(&anomaly.join("test").join("ok").join("d.png"));
    let p = Project::new("y".into(), Task::Anomaly, DataSource { dir: anomaly.display().to_string(), ..Default::default() });
    assert_eq!(labeling::move_to_category(&p, &bad, "boa").unwrap(), anomaly.join("test").join("ok").join("c.png"));
}

#[test]
fn rotulos_no_csv() {
    let dir = temp("csv");
    let images = dir.join("imagens");
    file(&images.join("a.jpg"));
    file(&images.join("sub").join("b.jpg"));
    let csv = dir.join("rotulos.csv");
    std::fs::write(&csv, "\u{feff}arquivo,rotulos\na.jpg,praia;sol\nsub/b.jpg,neve\n").unwrap();
    let p = Project::new(
        "z".into(),
        Task::MultiLabel,
        DataSource { images: images.display().to_string(), annotations: csv.display().to_string(), ..Default::default() },
    );
    assert_eq!(labeling::mode(&p), labeling::Mode::Labels);
    assert_eq!(labeling::parse_labels(" praia; Mar , praia | sol "), ["praia", "Mar", "sol"]);
    labeling::set_labels(&p, &images.join("sub").join("b.jpg"), &["neve".into(), "montanha".into()]).unwrap();
    labeling::set_labels(&p, &images.join("c.jpg"), &[]).unwrap();
    let text = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(text, "\u{feff}arquivo,rotulos\na.jpg,praia;sol\nsub/b.jpg,neve;montanha\nc.jpg,\n");
    let rows = lerdo::scan::read_label_csv(&csv).unwrap();
    assert_eq!(rows[1].1, ["neve", "montanha"]);
    assert!(rows[2].1.is_empty());
    assert!(labeling::set_labels(&p, &images.join("a.jpg"), &["com \"aspas\"".into()]).is_err());
}
