//! O servidor MCP do Lerdo: um agente (o Claude Desktop, o Claude Code...) lista os projetos,
//! lê os treinos e as métricas, treina, para e testa o ONNX.
//!
//! Duas pontas:
//! - o app aberto escuta em `http://127.0.0.1:<porta>/mcp` (o transporte HTTP do MCP, com a
//!   resposta em JSON): só a própria máquina conecta, e um `Origin` de fora é recusado. Com
//!   "aceitar conexões de outras máquinas", escuta em todas as interfaces, e quem vem de outra
//!   máquina manda a chave de acesso (`Authorization: Bearer <chave>`);
//! - `Lerdo.exe --mcp-stdio [--port N]` é a ponte para os clientes que só falam stdio (o
//!   Claude Desktop): cada linha da entrada vai ao app pelo HTTP, e a resposta volta na saída.
//!   Com o app fechado (e o servidor ligado), a ponte abre o Lerdo e espera ele responder.
//!
//! A porta, se o servidor liga, se aceita outras máquinas e a chave ficam em `mcp.json`, na
//! pasta de dados do app.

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
use crate::{gallery, pyenv, runs, scan};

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

// ---- A configuração ----

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub port: u16,
    /// Aceita conexões de outras máquinas (com a chave); sem isso, só desta.
    pub external: bool,
    /// A chave que outra máquina manda (`Authorization: Bearer <chave>`); criada na primeira vez.
    pub token: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: false, port: DEFAULT_PORT, external: false, token: String::new() }
    }
}

/// Uma chave nova: 256 bits das chaves aleatórias do `RandomState` (vêm do sistema).
pub fn new_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
    (0..4u64)
        .map(|part| {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u64(part);
            hasher.write_u128(nanos);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

/// O IP desta máquina na rede (o da interface que sai para fora; nenhum pacote é enviado).
pub fn local_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("8.8.8.8", 80)).ok()?;
    socket.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_unspecified())
}

/// O comando que adiciona o Lerdo ao Claude Code: o desta máquina, ou o de outra (com o IP e a
/// chave) quando o servidor aceita conexões de fora.
pub fn claude_code_command(settings: &Settings) -> String {
    let port = settings.port;
    match (settings.external, local_ip()) {
        (true, Some(ip)) => format!(
            "claude mcp add --transport http lerdo http://{ip}:{port}/mcp --header \"Authorization: Bearer {}\"",
            settings.token
        ),
        _ => format!("claude mcp add --transport http lerdo http://127.0.0.1:{port}/mcp"),
    }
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
    token: String,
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
/// parar). Com `external`, escuta em todas as interfaces e outra máquina manda `token`. Com a
/// porta ocupada, devolve o erro e fica desligado.
pub fn start(poster: Poster, port: u16, external: bool, token: &str) -> Result<(), String> {
    let same = SERVER.lock().ok().is_some_and(|s| {
        s.as_ref().is_some_and(|r| r.port == port && r.external == external && r.token == token)
    });
    if same {
        return Ok(());
    }
    stop();
    let address = if external { "0.0.0.0" } else { "127.0.0.1" };
    let listener = TcpListener::bind((address, port))
        .map_err(|e| format!("A porta {port} não está livre ({e}): escolha outra."))?;
    let key = token.to_string();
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
                let (poster, key) = (poster.clone(), key.clone());
                // Um pedido demorado (um teste do ONNX) não segura os outros.
                let _ = std::thread::Builder::new().name("lerdo-mcp-req".into()).spawn(move || serve(stream, &poster, &key));
            }
        })
        .map_err(|e| e.to_string())?;
    if let Ok(mut server) = SERVER.lock() {
        *server = Some(Running { port, external, token: token.to_string(), stop: flag, listener: thread });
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

/// Liga ou desliga conforme a configuração gravada (ao abrir o app). Aceitando outras máquinas
/// sem chave, cria e grava uma.
pub fn apply(poster: Poster) -> Result<(), String> {
    let mut s = settings();
    if s.external && s.token.is_empty() {
        s.token = new_token();
        save_settings(&s)?;
    }
    if s.enabled { start(poster, s.port, s.external, &s.token) } else {
        stop();
        Ok(())
    }
}

struct Request {
    method: String,
    path: String,
    origin: Option<String>,
    authorization: Option<String>,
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
    let (mut length, mut origin, mut authorization) = (0usize, None, None);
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
                "authorization" => authorization = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }
    if length > MAX_BODY {
        return Err("Pedido grande demais.".into());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    Ok(Request { method, path, origin, authorization, body })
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

/// A chave que veio no pedido confere (comparando tudo, para o tempo não dizer onde errou).
fn token_matches(authorization: Option<&str>, token: &str) -> bool {
    let sent = authorization.and_then(|a| a.strip_prefix("Bearer ")).unwrap_or_default().trim().as_bytes();
    let token = token.as_bytes();
    !token.is_empty() && sent.len() == token.len() && sent.iter().zip(token).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

fn serve(mut stream: TcpStream, poster: &Poster, token: &str) {
    let from_here = stream.peer_addr().is_ok_and(|a| a.ip().is_loopback());
    let request = match read_request(&mut stream) {
        Ok(r) => r,
        Err(e) => return respond(&mut stream, "400 Bad Request", &json!({ "error": e }).to_string()),
    };
    if !from_here && !token_matches(request.authorization.as_deref(), token) {
        return respond(&mut stream, "401 Unauthorized", &json!({ "error": "Chave de acesso ausente ou errada (Authorization: Bearer <chave>)" }).to_string());
    }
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
                "instructions": "O Lerdo treina modelos de classificação e de detecção em imagens e gera o ONNX. \
                    Comece por list_projects; get_project mostra as pastas e o estado; train treina (um por vez, \
                    na GPU), training_status acompanha e predict testa o ONNX nas imagens. O app mostra tudo na tela.",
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

fn tools() -> Value {
    let read_only = json!({ "readOnlyHint": true, "openWorldHint": false });
    json!([
        {
            "name": "list_projects",
            "title": "Listar os projetos",
            "description": "Os projetos do Lerdo: nome, id, tipo (classificação ou detecção) e o último treino.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": read_only,
        },
        {
            "name": "get_project",
            "title": "Ver um projeto",
            "description": "Os dados de um projeto: as pastas das imagens e dos labels, a pasta e o arquivo do ONNX, \
                as opções de treino, as cópias com filtros, o último treino e a conferência dos dados.",
            "inputSchema": { "type": "object", "properties": { "project": project_arg() }, "required": ["project"] },
            "annotations": read_only,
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
                Os parâmetros que faltarem ficam os do projeto; os dados passados ficam gravados nele.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "model": { "type": "string", "description": "O modelo: classificação mobilenetv4_conv_small.e2400_r224_in1k, efficientnet_b0.ra_in1k ou convnext_tiny.in12k_ft_in1k; detecção nano, small, medium ou large (o RF-DETR)." },
                    "epochs": { "type": "integer", "minimum": 1, "maximum": 1000 },
                    "batch_size": { "type": "integer", "minimum": 1, "maximum": 512, "description": "Um lote fixo (desliga o desempenho automático)." },
                    "auto": { "type": "boolean", "description": "O desempenho automático: o lote e os processos saem do que a máquina tem livre (o padrão)." },
                    "lr": { "type": "number", "exclusiveMinimum": 0, "description": "A taxa de aprendizado." },
                    "image_size": { "type": "integer", "enum": store::IMAGE_SIZES, "description": "O lado da imagem no modelo, em pixels (0: o do modelo). Menor é mais rápido; maior enxerga detalhes pequenos." },
                    "patience": { "type": "integer", "minimum": 0, "maximum": 1000, "description": "Para depois de tantas épocas sem melhora (0: não para)." },
                    "validate_every": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Valida a cada tantas épocas." },
                    "device": { "type": "string", "enum": ["auto", "gpu", "cpu"] }
                },
                "required": ["project"]
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false },
        },
        {
            "name": "training_status",
            "title": "Andamento do treino",
            "description": "O treino em andamento (ou o último) do projeto: a situação, a etapa, as métricas de cada época, \
                o fim do log e, concluído, o ONNX e a velocidade dele.",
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
            "description": "Roda o ONNX do último treino (pelo ONNX Runtime, na CPU) em imagens: na classificação, as 3 \
                categorias mais prováveis; na detecção, as caixas (x, y, w, h de 0 a 1) com a confiança. Cada imagem traz o \
                tempo (ms). Sem `images`, usa imagens do próprio projeto (com a resposta esperada).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": project_arg(),
                    "images": { "type": "array", "items": { "type": "string" }, "description": "Caminhos de imagens (até 200)." },
                    "sample": { "type": "integer", "minimum": 1, "maximum": 200, "description": "Sem `images`: quantas imagens do projeto (padrão 12)." },
                    "threshold": { "type": "number", "minimum": 0, "maximum": 1, "description": "Detecção: a confiança mínima (padrão 0,5)." }
                },
                "required": ["project"]
            },
            "annotations": read_only,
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
        "list_runs" => Ok(list_runs(&find_project(args)?)),
        "train" => train(args, poster),
        "training_status" => training_status(&find_project(args)?, poster),
        "stop_training" => on_ui(poster, |ui| crate::generated::principal::agent_stop(ui)),
        "predict" => predict(args),
        "environment" => Ok(environment()),
        _ => Err(format!("Ferramenta desconhecida: {name}")),
    }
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

fn train(args: &Value, poster: &Poster) -> Result<Value, String> {
    let mut project = find_project(args)?;
    let t = &mut project.train;
    if let Some(model) = args.get("model").and_then(Value::as_str) {
        let choice = store::models(project.task)
            .iter()
            .find(|m| m.key.eq_ignore_ascii_case(model) || m.label.eq_ignore_ascii_case(model))
            .ok_or_else(|| {
                let keys: Vec<&str> = store::models(project.task).iter().map(|m| m.key).collect();
                format!("Modelo desconhecido: {model}. Os modelos: {}", keys.join(", "))
            })?;
        t.model = choice.key.to_string();
    }
    if let Some(epochs) = args.get("epochs").and_then(Value::as_u64) {
        t.epochs = epochs.clamp(1, 1000) as u32;
    }
    if let Some(batch) = args.get("batch_size").and_then(Value::as_u64) {
        t.batch_size = batch.clamp(1, 512) as u32;
        t.auto = false; // o lote pedido vale; o resto fica automático (0)
    }
    if let Some(auto) = args.get("auto").and_then(Value::as_bool) {
        t.auto = auto;
    }
    if let Some(size) = args.get("image_size").and_then(Value::as_u64) {
        t.image_size = store::IMAGE_SIZES
            .iter()
            .copied()
            .find(|s| u64::from(*s) == size)
            .ok_or_else(|| format!("Tamanho da imagem desconhecido: {size}. Os tamanhos: {:?}", store::IMAGE_SIZES))?;
    }
    if let Some(patience) = args.get("patience").and_then(Value::as_u64) {
        t.patience = patience.min(1000) as u32;
    }
    if let Some(every) = args.get("validate_every").and_then(Value::as_u64) {
        t.validate_every = every.clamp(1, 100) as u32;
    }
    if let Some(lr) = args.get("lr").and_then(Value::as_f64) {
        if lr <= 0.0 {
            return Err("A taxa (`lr`) precisa ser maior que zero.".into());
        }
        t.lr = lr;
    }
    if let Some(device) = args.get("device").and_then(Value::as_str) {
        if !store::DEVICES.contains(&device) {
            return Err(format!("Dispositivo desconhecido: {device} (auto, gpu ou cpu)."));
        }
        t.device = device.to_string();
    }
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
    let job: Value = std::fs::read_to_string(dir.join("job.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let end: Value = std::fs::read_to_string(dir.join("run.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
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
        "live": live,
    }))
}

fn predict(args: &Value) -> Result<Value, String> {
    let project = find_project(args)?;
    let run = project.last_run.as_ref().filter(|r| r.status == "done" && Path::new(&r.onnx).is_file());
    let onnx = run.map(|r| r.onnx.clone()).ok_or("O projeto ainda não tem um ONNX: treine antes.")?;
    if !pyenv::python_exe().is_file() {
        return Err("O ambiente de treino não está pronto (página Ambiente).".into());
    }
    let mut expected = std::collections::HashMap::new();
    let images: Vec<String> = match args.get("images").and_then(Value::as_array) {
        Some(list) if !list.is_empty() => {
            let paths: Vec<String> = list.iter().filter_map(Value::as_str).map(str::to_string).collect();
            if let Some(missing) = paths.iter().find(|p| !Path::new(p).is_file()) {
                return Err(format!("Imagem não encontrada: {missing}"));
            }
            paths.into_iter().take(MAX_PREDICT).collect()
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
                    if project.task == Task::Classification {
                        expected.insert(path.clone(), s.label.clone());
                    }
                    path
                })
                .collect()
        }
    };
    let threshold = args.get("threshold").and_then(Value::as_f64).unwrap_or(0.5);
    let job_path = std::env::temp_dir().join(format!("lerdo_mcp_predict_{}.json", store::now()));
    let job = json!({ "onnx": onnx, "images": images, "threshold": threshold });
    std::fs::write(&job_path, job.to_string()).map_err(|e| e.to_string())?;
    crate::trainer::install()?;
    let mut cmd = pyenv::python();
    cmd.args(["-m", crate::trainer::PACKAGE, "predict", "--job"]).arg(&job_path);
    let (_process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;
    let (mut results, mut summary, mut error) = (Vec::new(), Value::Null, None);
    let deadline = Instant::now() + Duration::from_secs(600);
    while let Ok(out) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        match out {
            Output::Event(mut v) => match v.get("type").and_then(Value::as_str).unwrap_or_default() {
                "prediction" => {
                    if let Some(obj) = v.as_object_mut() {
                        for key in ["type", "index", "total"] {
                            obj.remove(key);
                        }
                        let path = obj.get("image").and_then(Value::as_str).unwrap_or_default().to_string();
                        if let Some(label) = expected.get(&path) {
                            let top = obj.get("top").and_then(|t| t.pointer("/0/label")).and_then(Value::as_str).unwrap_or_default().to_string();
                            obj.insert("expected".into(), json!(label));
                            obj.insert("correct".into(), json!(&top == label));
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
    if let Some(e) = error {
        return Err(format!("O teste falhou: {e}"));
    }
    let checked: Vec<&Value> = results.iter().filter(|r| r.get("correct").is_some()).collect();
    let right = checked.iter().filter(|r| r.get("correct") == Some(&json!(true))).count();
    Ok(json!({
        "project": project.name,
        "onnx": onnx,
        "images": results.len(),
        "correct": if checked.is_empty() { Value::Null } else { json!({ "right": right, "of": checked.len() }) },
        "avg_ms": summary.get("avg_ms"),
        "avg_model_ms": summary.get("avg_model_ms"),
        "device": "CPU",
        "results": results,
    }))
}

fn environment() -> Value {
    let status = pyenv::status();
    json!({
        "ready": status.as_ref().is_some_and(|s| s.ready),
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
