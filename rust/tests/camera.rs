//! A aba Câmera: o job do worker `watch`, os eventos, a lista dos alertas e a revisão.

use lerdo::store::{DataSource, Project, Task, Watch};
use lerdo::watch::{self, Alert, Event};
use serde_json::json;

fn home() {
    // SAFETY: os testes deste arquivo só leem o LERDO_HOME por `store`, e todos gravam o mesmo valor.
    unsafe { std::env::set_var("LERDO_HOME", std::env::temp_dir().join(format!("lerdo_camera_home_{}", std::process::id()))) };
}

#[test]
fn fonte_e_textos() {
    assert!(watch::is_live("rtsp://u:s@10.0.0.5/stream1"));
    assert!(watch::is_live(" 0 "));
    assert!(!watch::is_live(r"C:\videos\loja.mp4"));
    assert!(!watch::is_live(""));
    assert_eq!(watch::split_list(" pessoa, carro;; moto "), vec!["pessoa", "carro", "moto"]);
    assert_eq!(watch::time_text(75.4), "01:15");
    assert_eq!(watch::time_text(3723.0), "1:02:03");
}

#[test]
fn job_confere_o_projeto() {
    home();
    let class = Project::new("c".into(), Task::Classification, DataSource::default());
    let dir = std::env::temp_dir();
    assert!(watch::job(&class, &Watch::default(), &dir).unwrap_err().contains("acha caixas"));
    let det = Project::new("d".into(), Task::Detection, DataSource::default());
    // Sem treino, o modelo falta antes da fonte.
    assert!(watch::job(&det, &Watch::default(), &dir).unwrap_err().contains("Treine"));
}

#[test]
fn eventos_do_worker() {
    let opened = json!({"type": "opened", "width": 1280, "height": 720, "fps": 30.0, "seconds": 12.5, "live": false});
    assert_eq!(watch::parse(&opened, "r"), Some(Event::Opened { width: 1280, height: 720, fps: 30.0, seconds: 12.5, live: false }));
    let alert = json!({"type": "alert", "id": 2, "time": 8.0, "clock": "2026-12-05T10:00:00", "track": 3, "label": "pessoa",
        "score": 0.91, "chain": "Ana", "box": [0.1, 0.2, 0.3, 0.4], "snapshot": "C:/x.jpg", "source": "v.mp4"});
    let Some(Event::Alert(a)) = watch::parse(&alert, "123") else { panic!("não leu o alerta") };
    assert_eq!((a.run.as_str(), a.id, a.track, a.label.as_str(), a.chain.as_str()), ("123", 2, 3, "pessoa", "Ana"));
    assert_eq!(a.area, [0.1, 0.2, 0.3, 0.4]);
    assert_eq!(a.key(), "123:2");
    assert!(a.line().contains("00:08") && a.line().contains("→ Ana"));
    let done = json!({"type": "done", "seconds": 60.0, "frames": 120, "alerts": 2, "alerts_per_hour": 120.0, "objects": 5, "avg_ms": 30.0});
    assert!(matches!(watch::parse(&done, "r"), Some(Event::Done { alerts: 2, frames: 120, .. })));
    assert_eq!(watch::parse(&json!({"type": "error", "message": "x"}), "r"), Some(Event::Error("x".into())));
}

#[test]
fn alertas_e_revisao() {
    home();
    let project = Project::new("cam".into(), Task::Detection, DataSource::default());
    let _ = std::fs::remove_dir_all(project.dir());
    let alert = |id| Alert { run: "1".into(), id, label: "pessoa".into(), score: 0.8, ..Default::default() };
    watch::record(&project, &alert(1)).unwrap();
    watch::record(&project, &alert(2)).unwrap();
    let list = watch::alerts(&project);
    assert_eq!(list.iter().map(|a| a.id).collect::<Vec<_>>(), vec![2, 1], "o mais novo primeiro");
    watch::review(&project, "1:1", watch::DISCARDED).unwrap();
    watch::review(&project, "1:2", watch::CONFIRMED).unwrap();
    assert_eq!(watch::review_counts(&watch::alerts(&project)), (1, 1, 0));
    watch::review(&project, "1:2", "").unwrap();
    assert_eq!(watch::review_counts(&watch::alerts(&project)), (0, 1, 1));
    assert!(watch::review(&project, "1:2", "talvez").is_err());
    let _ = std::fs::remove_dir_all(project.dir());
}

/// Todo módulo do worker vai dentro do executável (`trainer.rs`): um esquecido só aparece quando
/// o app chama o comando dele (aconteceu com o `segment` e o `watch`).
#[test]
fn todos_os_modulos_do_worker_embutidos() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = std::fs::read_to_string(root.join("src").join("trainer.rs")).unwrap();
    let dir = root.join("..").join("trainer").join("lerdo_trainer");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().to_string();
        if name.ends_with(".py") && !listed.contains(&format!("(\"{name}\", include_str!")) {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "faltam no trainer.rs: {missing:?}");
}
