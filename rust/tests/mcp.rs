//! O Lerdo no `claude_desktop_config.json`: entra no `mcpServers` sem mexer no resto, atualiza
//! a porta e não estraga um arquivo que não é JSON.

use std::path::Path;

use serde_json::{Value, json};

fn temp_config(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("lerdo_mcp_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("claude_desktop_config.json")
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn adds_the_server_keeping_the_rest() {
    let path = temp_config("keep");
    let before = json!({
        "mcpServers": { "outro": { "command": "outro.exe", "args": [] } },
        "preferences": { "tema": "escuro" }
    });
    std::fs::write(&path, before.to_string()).unwrap();
    let exe = Path::new("C:\\Apps\\Lerdo\\Lerdo.exe");
    lerdo::mcp::add_to_config(&path, exe, 47811).unwrap();
    let after = read(&path);
    assert_eq!(after["preferences"]["tema"], "escuro");
    assert_eq!(after["mcpServers"]["outro"]["command"], "outro.exe");
    assert_eq!(after["mcpServers"]["lerdo"]["command"], "C:\\Apps\\Lerdo\\Lerdo.exe");
    assert_eq!(after["mcpServers"]["lerdo"]["args"], json!(["--mcp-stdio", "--port", "47811"]));
    // De novo, noutra porta: atualiza a mesma entrada.
    lerdo::mcp::add_to_config(&path, exe, 50000).unwrap();
    let again = read(&path);
    assert_eq!(again["mcpServers"]["lerdo"]["args"][2], "50000");
    assert_eq!(again["mcpServers"].as_object().unwrap().len(), 2);
}

#[test]
fn creates_the_file_when_missing_and_refuses_broken_json() {
    let path = temp_config("new");
    lerdo::mcp::add_to_config(&path, Path::new("Lerdo.exe"), 47811).unwrap();
    assert_eq!(read(&path)["mcpServers"]["lerdo"]["args"][0], "--mcp-stdio");
    std::fs::write(&path, "{ isto não é json").unwrap();
    assert!(lerdo::mcp::add_to_config(&path, Path::new("Lerdo.exe"), 47811).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ isto não é json", "o arquivo ruim ficou como estava");
}

/// Um `initialize` pelo HTTP; devolve a linha de status da resposta.
fn initialize(ip: std::net::IpAddr, port: u16) -> String {
    initialize_from(ip, port, "")
}

/// Como o [`initialize`], com mais cabeçalhos (cada um com o `\r\n`).
fn initialize_from(ip: std::net::IpAddr, port: u16, headers: &str) -> String {
    use std::io::{Read, Write};
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}}}"#;
    let mut stream = std::net::TcpStream::connect((ip, port)).unwrap();
    write!(stream, "POST /mcp HTTP/1.1\r\nHost: {ip}:{port}\r\n{headers}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply.lines().next().unwrap_or_default().to_string()
}

#[test]
fn outra_maquina_conecta_so_com_a_opcao() {
    let app = lerdo::app().unwrap();
    let Some(lan) = lerdo::mcp::local_ip() else { return eprintln!("sem rede: o teste não roda") };
    let port = 47_899;
    let here: std::net::IpAddr = [127, 0, 0, 1].into();
    let closed = |ip| std::net::TcpStream::connect_timeout(&(ip, port).into(), std::time::Duration::from_secs(2)).is_err();

    // Só esta máquina: o IP da rede nem conecta.
    lerdo::mcp::start(app.ui.poster(), port, false).unwrap();
    assert!(closed(lan));
    assert!(initialize(here, port).contains("200"));
    // Uma página de outro site, aberta no navegador, não fala com o servidor.
    assert!(initialize_from(here, port, "Origin: https://exemplo.com\r\n").contains("403"));
    assert!(initialize_from(here, port, "Origin: http://localhost:3000\r\n").contains("200"));

    // Aceitando outras máquinas (religa na mesma porta): pelo IP da rede e daqui.
    lerdo::mcp::start(app.ui.poster(), port, true).unwrap();
    assert!(lerdo::mcp::running_external());
    assert!(initialize(lan, port).contains("200"));
    assert!(initialize(here, port).contains("200"));

    // E de volta a só esta máquina.
    lerdo::mcp::start(app.ui.poster(), port, false).unwrap();
    assert!(closed(lan));
    assert!(initialize(here, port).contains("200"));
    lerdo::mcp::stop();
}
