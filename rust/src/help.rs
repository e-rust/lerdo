//! A ajuda de cada campo: o "?" da barra lateral (ou o F1) liga o modo de ajuda, o cursor ganha
//! o "?" e o clique num campo abre um cartão com o que ele faz e o que muda ao subir ou ao
//! baixar o valor (ao ligar ou ao desligar).
//!
//! As opções do Avançado têm o texto em `options.rs` (a dica, `up` e `down` de cada uma); os
//! campos das outras abas, aqui. Cada campo leva a chave no `tag_string` do rótulo e dos
//! controles (no Avançado, do frame da opção), e o cartão é um só, o `popAjuda` da janela
//! principal. O MCP lê o mesmo texto (`field_help`).

use aylis::prelude::handles::Handle;
use aylis::prelude::{ComponentId, Image, PointF, PropValue, Ui};
use serde_json::{Value, json};

use crate::options::{self, Kind};

/// Como o campo se mexe: diz os títulos das linhas de subir e de baixar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Um número: "Mais alto" e "Mais baixo".
    Number,
    /// Liga e desliga: "Ligado" e "Desligado".
    Switch,
    /// Uma escolha, uma pasta ou um texto: só o que é (as escolhas no texto).
    Other,
}

/// A ajuda de um campo.
pub struct Field {
    pub key: &'static str,
    /// A aba (ou a tela) em que o campo está.
    pub page: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    pub up: &'static str,
    pub down: &'static str,
    pub shape: Shape,
}

const fn field(
    key: &'static str,
    page: &'static str,
    title: &'static str,
    shape: Shape,
    what: &'static str,
    up: &'static str,
    down: &'static str,
) -> Field {
    Field { key, page, title, what, up, down, shape }
}

use Shape::{Number, Other, Switch};

pub const FIELDS: &[Field] = &[
    // ---- Treino ----
    field("train.model", "Treino", "Modelo", Other,
        "A rede que aprende. Os da lista já vêm pré-treinados em milhões de imagens: o treino só ensina o que é do seu projeto. \
         Os rápidos rodam bem em qualquer máquina; os mais precisos erram menos, mas treinam e respondem mais devagar e o ONNX fica maior.",
        "", ""),
    field("train.epochs", "Treino", "Épocas", Number,
        "Quantas vezes o treino passa por todas as imagens.",
        "Mais tempo aprendendo: o modelo costuma acertar mais, até parar de melhorar (aí só demora, e pode decorar o treino). \
         O \"Parar sem melhora\" corta o excesso sozinho.",
        "Treino mais curto: termina antes, e o modelo pode não ter aprendido tudo."),
    field("train.lr", "Treino", "Taxa de aprendizado", Number,
        "O tamanho de cada ajuste dos pesos. O padrão de cada modelo já é um bom ponto de partida.",
        "Passos maiores: aprende mais rápido no começo, e pode pular a melhor resposta ou ficar instável (a perda sobe ou vira NaN).",
        "Passos menores: mais estável e mais lento; baixo demais quase não aprende nas épocas que tem."),
    field("train.image_size", "Treino", "Tamanho da imagem", Other,
        "O lado da imagem que o modelo recebe (a imagem é reduzida até caber, sem cortar nem esticar). \
         Maior enxerga detalhes pequenos, treina e responde mais devagar e usa mais memória; menor é mais rápido e perde detalhes. \
         \"O do modelo\" usa o tamanho em que ele foi pré-treinado.",
        "", ""),
    field("train.device", "Treino", "Dispositivo", Other,
        "Onde o treino roda. Automático: a GPU, se o ambiente achou uma; senão a CPU. GPU força a placa. CPU funciona em qualquer \
         máquina, mas é muitas vezes mais lento.",
        "", ""),
    field("train.patience", "Treino", "Parar sem melhora", Number,
        "Depois de quantas épocas sem a validação melhorar o treino para sozinho, guardando a melhor época.",
        "Espera mais antes de parar: dá chance a uma melhora tardia, e pode gastar épocas à toa.",
        "Para mais cedo: economiza tempo, e pode parar antes de uma melhora; 0: vai até a última época."),
    field("train.validate_every", "Treino", "Validar a cada (épocas)", Number,
        "De quantas em quantas épocas o modelo é conferido nas imagens de validação. A última época sempre é validada.",
        "Valida menos vezes: o treino fica mais rápido, e o gráfico e o \"Parar sem melhora\" ficam com menos pontos.",
        "Valida mais vezes (1: toda época): acompanha melhor, e cada época demora um pouco mais."),
    field("train.performance", "Treino", "Desempenho", Other,
        "Automático: o Lerdo escolhe o lote, os processos e onde ficam as imagens pelo que a máquina tem livre. \
         Manual: mostra esses campos para você escolher.",
        "", ""),
    field("train.precision", "Treino", "Precisão dos cálculos", Other,
        "16 bits: mais rápido e usa menos memória da GPU, quase sem mudar o resultado. 32 bits: mais lento e pesado; use só se o \
         treino der erro ou resultado estranho (a perda vira NaN).",
        "", ""),
    field("train.batch_size", "Treino", "Imagens por lote", Number,
        "Quantas imagens o modelo vê antes de cada ajuste dos pesos.",
        "Lotes maiores: cada época fica mais rápida e o ajuste mais estável, e usa mais memória (grande demais: falta memória da GPU).",
        "Lotes menores: cabem em pouca memória, e o treino fica mais lento e oscila mais."),
    field("train.workers", "Treino", "Processos", Number,
        "Quantos processos leem e preparam as imagens enquanto a GPU treina.",
        "Mais processos: a GPU espera menos pelas imagens, e usa mais CPU e memória do computador.",
        "Menos processos: usa menos o computador, e a GPU pode ficar parada esperando; 0: automático."),
    field("train.cache", "Treino", "Onde ficam as imagens no treino", Other,
        "Onde as imagens já preparadas ficam entre as épocas. Memória da GPU: o mais rápido, se couber. Memória do computador: \
         rápido, usa a RAM. Arquivo temporário no disco: o mais lento, para conjuntos que não cabem na memória. \
         Automático: escolhe pelo que cabe.",
        "", ""),
    field("train.accumulate", "Treino", "Somar lotes", Number,
        "Quantos lotes o treino soma antes de cada ajuste: imita um lote maior sem usar mais memória.",
        "Ajustes mais estáveis, como com um lote maior, e menos ajustes por época.",
        "Mais ajustes por época; 1: ajusta a cada lote."),
    field("train.save_memory", "Treino", "Economizar memória", Other,
        "Sim: guarda menos coisas na memória da GPU e recalcula quando precisa. Cabe um lote maior (ou um modelo maior) numa placa \
         pequena, e cada passo demora mais. Não: o normal.",
        "", ""),
    // ---- Cópias ----
    field("copies.enabled", "Cópias", "Gerar estas cópias no treino", Switch,
        "Cada linha da lista gera uma cópia a mais de cada imagem de treino, com os filtros dela. A validação fica com as imagens \
         como são.",
        "As cópias entram no treino: o modelo vê mais variações (luz, ângulo, câmera) e aprende a não depender delas; cada época fica mais longa.",
        "O treino usa só as imagens originais."),
    field("copies.crop", "Cópias", "Recorte (% de/até)", Number,
        "Quanto da imagem sobra depois do recorte, sorteado entre os dois valores (na detecção, as caixas sempre ficam inteiras).",
        "Sobra mais da imagem: recortes leves; 100 nos dois desliga.",
        "Recortes mais fortes: o objeto aparece maior e às vezes pela metade, como numa foto de perto."),
    field("copies.crop_from", "Cópias", "Recortar de", Other,
        "De que lugar o recorte sai: sorteado a cada cópia (Aleatório) ou sempre do mesmo lado.",
        "", ""),
    field("copies.crop_aspect", "Cópias", "Proporção", Other,
        "Livre: a largura e a altura do recorte são sorteadas separadas (a imagem muda de formato). Manter: o recorte tem o formato \
         da imagem.",
        "", ""),
    field("copies.rotate", "Cópias", "Girar (graus)", Number,
        "Gira a imagem no sentido anti-horário. O quadro cresce para ela caber inteira (os cantos ganham a cor abaixo).",
        "Giros maiores: o modelo aprende objetos tortos ou de lado. Não use se a posição importa (um 6 girado vira 9).",
        "Giros menores; 0 desliga."),
    field("copies.corners", "Cópias", "Cor dos cantos", Other,
        "A cor que preenche os cantos que sobram do giro: preto, branco, cinza, vermelho, verde, azul, amarelo ou #RRGGBB. \
         Escolha uma cor parecida com o fundo das fotos.",
        "", ""),
    field("copies.flip", "Cópias", "Espelhar", Other,
        "Espelha a imagem: Horizontal (esquerda vira direita), Vertical (de cabeça para baixo) ou os dois. \
         Não use se o lado importa (textos, setas, mão esquerda e direita).",
        "", ""),
    field("copies.brightness", "Cópias", "Brilho (%)", Number,
        "Clareia ou escurece a imagem inteira.",
        "Mais claro: o modelo aprende fotos com muita luz.",
        "Valores negativos escurecem: fotos com pouca luz; 0 não muda."),
    field("copies.contrast", "Cópias", "Contraste (%)", Number,
        "A diferença entre o claro e o escuro.",
        "Mais contraste: cores e sombras mais marcadas.",
        "Valores negativos deixam a imagem lavada, como num dia nublado ou numa lente suja; 0 não muda."),
    field("copies.saturation", "Cópias", "Saturação (%)", Number,
        "A força das cores.",
        "Cores mais vivas.",
        "Valores negativos deixam as cores apagadas (-100: preto e branco); 0 não muda."),
    field("copies.hue", "Cópias", "Matiz (graus)", Number,
        "Gira as cores no círculo de cores (o vermelho vira laranja, amarelo...).",
        "As cores mudam mais. Não use se a cor é o que separa as categorias (maduro × verde).",
        "As cores mudam menos; 0 não muda."),
    field("copies.gamma", "Cópias", "Gama", Number,
        "Clareia ou escurece os tons do meio, sem mexer muito no preto e no branco.",
        "Acima de 1: os tons do meio ficam mais claros.",
        "Abaixo de 1: os tons do meio ficam mais escuros; 1 não muda."),
    field("copies.grayscale", "Cópias", "Preto e branco", Switch,
        "Tira as cores da cópia.",
        "O modelo aprende a forma sem depender da cor (bom se as câmeras forem preto e branco). Não use se a cor separa as categorias.",
        "A cópia mantém as cores."),
    field("copies.blur", "Cópias", "Desfoque (px)", Number,
        "Borra a imagem, como uma foto fora de foco ou tremida.",
        "Mais borrado: o modelo aprende fotos de câmeras ruins ou em movimento, e perde detalhes finos.",
        "Menos borrado; 0 desliga."),
    field("copies.sharpen", "Cópias", "Nitidez (%)", Number,
        "Realça as bordas, como o filtro de nitidez de um celular.",
        "Bordas mais marcadas.",
        "Menos realce; 0 desliga."),
    field("copies.noise", "Cópias", "Ruído (%)", Number,
        "Pontinhos aleatórios, como os de uma câmera em pouca luz (mudam a cada época).",
        "Mais granulado: o modelo aprende a ignorar o ruído das câmeras, e detalhes pequenos somem no meio.",
        "Menos ruído; 0 desliga."),
    field("copies.jpeg", "Cópias", "JPEG (qualidade)", Number,
        "Comprime a imagem em JPEG nessa qualidade: os blocos de uma câmera de segurança ou de uma foto mandada por mensagem.",
        "Qualidade maior: compressão leve, quase invisível.",
        "Qualidade menor: blocos e borrões fortes; 0 desliga."),
    field("copies.scale", "Cópias", "Tamanho (% de/até)", Number,
        "O tamanho da imagem dentro do quadro, sorteado entre os dois valores (o resto fica cinza): o objeto parece mais longe.",
        "Imagens maiores no quadro; 100 nos dois desliga.",
        "Imagens menores: o modelo aprende objetos pequenos e distantes."),
    // ---- Datasets prontos ----
    field("datasets.text", "Datasets prontos", "Busca", Other,
        "As palavras do que o modelo vai reconhecer. A busca olha o nome e a descrição das bases; em inglês acha mais (helmet, cat, defect, crack). Vazia, mostra as mais baixadas da tarefa.",
        "",
        ""),
    field("datasets.task", "Datasets prontos", "Tarefa", Other,
        "Só as bases anotadas para esta tarefa (as caixas da detecção, os contornos da segmentação...). A anomalia não tem categoria no Hugging Face: a busca procura pela palavra anomaly.",
        "",
        ""),
    field("datasets.commercial", "Datasets prontos", "Só os que permitem uso comercial", Switch,
        "Pela licença que o autor declarou: entram as que deixam usar num produto (algumas com condições, como dar o crédito ou manter a mesma licença numa base derivada).",
        "Esconde as bases só de pesquisa e as sem licença declarada.",
        "Mostra todas, cada uma com o selo de uso comercial."),
    field("datasets.max_images", "Datasets prontos", "Imagens no máximo", Number,
        "Quantas imagens baixar do dataset (0: todas). Com um limite, o Lerdo lê só o pedaço do arquivo que precisa e, na classificação, pega um pouco de cada classe.",
        "Mais imagens: o modelo aprende melhor, e o download e o treino demoram mais.",
        "Uma amostra pequena: rápida para experimentar se o dataset serve antes de baixar tudo."),
    field("datasets.hf_token", "Chaves de acesso", "Token do Hugging Face", Other,
        "Libera os datasets e os modelos fechados que a sua conta já aceitou (os que pedem o aceite dos termos na página, como o SAM 3). Crie em huggingface.co → Settings → Access Tokens; o tipo Read basta. Fica no arquivo token do HF_HOME, o mesmo do hf auth login.",
        "",
        ""),
    field("datasets.roboflow_key", "Chaves de acesso", "Chave da API do Roboflow", Other,
        "Com ela a busca inclui o Roboflow Universe e o Baixar exporta a versão do projeto num zip (YOLO, ou uma pasta por classe). Pegue a Private API Key em app.roboflow.com → Settings → API Keys.",
        "",
        ""),
    field("datasets.kaggle", "Chaves de acesso", "Entrada do Kaggle", Other,
        "Com ela a busca inclui o Kaggle e o Baixar traz o zip do dataset. Em kaggle.com → Settings → API, Create New Token: cole o usuario:chave do kaggle.json, o arquivo inteiro ou o token KGAT_...",
        "",
        ""),
    // ---- Galeria (Importar vídeos) ----
    field("video.every", "Galeria", "Um quadro a cada", Number,
        "De quanto em quanto tempo do vídeo sai uma imagem. Os quadros de um mesmo vídeo ficam juntos na divisão entre treino e validação.",
        "Menos imagens e mais diferentes entre si: a importação e o treino ficam mais rápidos, e lances curtos podem ficar de fora.",
        "Mais imagens, quase iguais entre si: mais para anotar e para treinar, sem muito ganho para o modelo."),
    field("video.max_side", "Galeria", "Lado maior", Number,
        "O lado maior de cada imagem tirada do vídeo, em pixels (0: o tamanho do vídeo). A imagem diminui inteira, sem cortar nem esticar.",
        "Imagens maiores: guarda os detalhes pequenos, e ocupa mais disco.",
        "Imagens menores: ocupa menos disco e carrega mais rápido; detalhes pequenos somem."),
    field("video.category", "Galeria", "Categoria", Other,
        "Nos projetos com uma pasta por categoria, a pasta onde entram as imagens do vídeo (uma que já existe ou uma nova). Nos outros, as imagens vão para a pasta das imagens, para anotar.",
        "",
        ""),
    // ---- Testar ----
    field("test.threshold", "Testar", "Confiança mínima", Number,
        "A confiança mínima para uma resposta valer no teste (uma caixa aparecer, um rótulo valer). Não muda o modelo nem o ONNX.",
        "Só as respostas mais certas: menos erros, e mais coisas esquecidas.",
        "Aceita respostas com menos certeza: acha mais, e erra mais."),
    field("test.copies", "Testar", "Testar também nas cópias", Switch,
        "Cada imagem é testada também em cada cópia da aba Cópias (girada, espelhada, com filtros).",
        "Mostra se o modelo aguenta as variações: o teste demora tantas vezes mais quantas forem as cópias.",
        "Só as imagens como são."),
    field("test.uncertainty", "Testar", "Ordenar pela dúvida", Switch,
        "Ordena os testes pela dúvida do modelo (de 0 a 100%).",
        "As mais duvidosas primeiro: rotular essas primeiro melhora o modelo com menos trabalho (aprendizado ativo).",
        "Na ordem das imagens."),
    // ---- Dados (Novo projeto e a aba Projeto) ----
    field("data.task", "Novo projeto", "Tipo", Other,
        "O que o modelo responde. Classificação: uma categoria por imagem. Vários rótulos: várias ao mesmo tempo. Detecção: \
         retângulos em volta de cada objeto. Segmentação: o contorno de cada objeto. Pontos-chave: pontos de cada objeto (as \
         juntas de uma pessoa). Anomalia: se a peça foge do normal, treinando só com peças boas. Semelhança: quais imagens se \
         parecem (achar a mesma pessoa ou o mesmo produto).",
        "", ""),
    field("data.base_dir", "Projeto", "Pasta base", Other,
        "A pasta com uma subpasta por categoria (o nome da subpasta é a categoria). Na anomalia, as subpastas de peças boas e de \
         defeitos; na semelhança, uma subpasta por pessoa ou objeto. Os arquivos não mudam.",
        "", ""),
    field("data.format", "Projeto", "Formato das anotações", Other,
        "Como as caixas (ou contornos, ou pontos) estão gravadas. YOLO: um .txt por imagem. COCO: um .json com todas. Anotar no \
         Lerdo (só na criação): o projeto começa sem anotações e você desenha na aba Anotar.",
        "", ""),
    field("data.images", "Projeto", "Pasta das imagens", Other,
        "A pasta com as imagens (as subpastas também contam). Os arquivos não mudam.",
        "", ""),
    field("data.annotations", "Projeto", "Anotações", Other,
        "YOLO: a pasta dos .txt (vazio: procura ao lado das imagens ou numa pasta labels). COCO: o arquivo .json. Vários rótulos: o \
         CSV com o arquivo e os rótulos de cada imagem.",
        "", ""),
    field("data.classes", "Projeto", "Arquivo das classes", Other,
        "YOLO: o arquivo com o nome de cada classe, uma por linha, na ordem dos números dos .txt (classes.txt, obj.names ou o \
         data.yaml). Vazio: procura sozinho.",
        "", ""),
    field("data.skip_unseen", "Projeto", "Só as imagens anotadas entram no treino", Switch,
        "O que fazer com uma imagem sem .txt.",
        "Ela ainda não foi vista na aba Anotar e fica fora do treino (o certo enquanto você anota).",
        "Ela conta como \"sem objetos\" (o jeito do YOLO): só desligue se todas as imagens já foram vistas."),
    field("data.onnx_dir", "Projeto", "Pasta do ONNX", Other,
        "Onde o ONNX de cada treino é salvo. Vazio: a pasta onnx dentro do projeto.",
        "", ""),
    // ---- Ambiente ----
    field("env.accel", "Ambiente", "Placa de vídeo", Other,
        "Qual PyTorch instalar: o da GPU AMD (ROCm), o da GPU NVIDIA (CUDA) ou o só de CPU. A GPU treina muitas vezes mais rápido; \
         escolha a da sua placa.",
        "", ""),
    field("env.mcp", "Ambiente", "Servidor MCP", Switch,
        "Deixa um agente (o Claude Desktop, o Claude Code...) usar o Lerdo: listar os projetos, anotar, treinar e testar.",
        "O Lerdo escuta na porta abaixo enquanto estiver aberto.",
        "Nenhum agente conecta."),
    field("env.mcp_port", "Ambiente", "Porta", Other,
        "A porta em que o servidor MCP escuta. Troque só se outro programa já usa esta.",
        "", ""),
    field("env.mcp_remote", "Ambiente", "Aceitar outras máquinas", Switch,
        "Se outras máquinas da rede podem conectar.",
        "Outras máquinas conectam pelo IP desta, sem chave: use só numa rede de confiança.",
        "Só esta máquina conecta (o mais seguro)."),
    // ---- Anotar ----
    field("annotate.prompt", "Anotar", "Em inglês, para as sugestões por texto", Other,
        "O que a classe escolhida é, em inglês, para o OWLv2 e o Grounding DINO acharem (eles só entendem inglês). Vazio: o nome \
         da classe. Seja concreto (\"red apple\", \"hard hat\"); o Medir diz se a pergunta funciona. Não muda o treino.",
        "", ""),
];

/// O texto do cartão: o título, o que é e as linhas de subir e de baixar (com os títulos).
pub struct Card {
    pub title: String,
    pub what: String,
    pub up: Option<(String, String)>,
    pub down: Option<(String, String)>,
    /// O padrão e a faixa ("Padrão: 0,2 · de 0,01 a 0,99"), nas opções do Avançado.
    pub range: String,
}

fn lines(shape: Shape, up: &str, down: &str) -> (Option<(String, String)>, Option<(String, String)>) {
    let (a, b) = match shape {
        Shape::Number => ("Mais alto", "Mais baixo"),
        Shape::Switch => ("Ligado", "Desligado"),
        Shape::Other => return (None, None),
    };
    let line = |title: &str, text: &str| (!text.is_empty()).then(|| (title.to_string(), text.to_string()));
    (line(a, up), line(b, down))
}

fn number(x: f64) -> String {
    let text = format!("{x:.5}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

/// O cartão de uma chave: `option:<chave>` (as do Avançado, com a tarefa para o padrão) ou a
/// chave de um campo de [`FIELDS`].
pub fn card(key: &str, task: crate::store::Task) -> Option<Card> {
    if let Some(name) = key.strip_prefix("option:") {
        let spec = options::spec(name)?;
        let shape = match spec.kind {
            Kind::Bool => Shape::Switch,
            Kind::Int { .. } | Kind::Float { .. } => Shape::Number,
            _ => Shape::Other,
        };
        let (up, down) = lines(shape, spec.up, spec.down);
        let default = options::text(spec, &options::get(&crate::store::Advanced::defaults(task), spec.key));
        let range = match spec.kind {
            Kind::Int { min, max } => format!("Padrão: {default} · de {min} a {max}"),
            Kind::Float { min, max, .. } => format!("Padrão: {default} · de {} a {}", number(min), number(max)),
            _ => format!("Padrão: {default}"),
        };
        return Some(Card { title: spec.label.to_string(), what: spec.hint.to_string(), up, down, range });
    }
    let f = FIELDS.iter().find(|f| f.key == key)?;
    let (up, down) = lines(f.shape, f.up, f.down);
    Some(Card { title: f.title.to_string(), what: f.what.to_string(), up, down, range: String::new() })
}

/// O texto do cartão em poucas linhas, para mostrar junto do campo (nos painéis flutuantes,
/// onde o modo de ajuda não chega: o cartão fecharia o painel).
pub fn inline_text(key: &str) -> String {
    let Some(card) = card(key, crate::store::Task::Detection) else { return String::new() };
    let mut text = card.what;
    for (title, line) in [card.up, card.down].into_iter().flatten() {
        text.push_str(&format!("\n{title}: {line}"));
    }
    text
}

/// A ajuda de todos os campos fora do Avançado, para o MCP (as opções estão em list_options).
pub fn fields_json() -> Value {
    let list: Vec<Value> = FIELDS
        .iter()
        .map(|f| {
            let (up, down) = lines(f.shape, f.up, f.down);
            json!({
                "key": f.key, "page": f.page, "title": f.title, "what": f.what,
                "up": up.map(|(t, x)| format!("{t}: {x}")), "down": down.map(|(t, x)| format!("{t}: {x}")),
            })
        })
        .collect();
    Value::Array(list)
}

/// A altura de um texto quebrado em linhas na largura `width` (uma conta aproximada pela média
/// da largura das letras: o cartão não tem altura automática).
fn text_height(text: &str, width: f64) -> f64 {
    const CHAR_W: f64 = 7.0;
    const LINE_H: f64 = 19.0;
    let per_line = (width / CHAR_W).floor().max(10.0);
    let lines: f64 = text.split('\n').map(|p| (p.chars().count() as f64 / per_line).ceil().max(1.0)).sum();
    lines * LINE_H + 4.0
}

/// Um componente qualquer como âncora do cartão (o `popup` pede um handle).
#[derive(Clone, Copy)]
struct Anchor(ComponentId);

impl Handle for Anchor {
    fn id(&self) -> ComponentId {
        self.0
    }
}

/// O cartão de ajuda do frmPrincipal (as páginas todas ficam na janela dele).
fn show_card(ui: &mut Ui, anchor: ComponentId, key: &str) {
    let Some(card) = card(key, crate::session::task()) else { return };
    let Some(c) = crate::generated::FrmPrincipal::components(ui) else { return };
    const WIDTH: f64 = 400.0;
    let inner = WIDTH - 28.0;
    let mut height = 28.0;
    let mut put = |ui: &mut Ui, label: crate::generated::Label, text: &str, extra: f64| {
        let visible = !text.is_empty();
        label.set_visible(ui, visible);
        if visible {
            let h = text_height(text, inner);
            label.set_text(ui, text);
            label.set_height(ui, h);
            height += h + extra;
        }
    };
    put(ui, c.lblAjudaTitulo, &card.title, 0.0);
    put(ui, c.lblAjudaTexto, &card.what, 0.0);
    let (up_title, up) = card.up.unwrap_or_default();
    let (down_title, down) = card.down.unwrap_or_default();
    put(ui, c.lblAjudaMaisTitulo, &up_title, 10.0);
    put(ui, c.lblAjudaMais, &up, 0.0);
    put(ui, c.lblAjudaMenosTitulo, &down_title, 8.0);
    put(ui, c.lblAjudaMenos, &down, 0.0);
    put(ui, c.lblAjudaFaixa, &card.range, 10.0);
    c.popAjuda.set_width(ui, WIDTH);
    c.popAjuda.set_height(ui, height);
    let _ = c.popAjuda.popup(ui, Anchor(anchor));
}

/// O campo com ajuda que tem `id` (ou um dos pais dele): sobe até um componente cujo
/// `tag_string` é a chave de um cartão. Os campos levam a chave no rótulo e nos controles; as
/// opções do Avançado, no frame de cada uma.
pub fn field_of(ui: &Ui, id: ComponentId) -> Option<(ComponentId, String)> {
    let mut current = Some(id);
    while let Some(id) = current {
        if let Ok(PropValue::String(key)) = ui.get_prop(id, "tag_string") {
            if !key.is_empty() && card(&key, crate::store::Task::Detection).is_some() {
                return Some((id, key));
            }
        }
        current = ui.parent(id);
    }
    None
}

/// O campo com ajuda sob o ponto `pos` do form: a camada do modo de ajuda some por um instante
/// para o `hit_test` achar o controle de baixo.
fn field_at(ui: &mut Ui, layer: ComponentId, pos: PointF) -> Option<(ComponentId, String)> {
    let root = ui.form_of(layer);
    let _ = ui.set_prop(layer, "visible", false);
    let hit = ui.hit_test(root, pos);
    let _ = ui.set_prop(layer, "visible", true);
    field_of(ui, hit?)
}

/// O cursor do modo de ajuda: a seta com um "?" ao lado (os cursores do sistema não têm o de
/// ajuda), no tamanho da escala da janela.
fn help_cursor(scale: f32) -> Image {
    const ARROW: [&str; 19] = [
        "B...........",
        "BB..........",
        "BWB.........",
        "BWWB........",
        "BWWWB.......",
        "BWWWWB......",
        "BWWWWWB.....",
        "BWWWWWWB....",
        "BWWWWWWWB...",
        "BWWWWWWWWB..",
        "BWWWWWWWWWB.",
        "BWWWWWWBBBBB",
        "BWWWBWWB....",
        "BWWBBWWB....",
        "BWB..BWWB...",
        "BB...BWWB...",
        "B.....BWWB..",
        "......BWWB..",
        ".......BB...",
    ];
    const MARK: [&str; 11] = [
        ".BBBBB.",
        "BB...BB",
        "BB...BB",
        ".....BB",
        "....BB.",
        "...BB..",
        "..BB...",
        "..BB...",
        ".......",
        "..BB...",
        "..BB...",
    ];
    const SIDE: usize = 26;
    let mut grid = vec![b'.'; SIDE * SIDE];
    for (y, row) in ARROW.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            grid[y * SIDE + x] = ch;
        }
    }
    let (ox, oy) = (15, 9);
    for (y, row) in MARK.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'B' {
                grid[(oy + y) * SIDE + ox + x] = b'Q';
            }
        }
    }
    // A borda branca do "?" (aparece em fundo escuro também).
    let mark = grid.clone();
    for y in 0..SIDE {
        for x in 0..SIDE {
            if grid[y * SIDE + x] != b'.' {
                continue;
            }
            let near = (-1i32..=1).any(|dy| {
                (-1i32..=1).any(|dx| {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    nx >= 0 && ny >= 0 && (nx as usize) < SIDE && (ny as usize) < SIDE && mark[ny as usize * SIDE + nx as usize] == b'Q'
                })
            });
            if near {
                grid[y * SIDE + x] = b'W';
            }
        }
    }
    let k = (scale.max(1.0).round() as usize).clamp(1, 4);
    let side = SIDE * k;
    let mut rgba = vec![0u8; side * side * 4];
    for y in 0..side {
        for x in 0..side {
            let px: [u8; 4] = match grid[(y / k) * SIDE + x / k] {
                b'B' | b'Q' => [0, 0, 0, 255],
                b'W' => [255, 255, 255, 255],
                _ => [0, 0, 0, 0],
            };
            rgba[(y * side + x) * 4..(y * side + x) * 4 + 4].copy_from_slice(&px);
        }
    }
    Image::rgba(side as u32, side as u32, rgba)
}

/// Liga ou desliga o modo de ajuda: com ele, a camada cobre a janela, o cursor ganha o "?" e o
/// próximo clique num campo abre o cartão dele (em vez de mexer no campo).
pub fn set_mode(ui: &mut Ui, on: bool) {
    let Some(c) = crate::generated::FrmPrincipal::components(ui) else { return };
    let layer = c.pnlModoAjuda;
    c.btnAjuda.set_checked(ui, on);
    c.pnlAjudaAlvo.set_visible(ui, false);
    if !on {
        layer.set_visible(ui, false);
        ui.clear_cursor_image(layer.id());
        return;
    }
    let form = ui.form_of(layer.id());
    let size = ui.absolute_rect(form).map(|r| (r.width as f64, r.height as f64)).unwrap_or((1360.0, 860.0));
    layer.set_left(ui, 0.0);
    layer.set_top(ui, 0.0);
    layer.set_width(ui, size.0);
    layer.set_height(ui, size.1);
    // O aviso no alto, no meio da área das páginas (à direita da barra lateral).
    let side = c.pnlLateral.width(ui);
    let width = c.pnlAvisoAjuda.width(ui);
    c.pnlAvisoAjuda.set_left(ui, side + ((size.0 - side - width) / 2.0).max(0.0));
    c.pnlAvisoAjuda.set_top(ui, 12.0);
    layer.set_visible(ui, true);
    let scale = ui.form_scale(form);
    let _ = ui.set_cursor_image(layer.id(), &help_cursor(scale), 0, 0);
    ui.set_focus(layer.id());
}

/// Está no modo de ajuda.
pub fn in_mode(ui: &Ui) -> bool {
    crate::generated::FrmPrincipal::components(ui).is_some_and(|c| c.pnlModoAjuda.visible(ui))
}

/// O mouse andou no modo de ajuda: o campo sob ele ganha o destaque.
pub fn hover(ui: &mut Ui, pos: PointF) {
    let Some(c) = crate::generated::FrmPrincipal::components(ui) else { return };
    let found = field_at(ui, c.pnlModoAjuda.id(), pos);
    let rect = found.and_then(|(id, _)| ui.absolute_rect(id));
    match rect {
        Some(r) => {
            c.pnlAjudaAlvo.set_left(ui, r.x as f64 - 3.0);
            c.pnlAjudaAlvo.set_top(ui, r.y as f64 - 3.0);
            c.pnlAjudaAlvo.set_width(ui, r.width as f64 + 6.0);
            c.pnlAjudaAlvo.set_height(ui, r.height as f64 + 6.0);
            c.pnlAjudaAlvo.set_visible(ui, true);
        }
        None => c.pnlAjudaAlvo.set_visible(ui, false),
    }
}

/// O clique no modo de ajuda: o cartão do campo sob o mouse. O modo sai depois do clique, como
/// o "?" das janelas do sistema (num ponto sem ajuda, também).
pub fn pick(ui: &mut Ui, pos: PointF) {
    let Some(c) = crate::generated::FrmPrincipal::components(ui) else { return };
    let found = field_at(ui, c.pnlModoAjuda.id(), pos);
    set_mode(ui, false);
    if let Some((id, key)) = found {
        show_card(ui, id, &key);
    }
}
