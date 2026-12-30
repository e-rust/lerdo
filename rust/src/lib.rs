//! Lerdo: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

// A lista das ferramentas do MCP é um `json!` grande.
#![recursion_limit = "256"]

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

/// A anotação (a aba Anotar e o MCP): caixas, contornos e pontos em YOLO ou COCO, e a conta do desenho.
pub mod annotate;
/// A cadeia de modelos: o recorte de cada caixa vai para o modelo de outro projeto.
pub mod chain;
/// A anotação assistida: o SAM contorna o objeto clicado (o worker `segment`).
pub mod assist;
/// Rotular pela Galeria: mover entre as categorias e trocar os rótulos do CSV.
pub mod labeling;
/// Os datasets prontos: a busca no Hugging Face e nas bases conhecidas, com a licença de cada um.
pub mod datasets;
/// O tempo restante do treino.
pub mod eta;
/// As DLLs do FFmpeg (copiado do NoOBS), carregadas sob demanda.
pub mod ffi;
/// A ajuda de cada campo (o modo de ajuda e o cartão com o que subir e baixar o valor fazem).
pub mod help;
/// As imagens do projeto (galeria e testes) e o desenho das miniaturas e das caixas.
pub mod gallery;
/// As chaves de acesso (Hugging Face, Roboflow, Kaggle).
pub mod keys;
/// A busca no Roboflow Universe e no Kaggle.
pub mod extsets;
/// A prévia de um dataset (as imagens de amostra na ficha).
pub mod preview;
/// A tarefa Movimento: os vídeos e os trechos marcados.
pub mod motion;
/// Os pedidos HTTP das threads de trabalho.
pub mod net;
/// As opções avançadas do treino: o padrão, a faixa e a dica de cada uma.
pub mod options;
/// As caixas, os contornos e os pontos desenhados por cima da imagem.
pub mod overlay;
/// As caixas sugeridas para anotar (o modelo do projeto, OWLv2, Grounding DINO).
pub mod suggest;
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
/// As tabelas: o `inspect` do worker (as colunas, os tipos, o resumo e os avisos).
pub mod tables;
/// O worker Python embutido no executável.
pub mod trainer;
/// Os quadros dos vídeos como imagens do projeto (pelo FFmpeg LGPL, carregado como no NoOBS).
pub mod video;
/// A aba Câmera: o modelo num vídeo ou numa câmera ao vivo, os alertas e a revisão.
pub mod watch;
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
