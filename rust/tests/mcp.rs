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
