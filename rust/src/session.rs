//! O projeto aberto na página do projeto: o que as abas (cada uma no seu frame) dividem.
//!
//! Só há um projeto aberto por vez, e tudo aqui roda na thread da tela. As funções devolvem
//! cópias: nada fica emprestado enquanto uma aba chama outra.

use std::cell::RefCell;
use std::sync::Arc;

use crate::gallery::Listing;
use crate::store::{LastRun, Project, Task};

#[derive(Default)]
struct Session {
    project: Project,
    /// As imagens do projeto (a Galeria lê numa thread; a Cópias e a Testar usam).
    listing: Option<Arc<Listing>>,
    /// Os dados passaram na conferência.
    data_ok: bool,
    /// O projeto em treino: um por vez (a GPU é uma só).
    running: Option<String>,
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::default();
}

fn with<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    SESSION.with(|s| f(&mut s.borrow_mut()))
}

/// Troca o projeto aberto: as imagens e a conferência do anterior saem.
pub fn open(project: Project) {
    with(|s| {
        s.project = project;
        s.listing = None;
        s.data_ok = false;
    });
}

pub fn project() -> Project {
    with(|s| s.project.clone())
}

pub fn task() -> Task {
    with(|s| s.project.task)
}

/// Muda o projeto aberto (sem gravar: para isso, `project().save()`).
pub fn change(f: impl FnOnce(&mut Project)) {
    with(|s| f(&mut s.project));
}

/// Muda o último treino do projeto aberto, se há um.
pub fn change_run(f: impl FnOnce(&mut LastRun)) {
    with(|s| s.project.last_run.as_mut().map(f));
}

pub fn listing() -> Option<Arc<Listing>> {
    with(|s| s.listing.clone())
}

pub fn set_listing(listing: Option<Arc<Listing>>) {
    with(|s| s.listing = listing);
}

pub fn data_ok() -> bool {
    with(|s| s.data_ok)
}

pub fn set_data_ok(ok: bool) {
    with(|s| s.data_ok = ok);
}

/// O id do projeto que está treinando agora.
pub fn running_project() -> Option<String> {
    with(|s| s.running.clone())
}

pub fn set_running(project: Option<String>) {
    with(|s| s.running = project);
}

/// Há um treino em andamento (o do projeto aberto: outro não abre no meio dele).
pub fn training() -> bool {
    with(|s| s.running.is_some())
}
