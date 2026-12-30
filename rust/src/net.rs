//! Os pedidos HTTP das threads de trabalho (as buscas de datasets, as prévias e o Python), pelo
//! HTTP do Aylis: o proxy do sistema, os redirecionamentos conferidos (a chave não vai para outro
//! host) e os limites. Nunca na thread da tela: o pedido espera a resposta.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use aylis::prelude::{HttpRequest, HttpResponse};
use aylis::providers::net::http_blocking;

/// Por que um pedido não deu certo.
#[derive(Debug, PartialEq)]
pub enum Fail {
    /// O servidor respondeu com um status que não é 2xx.
    Status(u16),
    /// Não chegou resposta (sem internet, prazo, TLS...).
    Transport(String),
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fail::Status(code) => write!(f, "o servidor respondeu {code}"),
            Fail::Transport(e) => f.write_str(e),
        }
    }
}

/// Um GET com o prazo em segundos.
pub fn get(url: &str, seconds: u32) -> HttpRequest {
    HttpRequest::get(url).timeout_ms(seconds * 1000)
}

/// O endereço com os parâmetros da busca.
pub fn with_query(url: &str, params: &[(&str, &str)]) -> String {
    let pairs: Vec<String> = params.iter().map(|(k, v)| format!("{k}={}", crate::datasets::encode(v))).collect();
    format!("{url}?{}", pairs.join("&"))
}

/// Manda e espera; só uma resposta 2xx é `Ok`.
pub fn send(request: HttpRequest) -> Result<HttpResponse, Fail> {
    let response = http_blocking(request).map_err(|e| Fail::Transport(e.to_string()))?;
    if response.ok() { Ok(response) } else { Err(Fail::Status(response.status)) }
}

/// Baixa um arquivo grande para `dest`, sem prazo; `progress` recebe os bytes recebidos e o
/// total (0: o servidor não diz). O `stop` cancela na hora, também com o servidor parado.
pub fn download(url: &str, dest: &Path, progress: &dyn Fn(u64, u64), stop: &AtomicBool) -> Result<(), String> {
    /// O maior arquivo aceito.
    const LIMIT: u64 = 4 << 30;
    let cancel = aylis::core::providers::HttpCancel::new();
    let (tx, rx) = mpsc::channel();
    let mut request = get(url, 0).max_response_bytes(LIMIT).save_to(dest).progress(move |received, total| {
        let _ = tx.send((received, total));
    });
    request.connect_timeout_ms = 30_000;
    request.cancel = Some(cancel.clone());
    let worker = std::thread::spawn(move || send(request));
    while !worker.is_finished() {
        if stop.load(Ordering::Relaxed) {
            cancel.cancel();
        }
        if let Ok((received, total)) = rx.recv_timeout(Duration::from_millis(200)) {
            progress(received, total);
        }
    }
    let result = worker.join().map_err(|_| "O download parou.".to_string())?;
    if cancel.is_cancelled() {
        return Err("Interrompido.".into());
    }
    result.map(|_| ()).map_err(|e| format!("Não foi possível baixar {url}: {e}"))
}
