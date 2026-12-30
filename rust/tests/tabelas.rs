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
    // Sem o ID e sem a resposta; o texto livre entra pelas palavras.
    assert_eq!(tables::features(&info, &data), ["idade", "cidade", "obs"]);
    let (ok, text) = tables::summary_of(&info, &data);
    assert!(ok, "{text}");
    assert!(text.starts_with("1.234 linhas, 5 colunas (1 identificador, 1 número, 2 categorias, 1 texto)."), "{text}");
    assert!(text.contains("Prever \"cancelou\" (uma categoria) com 3 colunas."), "{text}");
    assert!(text.contains("\n⚠ A classe \"sim\""), "{text}");
    // Tirar as três colunas: não sobra com o que prever.
    data.ignored = vec!["idade".into(), "cidade".into(), "obs".into()];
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
    data.filters.push(RowFilter { column: "loja".into(), op: "=".into(), value: "teste".into(), ..Default::default() });
    data.filters.push(RowFilter { column: "preco".into(), op: "empty".into(), value: String::new(), ..Default::default() });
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
    let f = |column: &str, op: &str, value: &str| RowFilter { column: column.into(), op: op.into(), value: value.into(), ..Default::default() };
    assert!(f("preco", ">", "").check().is_err());
    assert!(f("", "=", "1").check().is_err());
    assert!(f("a", "~", "1").check().is_err());
    assert!(f("a", "=", "").check().is_ok());
    assert!(f("a", "in", "").check().is_err() && f("a", "not_contains", "x").check().is_ok());
    // Um projeto gravado antes abre sem eles.
    let antigo: DataSource = serde_json::from_value(json!({ "file": "a.csv" })).unwrap();
    assert!(antigo.derived.is_empty() && antigo.filters.is_empty());
    assert!(antigo.joins.is_empty() && !antigo.dedupe);
}

/// Juntar tabelas, as repetidas, o filtro com "e" e os bancos pelo endereço.
#[test]
fn juntar_repetidas_e_bancos() {
    use store::{RowFilter, TableJoin};
    let mut data = DataSource { file: "vendas.csv".into(), dedupe: true, ..Default::default() };
    data.joins.push(TableJoin { path: "C:/dados/clientes.csv".into(), left: "cliente".into(), right: "codigo".into(),
        columns: vec!["cidade".into(), "uf".into()], ..Default::default() });
    data.joins.push(TableJoin { path: "C:/dados/loja.sqlite".into(), table: "lojas".into(), left: "loja".into(), ..Default::default() });
    data.filters.push(RowFilter { column: "loja".into(), op: "=".into(), value: "B".into(), ..Default::default() });
    data.filters.push(RowFilter { column: "valor".into(), op: "<".into(), value: "0".into(), with_previous: true });
    assert_eq!(data.joins[0].text(), "clientes: cliente = codigo (cidade, uf)");
    assert_eq!(data.joins[1].text(), "lojas: loja = loja (todas as colunas)");
    assert_eq!(data.filters[1].text(), "   e valor < 0");
    let job = tables::job(&data);
    assert_eq!(job["source"]["dedupe"], json!(true));
    assert_eq!(job["source"]["joins"][0]["right"], json!("codigo"));
    assert_eq!(job["source"]["joins"][1]["table"], json!("lojas"));
    assert_eq!(job["source"]["filters"][1]["with_previous"], json!(true));
    // Sem o "e", o campo nem vai.
    assert!(job["source"]["filters"][0].get("with_previous").is_none());
    // O arquivo que não existe é recusado; o endereço do banco, não.
    assert!(data.joins[0].check().is_err());
    assert!(TableJoin { path: "postgresql://ana@db/vendas".into(), left: "id".into(), ..Default::default() }.check().is_ok());
    // Os bancos: o DuckDB pela extensão; o PostgreSQL e o MySQL pelo endereço.
    assert_eq!(store::table_format("a.duckdb"), Some("duckdb"));
    assert_eq!(store::table_format("postgresql://ana@db.local:5432/vendas"), Some("postgres"));
    assert_eq!(store::table_format("mariadb://root@localhost/loja"), Some("mysql"));
    assert!(store::is_database("x.duckdb") && !store::is_database("x.csv"));
    let banco = DataSource { file: "postgresql://ana@db.local/vendas".into(), table: "vendas".into(), ..Default::default() };
    assert!(banco.check(store::Task::Tabular).is_ok());
    // A chave da senha: sem a senha do endereço, com a porta padrão.
    assert_eq!(lerdo::keys::db_key("postgresql://ana:x@DB.local/vendas").as_deref(), Some("postgres://ana@db.local:5432/vendas"));
    assert_eq!(lerdo::keys::db_key("mysql://root@127.0.0.1:3307/loja?ssl=1").as_deref(), Some("mysql://root@127.0.0.1:3307/loja"));
    assert_eq!(lerdo::keys::db_key("C:/a.csv"), None);
}

/// A tela escolhe a condição pela posição na lista: os itens do form e os do código têm de ser
/// os mesmos, na mesma ordem.
#[test]
fn as_condicoes_da_tela_sao_as_do_codigo() {
    fn items(node: &serde_json::Value, name: &str) -> Option<Vec<String>> {
        match node {
            serde_json::Value::Object(map) => {
                if map.get("name").and_then(|n| n.as_str()) == Some(name) {
                    return serde_json::from_value(map.get("items")?.clone()).ok();
                }
                map.values().find_map(|v| items(v, name))
            }
            serde_json::Value::Array(list) => list.iter().find_map(|v| items(v, name)),
            _ => None,
        }
    }
    let form: serde_json::Value = serde_json::from_str(include_str!("../../forms/fratabela.json")).unwrap();
    let ops: Vec<String> = store::FILTER_OPS.iter().map(|(_, text)| text.to_string()).collect();
    assert_eq!(items(&form, "cbFiltroCondicao"), Some(ops));
    assert_eq!(items(&form, "cbCalcParte").map(|l| l.len()), Some(store::DATE_PARTS.len()));
}

#[test]
fn ponto_de_corte_e_pesos_das_classes() {
    assert_eq!(tables::threshold_cut(0.3).unwrap(), json!({ "threshold": 0.3 }));
    assert_eq!(tables::threshold_cut(0.12345).unwrap(), json!({ "threshold": 0.123 }));
    for bad in [0.0, 1.0, -0.2, f64::NAN] {
        assert!(tables::threshold_cut(bad).is_err());
    }
    let cw = json!({ "labels": ["a", "b", "c d"], "values": [1.0, 1.5, 3.0], "best": [1.0, 0.7, 2.0],
                     "f1": 0.71, "base_f1": 0.64, "best_f1": 0.74 });
    assert_eq!(tables::weights_text(&cw, "values"), "a = 1; b = 1,5; c d = 3");
    assert_eq!(tables::weights_text(&cw, "best"), "a = 1; b = 0,7; c d = 2");
    let hint = tables::weights_hint(&cw);
    assert!(hint.contains("71%") && hint.contains("sem pesos, 64%") && hint.contains("74%"), "{hint}");
    let labels: Vec<String> = ["a", "b", "c d"].map(String::from).to_vec();
    // O que a tela escreve volta igual; a vírgula decimal e as classes que faltam.
    assert_eq!(tables::weights_cut("a = 1; b = 1,5; c d = 3", &labels).unwrap(), json!({ "weights": { "a": 1.0, "b": 1.5, "c d": 3.0 } }));
    assert_eq!(tables::weights_cut(" c d: 2 ", &labels).unwrap(), json!({ "weights": { "c d": 2.0 } }));
    for (bad, msg) in [("x = 2", "não tem a classe"), ("a = dois", "não é um número"), ("a = 0", "maior que zero"), ("a", "classe = número"), ("", "classe = número")] {
        let err = tables::weights_cut(bad, &labels).unwrap_err();
        assert!(err.contains(msg), "{bad}: {err}");
    }
}
