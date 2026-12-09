//! O servidor MCP do Lerdo: um agente (o Claude Desktop, o Claude Code...) lista os projetos,
//! lê os treinos e as métricas, treina, para e testa o ONNX.
//!
//! Duas pontas:
//! - o app aberto escuta em `http://127.0.0.1:<porta>/mcp` (o transporte HTTP do MCP, com a
//!   resposta em JSON): só a própria máquina conecta, e um `Origin` de fora é recusado. Com
//!   "aceitar conexões de outras máquinas", escuta em todas as interfaces e qualquer máquina da
//!   rede conecta;
//! - `Lerdo.exe --mcp-stdio [--port N]` é a ponte para os clientes que só falam stdio (o
//!   Claude Desktop): cada linha da entrada vai ao app pelo HTTP, e a resposta volta na saída.
//!   Com o app fechado (e o servidor ligado), a ponte abre o Lerdo e espera ele responder.
//!
//! A porta, se o servidor liga e se aceita outras máquinas ficam em `mcp.json`, na pasta de
//! dados do app.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::prelude::{Poster, Ui};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::store::{self, Project, Task};
use crate::worker::{self, Output};
use crate::{annotate, gallery, options, pyenv, runs, scan, suggest, tables};

/// A porta de partida (dá para trocar na página Ambiente).
pub const DEFAULT_PORT: u16 = 47811;
/// O nome do servidor no `claude_desktop_config.json`.
pub const SERVER_NAME: &str = "lerdo";
/// As versões do protocolo que o servidor fala (a primeira é a preferida).
const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
/// O maior corpo de pedido aceito.
const MAX_BODY: usize = 4 * 1024 * 1024;
/// Quantas imagens um `predict` testa no máximo.
const MAX_PREDICT: usize = 200;
/// O máximo de imagens que o suggest_labeling testa numa pasta.
const SUGGEST_LIMIT: usize = 2000;

// ---- A configuração ----

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub port: u16,
    /// Aceita conexões de outras máquinas da rede; sem isso, só desta.
    pub external: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: false, port: DEFAULT_PORT, external: false }
    }
}

/// O IP desta máquina na rede (o da interface que sai para fora; nenhum pacote é enviado).
pub fn local_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("8.8.8.8", 80)).ok()?;
    socket.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_unspecified())
}

/// O comando que adiciona o Lerdo ao Claude Code: o desta máquina, ou o de outra (com o IP
/// desta) quando o servidor aceita conexões de fora.
pub fn claude_code_command(settings: &Settings) -> String {
    let host = match (settings.external, local_ip()) {
        (true, Some(ip)) => ip.to_string(),
        _ => "127.0.0.1".to_string(),
    };
    format!("claude mcp add --transport http lerdo http://{host}:{}/mcp", settings.port)
}

fn settings_path() -> PathBuf {
    store::app_dir().join("mcp.json")
}

pub fn settings() -> Settings {
    std::fs::read_to_string(settings_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    std::fs::create_dir_all(store::app_dir()).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(), text).map_err(|e| format!("Não foi possível gravar {}: {e}", settings_path().display()))
}

// ---- O servidor HTTP (no app) ----

struct Running {
    port: u16,
    external: bool,
    stop: Arc<AtomicBool>,
    listener: std::thread::JoinHandle<()>,
}

static SERVER: Mutex<Option<Running>> = Mutex::new(None);

/// A porta em que o servidor está escutando agora.
pub fn running_port() -> Option<u16> {
    SERVER.lock().ok()?.as_ref().map(|r| r.port)
}

/// Se o servidor ligado aceita conexões de outras máquinas.
pub fn running_external() -> bool {
    SERVER.lock().ok().and_then(|s| s.as_ref().map(|r| r.external)).unwrap_or(false)
}

/// Liga (ou religa noutra porta) o servidor; `poster` leva à tela o que precisa dela (treinar,
/// parar). Com `external`, escuta em todas as interfaces (outras máquinas da rede conectam).
/// Com a porta ocupada, devolve o erro e fica desligado.
pub fn start(poster: Poster, port: u16, external: bool) -> Result<(), String> {
    let same = SERVER.lock().ok().is_some_and(|s| s.as_ref().is_some_and(|r| r.port == port && r.external == external));
    if same {
        return Ok(());
    }
    stop();
    let address = if external { "0.0.0.0" } else { "127.0.0.1" };
    let listener = TcpListener::bind((address, port))
        .map_err(|e| format!("A porta {port} não está livre ({e}): escolha outra."))?;
    let flag = Arc::new(AtomicBool::new(false));
    let stop_flag = flag.clone();
    let thread = std::thread::Builder::new()
        .name("lerdo-mcp".into())
        .spawn(move || {
            for stream in listener.incoming() {
                if stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                let poster = poster.clone();
                // Um pedido demorado (um teste do ONNX) não segura os outros.
                let _ = std::thread::Builder::new().name("lerdo-mcp-req".into()).spawn(move || serve(stream, &poster));
            }
        })
        .map_err(|e| e.to_string())?;
    if let Ok(mut server) = SERVER.lock() {
        *server = Some(Running { port, external, stop: flag, listener: thread });
    }
    Ok(())
}

/// Desliga o servidor (uma conexão a si mesmo destrava o `accept`) e espera a porta ficar livre,
/// para religar logo em seguida na mesma porta.
pub fn stop() {
    let running = SERVER.lock().ok().and_then(|mut s| s.take());
    if let Some(r) = running {
        r.stop.store(true, Ordering::Relaxed);
        if TcpStream::connect_timeout(&([127, 0, 0, 1], r.port).into(), Duration::from_millis(300)).is_ok() {
            let _ = r.listener.join();
        }
    }
}

/// Liga ou desliga conforme a configuração gravada (ao abrir o app).
pub fn apply(poster: Poster) -> Result<(), String> {
    let s = settings();
    if s.enabled { start(poster, s.port, s.external) } else {
        stop();
        Ok(())
    }
}

struct Request {
    method: String,
    path: String,
    origin: Option<String>,
    body: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    stream.set_read_timeout(Some(Duration::from_secs(30))).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let (mut length, mut origin) = (0usize, None);
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            match name.trim().to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().map_err(|_| "Content-Length inválido")?,
                "origin" => origin = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }
    if length > MAX_BODY {
        return Err("Pedido grande demais.".into());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    Ok(Request { method, path, origin, body })
}

fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let content = if body.is_empty() { "" } else { "Content-Type: application/json\r\n" };
    let head = format!("HTTP/1.1 {status}\r\n{content}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Both);
}

/// Só a própria máquina: uma página aberta no navegador não fala com o servidor (o `Origin`
/// dela é de fora).
fn local_origin(origin: &str) -> bool {
    let host = origin.split("://").nth(1).unwrap_or(origin);
    let host = host.split('/').next().unwrap_or_default();
    let host = if host.starts_with('[') { host.split(']').next().map(|h| format!("{h}]")).unwrap_or_default() } else { host.split(':').next().unwrap_or_default().to_string() };
    matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]")
}

fn serve(mut stream: TcpStream, poster: &Poster) {
    let request = match read_request(&mut stream) {
        Ok(r) => r,
        Err(e) => return respond(&mut stream, "400 Bad Request", &json!({ "error": e }).to_string()),
    };
    if request.origin.as_deref().is_some_and(|o| !local_origin(o)) {
        return respond(&mut stream, "403 Forbidden", &json!({ "error": "Origin de fora" }).to_string());
    }
    if request.path.split('?').next() != Some("/mcp") {
        return respond(&mut stream, "404 Not Found", "");
    }
    match request.method.as_str() {
        "POST" => {}
        // Sem o fluxo SSE do servidor: as respostas vão no corpo do POST.
        "GET" | "DELETE" => return respond(&mut stream, "405 Method Not Allowed", ""),
        _ => return respond(&mut stream, "405 Method Not Allowed", ""),
    }
    let message: Value = match serde_json::from_slice(&request.body) {
        Ok(v) => v,
        Err(e) => {
            let error = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("JSON inválido: {e}") } });
            return respond(&mut stream, "400 Bad Request", &error.to_string());
        }
    };
    let reply = match message {
        Value::Array(batch) => {
            let replies: Vec<Value> = batch.iter().filter_map(|m| handle(m, poster)).collect();
            (!replies.is_empty()).then(|| Value::Array(replies))
        }
        single => handle(&single, poster),
    };
    match reply {
        Some(reply) => respond(&mut stream, "200 OK", &reply.to_string()),
        // Só notificações: aceitas, sem corpo.
        None => respond(&mut stream, "202 Accepted", ""),
    }
}

// ---- O JSON-RPC do MCP ----

fn handle(message: &Value, poster: &Poster) -> Option<Value> {
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    // Notificação (sem id): nada a responder.
    let id = id?;
    let result = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
            let version = PROTOCOL_VERSIONS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOL_VERSIONS[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": SERVER_NAME, "title": "Lerdo", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "O Lerdo treina modelos de imagem (classificação, vários rótulos, detecção, segmentação, \
                    pontos-chave, anomalia e semelhança) e gera o ONNX. Comece por list_projects; get_project mostra as pastas \
                    e o estado; create_project cria e update_project muda um projeto (os dados, os parâmetros e as opções \
                    avançadas, que list_options explica uma a uma, com o padrão e a dica); train treina (um por vez, na GPU), \
                    training_status acompanha (com o resultado por classe) e predict testa o ONNX nas imagens; \
                    suggest_labeling diz o que rotular primeiro; \
                    num projeto de detecção, list_images, get_annotations, set_annotations e edit_classes anotam as caixas \
                    (como a aba Anotar; create_project com format annotate começa sem anotações), e suggest_annotations \
                    sugere caixas para conferir (o modelo do projeto, ou OWLv2/Grounding DINO pelo texto de cada classe);                     measure_suggestions mede cada fonte nas imagens já anotadas. O app mostra tudo na tela.",
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let outcome = call(name, &args, poster);
            Ok(match outcome {
                Ok(value) => json!({
                    "content": [{ "type": "text", "text": serde_json::to_string_pretty(&value).unwrap_or_default() }],
                    "structuredContent": if value.is_object() { value.clone() } else { json!({ "result": value }) },
                    "isError": false,
                }),
                Err(message) => json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
            })
        }
        _ => Err((-32601, format!("Método desconhecido: {method}"))),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
    })
}

fn project_arg() -> Value {
    json!({ "type": "string", "description": "O projeto: o nome (como na lista) ou o id." })
}

fn task_keys() -> Vec<&'static str> {
    Task::ALL.iter().map(|t| t.key()).collect()
}

/// As tarefas com o que cada uma pede de dados (para a descrição do create_project).
fn tasks_text() -> String {
    Task::ALL
        .iter()
        .map(|t| {
            let data = match t.data() {
                store::DataKind::Folders => "`dir` (uma subpasta por categoria)",
                store::DataKind::Annotated => "`images` e as anotações (YOLO: `labels`/`classes` opcionais; COCO: `annotations`, o .json)",
                store::DataKind::Csv => "`images` e `annotations` (o CSV arquivo,rotulos)",
                store::DataKind::Videos => "`dir` (a pasta dos vídeos; os trechos no `annotations`, padrão trechos.json nela, marcados pelo set_segments)",
                store::DataKind::Table => "`file` (CSV, Excel, Parquet ou SQLite), `table` ou `query` no SQLite e `target` (a coluna a prever)",
            };
            format!("{} ({}): {} Dados: {data}.", t.key(), t.label(), t.describe())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Os campos dos dados de um projeto (create_project e update_project).
fn data_properties() -> Value {
    json!({
        "dir": { "type": "string", "description": "Classificação, anomalia e semelhança: a pasta base (uma subpasta por categoria; na anomalia, \"boa\" com as peças boas). Movimento: a pasta dos vídeos." },
        "images": { "type": "string", "description": "Detecção, segmentação, pontos-chave e vários rótulos: a pasta das imagens." },
        "format": { "type": "string", "enum": ["yolo", "coco", "annotate"], "description": "O formato das anotações (detecção, segmentação, pontos-chave). `annotate` (só detecção): anotar dentro do Lerdo; basta `images`, e as caixas e as classes nascem na pasta do projeto (list_images, set_annotations, edit_classes)." },
        "skip_unseen": { "type": "boolean", "description": "YOLO: só as imagens com .txt entram no treino (as sem .txt ainda não foram anotadas). `annotate` liga sozinho." },
        "labels": { "type": "string", "description": "YOLO: a pasta dos .txt (vazio: junto das imagens ou em labels)." },
        "classes": { "type": "string", "description": "YOLO: o arquivo com os nomes das classes (vazio: procura sozinho)." },
        "annotations": { "type": "string", "description": "COCO: o .json. Vários rótulos: o CSV (arquivo,rotulos; rótulos separados por ; ou |)." },
        "onnx_dir": { "type": "string", "description": "A pasta onde o ONNX é gravado (vazio: a do projeto)." },
        "file": { "type": "string", "description": "Tabela: o arquivo (.csv, .xlsx, .parquet, .sqlite, .db ou .duckdb) ou o endereço de um PostgreSQL ou MySQL (postgresql://usuario@servidor:5432/banco; a senha o usuário grava no app, na aba Projeto)." },
        "table": { "type": "string", "description": "Tabela: a aba do Excel ou a tabela (ou visão) do SQLite (vazio: a primeira ou a única)." },
        "query": { "type": "string", "description": "Tabela no SQLite: uma consulta SELECT no lugar da tabela (o banco é aberto só para leitura)." },
        "target": { "type": "string", "description": "Tabela: a coluna a prever (vazio: a última que dá para prever)." },
        "kinds": { "type": "object", "additionalProperties": { "type": "string", "enum": ["number", "category", "date", "text", "id"] },
            "description": "Tabela: o tipo trocado de colunas ({\"cep\": \"category\"}); substitui todos os trocados." },
        "ignored": { "type": "array", "items": { "type": "string" }, "description": "Tabela: as colunas tiradas do treino (substitui a lista)." },
        "date_formats": { "type": "object", "additionalProperties": { "type": "string" },
            "description": "Tabela: o formato das colunas de data que não se leem sozinhas ({\"data\": \"dd/mm/aaaa\"}; dd, mm, mmm, aaaa, aa, hh:mm:ss). A coluna vira data." },
        "date_column": { "type": "string", "description": "Série no tempo: a coluna da data." },
        "series_column": { "type": "string", "description": "Série no tempo: a coluna que separa as séries (vazio: uma série só)." },
        "derived": { "type": "array", "description": "Tabela: as colunas calculadas, no fim da tabela (substitui a lista; [] tira todas). Uma parte de data: {\"column\": \"data\", \"part\": \"year|quarter|month|week|day|weekday|weekend|hour\"} (o nome vira data_ano, data_mes...). Uma conta: {\"name\": \"preco_m2\", \"formula\": \"preco / area_m2\"} (+ - * / // % **, parênteses, abs log log10 exp sqrt round min max; nome com espaço entre colchetes; data - data dá os dias). Condições e texto: se(idade < 18, \"menor\", \"adulto\"), idade >= 18 e renda > 0 (sai sim/não; e, ou, não; = ≠ < ≤ > ≥), faixa(idade, 18, 30, 50) (\"menos de 18\", \"18 a 30\"...), minusculas(), maiusculas(), inicio(cep, 2), fim(t, n), tamanho(), contem(obs, \"x\"), troca(t, \"a\", \"b\"), texto(), numero(), vazio(); texto + texto junta. Valem no treino e na previsão; não use a coluna a prever numa conta.",
            "items": { "type": "object", "properties": {
                "name": { "type": "string" }, "column": { "type": "string" },
                "part": { "type": "string", "enum": ["year", "quarter", "month", "week", "day", "weekday", "weekend", "hour"] },
                "formula": { "type": "string" } } } },
        "filters": { "type": "array", "description": "Tabela: os filtros que tiram linhas do treino (substitui a lista; [] tira todos). Cada um tira as linhas em que a coluna `op` o valor: {\"column\": \"preco\", \"op\": \"<\", \"value\": \"0\"}. Um número compara como número, uma data como data, o resto como texto; `in` recebe os valores separados por ; (\"teste; demo\"). Com \"with_previous\": true o filtro se junta ao de cima com \"e\" (a linha sai só se casar com os dois). inspect_table mostra quantas linhas cada filtro tira.",
            "items": { "type": "object", "required": ["column", "op"], "properties": {
                "column": { "type": "string" },
                "with_previous": { "type": "boolean" },
                "op": { "type": "string", "enum": ["=", "!=", "<", "<=", ">", ">=", "contains", "not_contains", "in", "empty"] },
                "value": { "type": "string" } } } },
        "joins": { "type": "array", "description": "Tabela: as outras tabelas juntadas pela chave, como o PROCV (substitui a lista; [] tira todas). Cada linha ganha as colunas da linha de lá com a mesma chave (sem par: vazias; chave repetida lá: vale a primeira). {\"path\": \"C:/dados/clientes.csv\", \"left\": \"cliente\", \"right\": \"codigo\", \"columns\": [\"cidade\"]}; `table`: a aba, a tabela ou a consulta. Valem no treino e na previsão; vêm antes das colunas calculadas e dos filtros.",
            "items": { "type": "object", "required": ["path", "left"], "properties": {
                "path": { "type": "string" }, "table": { "type": "string" }, "left": { "type": "string" },
                "right": { "type": "string" }, "columns": { "type": "array", "items": { "type": "string" } } } } },
        "dedupe": { "type": "boolean", "description": "Tabela: tira do treino as linhas repetidas (iguais em todas as colunas, depois das junções, das contas e dos filtros)." }
    })
}

/// Os parâmetros principais do treino (train, create_project e update_project).
fn train_properties() -> Value {
    json!({
        "model": { "type": "string", "description": "O modelo (a chave, como em get_project.models): classificação, vários rótulos e semelhança usam o timm; detecção, segmentação e pontos-chave, o tamanho do RF-DETR; anomalia, a rede do PatchCore." },
        "epochs": { "type": "integer", "minimum": 1, "maximum": 1000 },
        "batch_size": { "type": "integer", "minimum": 1, "maximum": 512, "description": "Um lote fixo (desliga o desempenho automático)." },
        "auto": { "type": "boolean", "description": "O desempenho automático: o lote e os processos saem do que a máquina tem livre (o padrão)." },
        "lr": { "type": "number", "exclusiveMinimum": 0, "description": "A taxa de aprendizado." },
        "image_size": { "type": "integer", "enum": store::IMAGE_SIZES, "description": "O lado da imagem no modelo, em pixels (0: o do modelo). Menor é mais rápido; maior enxerga detalhes pequenos." },
        "patience": { "type": "integer", "minimum": 0, "maximum": 1000, "description": "Para depois de tantas épocas sem melhora (0: não para)." },
        "validate_every": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Valida a cada tantas épocas." },
        "device": { "type": "string", "enum": ["auto", "gpu", "cpu"] },
        "options": options::schema(),
    })
}

/// Junta objetos de propriedades do JSON Schema.
fn merged(parts: &[Value]) -> Value {
    let mut all = serde_json::Map::new();
    for part in parts {
        if let Some(obj) = part.as_object() {
            all.extend(obj.clone());
        }
    }
    Value::Object(all)
}

fn tools() -> Value {
    let read_only = json!({ "readOnlyHint": true, "openWorldHint": false });
    let writes = json!({ "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false });
    let mut options_schema = options::schema();
    options_schema["description"] = json!(
        "As opções avançadas (as da aba Avançado), nome → valor. Só as da tarefa do projeto valem: veja list_options. \
         Os números fora da faixa são presos na faixa."
    );
    let mut train = train_properties();
    train["options"] = options_schema.clone();
    let mut create = merged(&[
        json!({
            "name": { "type": "string", "description": "O nome do projeto." },
            "task": { "type": "string", "enum": task_keys(), "description": tasks_text() },
        }),
        data_properties(),
        train.clone(),
    ]);
    create["options"] = options_schema.clone();
    let update = merged(&[
        json!({
            "project": project_arg(),
            "name": { "type": "string", "description": "O nome novo." },
            "reset_options": { "type": "boolean", "description": "Volta todas as opções avançadas ao padrão da tarefa (antes de aplicar `options`)." },
            "copies_enabled": { "type": "boolean", "description": "Liga ou desliga as cópias com filtros no treino (as receitas ficam como estão)." },
            "copies": { "type": "array", "items": { "type": "object" }, "description": "Troca as receitas das cópias (como get_project.copies.active[].recipe: flip, rotation, brightness, contrast, saturation, size_min...)." },
            "chain": { "type": "object", "description": "A cadeia no teste (detecção, segmentação, pontos-chave): o recorte de cada caixa vai para o modelo de outro projeto (classificação, vários rótulos, semelhança ou anomalia, com um treino pronto). `project`: o nome ou o id (vazio desliga); `align`: nos pontos-chave, os dois pontos (de 1) que ficam na horizontal antes do recorte, como \"1-2\"; `margin`: a folga em volta da caixa (0,1 = 10%).", "properties": { "project": { "type": "string" }, "align": { "type": "string" }, "margin": { "type": "number", "minimum": 0, "maximum": 1 } } },
        }),
        data_properties(),
        train.clone(),
    ]);
    let mut train_tool = merged(&[json!({ "project": project_arg() }), train]);
    train_tool["options"] = options_schema;
    json!([
        {
            "name": "list_projects",
            "title": "Listar os projetos",
            "description": "Os projetos do Lerdo: nome, id, tarefa (classificação, vários rótulos, detecção, segmentação, \
                pontos-chave, anomalia, semelhança, movimento, tabela, série no tempo ou padrões) e o último treino.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": read_only,
        },
        {
            "name": "get_project",
            "title": "Ver um projeto",
            "description": "Os dados de um projeto: as pastas das imagens e das anotações, a pasta e o arquivo do ONNX, \
                as opções de treino (com as avançadas), os modelos possíveis, as cópias com filtros, o último treino e a \
                conferência dos dados.",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
        },
        {
            "name": "list_options",
            "title": "Opções avançadas",
            "description": "As opções avançadas que valem para a tarefa do projeto (as da aba Avançado): o nome, o grupo, \
                o tipo e a faixa, o padrão, o valor atual e a dica de cada uma. Mude com update_project (ou train) em `options`.",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
        },
        {
            "name": "field_help",
            "title": "Ajuda dos campos",
            "description": "O texto do modo de ajuda (o \"?\" da barra lateral e um clique no campo) de cada campo da tela (Treino, Cópias, Testar, Dados, Novo projeto,                 Ambiente e Anotar): o que o campo é e o que muda ao subir ou baixar o valor (ou ligar e desligar). As                 opções do Avançado têm o mesmo, em up/down, no list_options.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": read_only,
        },
        {
            "name": "create_project",
            "title": "Criar um projeto",
            "description": "Cria um projeto com os dados (as pastas são conferidas) e, se vierem, as opções de treino. \
                Volta o projeto criado (como get_project). Não treina: chame train depois.",
            "inputSchema": { "type": "object", "properties": create, "required": ["name", "task"] },
            "annotations": writes,
        },
        {
            "name": "update_project",
            "title": "Mudar um projeto",
            "description": "Muda o nome, os dados, a pasta do ONNX, as opções de treino, as opções avançadas (`options`) \
                e as cópias de um projeto, e grava. Só o que vier muda; a tarefa não muda. Recusa durante o treino do projeto.",
            "inputSchema": { "type": "object", "properties": update, "required": ["project"] },
            "annotations": writes,
        },
        {
            "name": "list_runs",
            "title": "Comparar os treinos",
            "description": "Os treinos de um projeto (como a aba Comparar): parâmetros, o melhor resultado e a época dele, \
                a perda final, a duração e o tempo médio do ONNX por imagem (ms, CPU).",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
        },
        {
            "name": "train",
            "title": "Treinar",
            "description": "Começa um treino do projeto (um por vez) e volta logo: acompanhe com training_status. \
                Os parâmetros que faltarem ficam os do projeto; os passados (inclusive `options`) ficam gravados nele.",
            "inputSchema": { "type": "object", "properties": train_tool, "required": ["project"] },
            "annotations": writes,
        },
        {
            "name": "training_status",
            "title": "Andamento do treino",
            "description": "O treino em andamento (ou o último) do projeto: a situação, a etapa, as métricas de cada época, \
                o fim do log e, concluído, o ONNX, a velocidade dele e o resultado por classe (precisão, recall, F1 ou AP \
                de cada classe e, na classificação, a matriz de confusão).",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
        },
        {
            "name": "stop_training",
            "title": "Parar o treino",
            "description": "Para o treino em andamento (o ONNX não sai).",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
        },
        {
            "name": "predict",
            "title": "Testar o ONNX",
            "description": "Roda o ONNX do último treino (pelo ONNX Runtime, na CPU) em imagens. Conforme a tarefa: `top` \
                (as categorias mais prováveis), `labels` (vários rótulos), `boxes` (x, y, w, h de 0 a 1, com `polygon` na \
                segmentação e `keypoints` [x, y, confiança] nos pontos-chave), `score`/`anomalous`/`heatmap` (anomalia: a \
                imagem com o mapa) ou `neighbors` (semelhança). Toda imagem traz `uncertainty` (a dúvida, de 0 a 1) e o \
                tempo (ms). Sem `images` nem `folder`, usa imagens do próprio projeto (com a resposta esperada). O teste \
                em ladrilhos segue as opções do projeto. Com a cadeia (a do projeto, ou `chain`), cada caixa traz `chain`: a \
                resposta do segundo modelo sobre o recorte (`text`, `top`, `labels`, `anomalous`, `neighbors`, `ms`), e a imagem \
                traz `chain_ms`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "images": { "type": "array", "items": { "type": "string" }, "description": "Caminhos de imagens (até 200)." },
                    "folder": { "type": "string", "description": "Uma pasta: as imagens dela e das subpastas (até 200)." },
                    "sample": { "type": "integer", "minimum": 1, "maximum": 200, "description": "Sem `images`: quantas imagens do projeto (padrão 12)." },
                    "threshold": { "type": "number", "minimum": 0, "maximum": 1, "description": "Caixas: a confiança mínima (padrão 0,5)." },
                    "sort_by_uncertainty": { "type": "boolean", "description": "As mais duvidosas primeiro." },
                    "chain": { "type": "object", "description": "Só neste teste (sem gravar), a cadeia no lugar da do projeto (detecção, segmentação, pontos-chave): o recorte de cada caixa vai para o modelo de outro projeto (classificação, vários rótulos, semelhança ou anomalia, com um treino pronto). `project`: o nome ou o id (vazio desliga); `align`: nos pontos-chave, os dois pontos (de 1) que ficam na horizontal antes do recorte, como \"1-2\"; `margin`: a folga em volta da caixa (0,1 = 10%).", "properties": { "project": { "type": "string" }, "align": { "type": "string" }, "margin": { "type": "number", "minimum": 0, "maximum": 1 } } }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "inspect_table",
            "title": "Ler uma tabela",
            "description": "Lê uma tabela (a de um projeto, ou um arquivo CSV, Excel, Parquet, SQLite ou DuckDB, ou um \
                PostgreSQL ou MySQL pelo endereço postgresql://usuario@servidor:5432/banco, com a senha gravada no app) como a aba Dados: \
                as colunas com o tipo descoberto (número, categoria, data, texto, identificador), os vazios e os valores \
                diferentes, os avisos (uma coluna que entrega a resposta, a classe rara, o identificador), a coluna a prever \
                sugerida e as primeiras linhas. Com `task` (ou o projeto), diz se os dados servem para a tarefa e como.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "file": { "type": "string", "description": "Sem projeto: o arquivo (.csv, .xlsx, .parquet, .sqlite ou .db)." },
                    "table": { "type": "string", "description": "A aba do Excel ou a tabela do SQLite (vazio: a primeira)." },
                    "query": { "type": "string", "description": "No SQLite: uma consulta SELECT no lugar da tabela." },
                    "target": { "type": "string", "description": "A coluna a prever (ou, nos padrões, só para medir)." },
                    "task": { "type": "string", "enum": ["tabular", "forecast", "patterns"], "description": "Sem projeto: a tarefa (padrão tabular)." },
                    "rows": { "type": "integer", "minimum": 0, "maximum": 50, "description": "Quantas linhas de amostra (padrão 5)." }
                }
            },
            "annotations": read_only,
        },
        {
            "name": "predict_table",
            "title": "Prever numa tabela",
            "description": "Roda o ONNX do último treino de um projeto de tabela numa tabela (a do projeto, ou `file` com as \
                mesmas colunas). Tabela: a previsão de cada linha (com a `confiança` nas categorias) e, se a tabela tiver a \
                resposta, o acerto ou o erro e as métricas (`validation`: só as linhas da validação do treino). Série no \
                tempo: a previsão dos próximos passos de cada série, com a faixa (os quantis). Na tabela, o `por quê` de \
                cada linha: as 3 colunas que mais pesaram (quanto a chance ou o valor mudaria com a coluna no valor típico \
                do treino; num texto livre, a palavra). Padrões: o `grupo` de cada \
                linha, a `nota` (quanto foge do normal), se é `estranha` e o `por quê`, as mais estranhas primeiro, e o que \
                cada grupo tem. `save` grava o CSV com as colunas da previsão.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "file": { "type": "string", "description": "Outra tabela com as mesmas colunas (vazio: a do projeto)." },
                    "table": { "type": "string", "description": "Com `file`: a aba do Excel ou a tabela do SQLite." },
                    "query": { "type": "string", "description": "Com `file` no SQLite: a consulta SELECT." },
                    "validation": { "type": "boolean", "description": "Tabela: só as linhas da validação do último treino (as que o modelo não viu)." },
                    "threshold": { "type": "number", "minimum": 0.01, "maximum": 0.99, "description": "Tabela de duas classes: o ponto de corte (a chance da classe positiva a partir da qual a resposta é ela; padrão 0,5). Fica gravado no .json e no ONNX do modelo (o label do ONNX já sai com ele) e vale nas próximas previsões; o explain mostra a curva da validação (precisão e revocação em cada ponto)." },
                    "weights": { "type": "object", "additionalProperties": { "type": "number", "exclusiveMinimum": 0 }, "description": "Tabela de três classes ou mais: o peso de cada classe ({\"classe\": 2}; 1 = como o modelo aprendeu; as que faltam ficam como estão). A classe vem da maior chance × peso: um peso maior faz o modelo responder mais aquela classe. Fica gravado no .json e no ONNX; o explain mostra os pesos de melhor F1 médio na validação (class_weights.best)." },
                    "save": { "type": "string", "description": "Grava a tabela com a previsão neste CSV." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "Quantas linhas voltam (padrão 20)." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "explain",
            "title": "Explicar o modelo de uma tabela",
            "description": "O que o modelo do último treino de um projeto de tabela aprendeu, pelo .json ao lado do ONNX. \
                Tabela: quanto cada coluna pesa (`importance`), as métricas da validação e o modelo escolhido. Série no \
                tempo: as colunas da data, do valor e da série, o horizonte, o modelo e o erro (MASE, sMAPE, a cobertura da \
                faixa). Padrões: o que cada grupo tem de diferente (`profiles`), a silhueta de cada número de grupos, a nota \
                a partir da qual a linha é estranha e o normal de cada coluna (`stats`).",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
        },
        {
            "name": "suggest_labeling",
            "title": "O que rotular primeiro",
            "description": "Aprendizado ativo: roda o ONNX do projeto nas imagens de uma pasta (ainda sem rótulo) e devolve \
                as `count` em que o modelo tem mais dúvida, com a resposta dele. Rotular essas e pô-las nos dados do \
                projeto ensina mais, com menos trabalho, que rotular ao acaso.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "folder": { "type": "string", "description": "A pasta com as imagens sem rótulo (e as subpastas)." },
                    "count": { "type": "integer", "minimum": 1, "maximum": 500, "description": "Quantas sugerir (padrão 20)." }
                },
                "required": ["project", "folder"]
            },
            "annotations": read_only,
        },
        {
            "name": "list_images",
            "title": "Imagens para anotar",
            "description": "As imagens de um projeto de detecção (YOLO ou `annotate`), na ordem da aba Anotar, com quais já \
                foram anotadas (têm o .txt, mesmo vazio) e quantas caixas cada uma tem. Para anotar: list_images com \
                filter unseen, olhe cada imagem e grave com set_annotations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "filter": { "type": "string", "enum": ["all", "unseen", "seen"], "description": "Todas (padrão), só as não anotadas ou só as anotadas." },
                    "offset": { "type": "integer", "minimum": 0 },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "Padrão 100." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "get_annotations",
            "title": "Ver as anotações de uma imagem",
            "description": "As formas de uma imagem (a classe e x, y, w, h de 0 a 1, o canto de cima à esquerda, e em pixels; \
                na segmentação, `polygon` com os vértices [x, y]; nos pontos-chave, `points` com [x, y, v] por ponto, v 2 visível, \
                1 escondido, 0 fora), o tamanho dela, se já foi anotada, as classes do projeto e, nos pontos-chave, os nomes \
                dos pontos e o esqueleto.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "image": { "type": "string", "description": "O caminho da imagem, ou o caminho dentro da pasta das imagens (como em list_images)." }
                },
                "required": ["project", "image"]
            },
            "annotations": read_only,
        },
        {
            "name": "set_annotations",
            "title": "Gravar as anotações de uma imagem",
            "description": "Troca todas as formas de uma imagem (grava o .txt do YOLO ou o .json do COCO, como a aba Anotar). \
                `boxes` vazio marca a imagem como vista e sem objetos. Cada uma: `class` (o nome ou o número) e x, y, w, h (de 0 \
                a 1, o canto de cima à esquerda, a largura e a altura; com units pixels, em pixels). Na segmentação, `polygon` \
                ([[x, y], ...], pelo menos 3; a caixa sai dele e x, y, w, h podem faltar). Nos pontos-chave, `points` \
                ([[x, y, v], ...] na ordem dos pontos do projeto; v 2 visível, 1 escondido, 0 fora). A tela mostra na hora.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "image": { "type": "string", "description": "O caminho da imagem, ou o caminho dentro da pasta das imagens." },
                    "boxes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "class": { "type": ["string", "integer"] },
                                "x": { "type": "number" }, "y": { "type": "number" }, "w": { "type": "number" }, "h": { "type": "number" },
                                "polygon": { "type": "array", "items": { "type": "array", "items": { "type": "number" } } },
                                "points": { "type": "array", "items": { "type": "array", "items": { "type": "number" } } }
                            },
                            "required": ["class"]
                        }
                    },
                    "units": { "type": "string", "enum": ["normalized", "pixels"], "description": "Padrão normalized (0 a 1)." },
                    "add_missing_classes": { "type": "boolean", "description": "Uma classe com nome novo vira uma classe do projeto (senão é erro)." }
                },
                "required": ["project", "image", "boxes"]
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
        },
        {
            "name": "edit_classes",
            "title": "Classes da anotação",
            "description": "Acrescenta classes (no fim: o número delas é a posição), troca nomes (as caixas guardam o número: \
                nenhuma muda) e muda a pergunta em inglês de cada classe (para suggest_annotations). Nos pontos-chave, \
                `point_names` grava os pontos de cada objeto (a lista inteira, na ordem: pontos novos só no fim, os que existem \
                só mudam de nome) e `skeleton` as ligações ([[1, 2], [2, 3]], contando de 1). Volta as classes, as perguntas \
                e os pontos.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "add": { "type": "array", "items": { "type": "string" } },
                    "rename": { "type": "array", "items": { "type": "object", "properties": { "from": { "type": ["string", "integer"] }, "to": { "type": "string" } }, "required": ["from", "to"] } },
                    "prompts": { "type": "object", "additionalProperties": { "type": "string" }, "description": "A pergunta em inglês de cada classe (o nome da classe → o texto, como {\"carro\": \"car\"}), que o OWLv2 e o Grounding DINO usam em suggest_annotations. Vazio volta a usar o nome." },
                    "point_names": { "type": "array", "items": { "type": "string" }, "description": "Pontos-chave: os nomes de todos os pontos, na ordem." },
                    "skeleton": { "type": "array", "items": { "type": "array", "items": { "type": "integer" } }, "description": "Pontos-chave: as ligações, contando os pontos de 1." }
                },
                "required": ["project"]
            },
            "annotations": writes,
        },
        {
            "name": "suggest_annotations",
            "title": "Sugerir caixas",
            "description": "Caixas sugeridas para anotar, como o botão Sugerir da aba Anotar: o modelo do projeto (depois do \
                primeiro treino) ou um modelo que acha objetos pelo texto em inglês de cada classe, sem treino (OWLv2 ou \
                Grounding DINO, SAM 3 ou Qwen3-VL, locais; na segmentação o SAM 3 também dá o contorno e nos pontos-chave o ViTPose e o MediaPipe dão os pontos; a primeira vez baixa cerca de 600 MB e pode levar minutos). NÃO grava nada: \
                confira as caixas (cada uma traz a confiança) e grave as certas com set_annotations, que aceita a mesma \
                forma (class, x, y, w, h). As perguntas de cada classe mudam em edit_classes (prompts). O padrão da \
                fonte, da confiança e do limite de caixas está nas opções (list_options, grupo \"Sugestões na anotação\").",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "images": { "type": "array", "items": { "type": "string" }, "description": "As imagens (relativas à pasta das imagens, como em list_images). Sem elas, as primeiras ainda não anotadas." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Sem `images`: quantas não anotadas (padrão 10)." },
                    "source": { "type": "string", "enum": ["auto", "project", "owlv2", "gdino", "sam3", "qwen3vl", "vitpose", "mediapipe-face", "mediapipe-hand"], "description": "De onde vêm (padrão: a opção suggest_source do projeto). auto: na detecção, o modelo do projeto se já treinou, senão o OWLv2; na segmentação, o SAM 3 (caixa e contorno; repositório fechado: pede o token do Hugging Face); nos pontos-chave, o ViTPose (17 pontos do corpo). qwen3vl: caixas por texto, pesado. mediapipe-face/-hand: 478/21 pontos." },
                    "threshold": { "type": "number", "minimum": 0.01, "maximum": 0.99, "description": "A confiança mínima (padrão: a opção suggest_threshold)." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "measure_suggestions",
            "title": "Medir as sugestões",
            "description": "Mede as fontes de sugestão (como o Medir da aba Anotar): pede sugestões em imagens já anotadas e compara com as caixas delas. Volta, para cada fonte, a precisão (quantas sugestões estão certas), o recall (quantas caixas anotadas foram achadas) e o F1 no limiar das opções, o limiar com o melhor F1 e o recall sem olhar a classe. Uma sugestão acerta se cobre (IoU >= 0,5) uma caixa da mesma classe. Use para escolher a fonte (suggest_source) e a confiança mínima (suggest_threshold) pelo número.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "sources": { "type": "array", "items": { "type": "string", "enum": ["auto", "project", "owlv2", "gdino"] }, "description": "As fontes a medir, uma depois da outra (padrão: a das opções). O modelo do projeto só depois de um treino; ele já viu as imagens do treino, então o número dele sai otimista." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "Quantas imagens anotadas (padrão: a opção suggest_measure), espalhadas pela pasta." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "rank_doubtful",
            "title": "As imagens mais duvidosas",
            "description": "O aprendizado ativo (como o Duvidosas da aba Anotar): o modelo do projeto olha as imagens ainda não vistas e volta da mais duvidosa para a menos. A dúvida (0 a 1) é maior quando há caixas com a confiança perto de 50%. Anotar primeiro as duvidosas ensina mais por imagem anotada. Só na detecção, depois de um treino. A tela passa a seguir essa ordem no Próxima não anotada.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "limit": { "type": "integer", "minimum": 1, "maximum": 2000, "description": "Quantas imagens não vistas olhar (padrão 300), espalhadas pela pasta." },
                    "top": { "type": "integer", "minimum": 1, "maximum": 2000, "description": "Quantas voltar na lista (padrão 50)." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "import_videos",
            "title": "Importar vídeos",
            "description": "Tira imagens de vídeos para o projeto, como o Importar vídeos da aba Galeria: um quadro a cada                 `every` segundos, gravado como <vídeo>__<segundos>s.jpg. Nos projetos com uma pasta por categoria, os quadros                 entram na pasta `category` (criada se preciso); nos outros, na pasta das imagens, para anotar. No treino, os                 quadros de um mesmo vídeo ficam juntos (o vídeo inteiro no treino ou na validação). Precisa das DLLs do FFmpeg                 na pasta runtime do Lerdo. Pode levar minutos com vídeos longos.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "videos": { "type": "array", "items": { "type": "string" }, "description": "Os caminhos completos dos vídeos (mp4, mkv, mov, avi, webm...)." },
                    "every": { "type": "number", "minimum": 0.1, "maximum": 600, "description": "Um quadro a cada quantos segundos (padrão 1)." },
                    "max_side": { "type": "integer", "minimum": 0, "maximum": 8192, "description": "O lado maior de cada imagem em pixels, sem cortar nem esticar (padrão 1280; 0: o do vídeo)." },
                    "category": { "type": "string", "description": "A categoria (pasta) dos quadros, nos projetos com uma pasta por categoria." }
                },
                "required": ["project", "videos"]
            },
            "annotations": writes,
        },
        {
            "name": "search_datasets",
            "title": "Buscar datasets prontos",
            "description": "Procura bases de imagens prontas para treinar, como a página Datasets prontos: no Hugging Face (a API pública, os mais baixados primeiro), numa lista de bases conhecidas (COCO, Open Images, VisA, MVTec...) e, quando há a chave em Chaves de acesso, no Roboflow Universe (id roboflow:espaco/projeto/versao) e no Kaggle (id kaggle:autor/nome). Cada uma traz a licença e `commercial`: yes (pode usar num produto), conditions (pode, com condições como o crédito ou a mesma licença numa base derivada), no (só pesquisa ou não comercial) ou unknown (sem licença declarada: confira na página). A licença é a que o autor declarou; imagens coletadas da internet podem ter direitos próprios. Não baixa nada.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "O que o modelo vai reconhecer (em inglês acha mais: helmet, cat, defect). Vazio: os mais baixados da tarefa." },
                    "task": { "type": "string", "enum": task_keys(), "description": "Só as bases desta tarefa (sem ela: qualquer uma de imagem)." },
                    "commercial_only": { "type": "boolean", "description": "Só as que deixam o uso comercial (yes e conditions)." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Quantas voltam (padrão 20)." }
                }
            },
            "annotations": read_only,
        },
        {
            "name": "download_dataset",
            "title": "Baixar dataset e criar projeto",
            "description": "Baixa um dataset do Hugging Face, do Roboflow Universe ou do Kaggle (o `id` de search_datasets; os dois últimos pedem a chave em Chaves de acesso e vêm num zip inteiro) e cria um projeto do Lerdo com ele, como o Baixar e criar projeto da página Datasets prontos. Converte o parquet do Hugging Face (imagem com ClassLabel vira uma pasta por classe; objetos com bbox viram YOLO; lista de rótulos vira o CSV de vários rótulos) e os arquivos soltos (COCO, YOLO, pastas por classe). Com `plan: true`, só diz o que tem (a tarefa, as classes, o tamanho) sem baixar. Com `max_images`, baixa uma amostra (na classificação, um pouco de cada classe). Grava a página e a licença no FONTE.txt da pasta. Pode levar minutos com datasets grandes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "O dataset no Hugging Face (autor/nome)." },
                    "task": { "type": "string", "enum": task_keys(), "description": "A tarefa pedida (sem ela: a que os dados permitem)." },
                    "max_images": { "type": "integer", "minimum": 0, "description": "No máximo quantas imagens (padrão 1000; 0: todas)." },
                    "name": { "type": "string", "description": "O nome do projeto (padrão: o do dataset)." },
                    "plan": { "type": "boolean", "description": "Só dizer o que o dataset tem, sem baixar." }
                },
                "required": ["id"]
            },
            "annotations": writes,
        },
        {
            "name": "watch_video",
            "title": "Analisar um vídeo (alertas)",
            "description": "Como o Analisar da aba Câmera, num vídeo gravado: roda o modelo do projeto (detecção, segmentação ou pontos-chave; e a cadeia da aba Testar, se houver) a cada `every` segundos, segue cada objeto entre os quadros e gera um alerta quando um objeto da regra fica `min_seconds` seguidos em cena (um por objeto; `cooldown` segundos sem outro da mesma classe). Cada alerta volta com o tempo no vídeo, o objeto seguido, a classe, a confiança, a resposta da cadeia, a caixa (0 a 1) e a foto com a caixa; fica na lista da aba Câmera para uma pessoa revisar. Sem os campos da regra, vale a configuração da aba Câmera (nada dela muda). Volta também os alertas por hora, útil para medir os alarmes falsos. A câmera ao vivo (RTSP) roda só pela tela. Pode levar minutos.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "video": { "type": "string", "description": "O caminho completo do vídeo (mp4, mkv, mov, avi, webm...)." },
                    "classes": { "type": "array", "items": { "type": "string" }, "description": "As classes que viram alerta (vazio: qualquer uma)." },
                    "chain_labels": { "type": "array", "items": { "type": "string" }, "description": "Com a cadeia: as respostas do segundo modelo que viram alerta (vazio: qualquer uma)." },
                    "min_seconds": { "type": "number", "minimum": 0, "maximum": 3600, "description": "Os segundos seguidos em cena antes do alerta." },
                    "cooldown": { "type": "number", "minimum": 0, "maximum": 86400, "description": "Os segundos sem outro alerta da mesma classe." },
                    "every": { "type": "number", "minimum": 0.04, "maximum": 60, "description": "Os segundos de vídeo entre os quadros analisados." },
                    "threshold": { "type": "number", "minimum": 0.01, "maximum": 0.99, "description": "A confiança mínima das caixas." }
                },
                "required": ["project", "video"]
            },
            "annotations": writes,
        },
        {
            "name": "list_alerts",
            "title": "Os alertas da câmera",
            "description": "Os alertas da aba Câmera do projeto (do vídeo e da câmera ao vivo), do mais novo para o mais velho, com a revisão de cada um (`verdict`: confirmado, descartado ou vazio, falta revisar) e a conta da revisão. A `key` de cada alerta serve no review_alert.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "limit": { "type": "integer", "minimum": 1, "maximum": 5000, "description": "Quantos voltar (padrão 100)." },
                    "pending": { "type": "boolean", "description": "Só os que faltam revisar." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "review_alert",
            "title": "Revisar um alerta",
            "description": "Marca a revisão de um alerta da câmera, como o Confirmar e o Descartar da aba Câmera: `confirmado` (o alerta está certo), `descartado` (alarme falso) ou vazio (desfaz). Um alerta é um pedido de olhar: a revisão é de uma pessoa; marque só o que o usuário decidiu.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "key": { "type": "string", "description": "A `key` do alerta (do list_alerts ou do watch_video)." },
                    "verdict": { "type": "string", "enum": ["confirmado", "descartado", ""], "description": "A revisão." }
                },
                "required": ["project", "key", "verdict"]
            },
            "annotations": writes,
        },
        {
            "name": "list_segments",
            "title": "Trechos dos vídeos (movimento)",
            "description": "Num projeto de movimento: os vídeos da pasta, os trechos marcados em cada um (o começo e o fim em segundos, a classe e se é uma referência para a comparação pelo DTW), quais foram revistos (o tempo fora dos trechos conta como \"nada\") e o resumo dos dados.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": project_arg() },
                "required": ["project"]
            },
            "annotations": read_only,
        },
        {
            "name": "edit_segments",
            "title": "Marcar trechos (movimento)",
            "description": "Num projeto de movimento, como a aba Trechos: `add` junta um trecho (`video`, `start`, `end` em segundos, `class`, `reference` opcional; a classe nova é criada), `remove` apaga o trecho de número `index` (de 0, na ordem do list_segments) e `seen` marca o vídeo como revisto sem movimento (tudo vira \"nada\"). Marque só o que se vê no vídeo.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "action": { "type": "string", "enum": ["add", "remove", "seen"] },
                    "video": { "type": "string", "description": "O vídeo, pelo caminho dentro da pasta (como o list_segments mostra)." },
                    "start": { "type": "number" },
                    "end": { "type": "number" },
                    "class": { "type": "string" },
                    "reference": { "type": "boolean" },
                    "index": { "type": "integer", "minimum": 0 }
                },
                "required": ["project", "action", "video"]
            },
            "annotations": writes,
        },
        {
            "name": "environment",
            "title": "Ambiente de treino",
            "description": "O ambiente Python do Lerdo: se está pronto, a placa, as versões e a pasta.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": read_only,
        }
    ])
}

fn call(name: &str, args: &Value, poster: &Poster) -> Result<Value, String> {
    match name {
        "list_projects" => Ok(list_projects()),
        "get_project" => get_project(&find_project(args)?),
        "list_options" => {
            let project = find_project(args)?;
            Ok(json!({ "project": project.name, "task": project.task.key(), "options": options::docs(project.task, &project.train.advanced) }))
        }
        "field_help" => Ok(json!({ "fields": crate::help::fields_json() })),
        "create_project" => create_project(args, poster),
        "update_project" => update_project(args, poster),
        "list_runs" => Ok(list_runs(&find_project(args)?)),
        "train" => train(args, poster),
        "training_status" => training_status(&find_project(args)?, poster),
        "stop_training" => on_ui(poster, |ui| crate::generated::principal::agent_stop(ui)),
        "predict" => predict(args),
        "inspect_table" => inspect_table(args),
        "predict_table" => predict_table(args),
        "explain" => explain(args),
        "suggest_labeling" => suggest_labeling(args),
        "list_images" => list_images(args),
        "get_annotations" => get_annotations(args),
        "set_annotations" => set_annotations(args, poster),
        "edit_classes" => edit_classes(args, poster),
        "suggest_annotations" => suggest_annotations(args, poster),
        "measure_suggestions" => measure_suggestions(args, poster),
        "rank_doubtful" => rank_doubtful(args, poster),
        "import_videos" => import_videos(args, poster),
        "search_datasets" => search_datasets(args),
        "download_dataset" => download_dataset(args, poster),
        "environment" => Ok(environment()),
        "watch_video" => watch_video(args),
        "list_alerts" => list_alerts(args),
        "review_alert" => review_alert(args),
        "list_segments" => list_segments(args),
        "edit_segments" => edit_segments(args, poster),
        _ => Err(format!("Ferramenta desconhecida: {name}")),
    }
}

fn alert_json(alert: &crate::watch::Alert) -> Value {
    let mut v = serde_json::to_value(alert).unwrap_or(Value::Null);
    v["key"] = json!(alert.key());
    v["verdict"] = json!(alert.verdict);
    v
}

/// O `watch` num vídeo gravado, até o fim: os alertas ficam na lista da aba Câmera.
fn watch_video(args: &Value) -> Result<Value, String> {
    let mut project = find_project(args)?;
    if crate::session::training() {
        return Err("Há um treino rodando: espere ele terminar (o vídeo usa o mesmo computador).".into());
    }
    let video = args.get("video").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    if video.is_empty() || crate::watch::is_live(video) {
        return Err("Diga o caminho de um vídeo gravado (`video`); a câmera ao vivo roda pela aba Câmera.".into());
    }
    let list = |key: &str| args.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
    let w = &mut project.watch;
    w.source = video.to_string();
    if let Some(classes) = list("classes") {
        w.classes = classes;
    }
    if let Some(labels) = list("chain_labels") {
        w.chain_labels = labels;
    }
    for (key, field) in [("min_seconds", &mut w.min_seconds), ("cooldown", &mut w.cooldown), ("every", &mut w.every), ("threshold", &mut w.threshold)] {
        if let Some(n) = args.get(key).and_then(Value::as_f64) {
            *field = n;
        }
    }
    let (process, rx, run) = crate::watch::start(&project)?;
    let (mut alerts, mut summary, mut opened, mut error, mut last_line) = (Vec::new(), Value::Null, Value::Null, None, String::new());
    let deadline = Instant::now() + Duration::from_secs(3 * 3600);
    loop {
        let Ok(out) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) else {
            process.kill();
            return Err("O vídeo passou de 3 horas de análise: parado.".into());
        };
        match out {
            Output::Event(v) => match crate::watch::parse(&v, &run) {
                Some(crate::watch::Event::Alert(alert)) => {
                    crate::watch::record(&project, &alert)?;
                    alerts.push(alert);
                }
                Some(crate::watch::Event::Opened { .. }) => opened = v,
                Some(crate::watch::Event::Done { .. }) => summary = v,
                Some(crate::watch::Event::Error(e)) => error = Some(e),
                _ => {}
            },
            Output::Line(line) => last_line = line,
            Output::Exit(code) => {
                if error.is_none() && code != Some(0) {
                    error = Some(if last_line.is_empty() { format!("O Python saiu com o código {code:?}.") } else { last_line });
                }
                break;
            }
        }
    }
    if let Some(e) = error {
        return Err(format!("A análise falhou: {e}"));
    }
    let field = |v: &Value, key: &str| v.get(key).cloned().unwrap_or(Value::Null);
    Ok(json!({
        "project": project.name,
        "video": video,
        "width": field(&opened, "width"),
        "height": field(&opened, "height"),
        "fps": field(&opened, "fps"),
        "seconds": field(&summary, "seconds"),
        "frames": field(&summary, "frames"),
        "objects": field(&summary, "objects"),
        "alerts_per_hour": field(&summary, "alerts_per_hour"),
        "avg_ms": field(&summary, "avg_ms"),
        "rule": {
            "classes": crate::watch::split_list(&project.watch.classes),
            "chain_labels": crate::watch::split_list(&project.watch.chain_labels),
            "min_seconds": project.watch.min_seconds,
            "cooldown": project.watch.cooldown,
            "every": project.watch.every,
            "threshold": project.watch.threshold,
            "chain": chain_json(&project),
        },
        "alerts": alerts.iter().map(alert_json).collect::<Vec<_>>(),
        "note": "Cada alerta está na aba Câmera para uma pessoa revisar (Confirmar ou Descartar).",
    }))
}

fn list_alerts(args: &Value) -> Result<Value, String> {
    let project = find_project(args)?;
    let all = crate::watch::alerts(&project);
    let (confirmed, discarded, pending) = crate::watch::review_counts(&all);
    let only_pending = args.get("pending").and_then(Value::as_bool) == Some(true);
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(100).clamp(1, 5000) as usize;
    let list: Vec<Value> = all.iter().filter(|a| !only_pending || a.verdict.is_empty()).take(limit).map(alert_json).collect();
    Ok(json!({
        "project": project.name,
        "total": all.len(),
        "confirmed": confirmed,
        "discarded": discarded,
        "pending": pending,
        "alerts": list,
    }))
}

fn review_alert(args: &Value) -> Result<Value, String> {
    let project = find_project(args)?;
    let key = args.get("key").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    let verdict = args.get("verdict").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    let alert = crate::watch::alerts(&project).into_iter().find(|a| a.key() == key).ok_or_else(|| format!("Alerta não encontrado: {key}"))?;
    crate::watch::review(&project, key, verdict)?;
    Ok(json!({ "project": project.name, "key": key, "label": alert.label, "verdict": verdict }))
}

fn motion_project(args: &Value) -> Result<Project, String> {
    let project = find_project(args)?;
    if project.task != Task::Motion {
        return Err(format!("{} não é de movimento.", project.name));
    }
    Ok(project)
}

fn list_segments(args: &Value) -> Result<Value, String> {
    let project = motion_project(args)?;
    let marks = crate::motion::Segments::load(&project);
    let videos: Vec<Value> = crate::motion::videos(std::path::Path::new(&project.data.dir))
        .into_iter()
        .map(|v| {
            let seen = marks.videos.get(&v);
            json!({ "video": v, "seen": seen.is_some(), "segments": seen.map(|m| m.segments.clone()).unwrap_or_default() })
        })
        .collect();
    let (ok, summary) = crate::motion::summary(&project);
    Ok(json!({
        "project": project.name,
        "classes": marks.classes,
        "file": project.data.segments_path(),
        "videos": videos,
        "ready": ok,
        "summary": summary,
    }))
}

fn edit_segments(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = motion_project(args)?;
    let video = args.get("video").and_then(Value::as_str).map(str::trim).unwrap_or_default().replace('\\', "/");
    if !crate::motion::videos(std::path::Path::new(&project.data.dir)).contains(&video) {
        return Err(format!("Vídeo não encontrado na pasta do projeto: {video} (veja o list_segments)."));
    }
    let mut marks = crate::motion::Segments::load(&project);
    let num = |key: &str| args.get(key).and_then(Value::as_f64).ok_or_else(|| format!("Falta `{key}` (segundos)."));
    match args.get("action").and_then(Value::as_str).unwrap_or_default() {
        "add" => {
            let class = args.get("class").and_then(Value::as_str).unwrap_or_default();
            let reference = args.get("reference").and_then(Value::as_bool).unwrap_or(false);
            marks.add(&video, num("start")?, num("end")?, class, reference)?;
        }
        "remove" => {
            let index = args.get("index").and_then(Value::as_u64).ok_or("Falta `index` (o número do trecho, de 0).")? as usize;
            marks.remove(&video, index)?;
        }
        "seen" => marks.mark_seen(&video),
        other => return Err(format!("Ação desconhecida: {other} (add, remove ou seen).")),
    }
    marks.save(&project)?;
    // A aba Trechos e o resumo dos dados, se o projeto estiver aberto.
    let id = project.id.clone();
    let _ = on_ui(poster, move |ui| {
        crate::generated::principal::agent_project_changed(ui, &id);
        Ok(Value::Null)
    });
    let segments = marks.videos.get(&video).map(|m| m.segments.clone()).unwrap_or_default();
    Ok(json!({ "project": project.name, "video": video, "segments": segments, "classes": marks.classes }))
}

/// Roda `job` na thread da tela e espera a resposta.
fn on_ui(poster: &Poster, job: impl FnOnce(&mut Ui) -> Result<Value, String> + Send + 'static) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    poster.post(move |ui| {
        let _ = tx.send(job(ui));
    });
    rx.recv_timeout(Duration::from_secs(20)).map_err(|_| "A tela do Lerdo não respondeu (um diálogo aberto?).".to_string())?
}

fn find_project(args: &Value) -> Result<Project, String> {
    let wanted = args.get("project").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    if wanted.is_empty() {
        return Err("Diga o projeto (`project`: o nome ou o id).".into());
    }
    let projects = store::list();
    projects
        .iter()
        .find(|p| p.id == wanted)
        .or_else(|| projects.iter().find(|p| p.name.eq_ignore_ascii_case(wanted)))
        .cloned()
        .ok_or_else(|| {
            let names: Vec<&str> = projects.iter().map(|p| p.name.as_str()).collect();
            format!("Projeto não encontrado: {wanted}. Os projetos: {}", names.join(", "))
        })
}

fn last_run_json(project: &Project) -> Value {
    project.last_run.as_ref().map_or(Value::Null, |r| {
        json!({ "started": r.started, "status": r.status, "summary": r.summary, "onnx": r.onnx })
    })
}

fn list_projects() -> Value {
    let projects: Vec<Value> = store::list()
        .iter()
        .map(|p| json!({ "id": p.id, "name": p.name, "task": p.task.key(), "detail": p.detail(), "last_run": last_run_json(p) }))
        .collect();
    json!({ "projects": projects })
}

fn get_project(project: &Project) -> Result<Value, String> {
    let check = scan::scan(project);
    let copies: Vec<Value> = project.copies.active().iter().map(|r| json!({ "label": r.label(), "recipe": r })).collect();
    Ok(json!({
        "id": project.id,
        "name": project.name,
        "task": project.task.key(),
        "data": project.data,
        "onnx_dir": project.onnx_dir().display().to_string(),
        "next_onnx": project.onnx_path().display().to_string(),
        "train": project.train,
        "models": store::models(project.task).iter().map(|m| json!({ "key": m.key, "label": m.label })).collect::<Vec<_>>(),
        "copies": { "enabled": project.copies.enabled, "active": copies },
        "last_run": last_run_json(project),
        "chain": chain_json(project),
        "data_check": { "ok": check.ok, "text": check.text },
        "project_dir": project.dir().display().to_string(),
    }))
}

fn list_runs(project: &Project) -> Value {
    let metrics = runs::metrics(project.task);
    let headline = &metrics[0];
    let loss_key = if project.task == Task::Classification { "val_loss" } else { "train_loss" };
    let list: Vec<Value> = runs::list(project)
        .iter()
        .rev()
        .map(|r| {
            let best = r.best(headline);
            json!({
                "number": r.number,
                "started": r.started,
                "model": r.model,
                "epochs": r.epochs,
                "batch_size": r.batch,
                "lr": r.lr,
                "status": r.status,
                "best": best.map(|(v, e)| json!({ "metric": headline.key, "value": v, "epoch": e })),
                "final_loss": r.last(loss_key),
                "seconds": r.seconds,
                "ms_per_image": r.ms,
            })
        })
        .collect();
    json!({ "project": project.name, "metric": headline.key, "runs": list })
}

/// Os parâmetros de treino e as opções avançadas de `args` no projeto. Devolve o que mudou.
fn apply_settings(project: &mut Project, args: &Value) -> Result<Vec<String>, String> {
    let mut changed = Vec::new();
    let task = project.task;
    let t = &mut project.train;
    if let Some(model) = args.get("model").and_then(Value::as_str) {
        let choice = store::models(task)
            .iter()
            .find(|m| m.key.eq_ignore_ascii_case(model) || m.label.eq_ignore_ascii_case(model))
            .ok_or_else(|| {
                let keys: Vec<&str> = store::models(task).iter().map(|m| m.key).collect();
                format!("Modelo desconhecido: {model}. Os modelos: {}", keys.join(", "))
            })?;
        t.model = choice.key.to_string();
        changed.push("model".into());
    }
    if let Some(epochs) = args.get("epochs").and_then(Value::as_u64) {
        t.epochs = epochs.clamp(1, 1000) as u32;
        changed.push("epochs".into());
    }
    if let Some(batch) = args.get("batch_size").and_then(Value::as_u64) {
        t.batch_size = batch.clamp(1, 512) as u32;
        t.auto = false; // o lote pedido vale; o resto fica automático (0)
        changed.push("batch_size".into());
    }
    if let Some(auto) = args.get("auto").and_then(Value::as_bool) {
        t.auto = auto;
        changed.push("auto".into());
    }
    if let Some(size) = args.get("image_size").and_then(Value::as_u64) {
        t.image_size = store::IMAGE_SIZES
            .iter()
            .copied()
            .find(|s| u64::from(*s) == size)
            .ok_or_else(|| format!("Tamanho da imagem desconhecido: {size}. Os tamanhos: {:?}", store::IMAGE_SIZES))?;
        changed.push("image_size".into());
    }
    if let Some(patience) = args.get("patience").and_then(Value::as_u64) {
        t.patience = patience.min(1000) as u32;
        changed.push("patience".into());
    }
    if let Some(every) = args.get("validate_every").and_then(Value::as_u64) {
        t.validate_every = every.clamp(1, 100) as u32;
        changed.push("validate_every".into());
    }
    if let Some(lr) = args.get("lr").and_then(Value::as_f64) {
        if lr <= 0.0 {
            return Err("A taxa (`lr`) precisa ser maior que zero.".into());
        }
        t.lr = lr;
        changed.push("lr".into());
    }
    if let Some(device) = args.get("device").and_then(Value::as_str) {
        if !store::DEVICES.contains(&device) {
            return Err(format!("Dispositivo desconhecido: {device} (auto, gpu ou cpu)."));
        }
        t.device = device.to_string();
        changed.push("device".into());
    }
    if args.get("reset_options").and_then(Value::as_bool) == Some(true) {
        t.advanced = store::Advanced::defaults(task);
        changed.push("reset_options".into());
    }
    if let Some(changes) = args.get("options").and_then(Value::as_object) {
        changed.extend(options::apply(&mut t.advanced, task, changes)?.into_iter().map(|k| format!("options.{k}")));
    }
    Ok(changed)
}

/// Os dados (pastas e arquivos) de `args` no projeto, conferidos. Devolve o que mudou.
fn apply_data(project: &mut Project, args: &Value) -> Result<Vec<String>, String> {
    let mut changed = Vec::new();
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(|s| s.trim().trim_matches('"').to_string());
    let d = &mut project.data;
    for (key, field) in [
        ("dir", &mut d.dir),
        ("images", &mut d.images),
        ("labels", &mut d.labels),
        ("classes", &mut d.classes),
        ("annotations", &mut d.annotations),
        ("file", &mut d.file),
        ("table", &mut d.table),
        ("query", &mut d.query),
        ("target", &mut d.target),
    ] {
        if let Some(value) = text(key) {
            *field = value;
            changed.push(key.to_string());
        }
    }
    if let Some(skip) = args.get("skip_unseen").and_then(Value::as_bool) {
        d.skip_unseen = skip;
        changed.push("skip_unseen".into());
    }
    // As tabelas: os tipos, as colunas fora, as datas, as séries, as colunas calculadas e os filtros.
    for (key, field) in [("date_column", &mut d.date_column), ("series_column", &mut d.series_column)] {
        if let Some(value) = text(key) {
            *field = value;
            changed.push(key.to_string());
        }
    }
    let parse = |key: &str| -> Result<Option<Value>, String> { Ok(args.get(key).filter(|v| !v.is_null()).cloned()) };
    if let Some(v) = parse("kinds")? {
        let kinds: std::collections::BTreeMap<String, String> = serde_json::from_value(v).map_err(|e| format!("`kinds` inválido: {e}"))?;
        if let Some((c, k)) = kinds.iter().find(|(_, k)| !store::COLUMN_KINDS.iter().any(|(id, _)| id == k)) {
            return Err(format!("O tipo \"{k}\" de \"{c}\" não existe (number, category, date, text, id)."));
        }
        d.kinds = kinds;
        changed.push("kinds".into());
    }
    if let Some(v) = parse("ignored")? {
        d.ignored = serde_json::from_value(v).map_err(|e| format!("`ignored` inválido: {e}"))?;
        changed.push("ignored".into());
    }
    if let Some(v) = parse("date_formats")? {
        let formats: std::collections::BTreeMap<String, String> = serde_json::from_value(v).map_err(|e| format!("`date_formats` inválido: {e}"))?;
        // Como na tela: com o formato, a coluna é uma data.
        for column in formats.iter().filter(|(_, f)| !f.trim().is_empty()).map(|(c, _)| c) {
            d.kinds.insert(column.clone(), "date".into());
        }
        d.date_formats = formats.into_iter().filter(|(_, f)| !f.trim().is_empty()).collect();
        changed.push("date_formats".into());
    }
    if let Some(v) = parse("derived")? {
        let derived: Vec<store::DerivedColumn> = serde_json::from_value(v).map_err(|e| format!("`derived` inválido: {e}"))?;
        for c in &derived {
            match (c.part.is_empty(), c.formula.trim().is_empty()) {
                (false, true) if c.column.trim().is_empty() => return Err("Uma parte de data pede a coluna (`column`).".into()),
                (false, true) if !store::DATE_PARTS.iter().any(|(p, _, _)| *p == c.part) => {
                    return Err(format!("A parte \"{}\" não existe (year, quarter, month, week, day, weekday, weekend, hour).", c.part));
                }
                (true, false) if c.name.trim().is_empty() => return Err(format!("Dê um nome (`name`) à conta \"{}\".", c.formula)),
                (false, true) | (true, false) => {}
                _ => return Err("Cada coluna calculada é uma parte de data (`column` e `part`) ou uma conta (`name` e `formula`).".into()),
            }
        }
        d.derived = derived;
        changed.push("derived".into());
    }
    if let Some(v) = parse("filters")? {
        let filters: Vec<store::RowFilter> = serde_json::from_value(v).map_err(|e| format!("`filters` inválido: {e}"))?;
        for f in &filters {
            f.check()?;
        }
        d.filters = filters;
        changed.push("filters".into());
    }
    if let Some(v) = parse("joins")? {
        let joins: Vec<store::TableJoin> = serde_json::from_value(v).map_err(|e| format!("`joins` inválido: {e}"))?;
        for j in &joins {
            j.check()?;
        }
        d.joins = joins;
        changed.push("joins".into());
    }
    if let Some(v) = args.get("dedupe").and_then(Value::as_bool) {
        d.dedupe = v;
        changed.push("dedupe".into());
    }
    if let Some(format) = text("format") {
        match format.to_ascii_lowercase().as_str() {
            "yolo" => d.format = store::AnnFormat::Yolo,
            "coco" => d.format = store::AnnFormat::Coco,
            "annotate" => {
                if annotate::kind_of(project.task).is_none() {
                    return Err("`annotate` (anotar dentro do Lerdo) vale para detection, segmentation e keypoints.".into());
                }
                annotate::prepare_new(project)?;
            }
            _ => return Err(format!("Formato desconhecido: {format} (yolo, coco ou annotate).")),
        }
        changed.push("format".into());
    }
    if let Some(dir) = text("onnx_dir") {
        if !dir.is_empty() {
            std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível usar a pasta do ONNX {dir}: {e}"))?;
        }
        project.onnx_dir = dir;
        changed.push("onnx_dir".into());
    }
    project.data.check(project.task)?;
    Ok(changed)
}

fn create_project(args: &Value, poster: &Poster) -> Result<Value, String> {
    let name = args.get("name").and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string();
    if name.is_empty() {
        return Err("Dê um nome ao projeto (`name`).".into());
    }
    let wanted = args.get("task").and_then(Value::as_str).unwrap_or_default();
    let task = Task::parse(wanted).ok_or_else(|| format!("Tarefa desconhecida: {wanted}. As tarefas: {}", task_keys().join(", ")))?;
    if store::list().iter().any(|p| p.name.eq_ignore_ascii_case(&name)) {
        return Err(format!("Já há um projeto chamado {name}."));
    }
    let mut project = Project::new(name, task, store::DataSource::default());
    apply_data(&mut project, args)?;
    apply_settings(&mut project, args)?;
    project.save()?;
    let id = project.id.clone();
    let _ = on_ui(poster, move |ui| {
        crate::generated::principal::agent_project_changed(ui, &id);
        Ok(Value::Null)
    });
    get_project(&project)
}

fn update_project(args: &Value, poster: &Poster) -> Result<Value, String> {
    let mut project = find_project(args)?;
    let mut changed = Vec::new();
    if let Some(name) = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()) {
        project.name = name.to_string();
        changed.push("name".to_string());
    }
    changed.extend(apply_data(&mut project, args)?);
    changed.extend(apply_settings(&mut project, args)?);
    if let Some(enabled) = args.get("copies_enabled").and_then(Value::as_bool) {
        project.copies.enabled = enabled;
        changed.push("copies_enabled".into());
    }
    if let Some(recipes) = args.get("copies") {
        project.copies.recipes = serde_json::from_value(recipes.clone()).map_err(|e| format!("Receitas de cópias inválidas: {e}"))?;
        changed.push("copies".into());
    }
    if let Some(chain) = args.get("chain") {
        project.chain = chain_arg(&project, chain)?;
        changed.push("chain".into());
    }
    if changed.is_empty() {
        return Err("Nada a mudar: passe o que muda (veja o inputSchema).".into());
    }
    // Na thread da tela: o treino em andamento e o projeto aberto (que se recarrega) estão lá.
    let id = project.id.clone();
    let saved = project.clone();
    on_ui(poster, move |ui| {
        if crate::session::running_project().as_deref() == Some(id.as_str()) {
            return Err("O projeto está treinando: espere terminar (ou stop_training) para mudar.".into());
        }
        saved.save()?;
        crate::generated::principal::agent_project_changed(ui, &id);
        Ok(Value::Null)
    })?;
    let mut out = get_project(&project)?;
    out["changed"] = json!(changed);
    Ok(out)
}

fn train(args: &Value, poster: &Poster) -> Result<Value, String> {
    let mut project = find_project(args)?;
    apply_settings(&mut project, args)?;
    let train = project.train.clone();
    let id = project.id.clone();
    let started = on_ui(poster, move |ui| crate::generated::principal::agent_train(ui, &id, train))?;
    Ok(json!({
        "project": project.name,
        "started": started.get("started"),
        "run_dir": started.get("run_dir"),
        "train": project.train,
        "note": "O treino começou: acompanhe com training_status.",
    }))
}

fn training_status(project: &Project, poster: &Poster) -> Result<Value, String> {
    let Some(run) = &project.last_run else {
        return Ok(json!({ "project": project.name, "status": "never_trained" }));
    };
    let dir = project.dir().join("runs").join(run.started.to_string());
    let epochs: Vec<Value> = std::fs::read_to_string(dir.join(runs::METRICS_FILE))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let read = |name: &str| -> Value { std::fs::read_to_string(dir.join(name)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() };
    let (job, end, mut per_class) = (read("job.json"), read("run.json"), read(runs::PER_CLASS_FILE));
    if let Some(obj) = per_class.as_object_mut() {
        obj.remove("type");
    }
    let id = project.id.clone();
    // A etapa e o log vêm da tela (só do projeto aberto nela).
    let live = on_ui(poster, move |ui| Ok(crate::generated::principal::agent_progress(ui, &id))).unwrap_or(Value::Null);
    Ok(json!({
        "project": project.name,
        "status": run.status,
        "started": run.started,
        "epochs_total": job.pointer("/train/epochs"),
        "epochs": epochs,
        "summary": run.summary,
        "onnx": if run.status == "done" { Value::from(run.onnx.clone()) } else { Value::Null },
        "speed": end.get("speed").cloned().unwrap_or(Value::Null),
        "per_class": per_class,
        "live": live,
    }))
}

/// O ONNX do último treino concluído.
fn trained_onnx(project: &Project) -> Result<String, String> {
    let run = project.last_run.as_ref().filter(|r| r.status == "done" && Path::new(&r.onnx).is_file());
    let onnx = run.map(|r| r.onnx.clone()).ok_or("O projeto ainda não tem um ONNX: treine antes.")?;
    if !pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente).".into());
    }
    Ok(onnx)
}

/// Roda o `predict` do worker: um resultado por imagem (sem os campos de andamento) e o fim.
/// A cadeia de `update_project` e do `predict`: o projeto pelo nome ou pelo id, conferida.
fn chain_arg(project: &Project, v: &Value) -> Result<store::Chain, String> {
    let mut chain = project.chain.clone();
    if let Some(wanted) = v.get("project").and_then(Value::as_str).map(str::trim) {
        chain.project = if wanted.is_empty() {
            String::new()
        } else {
            let all = store::list();
            let found = all
                .iter()
                .find(|p| p.id == wanted)
                .or_else(|| all.iter().find(|p| p.name.eq_ignore_ascii_case(wanted)))
                .ok_or_else(|| format!("Projeto da cadeia não encontrado: {wanted}"))?;
            found.id.clone()
        };
    }
    if let Some(align) = v.get("align").and_then(Value::as_str) {
        chain.align = align.trim().to_string();
    }
    if let Some(margin) = v.get("margin").and_then(Value::as_f64) {
        chain.margin = margin.clamp(0.0, 1.0);
    }
    if !chain.project.is_empty() && !crate::chain::starts(project) {
        return Err(format!("A cadeia começa num modelo que acha caixas; {} é de {}.", project.name, project.task.label()));
    }
    crate::chain::job(project, &chain)?;
    Ok(chain)
}

fn chain_json(project: &Project) -> Value {
    if project.chain.project.is_empty() {
        return Value::Null;
    }
    let name = store::list().into_iter().find(|p| p.id == project.chain.project).map(|p| p.name);
    json!({ "project": project.chain.project, "name": name, "align": project.chain.align, "margin": project.chain.margin })
}

fn run_predict(project: &Project, onnx: &str, images: &[String], threshold: f64, limit: Duration) -> Result<(Vec<Value>, Value), String> {
    run_predict_chain(project, onnx, images, threshold, None, limit)
}

fn run_predict_chain(
    project: &Project,
    onnx: &str,
    images: &[String],
    threshold: f64,
    chain: Option<Value>,
    limit: Duration,
) -> Result<(Vec<Value>, Value), String> {
    let stamp = store::now();
    let job_path = std::env::temp_dir().join(format!("lerdo_mcp_predict_{stamp}.json"));
    let mut job = json!({ "onnx": onnx, "images": images, "threshold": threshold });
    if let Some(chain) = chain {
        job["chain"] = chain;
    }
    let advanced = &project.train.advanced;
    if project.task.boxes() && advanced.tiles {
        job["tiles"] = json!({ "size": advanced.tile_size, "overlap": advanced.tile_overlap });
    }
    if project.task == Task::Anomaly {
        job["heatmaps_dir"] = json!(project.dir().join("mcp_heatmaps").join(stamp.to_string()));
    }
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    crate::trainer::install()?;
    let mut cmd = pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "predict", "--job"]).arg(&job_path);
    let (_process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    let (mut results, mut summary, mut error) = (Vec::new(), Value::Null, None);
    let deadline = Instant::now() + limit;
    while let Ok(out) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        match out {
            Output::Event(mut v) => match v.get("type").and_then(Value::as_str).unwrap_or_default() {
                "prediction" => {
                    if let Some(obj) = v.as_object_mut() {
                        for key in ["type", "index", "total"] {
                            obj.remove(key);
                        }
                    }
                    results.push(v);
                }
                "done" => summary = v,
                "error" => error = v.get("message").and_then(Value::as_str).map(str::to_string),
                _ => {}
            },
            Output::Exit(_) => break,
            Output::Line(_) => {}
        }
    }
    let _ = std::fs::remove_file(&job_path);
    match error {
        Some(e) => Err(format!("O teste falhou: {e}")),
        None => Ok((results, summary)),
    }
}

/// A resposta do modelo comparada com a esperada (a pasta ou o CSV da imagem).
fn correct(task: Task, result: &Value, expected: &str) -> bool {
    let first = || result.pointer("/top/0/label").and_then(Value::as_str).unwrap_or_default().to_string();
    match task {
        Task::Anomaly => result.get("anomalous").and_then(Value::as_bool) == Some(!scan::is_normal(expected)),
        Task::MultiLabel => {
            let mut labels: Vec<&str> = result.get("labels").and_then(Value::as_array).into_iter().flatten().filter_map(|l| l.get("label")?.as_str()).collect();
            labels.sort_unstable();
            let answer = if labels.is_empty() { "nenhum rótulo".to_string() } else { labels.join(", ") };
            answer == expected
        }
        _ => first() == expected,
    }
}

fn uncertainty(v: &Value) -> f64 {
    v.get("uncertainty").and_then(Value::as_f64).unwrap_or(-1.0)
}

// ---- As tabelas ----

/// As linhas (`columns` e `preview`, listas de textos) como objetos coluna → valor.
fn table_rows(columns: &Value, preview: &Value, limit: usize) -> Vec<Value> {
    let names: Vec<&str> = columns.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    preview
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .map(|row| {
            let cells = row.as_array().cloned().unwrap_or_default();
            Value::Object(names.iter().zip(cells).map(|(n, v)| (n.to_string(), v)).collect())
        })
        .collect()
}

/// A tabela de um projeto de tabela (ou recusa o de imagens).
fn table_project(args: &Value) -> Result<Project, String> {
    let project = find_project(args)?;
    if !project.task.table() {
        return Err(format!("{} é um projeto de {}: as ferramentas de tabela valem para Tabela, Série no tempo e Padrões.", project.name, project.task.label()));
    }
    Ok(project)
}

/// Os campos da tabela que vieram (`file`, `table`/`query`, `target`) sobre `data`.
fn table_args(data: &mut store::DataSource, args: &Value) {
    let text = |k: &str| args.get(k).and_then(Value::as_str).map(str::trim);
    if let Some(file) = text("file").filter(|f| !f.is_empty()) {
        data.file = file.to_string();
        data.table.clear();
        data.query.clear();
        // Os filtros e as repetidas são do treino: outra tabela recebe a previsão em todas as
        // linhas (as junções e as colunas calculadas continuam: o modelo as pede).
        data.filters.clear();
        data.dedupe = false;
    }
    if let Some(table) = text("table") {
        data.table = table.to_string();
    }
    if let Some(query) = text("query") {
        data.query = query.to_string();
    }
    if let Some(target) = text("target") {
        data.target = target.to_string();
    }
}

fn inspect_table(args: &Value) -> Result<Value, String> {
    let has_project = args.get("project").and_then(Value::as_str).is_some_and(|p| !p.trim().is_empty());
    let mut trained_project = None;
    let (mut data, task) = if has_project {
        let project = table_project(args)?;
        trained_project = Some(project.clone());
        (project.data.clone(), project.task)
    } else {
        let key = args.get("task").and_then(Value::as_str).unwrap_or("tabular");
        let task = Task::parse(key).filter(|t| t.table()).ok_or_else(|| format!("Tarefa de tabela desconhecida: {key} (tabular, forecast ou patterns)."))?;
        (store::DataSource::default(), task)
    };
    table_args(&mut data, args);
    if data.file.trim().is_empty() {
        return Err("Diga a tabela: `project` ou `file`.".into());
    }
    if !store::is_server(&data.file) && !Path::new(&data.file).is_file() {
        return Err(format!("Arquivo não encontrado: {}", data.file));
    }
    pyenv::tables_ready()?;
    let info = tables::inspect(&data)?;
    let (ready, summary) = match task {
        Task::Forecast => tables::series_summary_of(&info, &data),
        Task::Patterns => tables::patterns_summary_of(&info, &data),
        _ => tables::summary_of(&info, &data),
    };
    // As colunas sem os histogramas (o que a tela desenha).
    let columns: Vec<Value> = info
        .get("summary")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|c| match c {
            Value::Object(map) => Value::Object(map.iter().filter(|(_, v)| !matches!(v, Value::Array(a) if a.len() > 12) && !v.is_object()).map(|(k, v)| (k.clone(), v.clone())).collect()),
            other => other.clone(),
        })
        .collect();
    let rows = args.get("rows").and_then(Value::as_u64).unwrap_or(5).min(50) as usize;
    // Nos padrões não há resposta: a coluna sugerida e o tipo do problema não valem.
    let patterns = task == Task::Patterns;
    let suggested = if patterns { Value::Null } else { info.get("suggested_target").cloned().unwrap_or(Value::Null) };
    let problem = if patterns { Value::Null } else { info.get("problem").cloned().unwrap_or(Value::Null) };
    Ok(json!({
        "file": data.file,
        "task": task.key(),
        "format": info.get("format"),
        "sheets": info.get("sheets"),
        "columns": columns,
        "warnings": info.get("warnings"),
        "suggested_target": suggested,
        "target": data.target,
        "problem": problem,
        "ready": ready,
        "summary": summary,
        "derived": data.derived.iter().map(|d| json!({ "column": d.column_name(), "how": d.text(),
            "error": info.pointer("/derived_errors").and_then(|e| e.get(d.column_name())) })).collect::<Vec<_>>(),
        "filters": data.filters.iter().enumerate().map(|(i, f)| json!({ "filter": f.text(),
            "rows_removed": info.pointer(&format!("/filtered/removed/{i}")),
            "error": info.pointer(&format!("/filtered/errors/{i}")) })).collect::<Vec<_>>(),
        "rows_before_filters": info.pointer("/filtered/before"),
        "joins": data.joins.iter().enumerate().map(|(i, j)| json!({ "join": j.text(),
            "rows_matched": info.pointer(&format!("/joined/{i}/matched")),
            "columns": info.pointer(&format!("/joined/{i}/columns")),
            "duplicate_keys": info.pointer(&format!("/joined/{i}/duplicates")),
            "error": info.pointer(&format!("/joined/{i}/error")) })).collect::<Vec<_>>(),
        "duplicates_removed": info.get("deduped"),
        // A tabela lida agora contra a do último treino (só com `project` e sem outra tabela).
        "changed_since_training": trained_project
            .as_ref()
            .filter(|p| p.data.file == data.file && p.data.table == data.table && p.data.query == data.query)
            .and_then(|p| tables::changed_since_training(p, &info)),
        "rows": table_rows(info.get("columns").unwrap_or(&Value::Null), info.get("preview").unwrap_or(&Value::Null), rows),
    }))
}

fn predict_table(args: &Value) -> Result<Value, String> {
    let project = table_project(args)?;
    let onnx = PathBuf::from(trained_onnx(&project)?);
    let mut data = project.data.clone();
    let other = args.get("file").and_then(Value::as_str).is_some_and(|f| !f.trim().is_empty());
    table_args(&mut data, &json!({ "file": args.get("file"), "table": args.get("table"), "query": args.get("query") }));
    if other && !store::is_server(&data.file) && !Path::new(&data.file).is_file() {
        return Err(format!("Arquivo não encontrado: {}", data.file));
    }
    let mut cut = None;
    if let Some(value) = args.get("threshold").and_then(Value::as_f64) {
        if tables::threshold(&onnx).is_none() {
            return Err("`threshold` vale para um modelo de tabela de duas classes (com mais, use `weights`).".into());
        }
        cut = Some(tables::threshold_cut(value)?);
    }
    if let Some(weights) = args.get("weights").filter(|w| !w.is_null()) {
        let cw = tables::class_weights(&onnx).ok_or("`weights` vale para um modelo de tabela de três classes ou mais (com duas, use `threshold`).")?;
        let labels: Vec<String> = cw.get("labels").and_then(Value::as_array).into_iter().flatten().map(|l| l.as_str().map_or_else(|| l.to_string(), str::to_string)).collect();
        let text = match weights {
            Value::Object(map) => map.iter().map(|(k, v)| format!("{k} = {}", v.as_f64().map_or_else(|| v.to_string(), |f| f.to_string()))).collect::<Vec<_>>().join("; "),
            Value::String(s) => s.clone(),
            _ => return Err("`weights`: um objeto com o peso de cada classe ({\"classe\": 2}).".into()),
        };
        cut = Some(tables::weights_cut(&text, &labels)?);
    }
    let save = args.get("save").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    if project.task == Task::Forecast {
        let res = tables::forecast(&onnx, data.table_source(), save)?;
        return Ok(forecast_answer(&res, args.get("limit").and_then(Value::as_u64).unwrap_or(20).clamp(1, 500) as usize));
    }
    let rows = if args.get("validation").and_then(Value::as_bool).unwrap_or(false) {
        if project.task != Task::Tabular || other {
            return Err("`validation` vale para a tabela do projeto, na tarefa Tabela.".into());
        }
        Some(tables::val_rows(&project).ok_or("O último treino não gravou as linhas da validação: treine de novo.")?)
    } else {
        None
    };
    if cut.is_some() && project.task != Task::Tabular {
        return Err("`threshold` e `weights` valem para a tarefa Tabela.".into());
    }
    let mut res = tables::predict(&onnx, data.table_source(), rows, save, cut)?;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20).clamp(1, 500) as usize;
    let rows = table_rows(res.get("columns").unwrap_or(&Value::Null), res.get("preview").unwrap_or(&Value::Null), limit);
    if let Value::Object(map) = &mut res {
        // O que é só para os gráficos da tela.
        for key in ["preview", "columns", "actual", "predicted", "map", "type"] {
            map.remove(key);
        }
        if let Some(Value::Object(cut)) = map.get_mut("threshold") {
            cut.remove("curve"); // a curva inteira está no explain
        }
        map.insert("predictions".into(), json!(rows));
    }
    Ok(res)
}

/// A previsão das séries para o agente: cada passo do futuro com a faixa, e só o fim do real
/// (o resto é o gráfico da tela).
fn forecast_answer(res: &Value, limit: usize) -> Value {
    let list = |v: &Value, k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let series: Vec<Value> = list(res, "series")
        .iter()
        .take(limit)
        .map(|s| {
            let future = s.get("future").cloned().unwrap_or(Value::Null);
            let (dates, low, mid, high) = (list(&future, "dates"), list(&future, "low"), list(&future, "mid"), list(&future, "high"));
            let steps: Vec<Value> = (0..dates.len())
                .map(|i| json!({ "date": dates[i], "forecast": mid.get(i), "low_10": low.get(i), "high_90": high.get(i) }))
                .collect();
            let (real_dates, values) = (list(s, "dates"), list(s, "values"));
            let keep = (dates.len() * 2).max(1).min(real_dates.len());
            let last: Vec<Value> = real_dates[real_dates.len() - keep..]
                .iter()
                .zip(&values[values.len().saturating_sub(keep)..])
                .map(|(d, v)| json!({ "date": d, "value": v }))
                .collect();
            json!({ "series": s.get("key"), "forecast": steps, "last_values": last })
        })
        .collect();
    let mut out = json!({ "series": series });
    for key in ["frequency", "horizon", "total_series", "skipped", "saved"] {
        if let Some(v) = res.get(key) {
            out[key] = v.clone();
        }
    }
    out
}

fn explain(args: &Value) -> Result<Value, String> {
    let project = table_project(args)?;
    let onnx = trained_onnx(&project)?;
    let path = Path::new(&onnx).with_extension("json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Não foi possível ler {}: {e}", path.display()))?;
    let mut meta: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Value::Object(map) = &mut meta {
        for key in ["lerdo", "fingerprint", "outputs", "inputs", "check", "calendar"] {
            map.remove(key);
        }
        // As colunas pelo nome (o resto é o preparo do ONNX).
        if let Some(Value::Array(columns)) = map.get_mut("columns") {
            *columns = columns.iter().map(|c| c.get("name").cloned().unwrap_or_else(|| c.clone())).collect();
        }
        if let Some(Value::Array(importance)) = map.get_mut("importance") {
            importance.truncate(30);
        }
    }
    let how = match project.task {
        Task::Forecast => "mase abaixo de 1: melhor que repetir a última estação; coverage: quanto do real caiu dentro da faixa.",
        Task::Patterns => "profiles: o que cada grupo tem de diferente da tabela toda; threshold: a nota a partir da qual a linha é estranha; stats: o normal de cada coluna (low e high, de 1% a 99%).",
        _ => "importance: quanto cada coluna pesa na previsão (maior pesa mais); val_*: as métricas na validação; threshold (duas classes): o ponto de corte e a curva da validação; class_weights (três ou mais): os pesos das classes (values), os de melhor F1 médio (best) e o F1 médio de cada um; fingerprint: a marca da tabela do treino.",
    };
    Ok(json!({ "project": project.name, "task": project.task.key(), "onnx": onnx, "how_to_read": how, "model": meta }))
}

fn predict(args: &Value) -> Result<Value, String> {
    let project = find_project(args)?;
    if project.task.table() {
        return Err("Este projeto é de tabela: use predict_table (e explain para o que o modelo aprendeu).".into());
    }
    let onnx = trained_onnx(&project)?;
    let mut expected = std::collections::HashMap::new();
    let folder = args.get("folder").and_then(Value::as_str).map(str::trim).filter(|f| !f.is_empty());
    let images: Vec<String> = match (args.get("images").and_then(Value::as_array), folder) {
        (Some(list), _) if !list.is_empty() => {
            let paths: Vec<String> = list.iter().filter_map(Value::as_str).map(str::to_string).collect();
            if let Some(missing) = paths.iter().find(|p| !Path::new(p).is_file()) {
                return Err(format!("Imagem não encontrada: {missing}"));
            }
            paths.into_iter().take(MAX_PREDICT).collect()
        }
        (_, Some(folder)) => {
            let found = scan::image_files(Path::new(folder), MAX_PREDICT);
            if found.is_empty() {
                return Err(format!("Não há imagens em {folder}."));
            }
            found.iter().map(|p| p.display().to_string()).collect()
        }
        _ => {
            let n = args.get("sample").and_then(Value::as_u64).unwrap_or(12).clamp(1, MAX_PREDICT as u64) as usize;
            let listing = gallery::list(&project)?;
            let step = (listing.samples.len() / n).max(1);
            listing
                .samples
                .iter()
                .step_by(step)
                .take(n)
                .map(|s| {
                    let path = s.path.display().to_string();
                    // Com caixas, o esperado não é uma resposta só.
                    if !project.task.boxes() {
                        expected.insert(path.clone(), s.label.clone());
                    }
                    path
                })
                .collect()
        }
    };
    let threshold = args.get("threshold").and_then(Value::as_f64).unwrap_or(0.5);
    let chain = match args.get("chain") {
        Some(v) => chain_arg(&project, v)?,
        None => project.chain.clone(),
    };
    let chain_job = crate::chain::job(&project, &chain)?;
    let (mut results, summary) = run_predict_chain(&project, &onnx, &images, threshold, chain_job, Duration::from_secs(600))?;
    for v in &mut results {
        let path = v.get("image").and_then(Value::as_str).unwrap_or_default().to_string();
        if let Some(label) = expected.get(&path) {
            let right = correct(project.task, v, label);
            v["expected"] = json!(label);
            v["correct"] = json!(right);
        }
    }
    if args.get("sort_by_uncertainty").and_then(Value::as_bool) == Some(true) {
        results.sort_by(|a, b| uncertainty(b).total_cmp(&uncertainty(a)));
    }
    let checked: Vec<&Value> = results.iter().filter(|r| r.get("correct").is_some()).collect();
    let right = checked.iter().filter(|r| r.get("correct") == Some(&json!(true))).count();
    Ok(json!({
        "project": project.name,
        "task": project.task.key(),
        "onnx": onnx,
        "images": results.len(),
        "correct": if checked.is_empty() { Value::Null } else { json!({ "right": right, "of": checked.len() }) },
        "avg_ms": summary.get("avg_ms"),
        "avg_model_ms": summary.get("avg_model_ms"),
        "device": "CPU",
        "results": results,
    }))
}

/// As imagens de uma pasta em que o modelo tem mais dúvida (o aprendizado ativo).
fn suggest_labeling(args: &Value) -> Result<Value, String> {
    let project = find_project(args)?;
    let onnx = trained_onnx(&project)?;
    let folder = args.get("folder").and_then(Value::as_str).map(str::trim).unwrap_or_default();
    let found = scan::image_files(Path::new(folder), SUGGEST_LIMIT);
    if found.is_empty() {
        return Err(format!("Não há imagens em {folder}."));
    }
    let count = args.get("count").and_then(Value::as_u64).unwrap_or(20).clamp(1, 500) as usize;
    let images: Vec<String> = found.iter().map(|p| p.display().to_string()).collect();
    let (mut results, _) = run_predict(&project, &onnx, &images, 0.5, Duration::from_secs(3600))?;
    results.sort_by(|a, b| uncertainty(b).total_cmp(&uncertainty(a)));
    let tested = results.len();
    let suggestions: Vec<Value> = results
        .into_iter()
        .take(count)
        .map(|v| {
            let mut answer = serde_json::Map::new();
            for key in ["top", "labels", "boxes", "score", "anomalous", "neighbors", "heatmap"] {
                if let Some(x) = v.get(key) {
                    answer.insert(key.to_string(), x.clone());
                }
            }
            json!({ "image": v.get("image"), "uncertainty": v.get("uncertainty"), "model_answer": answer })
        })
        .collect();
    Ok(json!({
        "project": project.name,
        "tested": tested,
        "limit_note": if found.len() >= SUGGEST_LIMIT { json!(format!("Só as primeiras {SUGGEST_LIMIT} imagens da pasta.")) } else { Value::Null },
        "suggestions": suggestions,
        "note": "Rotule estas primeiro (as de maior dúvida) e ponha nos dados do projeto; depois treine de novo.",
    }))
}

// ---- A anotação (a aba Anotar) ----

/// O máximo de imagens que o list_images devolve de uma vez.
const MAX_LIST: usize = 500;

/// O projeto de `args`, se dá para anotar nele.
fn annotation_project(args: &Value) -> Result<Project, String> {
    let project = find_project(args)?;
    annotate::check(&project)?;
    Ok(project)
}

/// A imagem de `args["image"]`: o caminho inteiro, ou relativo à pasta das imagens (ou só o nome).
fn annotation_image(project: &Project, args: &Value) -> Result<PathBuf, String> {
    let wanted = args.get("image").and_then(Value::as_str).map(|s| s.trim().trim_matches('"')).unwrap_or_default();
    if wanted.is_empty() {
        return Err("Diga a imagem (`image`: o caminho, ou o caminho dentro da pasta das imagens).".into());
    }
    let images = Path::new(&project.data.images);
    let direct = PathBuf::from(wanted);
    let path = if direct.is_absolute() { direct } else { images.join(wanted) };
    if !path.is_file() || !scan::is_image(&path) {
        return Err(format!("A imagem não existe: {}", path.display()));
    }
    if !path.starts_with(images) {
        return Err(format!("A imagem precisa estar na pasta das imagens do projeto ({}).", images.display()));
    }
    Ok(path)
}

/// As caixas como o MCP mostra: a classe (o nome e o número) e x, y, w, h de 0 a 1 (o canto de
/// cima à esquerda, a largura e a altura) e em pixels.
fn boxes_json(boxes: &[gallery::NormBox], size: Option<(u32, u32)>) -> Value {
    let list: Vec<Value> = boxes
        .iter()
        .map(|b| {
            let mut v = json!({ "class": b.label, "class_index": b.class, "x": b.x, "y": b.y, "w": b.w, "h": b.h });
            if !b.polygon.is_empty() {
                v["polygon"] = json!(b.polygon.iter().map(|(x, y)| [*x, *y]).collect::<Vec<_>>());
            }
            if !b.points.is_empty() {
                v["points"] = json!(b.points.iter().map(|(x, y, k)| [*x, *y, *k]).collect::<Vec<_>>());
            }
            if let Some((w, h)) = size {
                let (fw, fh) = (w as f32, h as f32);
                v["pixels"] = json!([(b.x * fw).round(), (b.y * fh).round(), (b.w * fw).round(), (b.h * fh).round()]);
            }
            v
        })
        .collect();
    Value::Array(list)
}

fn annotation_of(project: &Project, image: &Path) -> Value {
    let classes = annotate::classes(project);
    let boxes = annotate::read(project, image, &classes);
    let size = gallery::image_size(image);
    let rel = image.strip_prefix(&project.data.images).unwrap_or(image);
    let mut out = json!({
        "image": image.display().to_string(),
        "relative": rel.display().to_string(),
        "width": size.map(|s| s.0),
        "height": size.map(|s| s.1),
        "seen": boxes.is_some(),
        "boxes": boxes_json(boxes.as_deref().unwrap_or_default(), size),
        "label_file": annotate::storage_path(project, image).display().to_string(),
    });
    if annotate::kind(project) == annotate::Kind::Points {
        let schema = annotate::schema(project);
        out["point_names"] = json!(schema.names);
        out["skeleton"] = json!(schema.skeleton.iter().map(|(a, b)| [a + 1, b + 1]).collect::<Vec<_>>());
    }
    out
}

fn list_images(args: &Value) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let filter = args.get("filter").and_then(Value::as_str).unwrap_or("all");
    if !["all", "seen", "unseen"].contains(&filter) {
        return Err(format!("Filtro desconhecido: {filter} (all, seen ou unseen)."));
    }
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = (args.get("limit").and_then(Value::as_u64).unwrap_or(100) as usize).clamp(1, MAX_LIST);
    let mut files = scan::images_in(Path::new(&project.data.images));
    files.sort();
    let total = files.len();
    let seen = annotate::seen_all(&project, &files);
    let done = seen.iter().filter(|s| **s).count();
    let classes = annotate::classes(&project);
    let chosen: Vec<(PathBuf, bool)> =
        files.into_iter().zip(seen).filter(|(_, s)| filter == "all" || (filter == "seen") == *s).collect();
    let matching = chosen.len();
    let items: Vec<Value> = chosen
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(path, seen)| {
            let count = if seen { annotate::read(&project, &path, &classes).map_or(0, |b| b.len()) } else { 0 };
            let rel = path.strip_prefix(&project.data.images).unwrap_or(&path).display().to_string();
            json!({ "image": rel, "seen": seen, "boxes": count })
        })
        .collect();
    Ok(json!({
        "project": project.name,
        "images_dir": project.data.images,
        "total": total,
        "annotated": done,
        "matching": matching,
        "offset": offset,
        "items": items,
        "classes": classes,
        "note": "`image` é relativo à pasta das imagens; use-o em get_annotations e set_annotations.",
    }))
}

fn get_annotations(args: &Value) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let image = annotation_image(&project, args)?;
    let mut out = annotation_of(&project, &image);
    out["classes"] = json!(annotate::classes(&project));
    Ok(out)
}

/// O número da classe de uma caixa do MCP: o nome (ou o número). Com `add`, um nome novo vira
/// uma classe nova.
fn box_class(project: &Project, classes: &mut Vec<String>, value: Option<&Value>, add: bool) -> Result<usize, String> {
    match value {
        Some(Value::Number(n)) => {
            let i = n.as_u64().ok_or("O número da classe é um inteiro a partir de 0.")? as usize;
            if i >= classes.len() {
                return Err(format!("Não há a classe {i} (há {}).", classes.len()));
            }
            Ok(i)
        }
        Some(Value::String(name)) => {
            if let Some(i) = classes.iter().position(|c| c.eq_ignore_ascii_case(name.trim())) {
                return Ok(i);
            }
            if !add {
                return Err(format!(
                    "Classe desconhecida: {name}. As classes: {}. Crie com edit_classes ou passe add_missing_classes.",
                    if classes.is_empty() { "nenhuma".to_string() } else { classes.join(", ") }
                ));
            }
            let i = annotate::add_class(project, name)?;
            *classes = annotate::classes(project);
            Ok(i)
        }
        _ => Err("Cada caixa precisa da `class` (o nome ou o número).".into()),
    }
}

fn set_annotations(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let image = annotation_image(&project, args)?;
    let list = args.get("boxes").and_then(Value::as_array).ok_or("Passe `boxes` (uma lista; vazia: a imagem sem objetos).")?;
    let add = args.get("add_missing_classes").and_then(Value::as_bool).unwrap_or(false);
    let pixels = args.get("units").and_then(Value::as_str) == Some("pixels");
    let size = gallery::image_size(&image);
    if pixels && size.is_none() {
        return Err("Não foi possível ler o tamanho da imagem para converter os pixels.".into());
    }
    let mut classes = annotate::classes(&project);
    let mut boxes = Vec::with_capacity(list.len());
    for (n, item) in list.iter().enumerate() {
        let class = box_class(&project, &mut classes, item.get("class"), add).map_err(|e| format!("Caixa {}: {e}", n + 1))?;
        let num = |k: &str| item.get(k).and_then(Value::as_f64).map(|v| v as f32);
        let (iw, ih) = match (pixels, size) {
            (true, Some((w, h))) => (w as f32, h as f32),
            _ => (1.0, 1.0),
        };
        let pairs = |k: &str| -> Vec<Vec<f32>> {
            item.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|p| p.as_array().map(|c| c.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect())).collect()).unwrap_or_default()
        };
        let polygon: Vec<(f32, f32)> = pairs("polygon").iter().filter(|c| c.len() >= 2).map(|c| ((c[0] / iw).clamp(0.0, 1.0), (c[1] / ih).clamp(0.0, 1.0))).collect();
        let points: Vec<(f32, f32, f32)> = pairs("points")
            .iter()
            .map(|c| {
                let v = c.get(2).copied().unwrap_or(2.0).clamp(0.0, 2.0).round();
                if c.len() < 2 || v <= 0.0 { (0.0, 0.0, 0.0) } else { ((c[0] / iw).clamp(0.0, 1.0), (c[1] / ih).clamp(0.0, 1.0), v) }
            })
            .collect();
        if !polygon.is_empty() && polygon.len() < 3 {
            return Err(format!("Caixa {}: o contorno precisa de pelo menos 3 vértices.", n + 1));
        }
        if polygon.len() >= 3 && num("w").is_none() {
            let label = annotate::class_name(&classes, class);
            let mut b = gallery::NormBox { label, class, polygon, points, ..Default::default() };
            annotate::fit_polygon(&mut b);
            boxes.push(b);
            continue;
        }
        let (Some(mut x), Some(mut y), Some(mut w), Some(mut h)) = (num("x"), num("y"), num("w"), num("h")) else {
            return Err(format!("Caixa {}: faltam x, y, w e h (ou o polygon, na segmentação).", n + 1));
        };
        if let (true, Some((iw, ih))) = (pixels, size) {
            (x, y, w, h) = (x / iw as f32, y / ih as f32, w / iw as f32, h / ih as f32);
        }
        if w <= 0.0 || h <= 0.0 {
            return Err(format!("Caixa {}: a largura e a altura precisam ser maiores que 0.", n + 1));
        }
        let (x, y, w, h) = annotate::from_corners((x, y), (x + w, y + h));
        if w <= 0.0 || h <= 0.0 {
            return Err(format!("Caixa {}: fica fora da imagem (x, y, w, h vão de 0 a 1, ou use units: pixels).", n + 1));
        }
        let label = annotate::class_name(&classes, class);
        boxes.push(gallery::NormBox { label, class, x, y, w, h, polygon, points, ..Default::default() });
    }
    annotate::write(&project, &image, &boxes)?;
    notify_annotations(poster, &project);
    let mut out = annotation_of(&project, &image);
    out["classes"] = json!(classes);
    Ok(out)
}

fn edit_classes(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let mut changed = Vec::new();
    if let Some(list) = args.get("rename").and_then(Value::as_array) {
        for item in list {
            let classes = annotate::classes(&project);
            let to = item.get("to").and_then(Value::as_str).ok_or("Cada `rename` precisa do `to` (o nome novo).")?;
            let index = match item.get("from") {
                Some(Value::Number(n)) => n.as_u64().map(|n| n as usize),
                Some(Value::String(name)) => classes.iter().position(|c| c.eq_ignore_ascii_case(name.trim())),
                _ => None,
            }
            .ok_or("Cada `rename` precisa do `from`: o nome ou o número de uma classe que existe.")?;
            annotate::rename_class(&project, index, to)?;
            changed.push(format!("{index} → {to}"));
        }
    }
    if let Some(list) = args.get("add").and_then(Value::as_array) {
        for name in list.iter().filter_map(Value::as_str) {
            let index = annotate::add_class(&project, name)?;
            changed.push(format!("+{index} {name}"));
        }
    }
    if let Some(map) = args.get("prompts").and_then(Value::as_object) {
        let classes = annotate::classes(&project);
        for (class, text) in map {
            let name = classes
                .iter()
                .find(|c| c.eq_ignore_ascii_case(class.trim()))
                .or_else(|| class.trim().parse::<usize>().ok().and_then(|i| classes.get(i)))
                .ok_or_else(|| format!("Não há a classe {class}."))?;
            let text = text.as_str().ok_or("Cada pergunta em `prompts` é um texto.")?;
            annotate::set_prompt(&project, name, text)?;
            changed.push(format!("{name}: \"{}\"", text.trim()));
        }
    }
    let names = args.get("point_names").and_then(Value::as_array);
    let skeleton = args.get("skeleton").and_then(Value::as_array);
    if names.is_some() || skeleton.is_some() {
        if annotate::kind(&project) != annotate::Kind::Points {
            return Err("`point_names` e `skeleton` são dos projetos de pontos-chave.".into());
        }
        let mut schema = annotate::schema(&project);
        if let Some(list) = names {
            schema.names = list.iter().map(|v| v.as_str().map(str::to_string).ok_or("Cada ponto em `point_names` é um texto.")).collect::<Result<_, _>>()?;
        }
        if let Some(list) = skeleton {
            schema.skeleton = list
                .iter()
                .map(|pair| {
                    let p = pair.as_array().filter(|p| p.len() == 2).ok_or("Cada ligação do `skeleton` é um par [a, b].")?;
                    let a = p[0].as_u64().filter(|a| *a >= 1).ok_or("Os pontos do `skeleton` contam de 1.")?;
                    let b = p[1].as_u64().filter(|b| *b >= 1).ok_or("Os pontos do `skeleton` contam de 1.")?;
                    Ok::<_, &str>((a as usize - 1, b as usize - 1))
                })
                .collect::<Result<_, _>>()?;
        }
        annotate::set_schema(&project, &schema)?;
        changed.push(format!("pontos: {}", schema.names.join(", ")));
    }
    if !changed.is_empty() {
        notify_annotations(poster, &project);
    }
    let classes = annotate::classes(&project);
    let prompts = annotate::prompt_list(&project, &classes);
    let mut out = json!({ "project": project.name, "changed": changed, "classes": classes, "prompts": prompts, "file": annotate::classes_path(&project).display().to_string() });
    if annotate::kind(&project) == annotate::Kind::Points {
        let schema = annotate::schema(&project);
        out["point_names"] = json!(schema.names);
        out["skeleton"] = json!(schema.skeleton.iter().map(|(a, b)| [a + 1, b + 1]).collect::<Vec<_>>());
    }
    Ok(out)
}

/// O tempo máximo de suggest_annotations (a primeira vez baixa o modelo).
const SUGGEST_TIMEOUT: Duration = Duration::from_secs(900);

fn suggest_annotations(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let images: Vec<PathBuf> = match args.get("images").and_then(Value::as_array).filter(|l| !l.is_empty()) {
        Some(list) => list
            .iter()
            .take(MAX_PREDICT)
            .map(|v| annotation_image(&project, &json!({ "image": v.as_str().unwrap_or_default() })))
            .collect::<Result<_, _>>()?,
        None => {
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(10).clamp(1, 100) as usize;
            let mut files = scan::images_in(Path::new(&project.data.images));
            files.sort();
            let unseen: Vec<PathBuf> = files.into_iter().filter(|f| !annotate::seen(&project, f)).take(limit).collect();
            if unseen.is_empty() {
                return Err("Todas as imagens já foram anotadas: passe `images` para sugerir nelas.".into());
            }
            unseen
        }
    };
    let busy = on_ui(poster, |_| Ok(json!(crate::session::training())))?.as_bool().unwrap_or(false);
    let source = args.get("source").and_then(Value::as_str).unwrap_or_default();
    let threshold = args.get("threshold").and_then(Value::as_f64);
    let req = suggest::Request { images: &images, source, threshold, busy };
    let (found, summary, used) = suggest::run(&project, &req, SUGGEST_TIMEOUT)?;
    let items: Vec<Value> = found
        .iter()
        .map(|f| {
            let rel = f.path.strip_prefix(&project.data.images).unwrap_or(&f.path).display().to_string();
            let mut boxes = boxes_json(&f.boxes, None);
            for (v, b) in boxes.as_array_mut().into_iter().flatten().zip(&f.boxes) {
                v["score"] = json!(b.score.map(|s| (s * 1000.0).round() / 1000.0));
            }
            let mut item = json!({ "image": rel, "seen": annotate::seen(&project, &f.path), "boxes": boxes });
            if let Some(e) = &f.error {
                item["error"] = json!(e);
            }
            item
        })
        .collect();
    let classes = annotate::classes(&project);
    Ok(json!({
        "project": project.name,
        "source": used,
        "source_label": suggest::label(used),
        "model": summary.get("model"),
        "device": summary.get("device"),
        "avg_ms": summary.get("avg_ms"),
        "timed_out": summary.get("timeout").is_some(),
        "classes": classes,
        "prompts": annotate::prompt_list(&project, &classes),
        "items": items,
        "note": "Sugestões: nada foi gravado. Grave as certas com set_annotations (as caixas já estão na forma dele).",
    }))
}

fn measure_suggestions(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = annotation_project(args)?;
    let limit = args.get("limit").and_then(Value::as_u64).map_or(project.train.advanced.suggest_measure as usize, |n| n.clamp(1, 500) as usize);
    let images = suggest::measure_images(&project, limit);
    if images.is_empty() {
        return Err("Ainda não há imagens anotadas para medir: anote algumas antes.".into());
    }
    let names = annotate::classes(&project);
    let truth: Vec<Vec<gallery::NormBox>> = images.iter().map(|p| annotate::read(&project, p, &names).unwrap_or_default()).collect();
    let wanted: Vec<String> = match args.get("sources").and_then(Value::as_array).filter(|l| !l.is_empty()) {
        Some(list) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        None => vec![String::new()],
    };
    let busy = on_ui(poster, |_| Ok(json!(crate::session::training())))?.as_bool().unwrap_or(false);
    let current = project.train.advanced.suggest_threshold;
    let mut results = Vec::new();
    for source in &wanted {
        let req = suggest::Request { images: &images, source, threshold: Some(suggest::MEASURE_THRESHOLD), busy };
        let item = match suggest::run(&project, &req, SUGGEST_TIMEOUT) {
            Ok((found, summary, used)) => {
                let pairs: Vec<_> = images
                    .iter()
                    .zip(&truth)
                    .map(|(path, t)| (t.clone(), found.iter().find(|f| &f.path == path).map(|f| f.boxes.clone()).unwrap_or_default()))
                    .collect();
                let mut v = suggest::measure_json(&suggest::measure(&pairs, current), used);
                v["avg_ms"] = summary.get("avg_ms").cloned().unwrap_or(Value::Null);
                v["device"] = summary.get("device").cloned().unwrap_or(Value::Null);
                v
            }
            Err(e) => json!({ "source": source, "error": e }),
        };
        results.push(item);
    }
    Ok(json!({ "project": project.name, "images": images.len(), "threshold": current, "results": results }))
}

fn rank_doubtful(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = annotation_project(args)?;
    if suggest::project_onnx(&project).is_none() {
        return Err("As duvidosas pedem o modelo do projeto: treine antes (só na detecção).".into());
    }
    let limit = args.get("limit").and_then(Value::as_u64).map_or(suggest::DOUBT_POOL, |n| n.clamp(1, 2000) as usize);
    let top = args.get("top").and_then(Value::as_u64).map_or(50, |n| n.clamp(1, 2000) as usize);
    let images = suggest::unseen_images(&project, limit);
    if images.is_empty() {
        return Err("Todas as imagens já foram vistas.".into());
    }
    let busy = on_ui(poster, |_| Ok(json!(crate::session::training())))?.as_bool().unwrap_or(false);
    let req = suggest::Request { images: &images, source: "project", threshold: Some(suggest::MEASURE_THRESHOLD), busy };
    let (found, summary, _) = suggest::run(&project, &req, SUGGEST_TIMEOUT)?;
    let pairs: Vec<(PathBuf, Vec<gallery::NormBox>)> = found.into_iter().map(|f| (f.path, f.boxes)).collect();
    let ranked = suggest::rank_by_doubt(&pairs);
    let order: Vec<PathBuf> = ranked.iter().map(|(p, _)| p.clone()).collect();
    let id = project.id.clone();
    let _ = on_ui(poster, move |ui| {
        crate::generated::principal::agent_doubt_order(ui, &id, order);
        Ok(Value::Null)
    });
    let items: Vec<Value> = ranked
        .iter()
        .take(top)
        .map(|(path, d)| {
            let boxes = pairs.iter().find(|(p, _)| p == path).map_or(0, |(_, b)| b.len());
            json!({ "image": path, "doubt": (d * 1000.0).round() / 1000.0, "boxes": boxes })
        })
        .collect();
    Ok(json!({
        "project": project.name, "looked": images.len(), "timeout": summary.get("timeout").is_some(), "images": items
    }))
}

fn search_datasets(args: &Value) -> Result<Value, String> {
    let task = match args.get("task").and_then(Value::as_str).filter(|t| !t.is_empty()) {
        Some(key) => Some(Task::ALL.iter().copied().find(|t| t.key() == key).ok_or_else(|| format!("Tarefa desconhecida: {key}"))?),
        None => None,
    };
    let query = crate::datasets::Query {
        text: args.get("query").and_then(Value::as_str).unwrap_or_default().trim().to_string(),
        task,
        commercial_only: args.get("commercial_only").and_then(Value::as_bool).unwrap_or(false),
    };
    let limit = args.get("limit").and_then(Value::as_u64).map_or(20, |n| n.clamp(1, 100) as usize);
    let (found, error) = crate::datasets::search(&query);
    let total = found.len();
    let items: Vec<Value> = found.iter().take(limit).map(crate::datasets::Dataset::to_json).collect();
    let mut out = json!({ "total": total, "datasets": items });
    if let Some(e) = error {
        out["hugging_face_error"] = json!(e);
    }
    Ok(out)
}

fn download_dataset(args: &Value, poster: &Poster) -> Result<Value, String> {
    use crate::datasets;
    let repo = args.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or("Diga o dataset em `id` (autor/nome).")?;
    let task = match args.get("task").and_then(Value::as_str).filter(|t| !t.is_empty()) {
        Some(key) => Some(Task::ALL.iter().copied().find(|t| t.key() == key).ok_or_else(|| format!("Tarefa desconhecida: {key}"))?),
        None => None,
    };
    let source_text = format!("Dataset: {repo}
Página: https://huggingface.co/datasets/{repo}
Confira a licença na página.
Baixado pelo Lerdo.
");
    let name = args.get("name").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map_or_else(|| datasets::project_name(repo), str::to_string);
    let download = datasets::Download {
        repo: repo.to_string(),
        name: name.clone(),
        dest: datasets::default_dest(&name),
        task,
        max_images: args.get("max_images").and_then(Value::as_u64).map_or(1000, |n| n as usize),
        source_text,
    };
    let stop = AtomicBool::new(false);
    if args.get("plan").and_then(Value::as_bool).unwrap_or(false) {
        let v = datasets::run_worker(&download, true, &stop, &mut |_, _| {})?;
        let plan = datasets::parse_plan(&v).ok_or("Resposta inesperada do conversor.")?;
        return Ok(json!({
            "id": repo,
            "task": plan.task.key(),
            "source": plan.source,
            "images": plan.images,
            "rows": plan.rows,
            "columns": plan.columns,
            "bytes": plan.bytes,
            "bytes_with_limit": plan.bytes_for(download.max_images),
            "classes": plan.classes,
            "class_count": plan.class_count,
            "notes": plan.notes,
            "summary": plan.describe(),
        }));
    }
    let done = datasets::run_worker(&download, false, &stop, &mut |_, _| {})?;
    let project = datasets::create_project(&name, &done)?;
    let shown = project.clone();
    let _ = on_ui(poster, move |ui| {
        crate::generated::principal::open_new_project(ui, shown);
        Ok(Value::Null)
    });
    Ok(json!({
        "project": project.name,
        "project_id": project.id,
        "task": project.task.key(),
        "folder": download.dest.display().to_string(),
        "images": done.get("images"),
        "class_count": done.get("class_count"),
        "classes": done.get("classes"),
        "notes": done.get("notes"),
    }))
}

fn import_videos(args: &Value, poster: &Poster) -> Result<Value, String> {
    let project = find_project(args)?;
    crate::video::available()?;
    let videos: Vec<PathBuf> = args
        .get("videos")
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(Value::as_str).map(PathBuf::from).collect())
        .unwrap_or_default();
    if videos.is_empty() {
        return Err("Diga os vídeos em `videos`.".into());
    }
    let category = args.get("category").and_then(Value::as_str).unwrap_or_default();
    let dest = crate::video::destination(&project, category)?;
    let defaults = crate::video::Options::default();
    let options = crate::video::Options {
        every: args.get("every").and_then(Value::as_f64).map_or(defaults.every, |v| v.clamp(0.1, 600.0)),
        max_side: args.get("max_side").and_then(Value::as_u64).map_or(defaults.max_side, |v| v.min(8192) as u32),
        ..defaults
    };
    let done = crate::video::import(&videos, &dest, &options, &mut |_, _, _| true);
    if done.frames() > 0 {
        notify_annotations(poster, &project);
    }
    let items: Vec<Value> = done
        .videos
        .iter()
        .map(|(video, result)| match result {
            Ok(frames) => json!({ "video": video, "frames": frames }),
            Err(e) => json!({ "video": video, "error": e }),
        })
        .collect();
    Ok(json!({ "project": project.name, "folder": done.dest, "frames": done.frames(), "videos": items, "summary": done.describe() }))
}

/// A tela relê as anotações do projeto, se ele está aberto.
fn notify_annotations(poster: &Poster, project: &Project) {
    let id = project.id.clone();
    let _ = on_ui(poster, move |ui| {
        crate::generated::principal::agent_annotations_changed(ui, &id);
        Ok(Value::Null)
    });
}

fn environment() -> Value {
    let status = pyenv::status();
    json!({
        "ready": status.as_ref().is_some_and(|s| s.ready),
        "tables_ready": status.as_ref().is_some_and(|s| s.ready && s.tables),
        "description": status.as_ref().map(|s| s.describe()),
        "status": status,
        "dir": pyenv::env_dir().display().to_string(),
    })
}

// ---- A ponte stdio (Lerdo.exe --mcp-stdio) ----

/// Manda um pedido ao app e devolve o corpo da resposta (vazio numa notificação).
fn post(port: u16, body: &str) -> std::io::Result<String> {
    let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(2))?;
    stream.set_read_timeout(Some(Duration::from_secs(900)))?;
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response)?;
    let text = String::from_utf8_lossy(&response);
    Ok(text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default())
}

/// O nome do mutex que o app aberto segura (as pontes não): diz à ponte que já há um Lerdo.
#[cfg(windows)]
const APP_MUTEX: &str = "Local\\Lerdo.App";

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    unsafe extern "system" {
        pub fn CreateMutexW(attributes: *mut c_void, owner: i32, name: *const u16) -> *mut c_void;
        pub fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        pub fn CloseHandle(handle: *mut c_void) -> i32;
        pub fn GetStdHandle(which: u32) -> *mut c_void;
        pub fn SetHandleInformation(handle: *mut c_void, mask: u32, flags: u32) -> i32;
    }

    /// A entrada e as saídas desta ponte não passam para o app que ela abre: senão o app
    /// seguraria os canais do cliente abertos depois de a ponte terminar.
    pub fn keep_std_handles() {
        const HANDLE_FLAG_INHERIT: u32 = 1;
        // STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE.
        for which in [-10i32, -11, -12] {
            // SAFETY: handles do próprio processo; só o sinal de herança muda.
            unsafe {
                let handle = GetStdHandle(which as u32);
                if !handle.is_null() {
                    SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
                }
            }
        }
    }
    pub fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

/// O app abriu: segura o mutex até fechar (o processo solta sozinho).
pub fn mark_app_open() {
    #[cfg(windows)]
    {
        let name = win::wide(APP_MUTEX);
        // SAFETY: nome terminado em zero; o handle fica aberto de propósito, até o fim do processo.
        let _ = unsafe { win::CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
    }
}

/// Um Lerdo (o app, não uma ponte) já está aberto: aí a ponte não abre outro.
fn app_already_open() -> bool {
    #[cfg(windows)]
    {
        const SYNCHRONIZE: u32 = 0x0010_0000;
        let name = win::wide(APP_MUTEX);
        // SAFETY: nome terminado em zero; o handle aberto é fechado logo.
        let handle = unsafe { win::OpenMutexW(SYNCHRONIZE, 0, name.as_ptr()) };
        if handle.is_null() {
            return false;
        }
        unsafe { win::CloseHandle(handle) };
        true
    }
    #[cfg(not(windows))]
    false
}

/// Abre o Lerdo (sem a ponte), solto deste processo.
fn launch_app() {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut cmd = std::process::Command::new(exe);
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        win::keep_std_handles();
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    let _ = cmd.spawn();
}

/// A ponte: lê o JSON-RPC da entrada (uma mensagem por linha) e escreve as respostas na saída.
pub fn stdio_bridge(port: Option<u16>) {
    let port = port.unwrap_or_else(|| settings().port);
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let mut launched = false;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let mut reply = post(port, &line);
        // O app fechado (nenhum Lerdo aberto) e o servidor ligado: abre ele (uma vez) e espera o
        // servidor subir. Com um Lerdo aberto que não responde, não abre outro.
        if reply.is_err() && settings().enabled && (launched || !app_already_open()) {
            if !launched {
                launch_app();
                launched = true;
            }
            let until = Instant::now() + Duration::from_secs(40);
            while reply.is_err() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(500));
                reply = post(port, &line);
            }
        }
        let text = match reply {
            Ok(body) => body,
            Err(e) => {
                // Só um pedido (com id) espera resposta.
                let id = serde_json::from_str::<Value>(&line).ok().and_then(|v| v.get("id").cloned());
                let Some(id) = id else { continue };
                let hint = if !settings().enabled {
                    "ligue o servidor MCP no Lerdo (página Ambiente)"
                } else if app_already_open() {
                    "o Lerdo está aberto, mas não nesta porta: confira a porta na página Ambiente e adicione ao Claude Desktop de novo"
                } else {
                    "abra o Lerdo"
                };
                json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32000, "message": format!("O Lerdo não respondeu em 127.0.0.1:{port} ({e}): {hint}.") } }).to_string()
            }
        };
        if text.trim().is_empty() {
            continue;
        }
        if writeln!(stdout, "{}", text.trim()).and_then(|()| stdout.flush()).is_err() {
            break;
        }
    }
}

// ---- O Claude Desktop ----

/// Os `claude_desktop_config.json` do Claude Desktop instalado: o de `%APPDATA%\Claude` e o
/// da instalação pela Microsoft Store (o pacote guarda o `AppData` numa pasta dele).
pub fn claude_config_paths() -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = PathBuf::from(appdata).join("Claude");
        if dir.is_dir() {
            found.push(dir.join("claude_desktop_config.json"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        if let Ok(entries) = std::fs::read_dir(PathBuf::from(local).join("Packages")) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().starts_with("Claude_") {
                    let dir = entry.path().join("LocalCache").join("Roaming").join("Claude");
                    if dir.is_dir() {
                        found.push(dir.join("claude_desktop_config.json"));
                    }
                }
            }
        }
    }
    found
}

/// A entrada do Lerdo no `mcpServers`: a ponte stdio deste executável.
pub fn server_entry(exe: &Path, port: u16) -> Value {
    json!({ "command": exe.display().to_string(), "args": ["--mcp-stdio", "--port", port.to_string()] })
}

/// Põe (ou atualiza) o Lerdo no `mcpServers` de um `claude_desktop_config.json`, sem mexer no
/// resto. Um arquivo que não é JSON fica como está (erro).
pub fn add_to_config(path: &Path, exe: &Path, port: u16) -> Result<(), String> {
    let mut config: Value = match std::fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => serde_json::from_str(&text)
            .map_err(|e| format!("{} não é um JSON válido ({e}): corrija o arquivo antes.", path.display()))?,
        _ => json!({}),
    };
    let root = config.as_object_mut().ok_or_else(|| format!("{} não é um objeto JSON.", path.display()))?;
    let servers = root.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or_else(|| format!("O mcpServers de {} não é um objeto.", path.display()))?;
    servers.insert(SERVER_NAME.into(), server_entry(exe, port));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(|e| format!("Não foi possível gravar {}: {e}", path.display()))
}

/// Põe o Lerdo em todo Claude Desktop instalado; devolve os arquivos mudados.
pub fn add_to_claude_desktop(port: u16) -> Result<Vec<PathBuf>, String> {
    let paths = claude_config_paths();
    if paths.is_empty() {
        return Err("O Claude Desktop não foi encontrado (nem em %APPDATA%\\Claude, nem na instalação da Microsoft Store).".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    for path in &paths {
        add_to_config(path, &exe, port)?;
    }
    Ok(paths)
}
