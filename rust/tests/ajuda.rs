//! A ajuda dos campos: cada campo marcado nos forms tem cartão, e o cartão diz o que muda ao
//! subir e ao baixar.

use lerdo::help::{self, Shape};
use lerdo::options;
use lerdo::store::Task;
use serde_json::Value;

/// As chaves da ajuda (o `tag_string`) dos componentes de todos os forms.
fn field_keys() -> Vec<(String, String)> {
    fn walk(node: &Value, form: &str, out: &mut Vec<(String, String)>) {
        if let Some(key) = node["tag_string"].as_str().filter(|k| !k.is_empty()) {
            let name = node["name"].as_str().unwrap_or_default();
            out.push((format!("{form}.{name}"), key.to_string()));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, form, out);
        }
    }
    let mut out = Vec::new();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../forms");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let form: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            walk(&form["root"], &name, &mut out);
        }
    }
    out
}

#[test]
fn cada_campo_marcado_tem_cartao_e_todo_cartao_tem_campo() {
    let keys = field_keys();
    for (component, key) in &keys {
        let card = help::card(key, Task::Detection).unwrap_or_else(|| panic!("{component}: sem cartão para {key:?}"));
        assert!(!card.title.is_empty() && !card.what.is_empty(), "{component}: cartão vazio");
    }
    for field in help::FIELDS {
        assert!(keys.iter().any(|(_, k)| k == field.key), "nenhum campo leva a ajuda {}", field.key);
    }
}

#[test]
fn numeros_e_caixas_de_marcar_dizem_o_que_muda_para_cada_lado() {
    for field in help::FIELDS {
        let card = help::card(field.key, Task::Detection).unwrap();
        match field.shape {
            Shape::Number | Shape::Switch => {
                let (up, down) = (card.up.expect(field.key), card.down.expect(field.key));
                assert!(!up.1.is_empty() && !down.1.is_empty(), "{}", field.key);
                let words = if matches!(field.shape, Shape::Number) { ("Mais alto", "Mais baixo") } else { ("Ligado", "Desligado") };
                assert_eq!((up.0.as_str(), down.0.as_str()), words, "{}", field.key);
            }
            Shape::Other => {}
        }
        assert!(!field.what.contains("  "), "{}: espaços repetidos", field.key);
    }
}

#[test]
fn opcoes_do_avancado_tem_cartao_com_padrao() {
    for task in Task::ALL {
        for spec in options::for_task(task) {
            let card = help::card(&format!("option:{}", spec.key), task).unwrap();
            assert!(card.range.starts_with("Padrão: "), "{}: {}", spec.key, card.range);
            if matches!(spec.kind, options::Kind::Int { .. } | options::Kind::Float { .. } | options::Kind::Bool) {
                assert!(card.up.is_some() && card.down.is_some(), "{} sem subir/baixar", spec.key);
            }
        }
    }
}

#[test]
fn ajuda_dos_campos_no_mcp() {
    let fields = help::fields_json();
    let list = fields.as_array().unwrap();
    assert_eq!(list.len(), help::FIELDS.len());
    assert!(list.iter().any(|f| f["key"] == "train.epochs" && f["up"].as_str().unwrap().starts_with("Mais alto: ")));
}
