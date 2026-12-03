//! Lerdo: o ponto de entrada do desktop. Gerado pela IDE do Aylis (pode editar).
// Sem console no Windows quando publicado (em desenvolvimento, a saída vai para a IDE).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> Result<(), aylis::Error> {
    // `Lerdo.exe --mcp-stdio [--port N]`: a ponte do MCP para o Claude Desktop (sem janela; o
    // app aberto é quem responde).
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--mcp-stdio") {
        let port = args.iter().position(|a| a == "--port").and_then(|i| args.get(i + 1)).and_then(|p| p.parse().ok());
        lerdo::mcp::stdio_bridge(port);
        return Ok(());
    }
    lerdo::app()?.run()
}
