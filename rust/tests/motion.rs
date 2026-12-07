//! O Movimento: os trechos marcados nos vídeos, a conferência dos dados, as opções e o job da
//! aba Câmera.

use lerdo::motion::{self, Segments};
use lerdo::store::{DataKind, DataSource, Project, Task, Watch};

fn home() {
    // SAFETY: os testes deste arquivo só leem o LERDO_HOME por `store`, e todos gravam o mesmo valor.
    unsafe { std::env::set_var("LERDO_HOME", std::env::temp_dir().join(format!("lerdo_motion_home_{}", std::process::id()))) };
}

/// Uma pasta de vídeos de mentira (o conteúdo não importa para a lista).
fn videos_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("lerdo_motion_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("loja")).unwrap();
    std::fs::write(dir.join("b.mp4"), b"x").unwrap();
    std::fs::write(dir.join("loja").join("A.MKV"), b"x").unwrap();
    std::fs::write(dir.join("notas.txt"), b"x").unwrap();
    dir
}

#[test]
fn a_tarefa() {
    assert_eq!(Task::parse("motion"), Some(Task::Motion));
    assert_eq!(Task::Motion.data(), DataKind::Videos);
    assert!(Task::ALL.contains(&Task::Motion));
    assert!(!Task::Motion.boxes());
}

#[test]
fn trechos_validam_e_ordenam() {
    let mut s = Segments::default();
    assert!(s.add("a.mp4", 1.0, 2.0, " ", false).unwrap_err().contains("classe"));
    assert!(s.add("a.mp4", 1.0, 2.0, "Nada", false).unwrap_err().contains("nada"));
    assert!(s.add("a.mp4", 1.0, 1.1, "pegar", false).unwrap_err().contains("0,2"));
    s.add("a.mp4", 5.0, 3.0, "pegar", false).unwrap();
    s.add("a.mp4", 0.5, 1.5, "acenar", true).unwrap();
    let list = &s.videos["a.mp4"].segments;
    assert_eq!((list[0].start, list[0].class.as_str()), (0.5, "acenar"), "em ordem de começo");
    assert_eq!((list[1].start, list[1].end), (3.0, 5.0), "as pontas trocadas voltam à ordem");
    assert_eq!(s.classes, vec!["pegar", "acenar"]);
    s.mark_seen("b.mp4");
    let (seen, total, per, refs) = s.counts();
    assert_eq!((seen, total, per["pegar"], refs), (2, 2, 1, 1));
    let mut t = s.clone();
    t.remove("a.mp4", 0).unwrap();
    assert_eq!(t.classes, vec!["pegar"], "a classe sem trecho sai");
    assert!(t.remove("a.mp4", 5).is_err());
    let r = s.references();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["class"], "acenar");
    assert_eq!(motion::time_text(75.55), "01:15,5");
}

#[test]
fn videos_da_pasta_e_resumo() {
    home();
    let dir = videos_dir("resumo");
    assert_eq!(motion::videos(&dir), vec!["b.mp4", "loja/A.MKV"]);
    let data = DataSource { dir: dir.to_string_lossy().into(), ..DataSource::default() };
    let project = Project::new("mov".into(), Task::Motion, data);
    let (ok, text) = motion::summary(&project);
    assert!(!ok && text.contains("2 vídeos") && text.contains("Trechos"), "{text}");
    let mut s = Segments::load(&project);
    s.add("loja/A.MKV", 1.0, 2.5, "pegar", true).unwrap();
    s.save(&project).unwrap();
    assert!(dir.join("trechos.json").is_file(), "o padrão: trechos.json na pasta dos vídeos");
    let (ok, text) = motion::summary(&project);
    assert!(ok && text.contains("pegar: 1") && text.contains("referência"), "{text}");
    assert_eq!(Segments::load(&project), s, "grava e lê igual");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn opcoes_e_job_da_camera() {
    home();
    let dir = videos_dir("camera");
    let data = DataSource { dir: dir.to_string_lossy().into(), ..DataSource::default() };
    let mut project = Project::new("movcam".into(), Task::Motion, data);
    assert_eq!(project.train.model, "tcn");
    let keys: Vec<&str> = lerdo::options::for_task(Task::Motion).iter().map(|s| s.key).collect();
    for key in ["motion_pose", "motion_fps", "motion_window", "motion_clip", "motion_dtw"] {
        assert!(keys.contains(&key), "falta a opção {key}");
    }
    assert!(!lerdo::options::for_task(Task::Detection).iter().any(|s| s.key.starts_with("motion_")));
    let events = std::env::temp_dir();
    let watch = Watch { source: dir.join("b.mp4").to_string_lossy().into(), ..Watch::default() };
    // Sem treino e sem referência, não há o que comparar.
    assert!(lerdo::watch::job(&project, &watch, &events).unwrap_err().contains("referência"));
    let mut s = Segments::default();
    s.add("b.mp4", 0.0, 1.0, "acenar", true).unwrap();
    s.save(&project).unwrap();
    let job = lerdo::watch::job(&project, &watch, &events).unwrap();
    assert_eq!(job["motion"]["references"][0]["class"], "acenar");
    assert_eq!(job["motion"]["pose"]["source"], "vitpose-base");
    assert!(job["motion"]["onnx"].is_null());
    // A fonte "projeto" pede o projeto de pontos-chave escolhido.
    project.train.advanced.motion_pose = "project".into();
    assert!(lerdo::watch::job(&project, &watch, &events).unwrap_err().contains("pontos-chave"));
    let _ = std::fs::remove_dir_all(&dir);
}
