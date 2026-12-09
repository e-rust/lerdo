//! As tabelas no app (docs/TABELAS.md): a tarefa, os dados do projeto e o resumo do `inspect`.

use lerdo::store::{self, DataKind, DataSource, Project, Task};
use lerdo::{options, tables};
use serde_json::json;

#[test]
fn a_tarefa_tabela_le_uma_tabela() {
    assert_eq!(Task::parse("tabular"), Some(Task::Tabular));
    assert_eq!(Task::parse("Tabela"), Some(Task::Tabular));
    assert_eq!(Task::Tabular.data(), DataKind::Table);
    assert!(Task::Tabular.table() && !Task::Classification.table());
    assert!(!Task::IMAGES.contains(&Task::Tabular));
    assert!(lerdo::annotate::kind_of(Task::Tabular).is_none());
    // Sem cópias de imagens, e as opções das imagens não valem.
    assert!(store::Copies::defaults(Task::Tabular).recipes.is_empty());
    let keys: Vec<&str> = options::for_task(Task::Tabular).iter().map(|s| s.key).collect();
    assert!(keys.contains(&"tab_split") && !keys.contains(&"onnx_precision") && !keys.contains(&"ema"));
}

#[test]
fn o_formato_pela_extensao() {
    assert_eq!(store::table_format("C:\\d\\a.CSV"), Some("csv"));
    assert_eq!(store::table_format("a.xlsx"), Some("excel"));
    assert_eq!(store::table_format("a.parquet"), Some("parquet"));
    assert_eq!(store::table_format("a.db"), Some("sqlite"));
    assert_eq!(store::table_format("a.json"), None);
}

#[test]
fn a_tabela_ou_a_consulta_num_campo_so() {
    let mut d = DataSource::default();
    d.set_table_or_query("  select * from a join b using (id)");
    assert_eq!((d.table.as_str(), d.query.as_str()), ("", "select * from a join b using (id)"));
    assert_eq!(d.table_or_query(), d.query);
    d.set_table_or_query("clientes");
    assert_eq!((d.table.as_str(), d.query.as_str()), ("clientes", ""));
    assert_eq!(d.table_source()["sheet"], json!("clientes"));
}

#[test]
fn conferir_os_dados_da_tabela() {
    let dir = std::env::temp_dir().join(format!("lerdo-tabelas-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("t.csv");
    std::fs::write(&csv, "a,b\n1,x\n").unwrap();
    let mut d = DataSource::default();
    assert!(d.check(Task::Tabular).is_err(), "sem arquivo");
    d.file = csv.display().to_string();
    assert!(d.check(Task::Tabular).is_ok());
    d.query = "SELECT 1".into();
    assert!(d.check(Task::Tabular).is_err(), "consulta fora do SQLite");
    d.query.clear();
    let project = Project::new("t".into(), Task::Tabular, d);
    assert_eq!(project.data.folder(Task::Tabular), csv.display().to_string());
    let job = project.data.job(Task::Tabular);
    assert_eq!(job["source"]["path"], json!(csv.display().to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// O que o `inspect` devolve (o mesmo formato do `tabdata.py`).
fn inspected() -> serde_json::Value {
    json!({
        "format": "csv",
        "columns": ["id", "idade", "cidade", "obs", "cancelou"],
        "kinds": { "id": "id", "idade": "number", "cidade": "category", "obs": "text", "cancelou": "category" },
        "summary": [],
        "warnings": [{ "code": "imbalance", "column": "cancelou", "message": "A classe \"sim\" tem só 3 linhas." }],
        "preview": [],
        "fingerprint": { "rows": 1234, "columns": 5, "sha256": "abc" },
        "suggested_target": "cancelou",
        "problem": "category",
    })
}

#[test]
fn o_resumo_das_colunas() {
    let info = inspected();
    let mut data = DataSource::default();
    assert_eq!(tables::target(&info, &data), "cancelou");
    // Sem o ID, sem o texto e sem a resposta.
    assert_eq!(tables::features(&info, &data), ["idade", "cidade"]);
    let (ok, text) = tables::summary_of(&info, &data);
    assert!(ok, "{text}");
    assert!(text.starts_with("1.234 linhas, 5 colunas (1 identificador, 1 número, 2 categorias, 1 texto)."), "{text}");
    assert!(text.contains("Prever \"cancelou\" (uma categoria) com 2 colunas."), "{text}");
    assert!(text.contains("\n⚠ A classe \"sim\""), "{text}");
    // Tirar as duas colunas: não sobra com o que prever.
    data.ignored = vec!["idade".into(), "cidade".into()];
    assert!(!tables::summary_of(&info, &data).0);
    // Uma coluna que não existe.
    data.ignored.clear();
    data.target = "renda".into();
    assert!(!tables::summary_of(&info, &data).0);
}

#[test]
fn o_banco_com_varias_tabelas_pede_a_escolha() {
    let info = json!({ "format": "sqlite", "tables": [{ "name": "a" }, { "name": "b" }] });
    let (ok, text) = tables::summary_of(&info, &DataSource::default());
    assert!(!ok);
    assert!(text.contains("As tabelas: a, b."), "{text}");
}

#[test]
fn os_numeros_com_ponto_nos_milhares() {
    assert_eq!(tables::thousands(1234567), "1.234.567");
    assert_eq!(tables::thousands(12), "12");
    assert_eq!(tables::thousands_signed(-1500), "-1.500");
}
/// A ComboBox separa os itens por ";": um nome com ";" vira dois itens e desencontra a escolha
/// (o modelo escolhido na tela não seria o que treina).
#[test]
fn os_nomes_das_listas_nao_tem_ponto_e_virgula() {
    for task in Task::ALL {
        for model in store::models(task) {
            assert!(!model.label.contains(';'), "{:?}: {}", task, model.label);
        }
    }
    for (_, label) in store::COLUMN_KINDS {
        assert!(!label.contains(';'), "{label}");
    }
    for spec in options::SPECS {
        if let options::Kind::Choice(choices) = spec.kind {
            for (_, label) in choices {
                assert!(!label.contains(';'), "{}: {label}", spec.key);
            }
        }
    }
}

/// O formato da data vai junto com a fonte: o inspect, o treino e o teste leem a coluna igual.
#[test]
fn o_formato_da_data_vai_com_a_fonte() {
    let mut data = DataSource { file: "vendas.csv".into(), ..Default::default() };
    data.date_formats.insert("quando".into(), "aaaammdd".into());
    let job = tables::job(&data);
    assert_eq!(job["source"]["date_formats"]["quando"], "aaaammdd");
    // Um projeto gravado antes do formato abre sem ele.
    let antigo: DataSource = serde_json::from_value(json!({ "file": "a.csv" })).unwrap();
    assert!(antigo.date_formats.is_empty());
}

/// As colunas calculadas e os filtros vão na fonte (o Python aplica), com o nome e o texto da tela.
#[test]
fn colunas_calculadas_e_filtros_vao_com_a_fonte() {
    use store::{DerivedColumn, RowFilter};
    let mut data = DataSource { file: "vendas.csv".into(), ..Default::default() };
    data.derived.push(DerivedColumn { column: "quando".into(), part: "weekday".into(), ..Default::default() });
    data.derived.push(DerivedColumn { name: "por_m2".into(), formula: "preco / area".into(), ..Default::default() });
    data.filters.push(RowFilter { column: "loja".into(), op: "=".into(), value: "teste".into() });
    data.filters.push(RowFilter { column: "preco".into(), op: "empty".into(), value: String::new() });
    assert_eq!(data.derived[0].column_name(), "quando_dia_semana");
    assert_eq!(data.derived[0].text(), "quando_dia_semana: dia da semana de quando");
    assert_eq!(data.derived[1].text(), "por_m2 = preco / area");
    assert_eq!(data.filters[0].text(), "loja = teste");
    assert_eq!(data.filters[1].text(), "preco está vazia");
    let job = tables::job(&data);
    // Sem os campos vazios: o Python lê a parte ou a conta.
    assert_eq!(job["source"]["derived"], json!([{ "column": "quando", "part": "weekday" }, { "name": "por_m2", "formula": "preco / area" }]));
    assert_eq!(job["source"]["filters"][1], json!({ "column": "preco", "op": "empty", "value": "" }));
    // A conferência do filtro.
    assert!(RowFilter { column: "preco".into(), op: ">".into(), value: String::new() }.check().is_err());
    assert!(RowFilter { column: String::new(), op: "=".into(), value: "1".into() }.check().is_err());
    assert!(RowFilter { column: "a".into(), op: "~".into(), value: "1".into() }.check().is_err());
    assert!(RowFilter { column: "a".into(), op: "=".into(), value: String::new() }.check().is_ok());
    // Um projeto gravado antes abre sem eles.
    let antigo: DataSource = serde_json::from_value(json!({ "file": "a.csv" })).unwrap();
    assert!(antigo.derived.is_empty() && antigo.filters.is_empty());
}
