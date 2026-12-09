//! A busca de datasets prontos: a licença de cada um (se deixa o uso comercial), a leitura da
//! resposta do Hugging Face e as bases conhecidas. Sem rede: a resposta vem de um exemplo.

use lerdo::datasets::{self, Commercial, Query};
use lerdo::store::Task;

#[test]
fn licenca_diz_se_pode_usar_comercialmente() {
    let cases = [
        ("mit", Commercial::Yes, "MIT"),
        ("apache-2.0", Commercial::Yes, "Apache 2.0"),
        ("cc-by-4.0", Commercial::Yes, "CC BY 4.0"),
        ("cc0-1.0", Commercial::Yes, "CC0 (domínio público)"),
        ("cc-by-sa-4.0", Commercial::Conditions, "CC BY-SA 4.0"),
        ("odbl", Commercial::Conditions, "ODbL"),
        ("openrail", Commercial::Conditions, "OpenRAIL"),
        ("cc-by-nd-4.0", Commercial::Conditions, "CC BY-ND 4.0"),
        ("cc-by-nc-4.0", Commercial::No, "CC BY-NC 4.0"),
        ("cc-by-nc-sa-4.0", Commercial::No, "CC BY-NC-SA 4.0"),
        ("cc-by-nc-nd-4.0", Commercial::No, "CC BY-NC-ND 4.0"),
        ("other", Commercial::Unknown, "Outra (veja a página)"),
        ("", Commercial::Unknown, "Não informada"),
        ("licenca-estranha", Commercial::Unknown, "LICENCA-ESTRANHA"),
    ];
    for (id, commercial, name) in cases {
        let license = datasets::license(id);
        assert_eq!(license.commercial, commercial, "{id}");
        assert_eq!(license.name, name, "{id}");
        assert!(!license.note.is_empty());
    }
    assert!(Commercial::Yes.allowed() && Commercial::Conditions.allowed());
    assert!(!Commercial::No.allowed() && !Commercial::Unknown.allowed());
}

#[test]
fn endereco_da_busca() {
    let query = Query { text: "capacete de obra".into(), task: Some(Task::Detection), commercial_only: false };
    let url = datasets::hf_url(&query);
    assert!(url.starts_with("https://huggingface.co/api/datasets?"));
    assert!(url.contains("filter=task_categories%3Aobject-detection"));
    assert!(url.contains("search=capacete%20de%20obra"));
    // Sem tarefa: só os de imagem. A anomalia não tem categoria: vai pelo texto.
    assert!(datasets::hf_url(&Query::default()).contains("filter=modality%3Aimage"));
    let anomaly = datasets::hf_url(&Query { task: Some(Task::Anomaly), ..Query::default() });
    assert!(anomaly.contains("search=anomaly") && anomaly.contains("modality%3Aimage"));
}

const RESPOSTA: &str = r#"[
  {"id": "a/capacetes", "cardData": {"license": "mit"}, "gated": false, "likes": 2, "downloads": 5345,
   "lastModified": "2025-11-19T04:31:13.000Z",
   "tags": ["task_categories:object-detection", "license:mit", "size_categories:1K<n<10K", "format:imagefolder", "coco"],
   "description": "\n\t\n\tCapacetes\n\n  em obras\t\n"},
  {"id": "b/so-pesquisa", "cardData": {"license": ["cc-by-4.0", "cc-by-nc-4.0"]}, "gated": "manual", "downloads": 10,
   "tags": ["task_categories:image-classification", "size_categories:n<1K"]},
  {"id": "c/sem-licenca", "tags": ["task_categories:image-classification"]},
  {"sem": "id"}
]"#;

#[test]
fn le_a_resposta_do_hugging_face() {
    let all = datasets::parse_hf(RESPOSTA, false).unwrap();
    assert_eq!(all.len(), 3);
    let a = &all[0];
    assert_eq!(a.id, "a/capacetes");
    assert_eq!(a.url, "https://huggingface.co/datasets/a/capacetes");
    assert_eq!(a.license.commercial, Commercial::Yes);
    assert_eq!(a.size, "1K–10K");
    assert_eq!(a.formats, ["imagefolder", "coco"]);
    assert_eq!(a.description, "Capacetes\nem obras");
    assert_eq!(a.updated, "19/11/2025");
    assert!(!a.gated);
    assert!(a.detail().contains("MIT · Comercial: sim · 5.345 downloads"), "{}", a.detail());
    assert!(a.info().contains("Tarefas: detecção"));
    // Duas licenças: vale a mais restrita. "manual" pede aceite na página.
    let b = &all[1];
    assert_eq!(b.license.commercial, Commercial::No);
    assert!(b.gated && b.license_extra.contains("aceitar os termos"));
    assert_eq!(b.size, "até 1K");
    assert_eq!(all[2].license.commercial, Commercial::Unknown);
    // Só os de uso comercial.
    let commercial = datasets::parse_hf(RESPOSTA, true).unwrap();
    assert_eq!(commercial.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["a/capacetes"]);
    assert_eq!(commercial[0].to_json()["commercial"], "yes");
    assert!(datasets::parse_hf("{}", false).is_err());
    // Sem a tarefa escolhida, só as bases de visão.
    assert!(all.iter().all(datasets::is_vision));
    let mut robot = all[0].clone();
    robot.tasks = vec!["robotics".into()];
    assert!(!datasets::is_vision(&robot));
}

#[test]
fn bases_conhecidas_pela_tarefa_e_pelo_texto() {
    let names = |q: Query| datasets::search_known(&q).into_iter().map(|d| d.id).collect::<Vec<_>>();
    let anomaly = names(Query { task: Some(Task::Anomaly), ..Query::default() });
    assert_eq!(anomaly, ["VisA (Visual Anomaly)", "MVTec AD"]);
    // O MVTec é não comercial: sai com o filtro.
    assert_eq!(names(Query { task: Some(Task::Anomaly), commercial_only: true, ..Query::default() }), ["VisA (Visual Anomaly)"]);
    assert_eq!(names(Query { text: "Dog".into(), ..Query::default() }), ["Oxford-IIIT Pet"]);
    assert!(names(Query { text: "nada-disso".into(), ..Query::default() }).is_empty());
    for dataset in datasets::search_known(&Query::default()) {
        assert!(dataset.url.starts_with("http"), "{}", dataset.id);
        assert!(!dataset.license.note.is_empty());
    }
}

#[test]
fn plano_do_download() {
    let v = serde_json::json!({
        "type": "plan", "source": "parquet", "task": "detection", "bytes": 200_000_000u64, "files": 2, "images": 1000,
        "classes": ["Coverall", "Mask"], "class_count": 2, "notes": ["uma nota"]
    });
    let plan = datasets::parse_plan(&v).unwrap();
    assert_eq!(plan.task, Task::Detection);
    assert_eq!(plan.bytes_for(0), 200_000_000);
    assert_eq!(plan.bytes_for(100), 20_000_000);
    assert_eq!(plan.bytes_for(5000), 200_000_000);
    let text = plan.describe();
    assert!(text.starts_with("Detecção (parquet do Hugging Face) · 2 classes: Coverall, Mask"), "{text}");
    assert!(text.contains("1.000 imagens no dataset (200,0 MB)"), "{text}");
    // O parquet vem aos grupos de linhas: uma amostra pequena baixa pelo menos um grupo.
    let chunked = datasets::parse_plan(&serde_json::json!({"source": "parquet", "task": "detection", "bytes": 200_000_000u64, "images": 1000, "chunk_bytes": 25_000_000u64})).unwrap();
    assert_eq!(chunked.bytes_for(10), 25_000_000);
    assert_eq!(chunked.bytes_for(500), 100_000_000);
    assert!(datasets::parse_plan(&serde_json::json!({"source": "x", "task": "nada"})).is_none());
    assert_eq!(datasets::size_text(1_500_000_000), "1,5 GB");
    assert_eq!(datasets::project_name("rishitdagli/cppe-5"), "cppe 5");
    let dest = datasets::default_dest("autor/nome do: dataset");
    assert!(dest.ends_with("autor__nome_do__dataset") || dest.file_name().unwrap().to_string_lossy().starts_with("autor__nome_do__dataset-"));
}

#[test]
fn so_baixa_o_que_da() {
    let hf = datasets::parse_hf(RESPOSTA, false).unwrap();
    assert!(datasets::can_download(&hf[0]).is_ok());
    assert!(datasets::can_download(&hf[1]).unwrap_err().contains("login"));
    let known = datasets::search_known(&Query::default());
    assert!(datasets::can_download(&known[0]).unwrap_err().contains("página oficial"));
    let text = datasets::source_text(&hf[0]);
    assert!(text.contains("https://huggingface.co/datasets/a/capacetes") && text.contains("Licença: MIT"));
}

#[test]
fn projeto_do_dataset_baixado() {
    let home = std::env::temp_dir().join(format!("lerdo-ds-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    // SAFETY: só este teste mexe no LERDO_HOME (os projetos vão para uma pasta temporária).
    unsafe { std::env::set_var("LERDO_HOME", &home) };
    let data = home.join("dados");
    std::fs::create_dir_all(data.join("images")).unwrap();
    std::fs::create_dir_all(data.join("labels")).unwrap();
    std::fs::write(data.join("classes.txt"), "a\nb\n").unwrap();
    let done = serde_json::json!({
        "task": "detection",
        "data": { "format": "yolo", "images": data.join("images"), "labels": data.join("labels"), "classes": data.join("classes.txt") },
        "images": 0
    });
    let project = datasets::create_project("Capacetes", &done).unwrap();
    assert_eq!(project.task, Task::Detection);
    assert_eq!(project.data.labels, data.join("labels").display().to_string());
    assert!(lerdo::store::list().iter().any(|p| p.id == project.id));
    // Uma pasta que não existe: o projeto não é criado.
    let wrong = serde_json::json!({ "task": "classification", "data": { "dir": home.join("nao-existe") } });
    assert!(datasets::create_project("x", &wrong).is_err());
    // Uma tabela baixada: o projeto aponta para o arquivo, com a coluna sugerida.
    let file = home.join("dados.csv");
    std::fs::write(&file, "a,b,y\n1,2,3\n").unwrap();
    let done = serde_json::json!({ "task": "patterns", "data": { "file": file, "target": "y" } });
    let project = datasets::create_project("Clientes", &done).unwrap();
    assert_eq!(project.task, Task::Patterns);
    assert_eq!(project.data.file, file.display().to_string());
    assert_eq!(project.data.target, "y");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn tabelas_nas_bases_conhecidas() {
    let names = |q: Query| datasets::search_known(&q).into_iter().map(|d| d.id).collect::<Vec<_>>();
    // Sem a tarefa, a busca é das imagens: as tabelas não aparecem.
    assert!(!names(Query::default()).iter().any(|n| n.starts_with("Adult")));
    assert_eq!(names(Query { task: Some(Task::Forecast), ..Query::default() }), ["ETTh1 (transformador elétrico)"]);
    let patterns = datasets::search_known(&Query { task: Some(Task::Patterns), ..Query::default() });
    assert_eq!(patterns.len(), 2);
    for d in &patterns {
        // O Lerdo baixa sozinho, pelo `fetch` (não pelo nome).
        assert!(d.can_fetch() && d.is_table(), "{}", d.id);
        assert!(d.repo().starts_with("openml:") || d.repo().starts_with("url:"));
        assert!(datasets::can_download(d).is_ok());
    }
}

#[test]
fn nomes_das_tabelas_baixadas() {
    assert_eq!(datasets::project_name("openml:adult/1590"), "adult");
    assert_eq!(datasets::project_name("openml:1590"), "OpenML 1590");
    assert_eq!(datasets::project_name("url:https://x.org/ETT-small/ETTh1.csv#OT"), "ETTh1");
    assert_eq!(datasets::project_name("url:https://x.org/292/wholesale+customers.zip"), "wholesale customers");
    assert_eq!(datasets::openml_names("Wholesale Customers"), ["Wholesale-Customers", "wholesale-customers", "Wholesale_Customers", "wholesale_customers", "WholesaleCustomers", "wholesalecustomers"]);
    assert!(datasets::openml_names("  ").is_empty());
}

#[test]
fn plano_e_projeto_de_uma_tabela() {
    let v = serde_json::json!({ "source": "table", "task": "tabular", "bytes": 2_600_000u64, "rows": 48842, "columns": 15, "notes": [] });
    let plan = datasets::parse_plan(&v).unwrap();
    assert_eq!(plan.describe(), "Tabela (uma tabela) · 48.842 linhas, 15 colunas\n2,6 MB para baixar");
}
