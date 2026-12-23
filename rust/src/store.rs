//! Os projetos de treino no disco: um `project.json` por pasta, em
//! `%USERPROFILE%\.lerdo\projects\<id>` (`LERDO_HOME` troca a pasta base). Na pasta do
//! projeto ficam também os treinos (`runs\`) e o ONNX final (`onnx\`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// A pasta de dados do app (projetos, Python, ambiente).
///
/// Fora do `AppData` de propósito, como o Aylis faz com o `%USERPROFILE%\.aylis`: um app aberto
/// por um pacote MSIX (o Claude Desktop, a IDE aberta pelo MCP) grava o `AppData` numa cópia
/// privada do pacote, e os GB do ambiente Python ficariam lá, invisíveis para o app aberto
/// normalmente.
pub fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LERDO_HOME") {
        return PathBuf::from(dir);
    }
    home().join(".lerdo")
}

/// A pasta dos pesos base (os pré-treinados de onde o treino parte), se existir: a `models/base`
/// ao lado do executável (quem quiser deixar os arquivos prontos; a release não traz) ou a do
/// repositório (o app compilado pela IDE). O modelo que não estiver lá é baixado (`weights.py`).
pub fn base_models_dir() -> Option<PathBuf> {
    let beside_exe = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("models").join("base")));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(|root| root.join("models").join("base"));
    beside_exe.into_iter().chain(repo).find(|dir| dir.is_dir())
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Ao abrir o app nada está treinando: um treino ainda marcado `running` foi cortado (o app
/// fechou ou caiu no meio) e passa a `stopped`.
pub fn close_interrupted_runs() {
    for mut project in list() {
        if let Some(run) = project.last_run.as_mut().filter(|r| r.status == "running") {
            run.status = "stopped".into();
            let _ = project.save();
        }
    }
}

/// Os projetos de antes das cópias prontas passam a ter as cópias no lugar da variação padrão.
pub fn convert_old_projects() {
    for mut project in list() {
        if project.convert_default_augment() {
            let _ = project.save();
        }
    }
}

/// O app se chamava PaddLearn e guardava tudo em `.paddlearn`. Na primeira abertura com o nome
/// novo, a pasta muda de nome (o ambiente Python, de alguns GB, vai junto, sem baixar de novo)
/// e os caminhos gravados nos projetos acompanham.
pub fn migrate_old_home() -> Result<(), String> {
    if std::env::var_os("LERDO_HOME").is_some() {
        return Ok(());
    }
    let (old, new) = (home().join(".paddlearn"), app_dir());
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    std::fs::rename(&old, &new)
        .map_err(|e| format!("Não foi possível mudar {} para {}: {e}", old.display(), new.display()))?;
    let (old_text, new_text) = (old.display().to_string(), new.display().to_string());
    for mut project in list() {
        let Some(run) = project.last_run.as_mut() else { continue };
        if run.onnx.starts_with(&old_text) {
            run.onnx = run.onnx.replacen(&old_text, &new_text, 1);
            project.save()?;
        }
    }
    Ok(())
}

pub fn projects_dir() -> PathBuf {
    app_dir().join("projects")
}

/// Segundos desde 1970 (a data de criação e de cada treino).
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// "agora", "há 5 min", "há 3 h", "há 2 dias": sem fuso horário nem calendário.
pub fn ago(secs: u64) -> String {
    let d = now().saturating_sub(secs);
    match d {
        0..60 => "agora".into(),
        60..3600 => format!("há {} min", d / 60),
        3600..86_400 => format!("há {} h", d / 3600),
        _ => format!("há {} dias", d / 86_400),
    }
}

/// "23,4 ms" (com uma casa abaixo de 100 ms).
pub fn ms_text(ms: f64) -> String {
    decimal(ms, if ms < 100.0 { 1 } else { 0 }) + " ms"
}

/// "1 cópia", "3 cópias".
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Número com vírgula decimal, como se lê no Brasil.
pub fn decimal(value: f64, places: usize) -> String {
    format!("{value:.places$}").replace('.', ",")
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    #[default]
    Classification,
    Detection,
    #[serde(rename = "multilabel")]
    MultiLabel,
    Segmentation,
    Keypoints,
    Anomaly,
    Similarity,
    /// A sequência dos pontos do corpo nos vídeos vira uma classe de movimento.
    Motion,
    /// Uma tabela (CSV, Excel, Parquet ou SQLite): prever o valor de uma coluna.
    Tabular,
    /// Uma série no tempo (a data e o valor de uma tabela): prever os próximos valores.
    Forecast,
    /// Uma tabela sem resposta: os grupos que existem e as linhas fora do normal.
    Patterns,
}

/// De onde vêm os dados de cada tarefa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DataKind {
    /// Uma pasta com uma subpasta por categoria (classificação, anomalia, semelhança).
    Folders,
    /// A pasta das imagens e as anotações em YOLO ou COCO (detecção, segmentação, pontos-chave).
    Annotated,
    /// A pasta das imagens e um CSV com os rótulos de cada uma (vários rótulos).
    Csv,
    /// Uma pasta de vídeos e os trechos marcados em cada um (o movimento).
    Videos,
    /// Um arquivo de tabela (CSV, Excel, Parquet) ou um banco SQLite (a tabela ou a consulta).
    Table,
}

impl Task {
    /// As tarefas de imagem e de vídeo (as opções e as abas delas não servem às tabelas).
    pub const IMAGES: [Task; 8] = [
        Task::Classification,
        Task::MultiLabel,
        Task::Detection,
        Task::Segmentation,
        Task::Keypoints,
        Task::Anomaly,
        Task::Similarity,
        Task::Motion,
    ];

    /// Na ordem da tela (Novo projeto).
    pub const ALL: [Task; 11] = [
        Task::Classification,
        Task::MultiLabel,
        Task::Detection,
        Task::Segmentation,
        Task::Keypoints,
        Task::Anomaly,
        Task::Similarity,
        Task::Motion,
        Task::Tabular,
        Task::Forecast,
        Task::Patterns,
    ];

    /// Os dados são uma tabela (a aba Dados no lugar da Galeria).
    pub fn table(self) -> bool {
        self.data() == DataKind::Table
    }

    pub fn label(self) -> &'static str {
        match self {
            Task::Classification => "Classificação",
            Task::MultiLabel => "Vários rótulos",
            Task::Detection => "Detecção",
            Task::Segmentation => "Segmentação",
            Task::Keypoints => "Pontos-chave",
            Task::Anomaly => "Anomalia",
            Task::Similarity => "Semelhança",
            Task::Motion => "Movimento",
            Task::Tabular => "Tabela",
            Task::Forecast => "Série no tempo",
            Task::Patterns => "Padrões",
        }
    }

    /// O que a tarefa faz, numa linha (o Novo projeto e o MCP).
    pub fn describe(self) -> &'static str {
        match self {
            Task::Classification => "Uma categoria por imagem (gato ou cachorro).",
            Task::MultiLabel => "Vários rótulos por imagem (tem gato e tem cachorro), de um CSV.",
            Task::Detection => "Retângulos em volta de cada objeto.",
            Task::Segmentation => "O contorno (a máscara) de cada objeto.",
            Task::Keypoints => "Pontos de cada objeto (as juntas de uma pessoa, os cantos de uma peça).",
            Task::Anomaly => "Treina só com peças boas e aponta o que foge do normal.",
            Task::Similarity => "Imagens parecidas ficam perto: \"essa parece com quais?\".",
            Task::Motion => "O movimento de uma pessoa nos vídeos (pegar, cair, acenar), pelos pontos do corpo.",
            Task::Tabular => "O valor de uma coluna de uma tabela (CSV, Excel, Parquet ou SQLite): o cliente que vai cancelar, o preço.",
            Task::Forecast => "Os próximos valores de uma série no tempo (uma data e um valor): as vendas da semana que vem.",
            Task::Patterns => "Os grupos de uma tabela sem resposta e as linhas fora do normal: os tipos de cliente, a compra suspeita.",
        }
    }

    /// O nome da tarefa no job do worker Python.
    pub fn key(self) -> &'static str {
        match self {
            Task::Classification => "classification",
            Task::MultiLabel => "multilabel",
            Task::Detection => "detection",
            Task::Segmentation => "segmentation",
            Task::Keypoints => "keypoints",
            Task::Anomaly => "anomaly",
            Task::Similarity => "similarity",
            Task::Motion => "motion",
            Task::Tabular => "tabular",
            Task::Forecast => "forecast",
            Task::Patterns => "patterns",
        }
    }

    /// A tarefa pelo nome do job (`classification`) ou da tela (`Classificação`).
    pub fn parse(text: &str) -> Option<Task> {
        let text = text.trim();
        Task::ALL.into_iter().find(|t| t.key().eq_ignore_ascii_case(text) || t.label().eq_ignore_ascii_case(text))
    }

    pub fn data(self) -> DataKind {
        match self {
            Task::Classification | Task::Anomaly | Task::Similarity => DataKind::Folders,
            Task::Detection | Task::Segmentation | Task::Keypoints => DataKind::Annotated,
            Task::MultiLabel => DataKind::Csv,
            Task::Motion => DataKind::Videos,
            Task::Tabular | Task::Forecast | Task::Patterns => DataKind::Table,
        }
    }

    /// O modelo acha objetos com caixas (o RF-DETR).
    pub fn boxes(self) -> bool {
        self.data() == DataKind::Annotated
    }

    /// O treino é o do timm (as opções de classificação valem).
    pub fn timm(self) -> bool {
        matches!(self, Task::Classification | Task::MultiLabel | Task::Similarity)
    }

    /// O texto da pasta base e a dica embaixo dela, para as tarefas de uma pasta por categoria.
    pub fn folder_texts(self) -> (&'static str, &'static str) {
        match self {
            Task::Anomaly => (
                "Pasta base: as peças boas numa subpasta \"boa\" (ou normal, ok, good)",
                "O modelo aprende só com as boas. Outras subpastas (com defeitos), se houver, servem só para \
                 medir o acerto e escolher o limiar: não precisa de nenhuma para treinar.",
            ),
            Task::Motion => (
                "Pasta dos vídeos: os vídeos com os movimentos (mp4, mkv, mov, avi, webm)",
                "Os trechos de cada movimento são marcados na aba Trechos (o começo, o fim e a classe) e ficam \
                 no trechos.json da pasta. O tempo fora dos trechos, nos vídeos revistos, vira \"nada\".",
            ),
            Task::Similarity => (
                "Pasta base: uma subpasta por item (produto, pessoa, peça), com as fotos dele",
                "Fotos do mesmo item ficam perto. Depois do treino, itens novos entram só pondo as fotos \
                 no índice, sem treinar de novo. Com train\\ e val\\, essa divisão é usada.",
            ),
            _ => (
                "Pasta base: uma subpasta por categoria, com as imagens dentro",
                "Se a pasta tiver train\\ e val\\ (ou valid\\), essa divisão é usada; senão, 20% das imagens \
                 de cada categoria ficam para a validação.",
            ),
        }
    }

    /// O texto e o exemplo do campo das anotações (o CSV dos rótulos, o .json do COCO ou os .txt do YOLO).
    pub fn annotation_texts(self, coco: bool) -> (&'static str, &'static str) {
        if self.data() == DataKind::Csv {
            return ("Arquivo CSV: arquivo,rotulos (os rótulos separados por ; ou |)", "C:\\dados\\rotulos.csv");
        }
        if !coco {
            return ("Pasta dos .txt (vazio: junto das imagens ou na pasta labels ao lado)", "Opcional");
        }
        let label = match self {
            Task::Segmentation => "Arquivo COCO (.json) com os contornos (segmentation)",
            Task::Keypoints => "Arquivo COCO (.json) com os pontos (keypoints)",
            _ => "Arquivo COCO (.json) com os retângulos",
        };
        (label, "C:\\dados\\anotacoes.json")
    }
}

/// O formato dos retângulos na detecção.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum AnnFormat {
    #[default]
    Yolo,
    Coco,
}

/// De onde vêm os dados (veja [`DataKind`]): numa pasta de categorias só `dir`; com anotações,
/// o resto; com CSV, `images` e `annotations` (o CSV).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct DataSource {
    /// Classificação, anomalia e semelhança: a pasta com uma subpasta por categoria.
    pub dir: String,
    pub format: AnnFormat,
    /// Detecção, segmentação, pontos-chave e vários rótulos: a pasta das imagens.
    pub images: String,
    /// YOLO: a pasta dos `.txt` (vazio: procura junto das imagens ou em `labels`).
    pub labels: String,
    /// COCO: o arquivo `.json`. Vários rótulos: o CSV (`arquivo,rotulos`).
    pub annotations: String,
    /// YOLO: o arquivo com os nomes das classes (vazio: procura sozinho).
    pub classes: String,
    /// YOLO: só as imagens com `.txt` entram no treino (as outras ainda não foram vistas na aba
    /// Anotar). Desligado, uma imagem sem `.txt` conta como "sem objetos".
    pub skip_unseen: bool,
    /// Tabelas: o arquivo (`.csv`, `.xlsx`, `.parquet`, `.sqlite`/`.db`).
    pub file: String,
    /// Tabelas: a aba do Excel ou a tabela (ou visão) do SQLite (vazio: a primeira ou a única).
    pub table: String,
    /// Tabelas no SQLite: a consulta (`SELECT ... JOIN ...`) no lugar da tabela.
    pub query: String,
    /// Tabelas: a coluna a prever (vazio: a sugerida pelo `inspect`).
    pub target: String,
    /// Tabelas: o tipo trocado de cada coluna (`number`, `category`, `date`, `text`, `id`); as que
    /// não estão aqui ficam com o tipo descoberto.
    pub kinds: std::collections::BTreeMap<String, String>,
    /// Tabelas: as colunas tiradas do treino.
    pub ignored: Vec<String>,
    /// Tabelas: o formato de cada coluna de data que não se descobre sozinho (`dd/mm/aaaa`,
    /// `aaaammdd`; o `tabdata.strftime_format` explica as partes).
    pub date_formats: std::collections::BTreeMap<String, String>,
    /// Série no tempo: a coluna da data (vazio: a primeira coluna de data). O valor é o `target`.
    pub date_column: String,
    /// Série no tempo: a coluna que separa as séries (uma por loja, por máquina; vazio: uma série só).
    pub series_column: String,
    /// Tabelas: as colunas calculadas (as partes de uma data, uma conta), no fim da tabela.
    pub derived: Vec<DerivedColumn>,
    /// Tabelas: os filtros que tiram linhas do treino (uma linha sai se algum a pegar; um filtro
    /// com `with_previous` se junta ao de cima com "e").
    pub filters: Vec<RowFilter>,
    /// Tabelas: as outras tabelas juntadas pela chave (como o PROCV), antes das contas e dos filtros.
    pub joins: Vec<TableJoin>,
    /// Tabelas: tirar do treino as linhas repetidas (iguais em todas as colunas).
    pub dedupe: bool,
}

/// Uma tabela juntada: o arquivo ou o banco (`path`, com a aba, a tabela ou a consulta em `table`),
/// a chave daqui (`left`), a de lá (`right`; vazio: o mesmo nome) e as colunas trazidas (vazio: todas).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct TableJoin {
    pub path: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub table: String,
    pub left: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub right: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<String>,
}

impl TableJoin {
    /// O nome curto da tabela juntada (o mesmo do `tabdata.join_label`).
    pub fn label(&self) -> String {
        let table = self.table.trim();
        let first = table.split_whitespace().next().unwrap_or_default();
        if !table.is_empty() && !first.eq_ignore_ascii_case("select") && !first.eq_ignore_ascii_case("with") {
            return table.to_string();
        }
        if is_server(&self.path) {
            return self.path.rsplit('/').next().unwrap_or("banco").to_string();
        }
        Path::new(&self.path).file_stem().and_then(|s| s.to_str()).unwrap_or("tabela").to_string()
    }

    /// Como a tela mostra: "clientes: cliente = codigo (cidade, uf)".
    pub fn text(&self) -> String {
        let right = if self.right.trim().is_empty() { self.left.as_str() } else { self.right.as_str() };
        let columns = if self.columns.is_empty() { "todas as colunas".to_string() } else { self.columns.join(", ") };
        format!("{}: {} = {} ({columns})", self.label(), self.left, right)
    }

    /// A junção como o `tabdata.apply_joins` lê (a senha do banco entra na hora, sem ficar no projeto).
    pub fn source(&self) -> serde_json::Value {
        let mut data = DataSource { file: self.path.clone(), ..Default::default() };
        data.set_table_or_query(&self.table);
        let mut v = serde_json::json!({
            "path": self.path,
            "sheet": data.table,
            "table": data.table,
            "query": data.query,
            "left": self.left,
            "right": self.right,
            "columns": self.columns,
        });
        if let Some(password) = crate::keys::db_password(&self.path) {
            v["password"] = password.into();
        }
        v
    }

    /// Confere antes de gravar.
    pub fn check(&self) -> Result<(), String> {
        if self.path.trim().is_empty() {
            return Err("Escolha o arquivo (ou escreva o endereço do banco) da tabela a juntar.".into());
        }
        if !is_server(&self.path) {
            if !Path::new(&self.path).is_file() {
                return Err(format!("O arquivo não existe: {}", self.path));
            }
            if table_format(&self.path).is_none() {
                return Err("A tabela a juntar tem que ser CSV, Excel, Parquet, SQLite ou DuckDB.".into());
            }
        }
        if self.left.trim().is_empty() {
            return Err("Escolha a coluna da chave (a que as duas tabelas têm em comum).".into());
        }
        Ok(())
    }
}

/// Um endereço de servidor de banco (`postgresql://`, `mysql://`) no lugar do arquivo.
pub fn is_server(path: &str) -> bool {
    server_kind(path).is_some()
}

/// `postgres` ou `mysql` pelo começo do endereço (o mesmo do `tabdata.server_kind`).
pub fn server_kind(path: &str) -> Option<&'static str> {
    let (scheme, _) = path.trim().split_once("://")?;
    let scheme = scheme.split('+').next().unwrap_or_default().to_ascii_lowercase();
    match scheme.as_str() {
        "postgresql" | "postgres" => Some("postgres"),
        "mysql" | "mariadb" => Some("mysql"),
        _ => None,
    }
}

/// Uma coluna calculada: uma parte da data de `column` (`part`) ou uma conta (`formula`).
/// O `tabdata.add_derived` calcula; o nome vazio vira `<coluna>_<parte>`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct DerivedColumn {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub column: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub part: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub formula: String,
}

/// As partes de uma data: o nome no projeto, o fim do nome da coluna e o texto da tela.
pub const DATE_PARTS: &[(&str, &str, &str)] = &[
    ("year", "ano", "Ano"),
    ("quarter", "trimestre", "Trimestre"),
    ("month", "mes", "Mês"),
    ("week", "semana", "Semana do ano"),
    ("day", "dia", "Dia"),
    ("weekday", "dia_semana", "Dia da semana"),
    ("weekend", "fim_de_semana", "Fim de semana (sim ou não)"),
    ("hour", "hora", "Hora"),
];

impl DerivedColumn {
    /// O nome da coluna nova (o mesmo do `tabdata.derived_name`).
    pub fn column_name(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.trim().to_string();
        }
        if !self.part.is_empty() {
            let end = DATE_PARTS.iter().find(|(p, _, _)| *p == self.part).map_or(self.part.as_str(), |(_, e, _)| e);
            return format!("{}_{end}", self.column);
        }
        self.formula.trim().to_string()
    }

    /// Como a tela mostra: "quando_mes: o mês de quando" ou "dias = fim - inicio".
    pub fn text(&self) -> String {
        if self.part.is_empty() {
            return format!("{} = {}", self.column_name(), self.formula.trim());
        }
        let part = DATE_PARTS.iter().find(|(p, _, _)| *p == self.part).map_or(self.part.as_str(), |(_, _, l)| l);
        format!("{}: {} de {}", self.column_name(), part.to_lowercase(), self.column)
    }
}

/// Um filtro: tira as linhas em que `column` `op` `value`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct RowFilter {
    pub column: String,
    pub op: String,
    pub value: String,
    /// Junto com o filtro de cima ("e"): a linha sai só se casar com os dois.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub with_previous: bool,
}

/// As condições dos filtros: a do projeto (a do `tabdata.FILTER_OPS`) e o texto da tela.
pub const FILTER_OPS: &[(&str, &str)] = &[
    ("=", "="),
    ("!=", "≠"),
    ("<", "<"),
    ("<=", "≤"),
    (">", ">"),
    (">=", "≥"),
    ("contains", "contém"),
    ("not_contains", "não contém"),
    ("in", "é um de (a; b; c)"),
    ("empty", "está vazia"),
];

impl RowFilter {
    /// Como a tela mostra: "loja = teste", "preco está vazia", "  e valor < 0".
    pub fn text(&self) -> String {
        let op = FILTER_OPS.iter().find(|(o, _)| *o == self.op).map_or(self.op.as_str(), |(_, l)| l);
        let op = if self.op == "in" { "é um de" } else { op };
        let and = if self.with_previous { "   e " } else { "" };
        if self.op == "empty" {
            return format!("{and}{} {op}", self.column);
        }
        let value = if self.value.is_empty() { "(vazio)" } else { self.value.as_str() };
        format!("{and}{} {op} {value}", self.column)
    }

    /// Confere antes de gravar: a coluna, a condição e o valor que ela pede.
    pub fn check(&self) -> Result<(), String> {
        if self.column.trim().is_empty() {
            return Err("Escolha a coluna do filtro.".into());
        }
        if !FILTER_OPS.iter().any(|(o, _)| *o == self.op) {
            return Err(format!("Não conheço a condição \"{}\".", self.op));
        }
        if matches!(self.op.as_str(), "<" | "<=" | ">" | ">=" | "contains" | "not_contains" | "in") && self.value.trim().is_empty() {
            return Err("Escreva o valor do filtro.".into());
        }
        Ok(())
    }
}

/// Os tipos de coluna de uma tabela (os do `tabdata.py`), com o texto da tela.
pub const COLUMN_KINDS: &[(&str, &str)] = &[
    ("number", "Número"),
    ("category", "Categoria"),
    ("date", "Data"),
    ("text", "Texto livre (as palavras)"),
    ("id", "Identificador (fora do treino)"),
];

/// O formato de um arquivo de tabela pela extensão, ou o servidor pelo endereço (`None`: não é tabela).
pub fn table_format(path: &str) -> Option<&'static str> {
    if let Some(server) = server_kind(path) {
        return Some(server);
    }
    let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "csv" | "tsv" | "txt" => "csv",
        "xlsx" | "xlsm" => "excel",
        "parquet" | "pq" => "parquet",
        "sqlite" | "sqlite3" | "db" => "sqlite",
        "duckdb" | "ddb" => "duckdb",
        _ => return None,
    })
}

/// Um banco (com tabelas e consultas): SQLite, DuckDB, PostgreSQL ou MySQL.
pub fn is_database(path: &str) -> bool {
    matches!(table_format(path), Some("sqlite" | "duckdb" | "postgres" | "mysql"))
}

impl DataSource {
    /// Confere os caminhos que a tarefa pede (o resto fica como está).
    pub fn check(&self, task: Task) -> Result<(), String> {
        let dir = |p: &str| std::path::Path::new(p).is_dir();
        let file = |p: &str| std::path::Path::new(p).is_file();
        match task.data() {
            DataKind::Folders => {
                if !dir(&self.dir) {
                    return Err(format!("A pasta base não existe: {}", self.dir));
                }
            }
            DataKind::Csv => {
                if !dir(&self.images) {
                    return Err(format!("A pasta das imagens não existe: {}", self.images));
                }
                if !file(&self.annotations) {
                    return Err("Escolha o arquivo CSV com os rótulos de cada imagem.".into());
                }
            }
            DataKind::Annotated => {
                if !dir(&self.images) {
                    return Err(format!("A pasta das imagens não existe: {}", self.images));
                }
                match self.format {
                    AnnFormat::Coco if !file(&self.annotations) => return Err("Escolha o arquivo COCO (.json).".into()),
                    AnnFormat::Yolo if !self.labels.is_empty() && !dir(&self.labels) => {
                        return Err(format!("A pasta dos labels não existe: {}", self.labels));
                    }
                    AnnFormat::Yolo if !self.classes.is_empty() && !file(&self.classes) => {
                        return Err(format!("O arquivo dos nomes das classes não existe: {}", self.classes));
                    }
                    _ => {}
                }
            }
            DataKind::Videos => {
                if !dir(&self.dir) {
                    return Err(format!("A pasta dos vídeos não existe: {}", self.dir));
                }
            }
            DataKind::Table => {
                if !is_server(&self.file) && !file(&self.file) {
                    return Err(if self.file.trim().is_empty() {
                        "Escolha o arquivo da tabela (CSV, Excel, Parquet, SQLite ou DuckDB) ou escreva o endereço do banco.".into()
                    } else {
                        format!("O arquivo da tabela não existe: {}", self.file)
                    });
                }
                if table_format(&self.file).is_none() {
                    return Err("O Lerdo lê tabelas em CSV, Excel (.xlsx), Parquet, SQLite (.sqlite, .db), DuckDB (.duckdb) \
                                ou de um PostgreSQL ou MySQL (postgresql://usuario@servidor:5432/banco)."
                        .into());
                }
                if !self.query.trim().is_empty() && !is_database(&self.file) {
                    return Err("A consulta só vale num banco (SQLite, DuckDB, PostgreSQL ou MySQL).".into());
                }
            }
        }
        Ok(())
    }

    /// Tabelas: a origem como o `tabdata.py` lê (`job["source"]`).
    pub fn table_source(&self) -> serde_json::Value {
        let mut v = serde_json::json!({
            "path": self.file,
            "sheet": self.table,
            "table": self.table,
            "query": self.query.trim(),
            "date_formats": self.date_formats,
            "derived": self.derived,
            "filters": self.filters,
            "joins": self.joins.iter().map(TableJoin::source).collect::<Vec<_>>(),
            "dedupe": self.dedupe,
        });
        // A senha do banco vem das chaves deste computador, na hora (não fica no projeto).
        if let Some(password) = crate::keys::db_password(&self.file) {
            v["password"] = password.into();
        }
        v
    }

    /// Tabelas: o campo único da tela (a aba, a tabela ou a consulta) nos dois campos gravados.
    pub fn set_table_or_query(&mut self, text: &str) {
        let text = text.trim();
        let first = text.split_whitespace().next().unwrap_or_default();
        let query = first.eq_ignore_ascii_case("select") || first.eq_ignore_ascii_case("with");
        (self.table, self.query) = if query { (String::new(), text.to_string()) } else { (text.to_string(), String::new()) };
    }

    /// Tabelas: o que o campo único da tela mostra (a consulta, se houver; senão a tabela).
    pub fn table_or_query(&self) -> &str {
        if self.query.trim().is_empty() { &self.table } else { &self.query }
    }

    /// Tabelas: o texto da origem ("dados.sqlite · clientes" ou "· consulta").
    pub fn table_text(&self) -> String {
        let name = Path::new(&self.file).file_name().map_or(self.file.clone(), |n| n.to_string_lossy().into_owned());
        if !self.query.trim().is_empty() {
            format!("{name} · consulta")
        } else if !self.table.trim().is_empty() {
            format!("{name} · {}", self.table.trim())
        } else {
            name
        }
    }

    /// Os dados como o worker Python lê (`job["data"]`).
    /// A pasta das imagens (a base, nas tarefas de uma pasta por categoria).
    pub fn folder(&self, task: Task) -> &str {
        match task.data() {
            DataKind::Folders | DataKind::Videos => &self.dir,
            DataKind::Table => &self.file,
            DataKind::Annotated | DataKind::Csv => &self.images,
        }
    }

    pub fn job(&self, task: Task) -> serde_json::Value {
        use serde_json::json;
        match task.data() {
            DataKind::Folders => json!({ "dir": self.dir, "val_fraction": 0.2 }),
            DataKind::Csv => json!({ "images": self.images, "labels_csv": self.annotations, "val_fraction": 0.2 }),
            DataKind::Annotated => match self.format {
                AnnFormat::Yolo => json!({
                    "format": "yolo", "images": self.images, "labels": self.labels, "classes": self.classes, "val_fraction": 0.2,
                    "skip_unseen": self.skip_unseen,
                }),
                AnnFormat::Coco => json!({ "format": "coco", "images": self.images, "annotations": self.annotations, "val_fraction": 0.2 }),
            },
            DataKind::Videos => json!({ "dir": self.dir, "segments": self.segments_path() }),
            DataKind::Table => json!({
                "source": self.table_source(),
                "target": self.target,
                "kinds": self.kinds,
                "ignored": self.ignored,
                // A série no tempo (`forecast.py`): a data, o valor (o mesmo `target`) e a série.
                "date_column": self.date_column,
                "value_column": self.target,
                "series_column": self.series_column,
            }),
        }
    }

    /// Movimento: o arquivo dos trechos (`annotations`; vazio: `trechos.json` na pasta dos vídeos).
    pub fn segments_path(&self) -> PathBuf {
        if self.annotations.trim().is_empty() {
            Path::new(&self.dir).join("trechos.json")
        } else {
            PathBuf::from(&self.annotations)
        }
    }
}

/// Um modelo que dá para escolher na tela.
pub struct ModelChoice {
    /// O nome no timm (classificação) ou o tamanho do RF-DETR (detecção).
    pub key: &'static str,
    pub label: &'static str,
}

/// Classificação: modelos do timm com pesos pré-treinados (veja a licença de cada um no README).
pub const CLASSIFICATION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "mobilenetv4_conv_small.e2400_r224_in1k", label: "MobileNetV4 Small (rápido)" },
    ModelChoice { key: "efficientnet_b0.ra_in1k", label: "EfficientNet-B0 (equilibrado)" },
    ModelChoice { key: "convnext_tiny.in12k_ft_in1k", label: "ConvNeXt Tiny (mais preciso)" },
];

/// Detecção: só os tamanhos do RF-DETR com licença Apache 2.0.
pub const DETECTION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "nano", label: "RF-DETR Nano (rápido)" },
    ModelChoice { key: "small", label: "RF-DETR Small" },
    ModelChoice { key: "medium", label: "RF-DETR Medium (equilibrado)" },
    ModelChoice { key: "large", label: "RF-DETR Large (mais preciso)" },
];

/// Segmentação: o RF-DETR-Seg (todos os tamanhos Apache 2.0).
pub const SEGMENTATION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "nano", label: "RF-DETR-Seg Nano (rápido)" },
    ModelChoice { key: "small", label: "RF-DETR-Seg Small" },
    ModelChoice { key: "medium", label: "RF-DETR-Seg Medium (equilibrado)" },
    ModelChoice { key: "large", label: "RF-DETR-Seg Large (mais preciso)" },
    ModelChoice { key: "xlarge", label: "RF-DETR-Seg XLarge (pesado)" },
    ModelChoice { key: "2xlarge", label: "RF-DETR-Seg 2XLarge (o mais pesado)" },
];

/// Pontos-chave: o RF-DETR Keypoint (prévia, Apache 2.0).
pub const KEYPOINT_MODELS: &[ModelChoice] = &[ModelChoice { key: "preview", label: "RF-DETR Keypoint (prévia)" }];

/// Movimento: a rede sobre a sequência dos pontos do corpo (`motion.py`).
pub const MOTION_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "tcn", label: "Esqueleto (rede temporal, rápida)" },
];

/// Anomalia: a rede que descreve as imagens no PatchCore (`anomaly.py`).
pub const ANOMALY_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "wide_resnet50_2.tv_in1k", label: "Wide ResNet-50 (o do artigo: mais preciso, mais pesado)" },
    ModelChoice { key: "efficientnet_b0.ra_in1k", label: "EfficientNet-B0 (leve e rápido)" },
    ModelChoice { key: "mobilenetv4_conv_small.e2400_r224_in1k", label: "MobileNetV4 Small (o mais leve)" },
];

/// Tabela: as árvores (na CPU, em segundos), a rede do PyTorch e o Automático (`tabular.py`).
pub const TABULAR_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "lightgbm", label: "LightGBM (rápido, o melhor na maioria das tabelas)" },
    // Sem ";" nos nomes: a ComboBox separa os itens por ele.
    ModelChoice { key: "xgboost", label: "XGBoost (a outra árvore, às vezes ganha)" },
    ModelChoice { key: "mlp", label: "Rede neural (PyTorch, usa a GPU, para tabelas grandes)" },
    ModelChoice { key: "auto", label: "Automático (treina os três e fica com o melhor)" },
];

/// Série no tempo: o LightGBM com os atrasos, o Chronos-Bolt sem treinar, a régua e o Automático
/// (`forecast.py`).
pub const FORECAST_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "lightgbm", label: "LightGBM (aprende com a série, rápido)" },
    ModelChoice { key: "chronos", label: "Chronos-Bolt (já vem treinado, prevê sem treinar)" },
    ModelChoice { key: "naive", label: "Ingênuo sazonal (repete o último ciclo, a régua)" },
    ModelChoice { key: "auto", label: "Automático (testa os três e fica com o melhor)" },
];

/// Padrões: o modelo dos grupos (`patterns.py`); o das linhas estranhas fica no Avançado.
pub const PATTERN_MODELS: &[ModelChoice] = &[
    ModelChoice { key: "kmeans", label: "k-means (grupos redondos, rápido)" },
    ModelChoice { key: "gmm", label: "Mistura gaussiana (grupos de formas e tamanhos diferentes)" },
];

pub fn models(task: Task) -> &'static [ModelChoice] {
    match task {
        Task::Patterns => PATTERN_MODELS,
        Task::Tabular => TABULAR_MODELS,
        Task::Forecast => FORECAST_MODELS,
        Task::Classification | Task::MultiLabel | Task::Similarity => CLASSIFICATION_MODELS,
        Task::Detection => DETECTION_MODELS,
        Task::Segmentation => SEGMENTATION_MODELS,
        Task::Keypoints => KEYPOINT_MODELS,
        Task::Anomaly => ANOMALY_MODELS,
        Task::Motion => MOTION_MODELS,
    }
}

/// Os dispositivos da tela, na ordem do ComboBox.
pub const DEVICES: &[&str] = &["auto", "gpu", "cpu"];

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct TrainSettings {
    pub model: String,
    pub epochs: u32,
    pub batch_size: u32,
    pub lr: f64,
    /// `auto`, `gpu` ou `cpu`.
    pub device: String,
    /// O desempenho automático: o lote, os processos e onde as imagens ficam saem do que a
    /// máquina tem livre (`trainer/lerdo_trainer/perf.py`). Desligado, valem os campos abaixo.
    pub auto: bool,
    /// Os processos que leem as imagens (0: automático).
    pub workers: u32,
    /// Onde as imagens ficam no treino de classificação: `auto`, `gpu`, `ram` ou `disk`.
    pub cache: String,
    /// O lado da imagem no modelo, em pixels (0: o do modelo; veja [`IMAGE_SIZES`]).
    pub image_size: u32,
    /// Para depois de tantas épocas sem melhora (0: não para).
    pub patience: u32,
    /// Valida a cada tantas épocas.
    pub validate_every: u32,
    /// Os cálculos em 32 bits, e não em 16.
    pub full_precision: bool,
    /// Detecção: os lotes somados antes de cada ajuste.
    pub accumulate: u32,
    /// Detecção: menos memória da GPU, mais lento.
    pub save_memory: bool,
    /// Só nos projetos de antes das cópias prontas: a antiga variação padrão do treino, que o
    /// [`Project::convert_default_augment`] troca por cópias (faltando no arquivo, estava ligada).
    pub default_augment: bool,
    /// As opções da aba Avançado (veja `options.rs`: o nome, a dica e a faixa de cada uma).
    #[serde(flatten)]
    pub advanced: Advanced,
}

/// As opções da aba Avançado. Cada tarefa usa as suas (`options::SPECS`); o padrão de cada uma
/// é o de [`Advanced::defaults`], e a tela mostra o padrão ao lado do nome.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Advanced {
    /// O grupo que fica inteiro no treino ou na validação: `video`, `folder` ou `prefix`.
    pub split_group: String,
    pub ema: bool,
    pub ema_decay: f64,
    pub mixup: f64,
    pub cutmix: f64,
    pub mix_prob: f64,
    /// `auto`, `none`, `loss` ou `sampler`.
    pub balance: String,
    pub freeze_epochs: u32,
    pub layer_decay: f64,
    pub weight_decay: f64,
    pub label_smoothing: f64,
    pub warmup_epochs: f64,
    pub calibrate: bool,
    pub tta: bool,
    /// O treino professor da destilação (o início dele, a pasta em `runs`); vazio: sem destilação.
    pub distill_run: String,
    pub distill_alpha: f64,
    pub distill_temperature: f64,
    /// A pasta das imagens sem rótulo (os pseudo-rótulos); vazio: sem.
    pub unlabeled_dir: String,
    pub pseudo_threshold: f64,
    pub pseudo_epochs: u32,
    /// Vários rótulos: afinar o limiar de cada rótulo na validação; senão vale `threshold`.
    pub tune_thresholds: bool,
    pub threshold: f64,
    /// `fp32`, `fp16` ou `int8`.
    pub onnx_precision: String,
    /// O teste em ladrilhos (detecção, segmentação e pontos-chave).
    pub tiles: bool,
    pub tile_size: u32,
    pub tile_overlap: f64,
    // Anomalia (o PatchCore).
    pub coreset_ratio: f64,
    pub feature_dim: u32,
    /// `average` ou `random`.
    pub reduction: String,
    pub max_bank: u32,
    pub neighbors: u32,
    pub threshold_percentile: f64,
    pub blur_sigma: f64,
    /// As camadas da rede, como "2,3".
    pub layers: String,
    // Semelhança.
    pub embedding_dim: u32,
    /// `arcface` ou `cosface`.
    pub metric_loss: String,
    pub margin: f64,
    pub scale: f64,
    // A aba Anotar.
    /// O menor lado (em pixels da imagem) de uma caixa nova.
    pub annotate_min_px: u32,
    /// Depois de "sem objetos", vai para a próxima não vista.
    pub annotate_next: bool,
    /// O SAM da anotação assistida: `sam-base`, `slimsam` ou `sam-large`.
    pub assist_model: String,
    // O movimento.
    /// De onde vêm os pontos do corpo (`motion::POSE_SOURCES`).
    pub motion_pose: String,
    /// Os quadros por segundo lidos dos vídeos.
    pub motion_fps: f64,
    /// Os segundos de cada janela (a sequência que a rede vê).
    pub motion_window: f64,
    /// Os segundos entre o começo de uma janela e o da próxima.
    pub motion_stride: f64,
    /// Espelhar as janelas no treino (a esquerda troca com a direita).
    pub motion_mirror: bool,
    /// Treinar também o modelo de clipe (os recortes da pessoa).
    pub motion_clip: bool,
    pub motion_clip_epochs: u32,
    /// A confiança mínima de um movimento no teste (aba Câmera).
    pub motion_threshold: f64,
    /// A distância DTW máxima para uma janela parecer com uma referência.
    pub motion_dtw: f64,
    // As sugestões da aba Anotar.
    /// De onde vêm as caixas sugeridas: `auto`, `project`, `owlv2` ou `gdino`.
    pub suggest_source: String,
    /// A confiança mínima de uma caixa sugerida.
    pub suggest_threshold: f64,
    /// Quantas imagens ainda não vistas o "Sugerir" adianta, além da que está na tela.
    pub suggest_batch: u32,
    /// No máximo quantas caixas sugeridas por imagem.
    pub suggest_max: u32,
    /// Quantas imagens já anotadas entram no Medir.
    pub suggest_measure: u32,
    /// Tabela: como separar a validação (`random`, `date` ou `group`).
    pub tab_split: String,
    /// Tabela: a coluna da data ou do grupo da separação.
    pub tab_split_column: String,
    /// Tabela: a validação cruzada (5 partes).
    pub tab_cv: bool,
    /// Tabela: o peso da classe rara (`auto` ou `none`).
    pub tab_balance: String,
    /// Tabela: os vazios nos números (`median`, `mean` ou `zero`).
    pub tab_impute: String,
    /// Tabela: as categorias abaixo desta fração viram "outras".
    pub tab_rare: f64,
    /// Série: quantos passos à frente prever.
    pub fc_horizon: u32,
    /// Série: quantos valores do passado o modelo olha (0: 4 × o horizonte, no mínimo dois ciclos).
    pub fc_window: u32,
    /// Série: o ciclo (0: o do intervalo, 7 nos dias, 24 nas horas, 12 nos meses).
    pub fc_season: u32,
    /// Série: os buracos (`ffill`, `interpolate` ou `zero`).
    pub fc_fill: String,
    /// Série: as datas repetidas (`sum` ou `mean`).
    pub fc_aggregate: String,
    /// Série: quantas vezes o fim da série vira validação.
    pub fc_backtests: u32,
    /// Série: os feriados no calendário (`br` ou `none`).
    pub fc_holidays: String,
    /// Padrões: `both` (os grupos e as linhas estranhas), `groups` ou `outliers`.
    pub pt_mode: String,
    /// Padrões: o número de grupos (0: de 2 a 10, pela silhueta).
    pub pt_groups: u32,
    /// Padrões: a escala dos números (`standard`, `minmax` ou `none`).
    pub pt_scale: String,
    /// Padrões: o modelo das linhas estranhas (`iforest` ou `autoencoder`).
    pub pt_outliers: String,
    /// Padrões: a porcentagem de linhas estranhas esperada (onde fica o limiar da nota).
    pub pt_contamination: f64,
}

impl Default for Advanced {
    fn default() -> Self {
        Self::defaults(Task::Classification)
    }
}

impl Advanced {
    /// Os padrões (os mesmos `DEFAULTS` do Python), que mudam pouco de uma tarefa para outra.
    pub fn defaults(task: Task) -> Self {
        Self {
            split_group: "video".into(),
            ema: true,
            ema_decay: 0.9998,
            mixup: 0.0,
            cutmix: 0.0,
            mix_prob: 0.5,
            balance: "auto".into(),
            freeze_epochs: 0,
            layer_decay: 1.0,
            weight_decay: 0.05,
            label_smoothing: if task == Task::MultiLabel { 0.0 } else { 0.1 },
            warmup_epochs: 1.0,
            calibrate: true,
            tta: false,
            distill_run: String::new(),
            distill_alpha: 0.5,
            distill_temperature: 2.0,
            unlabeled_dir: String::new(),
            pseudo_threshold: 0.9,
            pseudo_epochs: 0,
            tune_thresholds: true,
            threshold: 0.5,
            onnx_precision: "fp32".into(),
            tiles: false,
            tile_size: 640,
            tile_overlap: 0.2,
            coreset_ratio: 0.1,
            feature_dim: 1024,
            reduction: "average".into(),
            max_bank: 0,
            neighbors: 1,
            threshold_percentile: 99.0,
            blur_sigma: 4.0,
            layers: "2,3".into(),
            embedding_dim: 256,
            metric_loss: "arcface".into(),
            margin: 0.3,
            scale: 30.0,
            annotate_min_px: 4,
            annotate_next: true,
            assist_model: "sam-base".into(),
            motion_pose: "vitpose-base".into(),
            motion_fps: 10.0,
            motion_window: 2.0,
            motion_stride: 0.5,
            motion_mirror: true,
            motion_clip: false,
            motion_clip_epochs: 8,
            motion_threshold: 0.6,
            motion_dtw: 0.25,
            suggest_source: "auto".into(),
            suggest_threshold: 0.2,
            suggest_batch: 10,
            suggest_max: 50,
            suggest_measure: 30,
            tab_split: "random".into(),
            tab_split_column: String::new(),
            tab_cv: false,
            tab_balance: "auto".into(),
            tab_impute: "median".into(),
            tab_rare: 0.01,
            fc_horizon: 7,
            fc_window: 0,
            fc_season: 0,
            fc_fill: "ffill".into(),
            fc_aggregate: "sum".into(),
            fc_backtests: 3,
            fc_holidays: "br".into(),
            pt_mode: "both".into(),
            pt_groups: 0,
            pt_scale: "standard".into(),
            pt_outliers: "iforest".into(),
            pt_contamination: 1.0,
        }
    }
}

/// Onde as imagens do treino ficam, na ordem do ComboBox.
pub const CACHES: &[&str] = &["auto", "gpu", "ram", "disk"];

/// Os tamanhos da imagem no modelo, na ordem do ComboBox (0: o do modelo). O RF-DETR pede múltiplos de 32.
pub const IMAGE_SIZES: &[u32] = &[0, 160, 192, 224, 256, 288, 320, 384, 448, 512, 576, 640, 704, 768];

impl TrainSettings {
    /// Valores de partida que funcionam na maioria dos dados.
    pub fn defaults(task: Task) -> Self {
        let base = Self {
            model: CLASSIFICATION_MODELS[1].key.into(),
            epochs: 30,
            batch_size: 32,
            lr: 5e-4,
            device: "auto".into(),
            auto: true,
            workers: 0,
            cache: "auto".into(),
            image_size: 0,
            patience: 0,
            validate_every: 1,
            full_precision: false,
            accumulate: 4,
            save_memory: false,
            default_augment: false,
            advanced: Advanced::defaults(task),
        };
        match task {
            Task::Classification | Task::MultiLabel | Task::Similarity => base,
            Task::Detection | Task::Segmentation => {
                Self { model: if task == Task::Detection { "medium" } else { "small" }.into(), epochs: 50, batch_size: 4, lr: 1e-4, ..base }
            }
            Task::Keypoints => Self { model: KEYPOINT_MODELS[0].key.into(), epochs: 50, batch_size: 4, lr: 1e-4, ..base },
            // O PatchCore não tem épocas: passa uma vez pelas imagens boas.
            Task::Anomaly => Self { model: ANOMALY_MODELS[0].key.into(), epochs: 1, batch_size: 16, ..base },
            // A rede do movimento é pequena: o lote grande e a taxa maior.
            Task::Motion => Self { model: MOTION_MODELS[0].key.into(), epochs: 40, batch_size: 64, lr: 1e-3, ..base },
            // Nas árvores, as "épocas" são as rodadas (com a parada quando a validação não melhora);
            // o lote e a taxa valem para a rede.
            Task::Tabular => Self { model: TABULAR_MODELS[0].key.into(), epochs: 500, batch_size: 256, lr: 0.05, patience: 50, ..base },
            // As rodadas do LightGBM; o Automático compara com o Chronos e a régua.
            Task::Forecast => Self { model: "auto".into(), epochs: 500, batch_size: 256, lr: 0.05, patience: 50, ..base },
            // As épocas, a taxa e a paciência valem para o autoencoder (as linhas estranhas).
            Task::Patterns => Self { model: PATTERN_MODELS[0].key.into(), epochs: 100, batch_size: 256, lr: 1e-3, patience: 10, ..base },
        }
    }
}

impl Default for TrainSettings {
    fn default() -> Self {
        Self { default_augment: true, ..Self::defaults(Task::Classification) }
    }
}

/// O último treino, para a lista e para reabrir o projeto.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct LastRun {
    pub started: u64,
    /// `running`, `done`, `failed` ou `stopped`.
    pub status: String,
    pub onnx: String,
    /// A métrica final em texto ("acurácia 93,2%").
    pub summary: String,
}

/// Uma receita da aba Cópias: os filtros que geram uma cópia de cada imagem de treino, com os
/// efeitos somados (quem aplica é o `trainer/lerdo_trainer/augment.py`, no treino, no teste e
/// na prévia). O valor neutro desliga o filtro.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Recipe {
    /// O recorte: o menor e o maior tamanho que sobra de cada lado, em % (100 nos dois desliga).
    pub crop_min: f64,
    pub crop_max: f64,
    /// De onde sai o pedaço (veja [`CROP_ANCHORS`]).
    pub crop_anchor: String,
    /// `livre` sorteia a largura e a altura separadas; `manter` usa a mesma fração nas duas.
    pub crop_aspect: String,
    /// Em graus, no sentido anti-horário: o quadro cresce para a imagem caber inteira.
    pub rotate: f64,
    /// A cor dos cantos que sobram do giro, em `#RRGGBB`.
    pub fill: String,
    /// O espelho: `none`, `h`, `v` ou `hv` (veja [`FLIPS`]).
    pub flip: String,
    /// Em %, de -100 a +100.
    pub brightness: f64,
    pub contrast: f64,
    pub saturation: f64,
    /// Em graus, de -180 a 180.
    pub hue: f64,
    /// 1 é neutro; acima de 1 clareia os tons médios.
    pub gamma: f64,
    pub gray: bool,
    /// O raio do desfoque, em pixels.
    pub blur: f64,
    /// A nitidez, em %.
    pub sharpen: f64,
    /// O ruído, em % de 255.
    pub noise: f64,
    /// A qualidade de uma compressão JPEG (0 desliga).
    pub jpeg: u32,
    /// O menor e o maior tamanho da imagem dentro do quadro, em % (100 nos dois desliga).
    pub size_min: f64,
    pub size_max: f64,
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            crop_min: 100.0,
            crop_max: 100.0,
            crop_anchor: "aleatorio".into(),
            crop_aspect: "livre".into(),
            rotate: 0.0,
            fill: "#000000".into(),
            flip: "none".into(),
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            hue: 0.0,
            gamma: 1.0,
            gray: false,
            blur: 0.0,
            sharpen: 0.0,
            noise: 0.0,
            jpeg: 0,
            size_min: 100.0,
            size_max: 100.0,
        }
    }
}

/// O espelho: o valor gravado e o texto da tela.
pub const FLIPS: &[(&str, &str)] = &[("none", "Não"), ("h", "Horizontal"), ("v", "Vertical"), ("hv", "Os dois")];

/// De onde sai o pedaço do recorte: o valor gravado e o texto da tela.
pub const CROP_ANCHORS: &[(&str, &str)] = &[
    ("aleatorio", "Aleatório"),
    ("centro", "Centro"),
    ("topo", "Topo"),
    ("base", "Base"),
    ("esquerda", "Esquerda"),
    ("direita", "Direita"),
];

fn num_text(value: f64) -> String {
    format!("{}", (value * 1000.0).round() / 1000.0).replace('.', ",")
}

/// De 10 a 100%, com o menor antes do maior; `None` se os dois são 100.
fn percent_range(a: f64, b: f64) -> Option<(f64, f64)> {
    let (a, b) = (a.clamp(10.0, 100.0), b.clamp(10.0, 100.0));
    (a.min(b) < 100.0).then(|| (a.min(b), a.max(b)))
}

/// "60%" ou "60–100%".
fn range_text((low, high): (f64, f64)) -> String {
    if low == high { format!("{}%", num_text(low)) } else { format!("{}–{}%", num_text(low), num_text(high)) }
}

fn signed_text(value: f64, unit: &str) -> String {
    format!("{}{}{unit}", if value > 0.0 { "+" } else { "" }, num_text(value))
}

impl Recipe {
    /// O giro entre 0 e 360.
    fn angle(&self) -> f64 {
        self.rotate.rem_euclid(360.0)
    }

    /// A receita muda alguma coisa (uma toda neutra só repetiria a imagem e fica fora do treino).
    pub fn is_active(&self) -> bool {
        // A cor dos cantos sozinha não muda nada (sem giro não há canto), nem o lugar do recorte.
        let neutral = Recipe::default();
        let rest = Recipe {
            rotate: self.angle(),
            fill: neutral.fill.clone(),
            crop_min: neutral.crop_min,
            crop_max: neutral.crop_max,
            crop_anchor: neutral.crop_anchor.clone(),
            crop_aspect: neutral.crop_aspect.clone(),
            size_min: neutral.size_min,
            size_max: neutral.size_max,
            ..self.clone()
        };
        self.crop().is_some() || self.size().is_some() || rest != neutral
    }

    /// O menor e o maior tamanho do recorte, em ordem; `None` sem recorte.
    fn crop(&self) -> Option<(f64, f64)> {
        percent_range(self.crop_min, self.crop_max)
    }

    /// O menor e o maior tamanho dentro do quadro, em ordem; `None` no tamanho inteiro.
    fn size(&self) -> Option<(f64, f64)> {
        percent_range(self.size_min, self.size_max)
    }

    /// O texto da receita ("45° · preto · preto e branco"), o mesmo do `label` do Python.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if let Some(range) = self.crop() {
            let anchor = CROP_ANCHORS.iter().find(|(key, _)| *key == self.crop_anchor).map_or("Aleatório", |(_, text)| *text);
            parts.push(format!("recorte {} · {}", range_text(range), anchor.to_lowercase()));
        }
        let angle = self.angle();
        if angle != 0.0 {
            if [90.0, 180.0, 270.0].contains(&angle) {
                parts.push(format!("{}°", num_text(angle)));
            } else {
                parts.push(format!("{}° · {}", num_text(angle), color_text(&self.fill)));
            }
        }
        match self.flip.as_str() {
            "h" => parts.push("espelho horizontal".into()),
            "v" => parts.push("espelho vertical".into()),
            "hv" => parts.push("espelho nos dois sentidos".into()),
            _ => {}
        }
        for (value, name) in [(self.brightness, "brilho"), (self.contrast, "contraste"), (self.saturation, "saturação")] {
            if value != 0.0 {
                parts.push(format!("{name} {}", signed_text(value, "%")));
            }
        }
        if self.hue != 0.0 {
            parts.push(format!("matiz {}", signed_text(self.hue, "°")));
        }
        if self.gamma != 1.0 {
            parts.push(format!("gama {}", num_text(self.gamma)));
        }
        if self.gray {
            parts.push("preto e branco".into());
        }
        if self.blur != 0.0 {
            parts.push(format!("desfoque {} px", num_text(self.blur)));
        }
        if self.sharpen != 0.0 {
            parts.push(format!("nitidez {}%", num_text(self.sharpen)));
        }
        if self.noise != 0.0 {
            parts.push(format!("ruído {}%", num_text(self.noise)));
        }
        if self.jpeg != 0 {
            parts.push(format!("JPEG {}", self.jpeg));
        }
        if let Some(range) = self.size() {
            parts.push(format!("tamanho {}", range_text(range)));
        }
        if parts.is_empty() { "sem filtro".into() } else { parts.join(" · ") }
    }
}

/// As cópias das imagens com filtros: cada receita gera uma cópia a mais de cada imagem de
/// treino (a validação fica com as imagens como são) e, se pedido, entra no teste.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Copies {
    /// Gerar as cópias no treino.
    pub enabled: bool,
    pub recipes: Vec<Recipe>,
}

impl Copies {
    /// As cópias de um projeto novo: o espelho e, na classificação, as cores para mais e para
    /// menos ou, na detecção, a imagem menor.
    pub fn defaults(task: Task) -> Self {
        let colors = |v: f64| Recipe { brightness: v, contrast: v, saturation: v, ..Recipe::default() };
        let mut recipes = vec![Recipe { flip: "h".into(), ..Recipe::default() }];
        match task {
            Task::Classification | Task::MultiLabel | Task::Similarity => recipes.extend([colors(20.0), colors(-20.0)]),
            Task::Detection | Task::Segmentation | Task::Keypoints => recipes.push(Recipe { size_min: 60.0, ..Recipe::default() }),
            // Na anomalia, uma cópia com filtro pode parecer defeito: só o espelho. O movimento
            // espelha as janelas no treino (a opção dele), sem cópias de imagens.
            Task::Anomaly | Task::Motion => {}
            // A tabela não tem imagens: nenhuma cópia.
            Task::Tabular | Task::Forecast | Task::Patterns => return Self { enabled: false, recipes: Vec::new() },
        }
        Self { enabled: true, recipes }
    }

    /// As receitas que mudam alguma coisa (as que o treino usa).
    pub fn active(&self) -> Vec<&Recipe> {
        self.recipes.iter().filter(|r| r.is_active()).collect()
    }
}

/// Os nomes de cor que a tela aceita (além do `#RRGGBB`).
pub const COLOR_NAMES: &[(&str, &str)] = &[
    ("preto", "#000000"),
    ("branco", "#FFFFFF"),
    ("cinza", "#808080"),
    ("vermelho", "#FF0000"),
    ("verde", "#00FF00"),
    ("azul", "#0000FF"),
    ("amarelo", "#FFFF00"),
];

/// "preto" ou "#FF8800" → a cor em `#RRGGBB`.
pub fn parse_color(text: &str) -> Result<String, String> {
    let lower = text.trim().to_lowercase();
    if let Some((_, hex)) = COLOR_NAMES.iter().find(|(name, _)| *name == lower) {
        return Ok((*hex).to_string());
    }
    let digits = lower.trim_start_matches('#');
    let full: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_string(),
        _ => String::new(),
    };
    if full.is_empty() || !full.chars().all(|c| c.is_ascii_hexdigit()) {
        let names: Vec<&str> = COLOR_NAMES.iter().map(|(n, _)| *n).collect();
        return Err(format!("Cor inválida: \"{}\" (use {} ou #RRGGBB).", text.trim(), names.join(", ")));
    }
    Ok(format!("#{}", full.to_uppercase()))
}

/// A cor como a tela mostra: pelo nome quando tem um.
pub fn color_text(hex: &str) -> String {
    COLOR_NAMES.iter().find(|(_, h)| h.eq_ignore_ascii_case(hex)).map_or_else(|| hex.to_uppercase(), |(n, _)| (*n).to_string())
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub task: Task,
    pub created: u64,
    pub data: DataSource,
    pub train: TrainSettings,
    /// As cópias com filtros (treino e teste).
    pub copies: Copies,
    pub last_run: Option<LastRun>,
    /// A pasta onde o ONNX é salvo (vazio: a pasta `onnx` do projeto).
    pub onnx_dir: String,
    /// A cadeia no teste: o modelo de outro projeto que recebe o recorte de cada caixa.
    pub chain: Chain,
    /// A aba Câmera: o vídeo ou a câmera ao vivo e a regra dos alertas.
    pub watch: Watch,
    /// Movimento: de onde vêm os pontos do corpo.
    pub motion: MotionSource,
}

/// Movimento: o projeto de pontos-chave que dá os pontos do corpo, quando a opção
/// `motion_pose` é "projeto" (vazio: o ViTPose).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MotionSource {
    pub pose_project: String,
}

/// A aba Câmera (veja `watch.rs`): a fonte e a regra dos alertas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Watch {
    /// O arquivo de vídeo, o endereço (`rtsp://`, `http://`) ou o número da webcam.
    pub source: String,
    /// Os segundos de vídeo entre os quadros analisados.
    pub every: f64,
    /// A confiança mínima das caixas.
    pub threshold: f64,
    /// As classes que viram alerta, separadas por vírgula (vazio: qualquer uma).
    pub classes: String,
    /// As respostas da cadeia que viram alerta, separadas por vírgula (vazio: qualquer uma).
    pub chain_labels: String,
    /// Os segundos seguidos em cena antes do alerta.
    pub min_seconds: f64,
    /// Os segundos sem outro alerta da mesma classe.
    pub cooldown: f64,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            source: String::new(),
            every: 0.5,
            threshold: 0.5,
            classes: String::new(),
            chain_labels: String::new(),
            min_seconds: 1.0,
            cooldown: 30.0,
        }
    }
}

/// A cadeia de modelos no teste: cada caixa achada vai, recortada, para o modelo de outro
/// projeto (veja `chain.rs`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Chain {
    /// O id do projeto que recebe os recortes (vazio: sem cadeia).
    pub project: String,
    /// Os dois pontos-chave (contados a partir de 1) que ficam na horizontal, como "1-2"
    /// (vazio: o recorte não gira).
    pub align: String,
    /// A folga em volta da caixa, em fração do lado (0,1: 10% de cada lado).
    pub margin: f64,
}

impl Default for Chain {
    fn default() -> Self {
        Self { project: String::new(), align: String::new(), margin: 0.1 }
    }
}

impl Project {
    pub fn new(name: String, task: Task, data: DataSource) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        Self {
            id: format!("{nanos:x}"),
            name,
            task,
            created: now(),
            data,
            train: TrainSettings::defaults(task),
            copies: Copies::defaults(task),
            last_run: None,
            onnx_dir: String::new(),
            chain: Chain::default(),
            watch: Watch::default(),
            motion: MotionSource::default(),
        }
    }

    /// Troca a antiga variação padrão pelas cópias prontas, se o projeto não tem cópias dele.
    /// `false`: já estava trocada.
    pub fn convert_default_augment(&mut self) -> bool {
        if !std::mem::take(&mut self.train.default_augment) {
            return false;
        }
        if self.copies.recipes.is_empty() {
            self.copies = Copies::defaults(self.task);
        }
        true
    }

    /// A pasta do ONNX: a escolhida ou a `onnx` do projeto.
    pub fn onnx_dir(&self) -> PathBuf {
        if self.onnx_dir.trim().is_empty() { self.dir().join("onnx") } else { PathBuf::from(self.onnx_dir.trim()) }
    }

    pub fn dir(&self) -> PathBuf {
        projects_dir().join(&self.id)
    }

    /// A pasta de um treino (`runs\<início>`).
    pub fn run_dir(&self, started: u64) -> PathBuf {
        self.dir().join("runs").join(started.to_string())
    }

    /// O ONNX do último treino concluído.
    pub fn trained_onnx(&self) -> Option<PathBuf> {
        let run = self.last_run.as_ref()?;
        let path = PathBuf::from(&run.onnx);
        (run.status == "done" && path.is_file()).then_some(path)
    }

    /// Onde o ONNX final fica (o `.json` com as classes e o pré-processamento vai ao lado).
    pub fn onnx_path(&self) -> PathBuf {
        self.onnx_dir().join(format!("{}.onnx", file_stem(&self.name)))
    }

    /// Grava por um arquivo temporário e troca: um desligamento no meio não estraga o projeto.
    pub fn save(&self) -> Result<(), String> {
        let dir = self.dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = dir.join("project.json.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("Não foi possível gravar o projeto: {e}"))?;
        std::fs::rename(&tmp, dir.join("project.json")).map_err(|e| format!("Não foi possível gravar o projeto: {e}"))
    }

    /// A linha de detalhe da lista de projetos.
    pub fn detail(&self) -> String {
        let run = match &self.last_run {
            None => "nunca treinado".to_string(),
            Some(r) => {
                let when = ago(r.started);
                match r.status.as_str() {
                    "done" if r.summary.is_empty() => format!("treinado {when}"),
                    "done" => format!("treinado {when}, {}", r.summary),
                    "failed" => format!("o treino {when} falhou"),
                    "stopped" => format!("treino parado {when}"),
                    _ => format!("treino começado {when}"),
                }
            }
        };
        format!("{} · {run}", self.task.label())
    }
}

/// Os projetos, do mais novo para o mais velho (os que não abrem ficam de fora).
pub fn list() -> Vec<Project> {
    let Ok(entries) = std::fs::read_dir(projects_dir()) else { return Vec::new() };
    let mut projects: Vec<Project> = entries
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("project.json")).ok())
        .filter_map(|text| serde_json::from_str::<Project>(&text).ok())
        .collect();
    projects.sort_by(|a, b| b.created.cmp(&a.created));
    projects
}

/// Manda a pasta do projeto para a Lixeira (treinos e ONNX inclusive; os dados de origem não são
/// tocados).
pub fn delete(project: &Project) -> Result<(), String> {
    if project.id.is_empty() || project.id.contains(['/', '\\', '.']) {
        return Err("Projeto inválido.".into());
    }
    aylis::platform::move_to_trash(&[project.dir()]).map_err(|e| format!("Não foi possível excluir o projeto: {e}"))
}

/// Um nome de arquivo a partir do nome do projeto (só letras, números, `-` e `_`).
pub fn file_stem(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let stem = stem.trim_matches('_').to_string();
    if stem.is_empty() { "modelo".into() } else { stem }
}
