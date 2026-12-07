//! Um processo filho (o Python) com a saída lida em linhas: `@@lerdo {json}` é evento do
//! worker (`trainer/lerdo_trainer/events.py`); o resto é o log das bibliotecas.

use std::io::Read;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub const EVENT_PREFIX: &str = "@@lerdo ";

/// O que o processo mandou.
#[derive(Debug)]
pub enum Output {
    Line(String),
    Event(serde_json::Value),
    /// Terminou (o código de saída, `None` se foi derrubado).
    Exit(Option<i32>),
}

/// Um número de um evento do worker.
pub fn num(v: &serde_json::Value, key: &str) -> Option<f64> {
    v.get(key).and_then(serde_json::Value::as_f64)
}

/// Um texto de um evento do worker (vazio se não veio).
pub fn text(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(serde_json::Value::as_str).unwrap_or_default().to_string()
}

/// O processo em andamento (para parar).
#[derive(Clone)]
pub struct Process {
    pid: u32,
}

impl Process {
    /// Derruba a árvore inteira: os DataLoaders do PyTorch abrem processos filhos.
    pub fn kill(&self) {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/PID", &self.pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null());
        hide_window(&mut cmd);
        let _ = cmd.status();
    }
}

/// Sem a janela de console piscando no Windows.
pub fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// Inicia o processo; a saída (as duas) chega pelo canal, e `Exit` por último.
pub fn spawn(cmd: Command) -> std::io::Result<(Process, Receiver<Output>)> {
    spawn_inner(cmd, false).map(|(p, rx, _)| (p, rx))
}

/// Como o [`spawn`], com a entrada aberta: o app manda os pedidos, um por linha (o worker que
/// fica vivo, como o do SAM). Fechar a entrada encerra o worker.
pub fn spawn_with_input(cmd: Command) -> std::io::Result<(Process, Receiver<Output>, ChildStdin)> {
    let (process, rx, input) = spawn_inner(cmd, true)?;
    Ok((process, rx, input.ok_or_else(|| std::io::Error::other("sem a entrada do processo"))?))
}

fn spawn_inner(mut cmd: Command, input: bool) -> std::io::Result<(Process, Receiver<Output>, Option<ChildStdin>)> {
    cmd.stdin(if input { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    hide_window(&mut cmd);
    let mut child = cmd.spawn()?;
    let pid = child.id();
    let stdin = child.stdin.take();
    let (tx, rx) = mpsc::channel();
    let mut readers = Vec::new();
    if let Some(out) = child.stdout.take() {
        let tx = tx.clone();
        readers.push(thread::spawn(move || read_lines(out, &tx)));
    }
    if let Some(err) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(thread::spawn(move || read_lines(err, &tx)));
    }
    thread::spawn(move || {
        for reader in readers {
            let _ = reader.join();
        }
        let code = child.wait().ok().and_then(|s| s.code());
        let _ = tx.send(Output::Exit(code));
    });
    Ok((Process { pid }, rx, stdin))
}

/// Linhas terminadas em `\n` ou `\r`: as barras de progresso (tqdm) reescrevem a linha com `\r`.
fn read_lines(mut reader: impl Read, tx: &Sender<Output>) {
    let mut buf = [0u8; 8192];
    let mut line = Vec::new();
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                send_line(&mut line, tx);
            } else {
                line.push(b);
            }
        }
    }
    send_line(&mut line, tx);
}

fn send_line(line: &mut Vec<u8>, tx: &Sender<Output>) {
    let text = String::from_utf8_lossy(line).trim_end().to_string();
    line.clear();
    if text.is_empty() {
        return;
    }
    let out = match text.strip_prefix(EVENT_PREFIX).and_then(|json| serde_json::from_str(json).ok()) {
        Some(event) => Output::Event(event),
        None => Output::Line(text),
    };
    let _ = tx.send(out);
}

/// Repassa a saída em lotes, para a tela não repintar a cada linha: o log no máximo a cada
/// 150 ms; um evento sai na hora (com o log que veio antes dele).
pub fn forward(rx: Receiver<Output>, deliver: impl Fn(Vec<Output>) + Send + 'static) {
    const EVERY: Duration = Duration::from_millis(150);
    /// Uma barra de progresso pode mandar milhares de linhas: a tela guarda só as últimas.
    const MAX_LINES: usize = 400;
    thread::spawn(move || {
        let mut pending: Vec<Output> = Vec::new();
        let mut last = Instant::now();
        loop {
            let (flush, done) = match rx.recv_timeout(EVERY) {
                Ok(Output::Line(line)) => {
                    pending.push(Output::Line(line));
                    (last.elapsed() >= EVERY, false)
                }
                Ok(Output::Exit(code)) => {
                    pending.push(Output::Exit(code));
                    (true, true)
                }
                Ok(event) => {
                    pending.push(event);
                    (true, false)
                }
                Err(RecvTimeoutError::Timeout) => (!pending.is_empty(), false),
                Err(RecvTimeoutError::Disconnected) => (true, true),
            };
            if flush && !pending.is_empty() {
                let lines = pending.iter().filter(|o| matches!(o, Output::Line(_))).count();
                if lines > MAX_LINES {
                    let mut skip = lines - MAX_LINES;
                    pending.retain(|o| {
                        if skip > 0 && matches!(o, Output::Line(_)) {
                            skip -= 1;
                            false
                        } else {
                            true
                        }
                    });
                }
                deliver(std::mem::take(&mut pending));
                last = Instant::now();
            }
            if done {
                break;
            }
        }
    });
}
