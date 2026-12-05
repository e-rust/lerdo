//! Lerdo: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

/// O tempo restante do treino.
pub mod eta;
/// As imagens do projeto (galeria e testes) e o desenho das miniaturas e das caixas.
pub mod gallery;
/// O servidor MCP (para o Claude e outros agentes) e a ponte stdio.
pub mod mcp;
/// O ambiente Python de treino (o Python portátil, o PyTorch, as bibliotecas).
pub mod pyenv;
/// Os treinos de um projeto, para a comparação.
pub mod runs;
/// A conferência dos dados de um projeto.
pub mod scan;
/// O projeto aberto: o que as abas da página do projeto dividem.
pub mod session;
/// Os projetos de treino no disco.
pub mod store;
/// O worker Python embutido no executável.
pub mod trainer;
/// O processo do Python e a leitura dos eventos dele.
pub mod worker;
/// O zoom da imagem ampliada.
pub mod zoom;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    Ok(app)
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: aylis::platform::android::AndroidApp) {
    aylis::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn aylis_start() {
    aylis::run_web(app);
}
