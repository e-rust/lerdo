//! A aba Anotar: os .txt do YOLO, as classes e a conta do desenho (do mouse à imagem).

use std::path::{Path, PathBuf};

use lerdo::annotate::{self, Handle, Mapping};
use lerdo::gallery::NormBox;
use lerdo::store::{AnnFormat, DataSource, Project, Task};
use lerdo::zoom::Zoom;

/// Uma pasta de teste limpa (com o `LERDO_HOME` dentro dela: nada vai para o `.lerdo` de verdade).
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lerdo_anotar_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // SAFETY: os testes deste arquivo só leem o LERDO_HOME por `store`, e todos gravam o mesmo valor.
    unsafe { std::env::set_var("LERDO_HOME", std::env::temp_dir().join(format!("lerdo_anotar_home_{}", std::process::id()))) };
    dir
}

fn png(path: &Path, w: u32, h: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image::RgbImage::new(w, h).save(path).unwrap();
}

/// Um projeto de detecção novo, para anotar no Lerdo, com duas imagens (uma numa subpasta).
fn project(name: &str) -> (Project, PathBuf, PathBuf) {
    let dir = temp(name);
    let images = dir.join("imagens");
    let (a, b) = (images.join("a.png"), images.join("sub").join("b.png"));
    png(&a, 200, 100);
    png(&b, 50, 50);
    let mut p = Project::new(name.into(), Task::Detection, DataSource { images: images.display().to_string(), ..Default::default() });
    annotate::prepare_new(&mut p).unwrap();
    (p, a, b)
}

#[test]
fn projeto_novo_para_anotar() {
    let (p, a, _) = project("novo");
    assert_eq!(p.data.format, AnnFormat::Yolo);
    assert!(p.data.skip_unseen);
    assert!(Path::new(&p.data.labels).is_dir());
    assert!(annotate::check(&p).is_ok());
    assert!(annotate::classes(&p).is_empty());
    assert!(!annotate::seen(&p, &a));
    // Ainda sem caixas: a conferência pede para anotar, e a imagem é "não anotada".
    let summary = lerdo::scan::scan(&p);
    assert!(!summary.ok && summary.text.contains("aba Anotar"), "{}", summary.text);
    let listing = lerdo::gallery::list(&p).unwrap();
    assert!(listing.samples.iter().all(|s| s.label == lerdo::gallery::NOT_SEEN));
    // O job leva o skip_unseen para o Python.
    assert_eq!(p.data.job(p.task)["skip_unseen"], serde_json::json!(true));
}

#[test]
fn classes_novas_e_renomeadas() {
    let (p, _, _) = project("classes");
    assert_eq!(annotate::add_class(&p, " gato ").unwrap(), 0);
    assert_eq!(annotate::add_class(&p, "cão").unwrap(), 1);
    assert!(annotate::add_class(&p, "GATO").is_err(), "repetida");
    assert!(annotate::add_class(&p, "  ").is_err(), "vazia");
    annotate::rename_class(&p, 1, "cachorro").unwrap();
    assert!(annotate::rename_class(&p, 0, "cachorro").is_err(), "o nome de outra");
    annotate::rename_class(&p, 0, "Gato").unwrap();
    assert_eq!(annotate::classes(&p), ["Gato", "cachorro"]);
}

#[test]
fn gravar_e_ler_as_caixas() {
    let (p, a, b) = project("caixas");
    annotate::add_class(&p, "gato").unwrap();
    let names = annotate::classes(&p);
    let boxes = vec![NormBox { class: 0, x: 0.1, y: 0.2, w: 0.3, h: 0.4, ..NormBox::default() }];
    annotate::write(&p, &a, &boxes).unwrap();
    // A subpasta das imagens se repete na pasta dos .txt.
    annotate::write(&p, &b, &[]).unwrap();
    assert!(annotate::label_path(&p, &b).ends_with(Path::new("sub").join("b.txt")));
    let text = std::fs::read_to_string(annotate::label_path(&p, &a)).unwrap();
    assert_eq!(text, "0 0.250000 0.400000 0.300000 0.400000\n");
    let back = annotate::read(&p, &a, &names).unwrap();
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].label, "gato");
    assert!((back[0].x - 0.1).abs() < 1e-5 && (back[0].h - 0.4).abs() < 1e-5);
    assert_eq!(annotate::read(&p, &b, &names).unwrap().len(), 0, "vista, sem objetos");
    // Agora a conferência passa e conta as duas como anotadas.
    let summary = lerdo::scan::scan(&p);
    assert!(summary.ok, "{}", summary.text);
    assert!(summary.text.contains("2 com anotação"), "{}", summary.text);
}

#[test]
fn outras_tarefas_ficam_de_fora() {
    let (mut p, _, _) = project("fora");
    p.task = Task::Classification;
    assert!(annotate::check(&p).is_err());
    // COCO sem o .json escolhido.
    p.task = Task::Detection;
    p.data.format = AnnFormat::Coco;
    p.data.annotations.clear();
    assert!(annotate::check(&p).unwrap_err().contains(".json"));
}

/// Um projeto de uma tarefa com anotação, em YOLO, pronto para anotar.
fn shaped(name: &str, task: Task) -> (Project, PathBuf, PathBuf) {
    let dir = temp(name);
    let images = dir.join("imagens");
    let (a, b) = (images.join("a.png"), images.join("b.png"));
    png(&a, 200, 100);
    png(&b, 50, 50);
    let mut p = Project::new(name.into(), task, DataSource { images: images.display().to_string(), ..Default::default() });
    annotate::prepare_new(&mut p).unwrap();
    (p, a, b)
}

#[test]
fn contornos_no_yolo() {
    let (p, a, _) = shaped("contornos", Task::Segmentation);
    assert_eq!(annotate::kind(&p), annotate::Kind::Polygons);
    annotate::add_class(&p, "folha").unwrap();
    let mut b = NormBox { class: 0, polygon: vec![(0.1, 0.1), (0.5, 0.2), (0.3, 0.6)], ..NormBox::default() };
    annotate::fit_polygon(&mut b);
    assert!((b.w - 0.4).abs() < 1e-5 && (b.h - 0.5).abs() < 1e-5);
    annotate::write(&p, &a, &[b, NormBox { class: 0, x: 0.6, y: 0.6, w: 0.2, h: 0.2, ..NormBox::default() }]).unwrap();
    let text = std::fs::read_to_string(annotate::label_path(&p, &a)).unwrap();
    let first = text.lines().next().unwrap();
    assert_eq!(first.split_whitespace().count(), 7, "{first}");
    // A caixa sem contorno vira o retângulo.
    assert_eq!(text.lines().nth(1).unwrap().split_whitespace().count(), 9);
    let back = annotate::read(&p, &a, &annotate::classes(&p)).unwrap();
    assert_eq!(back[0].polygon.len(), 3);
    assert_eq!(back[0].label, "folha");
    assert!((back[0].x - 0.1).abs() < 1e-5);
    assert_eq!(back[1].polygon.len(), 4);
    // Uma linha de caixa num projeto de segmentação também é lida (como retângulo).
    let boxes = annotate::parse_kind("0 0.5 0.5 0.2 0.2\n", &[], annotate::Kind::Polygons, 0);
    assert_eq!(boxes[0].polygon.len(), 4);
}

#[test]
fn pontos_no_yolo() {
    let (p, a, _) = shaped("pontos", Task::Keypoints);
    assert!(annotate::classes_path(&p).ends_with("data.yaml"));
    annotate::add_class(&p, "pessoa").unwrap();
    assert_eq!(annotate::classes(&p), ["pessoa"]);
    assert!(annotate::schema(&p).names.is_empty());
    let schema = annotate::Schema { names: vec!["nariz".into(), "olho_esquerdo".into(), "olho_direito".into()], skeleton: vec![(0, 1), (0, 2)] };
    annotate::set_schema(&p, &schema).unwrap();
    assert_eq!(annotate::schema(&p), schema);
    let yaml = std::fs::read_to_string(annotate::classes_path(&p)).unwrap();
    assert!(yaml.contains("kpt_shape: [3, 3]") && yaml.contains("flip_idx: [0, 2, 1]"), "{yaml}");
    assert_eq!(lerdo::gallery::read_names(&annotate::classes_path(&p)), ["pessoa"]);
    // Um ponto não sai; um nome repetido não entra; a ligação precisa de pontos que existem.
    assert!(annotate::set_schema(&p, &annotate::Schema { names: vec!["nariz".into()], skeleton: vec![] }).is_err());
    assert!(annotate::set_schema(&p, &annotate::Schema { names: vec!["a".into(), "A".into(), "b".into()], skeleton: vec![] }).is_err());
    assert!(annotate::set_schema(&p, &annotate::Schema { names: schema.names.clone(), skeleton: vec![(0, 5)] }).is_err());
    let person = NormBox { class: 0, x: 0.2, y: 0.2, w: 0.5, h: 0.6, points: vec![(0.4, 0.3, 2.0), (0.0, 0.0, 0.0), (0.5, 0.3, 1.0)], ..NormBox::default() };
    annotate::write(&p, &a, &[person]).unwrap();
    let line = std::fs::read_to_string(annotate::label_path(&p, &a)).unwrap();
    assert_eq!(line.split_whitespace().count(), 5 + 9, "{line}");
    let back = annotate::read(&p, &a, &annotate::classes(&p)).unwrap();
    assert_eq!(back[0].points.len(), 3);
    assert_eq!(back[0].points[1].2, 0.0);
    assert_eq!(back[0].points[2].2, 1.0);
    assert_eq!(*back[0].skeleton, vec![(0, 1), (0, 2)]);
    // Um ponto novo no fim: as anotações antigas ganham o ponto como "fora".
    let mut more = schema.clone();
    more.names.push("boca".into());
    annotate::set_schema(&p, &more).unwrap();
    assert_eq!(annotate::read(&p, &a, &[]).unwrap()[0].points.len(), 4);
}

#[test]
fn yaml_troca_so_a_chave() {
    let text = "path: ../dados\nnames:\n  0: gato\n  1: cao\ntrain: images\n";
    let out = annotate::yaml_set(text, "names", Some("[\"gato\", \"cao\", \"rato\"]"));
    assert_eq!(out, "path: ../dados\nnames: [\"gato\", \"cao\", \"rato\"]\ntrain: images\n");
    assert_eq!(annotate::yaml_set(&out, "train", None), "path: ../dados\nnames: [\"gato\", \"cao\", \"rato\"]\n");
    assert!(annotate::yaml_set("a: 1\n", "b", Some("2")).ends_with("b: 2\n"));
    assert_eq!(annotate::flip_index(&["nose".into(), "left_eye".into(), "right_eye".into()]), Some(vec![0, 2, 1]));
    assert_eq!(annotate::flip_index(&["a".into(), "b".into()]), None);
}

/// Um projeto COCO com uma imagem anotada (a.png) e outra fora do .json (b.png).
fn coco_project(name: &str, task: Task) -> (Project, PathBuf, PathBuf) {
    let dir = temp(name);
    let images = dir.join("imagens");
    let (a, b) = (images.join("a.png"), images.join("b.png"));
    png(&a, 200, 100);
    png(&b, 50, 50);
    let json = dir.join("anotacoes.json");
    std::fs::write(
        &json,
        r#"{"info": {"versao": 1},
            "images": [{"id": 7, "file_name": "a.png", "width": 200, "height": 100}],
            "categories": [{"id": 3, "name": "gato"}, {"id": 1, "name": "cao"}],
            "annotations": [{"id": 1, "image_id": 7, "category_id": 3, "bbox": [20, 10, 40, 30], "area": 1200, "iscrowd": 0,
                             "segmentation": [[20, 10, 60, 10, 60, 40]], "keypoints": [30, 20, 2, 0, 0, 0]}]}"#,
    )
    .unwrap();
    let p = Project::new(
        name.into(),
        task,
        DataSource { images: images.display().to_string(), annotations: json.display().to_string(), format: AnnFormat::Coco, ..Default::default() },
    );
    (p, a, b)
}

#[test]
fn caixas_no_coco() {
    let (p, a, b) = coco_project("coco_caixas", Task::Detection);
    assert!(annotate::check(&p).is_ok());
    // As classes na ordem dos ids: cao (1), gato (3).
    assert_eq!(annotate::classes(&p), ["cao", "gato"]);
    assert_eq!(annotate::seen_all(&p, &[a.clone(), b.clone()]), [true, false]);
    let boxes = annotate::read(&p, &a, &annotate::classes(&p)).unwrap();
    assert_eq!(boxes.len(), 1);
    assert_eq!(boxes[0].label, "gato");
    assert!((boxes[0].x - 0.1).abs() < 1e-5 && (boxes[0].h - 0.3).abs() < 1e-5);
    assert!(annotate::read(&p, &b, &[]).is_none());
    // Gravar b: a imagem entra no .json, com a caixa em pixels.
    annotate::write(&p, &b, &[NormBox { class: 0, x: 0.5, y: 0.5, w: 0.5, h: 0.5, ..NormBox::default() }]).unwrap();
    assert!(annotate::seen(&p, &b));
    let coco: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p.data.annotations).unwrap()).unwrap();
    assert_eq!(coco["info"]["versao"], 1, "o resto do .json fica");
    let image = coco["images"].as_array().unwrap().iter().find(|i| i["file_name"] == "b.png").unwrap();
    let ann = coco["annotations"].as_array().unwrap().iter().find(|x| x["image_id"] == image["id"]).unwrap();
    assert_eq!(ann["category_id"], 1);
    assert_eq!(ann["bbox"], serde_json::json!([25.0, 25.0, 25.0, 25.0]));
    // Classes: uma nova ganha o próximo id; renomear muda o nome.
    assert_eq!(annotate::add_class(&p, "rato").unwrap(), 2);
    annotate::rename_class(&p, 0, "cachorro").unwrap();
    assert_eq!(annotate::classes(&p), ["cachorro", "gato", "rato"]);
    // Desfazer a primeira gravação de b: a imagem sai do .json.
    annotate::restore(&p, &annotate::Snapshot { image: b.clone(), boxes: vec![], seen: false }).unwrap();
    assert!(!annotate::seen(&p, &b));
    assert!(annotate::seen(&p, &a));
}

#[test]
fn contornos_e_pontos_no_coco() {
    let (p, a, _) = coco_project("coco_contornos", Task::Segmentation);
    let shapes = annotate::read(&p, &a, &[]).unwrap();
    assert_eq!(shapes[0].polygon.len(), 3);
    assert!((shapes[0].polygon[1].0 - 0.3).abs() < 1e-5);
    let mut moved = shapes[0].clone();
    moved.polygon = vec![(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5)];
    annotate::write(&p, &a, &[moved]).unwrap();
    let coco: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p.data.annotations).unwrap()).unwrap();
    let ann = &coco["annotations"][0];
    assert_eq!(ann["segmentation"], serde_json::json!([[0.0, 0.0, 100.0, 0.0, 100.0, 50.0, 0.0, 50.0]]));
    assert_eq!(ann["area"], 5000.0);
    assert_eq!(ann["bbox"], serde_json::json!([0.0, 0.0, 100.0, 50.0]));

    let (p, a, _) = coco_project("coco_pontos", Task::Keypoints);
    // Sem nomes no .json: os pontos das anotações viram ponto_1, ponto_2.
    assert_eq!(annotate::schema(&p).names, ["ponto_1", "ponto_2"]);
    annotate::set_schema(&p, &annotate::Schema { names: vec!["cabeca".into(), "cauda".into()], skeleton: vec![(0, 1)] }).unwrap();
    let schema = annotate::schema(&p);
    assert_eq!(schema.names, ["cabeca", "cauda"]);
    assert_eq!(schema.skeleton, [(0, 1)]);
    let mut cat = annotate::read(&p, &a, &[]).unwrap().remove(0);
    assert_eq!(cat.points[0], (0.15, 0.2, 2.0));
    cat.points[1] = (0.25, 0.3, 1.0);
    annotate::write(&p, &a, &[cat]).unwrap();
    let coco: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p.data.annotations).unwrap()).unwrap();
    assert_eq!(coco["annotations"][0]["keypoints"], serde_json::json!([30.0, 20.0, 2.0, 50.0, 30.0, 1.0]));
    assert_eq!(coco["annotations"][0]["num_keypoints"], 2);
    assert_eq!(coco["categories"][0]["skeleton"], serde_json::json!([[1, 2]]));
}

#[test]
fn do_mouse_para_a_imagem_com_e_sem_zoom() {
    // Uma imagem 200x100 numa área 400x400: cabe com 400x200, com faixas de 100 em cima e embaixo.
    let map = Mapping::new((400.0, 400.0), Zoom::default(), (200, 100)).unwrap();
    assert_eq!(map.origin, (0.0, 100.0));
    assert_eq!(map.size, (400.0, 200.0));
    assert_eq!(map.to_norm((200.0, 200.0)), (0.5, 0.5));
    assert_eq!(map.to_area((1.0, 1.0)), (400.0, 300.0));
    // Com zoom 2 e a folha deslocada, o mesmo ponto da imagem anda junto.
    let zoom = Zoom { scale: 2.0, x: -100.0, y: -50.0 };
    let map = Mapping::new((400.0, 400.0), zoom, (200, 100)).unwrap();
    let (x, y) = map.to_area((0.5, 0.5));
    assert_eq!(map.to_norm((x, y)), (0.5, 0.5));
    assert_eq!(map.size, (800.0, 400.0));
}

#[test]
fn pegar_mover_e_redimensionar() {
    let boxes = vec![
        NormBox { x: 0.1, y: 0.1, w: 0.8, h: 0.8, ..NormBox::default() },
        NormBox { x: 0.4, y: 0.4, w: 0.2, h: 0.2, ..NormBox::default() },
    ];
    let tol = (0.02, 0.02);
    // No miolo das duas, a menor ganha; fora de todas, nada.
    assert_eq!(annotate::hit(&boxes, None, (0.5, 0.5), tol), Some((1, Handle::Move)));
    assert_eq!(annotate::hit(&boxes, None, (0.05, 0.5), tol), None);
    // A borda da selecionada vira alça.
    assert_eq!(annotate::hit(&boxes, Some(0), (0.9, 0.5), tol), Some((0, Handle::Right)));
    assert_eq!(annotate::hit(&boxes, Some(0), (0.1, 0.1), tol), Some((0, Handle::TopLeft)));
    // Mover fica dentro da imagem; puxar a borda esquerda além da direita vira a caixa.
    let moved = annotate::drag(&boxes[1], Handle::Move, (0.9, 0.0));
    assert!((moved.x - 0.8).abs() < 1e-6 && (moved.w - 0.2).abs() < 1e-6);
    let flipped = annotate::drag(&boxes[1], Handle::Left, (0.3, 0.0));
    assert!((flipped.x - 0.6).abs() < 1e-6 && (flipped.w - 0.1).abs() < 1e-6, "{flipped:?}");
    // Dois cantos quaisquer, presos na imagem.
    assert_eq!(annotate::from_corners((0.5, 1.2), (-0.1, 0.4)), (0.0, 0.4, 0.5, 0.6));
}

#[test]
fn o_formato_do_yolo_le_o_que_grava() {
    let names = vec!["a".to_string()];
    let boxes = annotate::parse("0 0.5 0.5 0.2 0.4\n3 0.1 0.1 0.1 0.1\nlixo\n", &names);
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[1].label, "classe_3");
    assert_eq!(annotate::parse(&annotate::format(&boxes), &names).len(), 2);
}

#[test]
fn perguntas_das_classes() {
    let (p, _, _) = project("perguntas");
    annotate::add_class(&p, "carro").unwrap();
    annotate::add_class(&p, "pessoa").unwrap();
    let names = annotate::classes(&p);
    // Sem pergunta: o nome da classe.
    assert_eq!(annotate::prompt_list(&p, &names), ["carro", "pessoa"]);
    annotate::set_prompt(&p, "carro", " car ").unwrap();
    assert!(annotate::set_prompt(&p, "carro", "a\nb").is_err(), "uma linha só");
    assert_eq!(annotate::prompt_list(&p, &names), ["car", "pessoa"]);
    // Renomear a classe leva a pergunta junto.
    annotate::rename_class(&p, 0, "automóvel").unwrap();
    let names = annotate::classes(&p);
    assert_eq!(annotate::prompt_list(&p, &names), ["car", "pessoa"]);
    // Vazio volta ao nome.
    annotate::set_prompt(&p, "automóvel", "").unwrap();
    assert_eq!(annotate::prompt_list(&p, &names), ["automóvel", "pessoa"]);
}

#[test]
fn fonte_e_eventos_das_sugestoes() {
    use lerdo::suggest::{self, Event};
    let (p, a, _) = project("sugestoes");
    // Sem treino: o automático vai para o OWLv2, e o modelo do projeto é recusado.
    assert_eq!(suggest::resolve(&p, "auto").unwrap(), "owlv2");
    assert_eq!(suggest::resolve(&p, "").unwrap(), "owlv2");
    assert_eq!(suggest::resolve(&p, "gdino").unwrap(), "gdino");
    assert!(suggest::resolve(&p, "project").is_err());
    assert!(suggest::resolve(&p, "yolo").is_err());
    assert_eq!(p.train.advanced.suggest_source, "auto");
    // Sem classes, nem começa.
    let images = vec![a.clone()];
    let req = suggest::Request { images: &images, source: "owlv2", threshold: None, busy: false };
    assert!(suggest::start(&p, &req).is_err());
    // O evento de uma imagem vira caixas nas classes do projeto.
    let names = vec!["carro".to_string(), "pessoa".to_string()];
    let v = serde_json::json!({ "type": "suggestion", "image": a.display().to_string(), "index": 1, "total": 2,
        "boxes": [{ "class": 1, "score": 0.8, "box": [0.1, 0.2, 0.3, 0.4] }] });
    match suggest::parse(&v, &names) {
        Some(Event::Image { path, index, total, boxes, error }) => {
            assert_eq!((path, index, total, error), (a.clone(), 1, 2, None));
            assert_eq!(boxes.len(), 1);
            assert_eq!((boxes[0].class, boxes[0].label.as_str()), (1, "pessoa"));
            assert!((boxes[0].w - 0.3).abs() < 1e-6 && boxes[0].score == Some(0.8));
        }
        _ => panic!("esperava uma imagem"),
    }
    assert!(matches!(suggest::parse(&serde_json::json!({ "type": "error", "message": "x" }), &names), Some(Event::Error(m)) if m == "x"));
    assert!(suggest::parse(&serde_json::json!({ "type": "progress" }), &names).is_none());
}

#[test]
fn medir_as_sugestoes() {
    use lerdo::suggest::{self, score};
    let b = |class: usize, x: f32, score: Option<f32>| NormBox { class, x, y: 0.1, w: 0.2, h: 0.2, score, ..NormBox::default() };
    // Duas imagens, três caixas anotadas.
    let pairs = vec![
        (
            vec![b(0, 0.1, None), b(1, 0.6, None)],
            // Certa (0,9), classe trocada (0,8), uma fraca no vazio (0,1).
            vec![b(0, 0.11, Some(0.9)), b(0, 0.6, Some(0.8)), b(1, 0.35, Some(0.1))],
        ),
        (vec![b(0, 0.3, None)], vec![b(0, 0.3, Some(0.3))]),
    ];
    let s = score(&pairs, 0.05, true);
    assert_eq!((s.tp, s.fp, s.missed), (2, 2, 1));
    // Sem olhar a classe, a trocada conta.
    let any = score(&pairs, 0.05, false);
    assert_eq!((any.tp, any.fp, any.missed), (3, 1, 0));
    // Acima de 0,1 a fraca some.
    let s = score(&pairs, 0.2, true);
    assert_eq!((s.tp, s.fp, s.missed), (2, 1, 1));
    let m = suggest::measure(&pairs, 0.05);
    assert_eq!((m.images, m.boxes), (2, 3));
    assert!(m.best.f1 > m.current.f1 && m.best.threshold > 0.1 && m.best.threshold < 0.31, "{:?}", m.best);
    let text = suggest::describe(&m, "owlv2");
    assert!(text.contains("OWLv2") && text.contains("2 imagens anotadas") && text.contains("melhor limiar"), "{text}");
    assert!(text.contains("confunde as classes"), "{text}");
    assert!(suggest::describe(&suggest::measure(&[], 0.2), "owlv2").contains("anote"));
}

#[test]
fn imagens_para_medir() {
    let (p, a, b) = project("medir");
    assert!(lerdo::suggest::measure_images(&p, 10).is_empty());
    annotate::write(&p, &a, &[]).unwrap();
    assert_eq!(lerdo::suggest::measure_images(&p, 10), vec![a.clone()]);
    annotate::write(&p, &b, &[]).unwrap();
    assert_eq!(lerdo::suggest::measure_images(&p, 1).len(), 1);
}

#[test]
fn desfazer_e_refazer() {
    use annotate::{History, Snapshot};
    let (p, a, b) = project("desfazer");
    let caixa = |x: f32| NormBox { class: 0, x, y: 0.1, w: 0.2, h: 0.2, ..NormBox::default() };
    let state = |image: &Path| Snapshot {
        image: image.to_path_buf(),
        boxes: annotate::read(&p, image, &[]).unwrap_or_default(),
        seen: annotate::seen(&p, image),
    };
    let mut history = History::default();
    assert!(!history.can_undo() && !history.can_redo());
    // Uma caixa em a (que não tinha sido vista), outra em a, e b marcada sem objetos.
    history.record(state(&a));
    annotate::write(&p, &a, &[caixa(0.1)]).unwrap();
    history.record(state(&a));
    annotate::write(&p, &a, &[caixa(0.1), caixa(0.5)]).unwrap();
    history.record(state(&b));
    annotate::write(&p, &b, &[]).unwrap();
    // Desfaz o b: volta a não vista (o .txt some).
    assert_eq!(history.undo_image(), Some(b.as_path()));
    let back = history.undo(state(&b)).unwrap();
    annotate::restore(&p, &back).unwrap();
    assert!(!annotate::seen(&p, &b));
    // Desfaz a segunda caixa de a.
    let back = history.undo(state(&a)).unwrap();
    annotate::restore(&p, &back).unwrap();
    assert_eq!(annotate::read(&p, &a, &[]).unwrap().len(), 1);
    // Refaz: as duas caixas de novo.
    assert_eq!(history.redo_image(), Some(a.as_path()));
    let again = history.redo(state(&a)).unwrap();
    annotate::restore(&p, &again).unwrap();
    assert_eq!(annotate::read(&p, &a, &[]).unwrap().len(), 2);
    // Uma mudança nova apaga o refazer.
    assert!(history.can_redo());
    history.record(state(&a));
    assert!(!history.can_redo());
    // O limite do desfazer.
    for _ in 0..annotate::HISTORY_MAX + 10 {
        history.record(state(&a));
    }
    let mut n = 0;
    while history.undo(state(&a)).is_some() {
        n += 1;
    }
    assert_eq!(n, annotate::HISTORY_MAX);
    history.clear();
    assert!(!history.can_redo());
}

#[test]
fn geometria_dos_contornos_e_pontos() {
    let square = vec![(0.2, 0.2), (0.6, 0.2), (0.6, 0.6), (0.2, 0.6)];
    assert!(annotate::inside_polygon(&square, (0.4, 0.4)));
    assert!(!annotate::inside_polygon(&square, (0.7, 0.4)));
    let tol = (0.02, 0.02);
    assert_eq!(annotate::near_vertex(&square, (0.61, 0.59), tol), Some(2));
    assert_eq!(annotate::near_vertex(&square, (0.4, 0.4), tol), None);
    let (side, at) = annotate::near_edge(&square, (0.4, 0.21), tol).unwrap();
    assert_eq!(side, 0);
    assert!((at.1 - 0.2).abs() < 1e-5);
    // O duplo clique põe o último vértice duas vezes; perto do primeiro, fecha nele.
    let drawn = vec![(0.1, 0.1), (0.5, 0.1), (0.5, 0.5), (0.5, 0.5), (0.105, 0.1)];
    assert_eq!(annotate::close_polygon(&drawn, tol).unwrap(), vec![(0.1, 0.1), (0.5, 0.1), (0.5, 0.5)]);
    assert!(annotate::close_polygon(&[(0.1, 0.1), (0.1, 0.1), (0.3, 0.3)], tol).is_none());
    // Andar o objeto leva o contorno e os pontos marcados, sem sair da imagem.
    let mut b = NormBox { polygon: square.clone(), points: vec![(0.3, 0.3, 2.0), (0.0, 0.0, 0.0)], ..NormBox::default() };
    annotate::fit_polygon(&mut b);
    let moved = annotate::shift_shape(&b, (0.9, -0.05));
    assert!((moved.x - 0.6).abs() < 1e-5 && (moved.y - 0.15).abs() < 1e-5);
    assert!((moved.polygon[0].0 - 0.6).abs() < 1e-5);
    assert!((moved.points[0].0 - 0.7).abs() < 1e-5);
    assert_eq!(moved.points[1], (0.0, 0.0, 0.0));
    assert_eq!(annotate::near_point(&b.points, (0.305, 0.3), tol), Some(0));
    assert_eq!(annotate::next_point(&b, 3, 0), Some(1));
    assert_eq!(annotate::next_point(&b, 3, 2), Some(2));
    let many = vec![b.clone(), NormBox { polygon: vec![(0.3, 0.3), (0.4, 0.3), (0.4, 0.4)], w: 0.1, h: 0.1, ..NormBox::default() }];
    assert_eq!(annotate::hit_polygon(&many, (0.35, 0.32)), Some(1), "o menor primeiro");
    // O caminho do Path começa em 0, 0 e o retângulo leva a posição.
    let (rect, data) = annotate::svg_path(&[vec![(10.0, 20.0), (30.0, 20.0), (30.0, 50.0)]], true).unwrap();
    assert_eq!(rect, (10.0, 20.0, 20.0, 30.0));
    assert_eq!(data, "M0.0 0.0 L20.0 0.0 L20.0 30.0 Z");
    assert!(annotate::svg_path(&[], false).is_none());
}

#[test]
fn duvidosas_primeiro() {
    use lerdo::suggest;
    let b = |score: f32| NormBox { score: Some(score), w: 0.1, h: 0.1, ..Default::default() };
    // Perto de 50%: a dúvida maior. Bem firme (ou nada achado): quase nenhuma.
    assert!((suggest::doubt(&[b(0.5)]) - 1.0 / 1.375).abs() < 1e-5);
    assert!(suggest::doubt(&[b(0.98)]) < 0.05);
    assert_eq!(suggest::doubt(&[]), 0.0);
    // Várias caixas na dúvida pesam mais que uma.
    assert!(suggest::doubt(&[b(0.5), b(0.45), b(0.55)]) > suggest::doubt(&[b(0.5)]));
    assert!((suggest::doubt(&[b(0.5), b(0.5), b(0.5), b(0.5)]) - 1.0).abs() < 1e-5);
    let found = vec![
        (PathBuf::from("firme.jpg"), vec![b(0.97)]),
        (PathBuf::from("duvida.jpg"), vec![b(0.95), b(0.48)]),
        (PathBuf::from("vazia.jpg"), vec![]),
        (PathBuf::from("meio.jpg"), vec![b(0.7)]),
    ];
    let order: Vec<_> = suggest::rank_by_doubt(&found).into_iter().map(|(p, _)| p).collect();
    assert_eq!(order, ["duvida.jpg", "meio.jpg", "firme.jpg", "vazia.jpg"].map(PathBuf::from));
}

#[test]
fn pedidos_e_respostas_do_sam() {
    use lerdo::assist::{self, Event, Prompt};
    let prompt = Prompt { points: vec![(0.25, 0.5, true), (0.75, 0.5, false)], area: Some((0.1, 0.2, 0.3, 0.4)) };
    let v = assist::request_json(7, Path::new("C:/x/a.jpg"), &prompt);
    assert_eq!(v["id"], 7);
    assert_eq!(v["points"], serde_json::json!([[0.25, 0.5, 1], [0.75, 0.5, 0]]));
    assert_eq!(v["box"].as_array().unwrap().len(), 4);
    assert!(assist::request_json(1, Path::new("a.jpg"), &Prompt::default()).get("box").is_none());
    assert!(Prompt::default().is_empty() && !prompt.is_empty());
    assert_eq!(assist::model_name("slimsam"), "Zigeng/SlimSAM-uniform-77");
    assert_eq!(assist::model_name("qualquer"), "facebook/sam-vit-base");

    let mask = serde_json::json!({"type": "mask", "id": 7, "polygon": [[0.1, 0.1], [0.5, 0.1], [0.3, 0.6]], "box": [0.1, 0.1, 0.4, 0.5], "score": 0.93});
    match assist::parse(&mask) {
        Some(Event::Mask { id, polygon, area, score }) => {
            assert_eq!((id, polygon.len()), (7, 3));
            assert!((area.2 - 0.4).abs() < 1e-6 && (score - 0.93).abs() < 1e-6);
        }
        other => panic!("{other:?}"),
    }
    let failed = serde_json::json!({"type": "mask", "id": 8, "error": "O SAM não achou um objeto aí."});
    assert_eq!(assist::parse(&failed), Some(Event::Failed { id: 8, error: "O SAM não achou um objeto aí.".into() }));
    assert_eq!(assist::parse(&serde_json::json!({"type": "ready", "device": "cuda"})), Some(Event::Ready("cuda".into())));
    assert!(assist::parse(&serde_json::json!({"type": "outro"})).is_none());
}

#[test]
fn cadeia_pontos_de_alinhar() {
    use lerdo::chain;
    assert_eq!(chain::parse_align("", None), Ok(None));
    assert_eq!(chain::parse_align(" 1-2 ", None), Ok(Some((0, 1))));
    assert_eq!(chain::parse_align("3,1", Some(3)), Ok(Some((2, 0))));
    assert!(chain::parse_align("1-", None).is_err());
    assert!(chain::parse_align("1-1", None).is_err());
    assert!(chain::parse_align("0-2", None).is_err());
    assert!(chain::parse_align("1-5", Some(3)).unwrap_err().contains("3 pontos"));
    // Sem projeto escolhido, ou num projeto que não acha caixas: sem cadeia.
    let project = Project::new("x".into(), Task::Classification, DataSource::default());
    assert!(chain::job(&project, &project.chain).unwrap().is_none());
    assert!(!chain::starts(&project));
    let det = Project::new("y".into(), Task::Detection, DataSource::default());
    let wrong = lerdo::store::Chain { project: "nao-existe".into(), ..Default::default() };
    assert!(chain::job(&det, &wrong).is_err());
    assert!((det.chain.margin - 0.1).abs() < 1e-9);
}
