//! O Roboflow Universe e o Kaggle na busca de datasets, e as chaves: sem rede (as respostas vêm de
//! exemplos).

use lerdo::datasets::{self, Commercial};
use lerdo::extsets;
use lerdo::keys::{self, Kaggle};
use serde_json::json;

#[test]
fn licenca_por_extenso_vira_o_identificador() {
    let cases = [
        ("CC BY 4.0", "cc-by-4.0", Commercial::Yes),
        ("Attribution 4.0 International (CC BY 4.0)", "cc-by-4.0", Commercial::Yes),
        ("CC BY-NC-SA 4.0", "cc-by-nc-sa-4.0", Commercial::No),
        ("Attribution-NonCommercial 4.0 International", "cc-by-nc-4.0", Commercial::No),
        ("CC0: Public Domain", "cc0-1.0", Commercial::Yes),
        ("Public Domain", "cc0-1.0", Commercial::Yes),
        ("Apache 2.0", "apache-2.0", Commercial::Yes),
        ("MIT", "mit", Commercial::Yes),
        ("ODbL 1.0", "odbl", Commercial::Conditions),
        ("CC BY-SA 3.0", "cc-by-sa-3.0", Commercial::Conditions),
    ];
    for (text, id, commercial) in cases {
        assert_eq!(extsets::license_id(text), id, "{text}");
        assert_eq!(datasets::license(id).commercial, commercial, "{text}");
    }
    assert_eq!(extsets::license_id(""), "");
}

#[test]
fn projeto_do_roboflow() {
    let item = json!({
        "workspace": "espaco", "projectId": "capacetes", "latestVersion": 3, "type": "object-detection",
        "license": "CC BY 4.0", "name": "Capacetes", "classes": {"capacete": 10, "cabeca": 4}, "images": 812
    });
    let d = extsets::from_roboflow(&item).unwrap();
    assert_eq!(d.id, "roboflow:espaco/capacetes/3");
    assert_eq!(d.source, extsets::ROBOFLOW);
    assert_eq!(d.license.commercial, Commercial::Yes);
    assert_eq!(d.tasks, vec!["object-detection".to_string()]);
    assert!(d.description.contains("capacete"));
    assert_eq!(d.url, "https://universe.roboflow.com/espaco/capacetes");
    assert!(extsets::is_external(&d.id));
    assert_eq!(datasets::project_name(&d.id), "capacetes");
    // Sem o espaço não dá o id.
    assert!(extsets::from_roboflow(&json!({"projectId": "x"})).is_none());
}

#[test]
fn dataset_do_kaggle() {
    let item = json!({
        "ref": "autor/frutas", "title": "Frutas", "subtitle": "Fotos de frutas", "licenseName": "CC0: Public Domain",
        "totalBytes": 52_000_000, "downloadCount": 1200, "voteCount": 40, "lastUpdated": "2025-03-14T10:00:00Z"
    });
    let d = extsets::from_kaggle(&item).unwrap();
    assert_eq!(d.id, "kaggle:autor/frutas");
    assert_eq!(d.license.commercial, Commercial::Yes);
    assert_eq!(d.updated, "14/03/2025");
    assert_eq!(d.url, "https://www.kaggle.com/datasets/autor/frutas");
    assert!(!d.size.is_empty());
    assert_eq!(datasets::project_name(&d.id), "frutas");
    assert!(extsets::from_kaggle(&json!({"ref": "semdono"})).is_none());
}

#[test]
fn entrada_do_kaggle() {
    assert_eq!(Kaggle::parse("ana:abc123"), Some(Kaggle::Basic { user: "ana".into(), key: "abc123".into() }));
    assert_eq!(Kaggle::parse(r#"{"username":"ana","key":"abc123"}"#), Some(Kaggle::Basic { user: "ana".into(), key: "abc123".into() }));
    assert_eq!(Kaggle::parse("KGAT_xyz"), Some(Kaggle::Token("KGAT_xyz".into())));
    assert_eq!(Kaggle::parse("  "), None);
    assert_eq!(Kaggle::Token("t".into()).header(), "Bearer t");
    // "ana:abc123" em base64.
    assert_eq!(Kaggle::parse("ana:abc123").unwrap().header(), "Basic YW5hOmFiYzEyMw==");
    assert_eq!(keys::base64(b""), "");
    assert_eq!(keys::base64(b"f"), "Zg==");
    assert_eq!(keys::base64(b"fo"), "Zm8=");
    assert_eq!(keys::base64(b"foo"), "Zm9v");
}

#[test]
fn chaves_validam_o_formato() {
    assert!(keys::set_hf_token("abc").is_err());
    assert!(keys::set_roboflow_key("tem espaco").is_err());
    assert!(keys::set_kaggle("{nao e json").is_err());
}

#[test]
fn previa_do_visualizador_do_hugging_face() {
    use lerdo::preview;
    let rows = json!({
        "features": [
            {"name": "label", "type": {"_type": "ClassLabel"}},
            {"name": "img", "type": {"_type": "Image"}}
        ],
        "rows": (0..10).map(|i| json!({"row": {"label": i / 5, "img": {"src": format!("https://x/{i}.jpg?Expires=1"), "width": 32}}})).collect::<Vec<_>>()
    });
    let srcs = preview::image_srcs(&rows);
    assert_eq!(srcs.len(), 10);
    assert_eq!(srcs[3], "https://x/3.jpg?Expires=1");
    // Espalhadas pela lista: as duas classes aparecem.
    let picked = preview::spread(&srcs, 4);
    assert_eq!(picked, vec!["https://x/0.jpg?Expires=1", "https://x/2.jpg?Expires=1", "https://x/5.jpg?Expires=1", "https://x/7.jpg?Expires=1"]);
    assert_eq!(preview::spread(&srcs[..2], 6).len(), 2);
    // Sem coluna de imagem, nada.
    assert!(preview::image_srcs(&json!({"features": [{"name": "t", "type": {"_type": "Value"}}], "rows": []})).is_empty());
}

#[test]
fn previa_so_onde_ha_imagens() {
    use lerdo::preview;
    let mut d = extsets::from_kaggle(&json!({"ref": "autor/frutas", "title": "Frutas"})).unwrap();
    assert!(preview::unavailable(&d).is_some());
    d.preview = vec!["https://img/1.jpg".into()];
    assert!(preview::unavailable(&d).is_none());
    assert_eq!(preview::urls(&d).unwrap(), vec!["https://img/1.jpg".to_string()]);
    let r = extsets::from_roboflow(&json!({"workspace": "w", "projectId": "p", "image": "https://rf/x.jpg"})).unwrap();
    assert_eq!(r.preview, vec!["https://rf/x.jpg".to_string()]);
}
