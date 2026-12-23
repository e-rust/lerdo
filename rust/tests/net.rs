//! Os pedidos HTTP das threads de trabalho, contra um servidor de teste neste computador.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use lerdo::net;

/// Um servidor que responde `head` e `body` a um pedido e segura a conexão por `hold`.
fn server(head: String, body: Vec<u8>, hold: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0u8; 4096]);
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
        let _ = stream.flush();
        std::thread::sleep(hold);
    });
    format!("http://127.0.0.1:{port}/arquivo")
}

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("lerdo_net_{}_{name}", std::process::id()))
}

#[test]
fn baixa_o_arquivo_inteiro_com_o_progresso() {
    let body: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();
    let url = server(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()), body.clone(), Duration::ZERO);
    let dest = temp("inteiro.bin");
    let last = AtomicU64::new(0);
    net::download(&url, &dest, &|_, total| last.store(total, Ordering::Relaxed), &AtomicBool::new(false)).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), body);
    assert_eq!(last.load(Ordering::Relaxed), 300_000);
    let _ = std::fs::remove_file(&dest);
}

#[test]
fn parar_vale_com_o_servidor_parado() {
    // Promete 1 MB, manda 10 bytes e para.
    let url = server("HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\n".into(), vec![1; 10], Duration::from_secs(15));
    let dest = temp("parado.bin");
    let stop = AtomicBool::new(false);
    let started = Instant::now();
    let result = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(500));
            stop.store(true, Ordering::Relaxed);
        });
        net::download(&url, &dest, &|_, _| {}, &stop)
    });
    assert_eq!(result, Err("Interrompido.".to_string()));
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
    assert!(!dest.exists());
}

#[test]
fn status_de_erro_nao_e_resposta() {
    let url = server("HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(), Vec::new(), Duration::ZERO);
    assert_eq!(net::send(net::get(&url, 5)).unwrap_err(), net::Fail::Status(403));
}

#[test]
fn parametros_da_busca() {
    assert_eq!(net::with_query("https://a.b/c", &[("q", "cão e gato"), ("page", "1")]), "https://a.b/c?q=c%C3%A3o%20e%20gato&page=1");
}
