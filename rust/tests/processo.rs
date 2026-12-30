//! O processo do treino: parar encerra também os que ele abriu, e soltar não encerra.
#![cfg(windows)]

use std::process::Command;
use std::time::{Duration, Instant};

use lerdo::worker::{self, Output};

fn cmd(line: &str) -> Command {
    let mut cmd = Command::new("cmd");
    cmd.args(["/d", "/c", line]);
    cmd
}

/// As linhas e o código de saída.
fn finish(rx: std::sync::mpsc::Receiver<Output>) -> (Vec<String>, Option<i32>) {
    let mut lines = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_secs(20)).expect("o processo não terminou") {
            Output::Line(line) => lines.push(line),
            Output::Event(_) => {}
            Output::Exit(code) => return (lines, code),
        }
    }
}

#[test]
fn parar_encerra_os_filhos() {
    // O `ping` é filho do `cmd` e segura a saída: vivo, o fim só chegaria depois dele.
    let (process, rx) = worker::spawn(cmd("ping -n 60 127.0.0.1 & echo fim")).unwrap();
    let Ok(Output::Line(_)) = rx.recv_timeout(Duration::from_secs(20)) else { panic!("o ping não começou") };
    let start = Instant::now();
    process.kill();
    let (lines, code) = finish(rx);
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_ne!(code, Some(0));
    assert!(!lines.iter().any(|l| l == "fim"), "{lines:?}");
    // De novo, com ele já parado: nada acontece.
    process.kill();
}

#[test]
fn soltar_nao_encerra_e_o_codigo_de_saida_chega() {
    let (process, rx) = worker::spawn(cmd("ping -n 2 127.0.0.1 >nul & echo fim & exit 7")).unwrap();
    drop(process);
    let (lines, code) = finish(rx);
    assert_eq!((lines, code), (vec!["fim".to_string()], Some(7)));
}
