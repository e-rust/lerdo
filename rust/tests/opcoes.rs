//! As opções avançadas (a aba Avançado e o MCP), as tarefas novas e o que a tela mostra delas.

use lerdo::options::{self, Kind};
use lerdo::store::{Advanced, DataKind, Project, Task, TrainSettings};
use serde_json::{Map, Value, json};

#[test]
fn toda_opcao_tem_valor_padrao_que_passa_na_conferencia() {
    for task in Task::ALL {
        let defaults = Advanced::defaults(task);
        for spec in options::for_task(task) {
            let value = options::get(&defaults, spec.key);
            assert!(!value.is_null(), "{} não está no Advanced", spec.key);
            assert_eq!(options::check(spec, &value).unwrap(), value, "o padrão de {} sai da faixa", spec.key);
            assert!(!spec.hint.trim().is_empty(), "{} sem dica", spec.key);
            assert!(options::GROUPS.contains(&spec.group), "{}: grupo {} fora da lista", spec.key, spec.group);
            assert!(options::label_with_default(spec, task).contains("(padrão: "));
        }
    }
}

#[test]
fn cada_tarefa_tem_opcoes_e_o_schema_tem_todas() {
    let schema = options::schema();
    for task in Task::ALL {
        assert!(!options::for_task(task).is_empty(), "{} sem opções", task.label());
    }
    for spec in options::SPECS {
        assert!(schema.pointer(&format!("/properties/{}", spec.key)).is_some(), "{} fora do schema", spec.key);
    }
}

#[test]
fn aplicar_confere_a_tarefa_a_faixa_e_as_escolhas() {
    let mut advanced = Advanced::defaults(Task::Classification);
    let changes = |v: Value| -> Map<String, Value> { v.as_object().unwrap().clone() };
    // Fora da faixa: preso na faixa. Uma escolha pelo texto da tela também vale.
    let mut changed = options::apply(&mut advanced, Task::Classification, &changes(json!({ "mixup": 9.0, "balance": "Sortear equilibrado" }))).unwrap();
    changed.sort();
    assert_eq!(changed, ["balance", "mixup"]);
    assert_eq!((advanced.mixup, advanced.balance.as_str()), (2.0, "sampler"));
    // Opção desconhecida, de outra tarefa ou escolha inválida: erro, e nada muda.
    let before = serde_json::to_value(&advanced).unwrap();
    assert!(options::apply(&mut advanced, Task::Classification, &changes(json!({ "mosaic": 1 }))).is_err());
    assert!(options::apply(&mut advanced, Task::Classification, &changes(json!({ "coreset_ratio": 0.2 }))).is_err());
    assert!(options::apply(&mut advanced, Task::Classification, &changes(json!({ "ema": false, "balance": "talvez" }))).is_err());
    assert_eq!(serde_json::to_value(&advanced).unwrap(), before);
}

#[test]
fn os_textos_das_opcoes() {
    let spec = options::spec("ema_decay").unwrap();
    assert!(matches!(spec.kind, Kind::Float { .. }));
    assert_eq!(options::text(spec, &json!(0.9998)), "0,9998");
    assert_eq!(options::text(options::spec("ema").unwrap(), &json!(true)), "ligado");
    assert_eq!(options::text(options::spec("distill_run").unwrap(), &json!("")), "nenhum");
    assert_eq!(options::text(options::spec("unlabeled_dir").unwrap(), &json!("")), "vazio");
    assert_eq!(options::label_with_default(options::spec("mixup").unwrap(), Task::Classification), "Mixup (padrão: 0)");
}

#[test]
fn projeto_antigo_abre_com_as_opcoes_no_padrao() {
    let train: TrainSettings = serde_json::from_str(r#"{"model": "efficientnet_b0.ra_in1k", "epochs": 10}"#).unwrap();
    assert_eq!(serde_json::to_value(&train.advanced).unwrap(), serde_json::to_value(Advanced::default()).unwrap());
    // As opções ficam no mesmo nível do resto (o job do worker lê assim).
    let saved = serde_json::to_value(&train).unwrap();
    assert_eq!(saved["mixup"], json!(0.0));
    assert!(saved.get("advanced").is_none());
}

#[test]
fn as_tarefas_pelo_nome_e_os_dados_de_cada_uma() {
    for task in Task::ALL {
        assert_eq!(Task::parse(task.key()), Some(task));
        assert_eq!(Task::parse(task.label()), Some(task));
        // O nome no JSON do projeto é o mesmo do job.
        assert_eq!(serde_json::to_value(task).unwrap(), json!(task.key()));
        assert!(!store_models(task).is_empty(), "{} sem modelos", task.label());
        let project = Project::new("x".into(), task, Default::default());
        assert!(store_models(task).iter().any(|m| m.key == project.train.model), "{}: o modelo padrão fora da lista", task.label());
    }
    assert_eq!(Task::MultiLabel.data(), DataKind::Csv);
    assert_eq!(Task::Anomaly.data(), DataKind::Folders);
    assert!(Task::Keypoints.boxes() && !Task::Similarity.boxes());
    assert_eq!(Task::parse("vários rótulos"), Some(Task::MultiLabel));
}

fn store_models(task: Task) -> &'static [lerdo::store::ModelChoice] {
    lerdo::store::models(task)
}

#[test]
fn contorno_e_pontos_pintados_na_imagem() {
    use lerdo::gallery::NormBox;
    let mut img = image::RgbaImage::from_pixel(100, 100, image::Rgba([0, 0, 0, 255]));
    let shape = NormBox {
        polygon: vec![(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)],
        points: vec![(0.1, 0.9, 1.0), (0.9, 0.9, 0.0)],
        skeleton: std::sync::Arc::new(vec![(0, 1)]),
        ..NormBox::default()
    };
    lerdo::overlay::draw(&mut img, &[shape]);
    assert_ne!(img.get_pixel(50, 50).0, [0, 0, 0, 255], "o meio do contorno fica pintado");
    assert_eq!(img.get_pixel(2, 50).0, [0, 0, 0, 255], "fora do contorno, nada");
    assert_ne!(img.get_pixel(10, 90).0, [0, 0, 0, 255], "o ponto visível aparece");
    assert_eq!(img.get_pixel(90, 90).0, [0, 0, 0, 255], "o ponto com visibilidade 0 não");
}

#[test]
fn resultado_por_classe_com_a_matriz() {
    let lines = lerdo::runs::per_class_lines(&json!({
        "rows": [
            { "label": "azul", "precision": 1.0, "recall": 0.5, "f1": 0.667, "count": 4 },
            { "label": "vermelho", "precision": 0.667, "recall": 1.0, "f1": 0.8, "count": 2 }
        ],
        "labels": ["azul", "vermelho"],
        "confusion": [[2, 2], [0, 2]]
    }));
    assert!(lines[1].contains("azul: precisão 100% · recall 50% · F1 67% · 4 na validação"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("Matriz de confusão")));
    assert!(lines.last().unwrap().trim_end().ends_with("0        2"), "{lines:?}");
}

#[test]
fn imagens_de_uma_pasta_com_as_subpastas() {
    let dir = std::env::temp_dir().join(format!("lerdo_teste_pasta_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("b")).unwrap();
    for name in ["a.jpg", "nota.txt", "b/c.PNG", "b/d.webp"] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    let found = lerdo::scan::image_files(&dir, 10);
    let names: Vec<String> = found.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["a.jpg", "c.PNG", "d.webp"]);
    assert_eq!(lerdo::scan::image_files(&dir, 2).len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}
