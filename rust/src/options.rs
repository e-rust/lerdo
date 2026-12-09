//! As opções da aba Avançado: o nome, o grupo, a dica, a faixa e as tarefas de cada uma, num
//! lugar só. A tela (fraAvancado), o MCP (`list_options`, `update_project`) e a conferência dos
//! valores leem daqui; o valor fica em [`Advanced`] e o padrão em [`Advanced::defaults`].

use serde_json::{Map, Value, json};

use crate::store::{Advanced, Task};

/// O tipo de valor de uma opção.
pub enum Kind {
    Bool,
    Int { min: i64, max: i64 },
    Float { min: f64, max: f64, decimals: u32 },
    /// O valor gravado e o texto da tela.
    Choice(&'static [(&'static str, &'static str)]),
    /// Uma pasta (vazio: desligado).
    Folder,
    /// Um treino anterior do projeto (o início dele; vazio: nenhum).
    Run,
    /// Um texto livre.
    Text,
}

pub struct Spec {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub hint: &'static str,
    /// O que acontece ao subir o valor (num número) ou ao ligar (numa caixa de marcar), para o
    /// cartão de ajuda. Vazio: a dica já explica (as escolhas, as pastas).
    pub up: &'static str,
    /// O que acontece ao baixar o valor ou ao desligar.
    pub down: &'static str,
    pub kind: Kind,
    pub tasks: &'static [Task],
}

const CLS: &[Task] = &[Task::Classification, Task::MultiLabel];
const MULTI: &[Task] = &[Task::MultiLabel];
const BOXES: &[Task] = &[Task::Detection, Task::Segmentation, Task::Keypoints];
const ANOMALY: &[Task] = &[Task::Anomaly];
const SIMILARITY: &[Task] = &[Task::Similarity];
/// A aba Anotar: as tarefas que ela anota, as que desenham caixas e as que têm sugestões.
const ANNOTATE: &[Task] = &[Task::Detection, Task::Segmentation, Task::Keypoints];
const DRAW_BOXES: &[Task] = &[Task::Detection, Task::Keypoints];
const SUGGEST: &[Task] = &[Task::Detection, Task::Segmentation, Task::Keypoints];
/// A anotação assistida (o SAM): as caixas e os contornos.
const ASSIST: &[Task] = &[Task::Detection, Task::Segmentation];
/// As tarefas de imagem e de vídeo (as tabelas têm as opções delas).
const IMAGES: &[Task] = &Task::IMAGES;
const MOTION: &[Task] = &[Task::Motion];
const TABLE: &[Task] = &[Task::Tabular];
/// O preparo das colunas (os vazios e as categorias raras): a Tabela e os Padrões.
const TABLE_PREP: &[Task] = &[Task::Tabular, Task::Patterns];
const FORECAST: &[Task] = &[Task::Forecast];
const PATTERNS: &[Task] = &[Task::Patterns];
/// As tarefas que separam a validação sorteando imagens (a semelhança separa por identidade).
const SPLIT: &[Task] = &[Task::Classification, Task::MultiLabel, Task::Detection, Task::Segmentation, Task::Keypoints, Task::Anomaly];

pub const BALANCES: &[(&str, &str)] = &[
    ("auto", "Automático"),
    ("none", "Não"),
    ("loss", "Pesar a perda"),
    ("sampler", "Sortear equilibrado"),
];
pub const PRECISIONS: &[(&str, &str)] = &[("fp32", "32 bits (FP32)"), ("fp16", "16 bits (FP16)"), ("int8", "8 bits (INT8)")];
pub const REDUCTIONS: &[(&str, &str)] = &[("average", "Média dos vizinhos"), ("random", "Projeção aleatória")];
pub const SUGGEST_SOURCES: &[(&str, &str)] = &[
    ("auto", "Automático"),
    ("project", "O modelo do projeto"),
    ("owlv2", "OWLv2 (por texto)"),
    ("gdino", "Grounding DINO (por texto)"),
    ("sam3", "SAM 3 (por texto, caixa e contorno)"),
    ("qwen3vl", "Qwen3-VL 2B (por texto)"),
    ("vitpose", "ViTPose (pessoas, 17 pontos)"),
    ("mediapipe-face", "MediaPipe rosto (478 pontos)"),
    ("mediapipe-hand", "MediaPipe mão (21 pontos)"),
];
pub const SPLIT_GROUPS: &[(&str, &str)] = &[
    ("video", "Só os vídeos"),
    ("folder", "A subpasta"),
    ("prefix", "O começo do nome"),
];
pub const ASSIST_MODELS: &[(&str, &str)] = &[
    ("sam-base", "SAM base (375 MB)"),
    ("slimsam", "SlimSAM (40 MB, mais leve)"),
    ("sam-large", "SAM large (1,2 GB, mais preciso)"),
    ("sam2-tiny", "SAM 2.1 tiny (156 MB)"),
    ("sam2-small", "SAM 2.1 small (184 MB)"),
    ("sam2-base", "SAM 2.1 base+ (320 MB)"),
    ("sam2-large", "SAM 2.1 large (900 MB, o mais preciso)"),
];
pub const METRIC_LOSSES: &[(&str, &str)] = &[("arcface", "ArcFace"), ("cosface", "CosFace")];

/// Os grupos, na ordem da tela.
pub const GROUPS: &[&str] = &[
    "Validação",
    "Regularização",
    "Ajuste fino",
    "Categorias desbalanceadas",
    "Destilação (aprender com outro treino)",
    "Imagens sem rótulo (pseudo-rótulos)",
    "Vários rótulos",
    "Anomalia",
    "Semelhança",
    "Resultado e ONNX",
    "Teste em ladrilhos",
    "Anotação",
    "Sugestões na anotação",
    "Movimento",
    "Tabela",
    "Série",
    "Padrões",
];

pub const TABLE_SPLITS: &[(&str, &str)] = &[
    ("random", "Aleatória"),
    ("date", "Pela coluna de data (a validação fica com o fim)"),
    ("group", "Por uma coluna de grupo"),
];
pub const TABLE_BALANCES: &[(&str, &str)] = &[("auto", "Automático"), ("none", "Não")];
pub const TABLE_IMPUTES: &[(&str, &str)] = &[("median", "A mediana"), ("mean", "A média"), ("zero", "Zero")];
pub const FORECAST_FILLS: &[(&str, &str)] =
    &[("ffill", "Repetir o anterior"), ("interpolate", "A reta entre os vizinhos"), ("zero", "Zero")];
pub const FORECAST_AGGREGATES: &[(&str, &str)] = &[("sum", "A soma"), ("mean", "A média")];
pub const FORECAST_HOLIDAYS: &[(&str, &str)] = &[("br", "Os do Brasil"), ("none", "Nenhum")];
pub const PATTERN_MODES: &[(&str, &str)] =
    &[("both", "Os grupos e as linhas estranhas"), ("groups", "Só os grupos"), ("outliers", "Só as linhas estranhas")];
pub const PATTERN_SCALES: &[(&str, &str)] =
    &[("standard", "Padronizar (média 0, desvio 1)"), ("minmax", "De 0 a 1"), ("none", "Como estão")];
pub const PATTERN_OUTLIERS: &[(&str, &str)] =
    &[("iforest", "Isolation Forest (rápido, padrão)"), ("autoencoder", "Autoencoder (PyTorch, tabelas grandes)")];

pub const SPECS: &[Spec] = &[
    Spec {
        key: "split_group",
        label: "Separar a validação por",
        group: "Validação",
        hint: "Imagens do mesmo grupo se parecem (a mesma pessoa, o mesmo lote, a mesma câmera): se umas caem no                treino e outras na validação, a validação mede memória e o número sai otimista. O grupo inteiro vai                para um lado só. Só os vídeos: os quadros de cada vídeo importado ficam juntos. A subpasta: uma pasta                por pessoa, lote ou câmera (dentro da pasta da categoria, na classificação). O começo do nome: até o                primeiro _, - ou espaço (joao_001.jpg, camera3-0812.jpg). Com um grupo só, vale o sorteio de cada imagem.",
        up: "",
        down: "",
        kind: Kind::Choice(SPLIT_GROUPS),
        tasks: SPLIT,
    },
    Spec {
        key: "ema",
        label: "Média dos pesos (EMA)",
        group: "Regularização",
        hint: "Guarda uma cópia \"alisada\" do modelo, a média dos pesos ao longo do treino, e valida e exporta essa \
               cópia. Costuma acertar um pouco mais, sem custar tempo.",
        up: "O treino valida e exporta a média dos pesos: costuma acertar um pouco mais e oscila menos entre as épocas.",
        down: "Vale o modelo do último passo, que pode variar mais de uma época para outra.",
        kind: Kind::Bool,
        tasks: CLS,
    },
    Spec {
        key: "ema_decay",
        label: "Memória da média",
        group: "Regularização",
        hint: "Quanto a média lembra dos pesos antigos (perto de 1: lembra mais e muda devagar). O padrão serve para \
               quase tudo; com poucos passos por treino, o Lerdo começa com uma memória curta e vai aumentando.",
        up: "A média lembra mais do passado: fica mais estável, mas demora mais para refletir o que o modelo aprendeu agora.",
        down: "A média segue o modelo de perto: muda mais rápido e alisa menos.",
        kind: Kind::Float { min: 0.9, max: 0.99999, decimals: 5 },
        tasks: CLS,
    },
    Spec {
        key: "mixup",
        label: "Mixup",
        group: "Regularização",
        hint: "Mistura duas imagens do lote (uma por cima da outra, transparentes) e os rótulos na mesma proporção. \
               Ajuda contra decorar o treino quando há poucas imagens. 0 desliga; 0,2 é um bom começo.",
        up: "As imagens se misturam com mais força: o modelo decora menos o treino, mas aprende mais devagar.",
        down: "Menos mistura; 0 desliga. Com muitas imagens, misturar pouco ou nada costuma bastar.",
        kind: Kind::Float { min: 0.0, max: 2.0, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "cutmix",
        label: "CutMix",
        group: "Regularização",
        hint: "Cola um pedaço de uma imagem do lote noutra, e os rótulos na proporção da área. Ensina a olhar a imagem \
               inteira, e não um detalhe só. 0 desliga; 1 é o valor comum.",
        up: "Os pedaços colados ficam maiores e mais variados: o modelo aprende a olhar a imagem inteira.",
        down: "Pedaços menores; 0 desliga.",
        kind: Kind::Float { min: 0.0, max: 2.0, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "mix_prob",
        label: "Chance de misturar",
        group: "Regularização",
        hint: "A chance de cada lote passar pelo Mixup ou pelo CutMix (com os dois ligados, um deles é sorteado).",
        up: "Mais lotes passam pela mistura: segura mais o modelo, e ele demora mais para acertar o treino.",
        down: "Menos lotes misturados; 0 desliga o Mixup e o CutMix.",
        kind: Kind::Float { min: 0.0, max: 1.0, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "label_smoothing",
        label: "Suavização do rótulo",
        group: "Regularização",
        hint: "Em vez de 100% de certeza na categoria certa, o treino pede um pouco menos (0,1: 90% e o resto \
               dividido). O modelo fica menos convencido e erra menos em imagens novas.",
        up: "O modelo fica menos convencido das respostas: costuma errar menos em imagens novas, e as confianças ficam mais baixas.",
        down: "O treino pede certeza total na categoria certa; 0 desliga.",
        kind: Kind::Float { min: 0.0, max: 0.5, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "weight_decay",
        label: "Decaimento dos pesos",
        group: "Regularização",
        hint: "Puxa os pesos para perto de zero a cada passo, para o modelo não ficar complicado demais. Mais alto \
               segura mais; o padrão do AdamW serve para quase tudo.",
        up: "Segura mais os pesos: o modelo fica mais simples e decora menos, mas pode aprender menos.",
        down: "Segura menos: o modelo se ajusta mais ao treino (e pode decorar).",
        kind: Kind::Float { min: 0.0, max: 0.5, decimals: 3 },
        tasks: CLS,
    },
    Spec {
        key: "freeze_epochs",
        label: "Épocas só com a última camada",
        group: "Ajuste fino",
        hint: "Nas primeiras épocas, só a última camada (a que dá a resposta) aprende, e o resto do modelo fica como \
               veio do pré-treino. Ajuda muito com poucas imagens. 0: tudo aprende desde o começo.",
        up: "Mais épocas só com a última camada: protege o pré-treino, bom com poucas imagens; o resto do modelo começa a aprender mais tarde.",
        down: "O modelo inteiro aprende mais cedo; 0: desde a primeira época.",
        kind: Kind::Int { min: 0, max: 1000 },
        tasks: CLS,
    },
    Spec {
        key: "layer_decay",
        label: "Taxa menor nas camadas de baixo",
        group: "Ajuste fino",
        hint: "Cada camada, da última para a primeira, aprende com a taxa multiplicada por este número (0,75: a \
               penúltima com 75%, a anterior com 56%...). As de baixo, que veem bordas e texturas, mudam menos. \
               1 desliga.",
        up: "Perto de 1: as camadas de baixo aprendem quase tão rápido quanto as de cima (1 desliga).",
        down: "As camadas de baixo mudam bem menos que as de cima: guarda mais do pré-treino.",
        kind: Kind::Float { min: 0.3, max: 1.0, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "warmup_epochs",
        label: "Épocas de aquecimento",
        group: "Ajuste fino",
        hint: "No começo a taxa de aprendizado sobe aos poucos, de quase zero até a escolhida, para os primeiros \
               passos não estragarem o pré-treino. Em épocas (no máximo 10% do treino).",
        up: "A taxa sobe mais devagar no começo: mais seguro para o pré-treino, e o começo do treino fica mais lento.",
        down: "A taxa chega mais cedo ao valor escolhido; 0: sem aquecimento.",
        kind: Kind::Float { min: 0.0, max: 20.0, decimals: 1 },
        tasks: CLS,
    },
    Spec {
        key: "balance",
        label: "Balanceamento",
        group: "Categorias desbalanceadas",
        hint: "Quando uma categoria tem muito mais imagens, o modelo tende a responder sempre ela. Pesar a perda: o \
               erro numa categoria pequena conta mais. Sortear equilibrado: os lotes trazem as categorias na mesma \
               proporção. Automático: pesa a perda quando a maior tem 2 vezes ou mais imagens que a menor.",
        up: "",
        down: "",
        kind: Kind::Choice(BALANCES),
        tasks: CLS,
    },
    Spec {
        key: "distill_run",
        label: "Professor",
        group: "Destilação (aprender com outro treino)",
        hint: "Um treino anterior do projeto (de preferência com um modelo maior). O modelo deste treino aprende a \
               imitar as respostas dele, além das categorias: fica quase tão bom quanto o maior, com a velocidade \
               do menor. Precisa das mesmas categorias.",
        up: "",
        down: "",
        kind: Kind::Run,
        tasks: CLS,
    },
    Spec {
        key: "distill_alpha",
        label: "Peso do professor",
        group: "Destilação (aprender com outro treino)",
        hint: "Quanto da perda vem de imitar o professor (o resto vem das categorias certas). 0,5: metade de cada.",
        up: "O modelo imita mais o professor e olha menos as categorias certas.",
        down: "O modelo olha mais as categorias certas; 0: ignora o professor.",
        kind: Kind::Float { min: 0.0, max: 1.0, decimals: 2 },
        tasks: CLS,
    },
    Spec {
        key: "distill_temperature",
        label: "Temperatura da destilação",
        group: "Destilação (aprender com outro treino)",
        hint: "Amacia as respostas do professor antes de imitar: acima de 1, as segundas opções dele (\"parece um \
               pouco com gato\") também ensinam.",
        up: "As respostas do professor ficam mais macias: as segundas opções dele ensinam mais.",
        down: "Imita só a resposta principal do professor; 1: sem amaciar.",
        kind: Kind::Float { min: 1.0, max: 10.0, decimals: 1 },
        tasks: CLS,
    },
    Spec {
        key: "unlabeled_dir",
        label: "Pasta das imagens sem rótulo",
        group: "Imagens sem rótulo (pseudo-rótulos)",
        hint: "Depois do treino, o modelo responde nessas imagens; as respostas com confiança alta viram rótulos e o \
               treino segue mais algumas épocas com elas. Vazio desliga. Os arquivos da pasta não mudam.",
        up: "",
        down: "",
        kind: Kind::Folder,
        tasks: CLS,
    },
    Spec {
        key: "pseudo_threshold",
        label: "Confiança mínima",
        group: "Imagens sem rótulo (pseudo-rótulos)",
        hint: "Só entram as imagens em que o modelo tem pelo menos esta confiança (com vários rótulos, em todos os \
               rótulos). Mais alto: menos imagens, menos erros.",
        up: "Entram menos imagens novas, com menos erros nos rótulos.",
        down: "Entram mais imagens novas, com mais rótulos errados no meio.",
        kind: Kind::Float { min: 0.5, max: 0.999, decimals: 3 },
        tasks: CLS,
    },
    Spec {
        key: "pseudo_epochs",
        label: "Épocas com os pseudo-rótulos",
        group: "Imagens sem rótulo (pseudo-rótulos)",
        hint: "Quantas épocas a mais o treino faz com as imagens novas (com a metade da taxa). 0: metade das épocas.",
        up: "O treino segue mais tempo com as imagens novas: aproveita mais, e demora mais.",
        down: "Menos épocas extras; 0: a metade das épocas do treino.",
        kind: Kind::Int { min: 0, max: 1000 },
        tasks: CLS,
    },
    Spec {
        key: "tune_thresholds",
        label: "Afinar o limiar de cada rótulo",
        group: "Vários rótulos",
        hint: "No fim do treino, o limiar de cada rótulo é escolhido na validação (o que dá o melhor F1) e vai no \
               .json do ONNX. Desligado, todos usam o limiar abaixo.",
        up: "Cada rótulo ganha o limiar que acerta mais na validação (vai no .json do ONNX).",
        down: "Todos os rótulos usam o mesmo limiar (o campo de baixo).",
        kind: Kind::Bool,
        tasks: MULTI,
    },
    Spec {
        key: "threshold",
        label: "Limiar dos rótulos",
        group: "Vários rótulos",
        hint: "Um rótulo vale quando a probabilidade dele chega a este valor (sem afinar, para todos; afinando, só \
               nas métricas de cada época).",
        up: "Um rótulo precisa de mais certeza para valer: menos rótulos errados e mais rótulos esquecidos.",
        down: "Basta menos certeza: acha mais rótulos, e também marca mais rótulos errados.",
        kind: Kind::Float { min: 0.05, max: 0.95, decimals: 2 },
        tasks: MULTI,
    },
    Spec {
        key: "coreset_ratio",
        label: "Parte guardada das peças boas",
        group: "Anomalia",
        hint: "Quanto dos pedaços das peças boas o modelo guarda para comparar. Mais guarda mais detalhes, mas o \
               arquivo fica maior e mais lento.",
        up: "Guarda mais pedaços das peças boas: pega defeitos menores, e o ONNX fica maior e mais lento.",
        down: "Guarda menos: o ONNX fica menor e mais rápido, e defeitos sutis podem passar.",
        kind: Kind::Float { min: 0.001, max: 1.0, decimals: 3 },
        tasks: ANOMALY,
    },
    Spec {
        key: "feature_dim",
        label: "Números por pedaço",
        group: "Anomalia",
        hint: "Quantos números descrevem cada pedaço da imagem. Menos deixa o arquivo menor e mais rápido, e a \
               precisão cai um pouco. 0 não reduz.",
        up: "Mais números por pedaço: mais detalhe, ONNX maior e mais lento (0: sem reduzir).",
        down: "Menos números: ONNX menor e mais rápido, com um pouco menos de precisão.",
        kind: Kind::Int { min: 0, max: 4096 },
        tasks: ANOMALY,
    },
    Spec {
        key: "reduction",
        label: "Redução dos números",
        group: "Anomalia",
        hint: "Como os números de cada pedaço são reduzidos: pela média dos vizinhos (recomendado) ou por uma \
               projeção aleatória.",
        up: "",
        down: "",
        kind: Kind::Choice(REDUCTIONS),
        tasks: ANOMALY,
    },
    Spec {
        key: "max_bank",
        label: "Máximo de pedaços guardados",
        group: "Anomalia",
        hint: "O máximo de pedaços das peças boas dentro do modelo. Com 0, o Lerdo escolhe um limite que mantém o \
               arquivo leve (64 MB de pedaços).",
        up: "Cabem mais pedaços no modelo: mais detalhe, arquivo maior e teste mais lento.",
        down: "Menos pedaços: arquivo menor e mais rápido; 0 deixa o Lerdo escolher.",
        kind: Kind::Int { min: 0, max: 200_000 },
        tasks: ANOMALY,
    },
    Spec {
        key: "neighbors",
        label: "Vizinhos comparados",
        group: "Anomalia",
        hint: "Com quantos pedaços normais parecidos cada pedaço é comparado. 1 é o padrão do método; mais deixa o \
               resultado mais estável.",
        up: "Compara com mais vizinhos: o resultado fica mais estável, e um defeito pequeno pode sumir na média.",
        down: "Compara só com o mais parecido (1): mais sensível, e mais ruído.",
        kind: Kind::Int { min: 1, max: 9 },
        tasks: ANOMALY,
    },
    Spec {
        key: "threshold_percentile",
        label: "Limite sem fotos de defeito (%)",
        group: "Anomalia",
        hint: "Sem fotos de defeito na validação, o limite fica acima desta porcentagem das peças boas. Mais alto dá \
               menos alarmes falsos e deixa passar mais defeitos. Com fotos de defeito, o limite é o de melhor F1.",
        up: "O limite sobe: menos alarmes falsos, e mais defeitos passam.",
        down: "O limite desce: pega mais defeitos, e dá mais alarmes falsos.",
        kind: Kind::Float { min: 50.0, max: 100.0, decimals: 1 },
        tasks: ANOMALY,
    },
    Spec {
        key: "blur_sigma",
        label: "Suavização do mapa",
        group: "Anomalia",
        hint: "Quanto o mapa de calor é suavizado, em pixels. Mais suave dá menos ruído e manchas menos precisas. \
               0 desliga.",
        up: "O mapa de calor fica mais liso: menos pontinhos soltos, manchas mais largas.",
        down: "O mapa fica mais nítido e mais ruidoso; 0 desliga.",
        kind: Kind::Float { min: 0.0, max: 16.0, decimals: 1 },
        tasks: ANOMALY,
    },
    Spec {
        key: "layers",
        label: "Camadas da rede",
        group: "Anomalia",
        hint: "Quais camadas da rede descrevem a imagem (de 0 a 4, separadas por vírgula). As do meio equilibram \
               detalhe e contexto; mexa só se souber o que está fazendo.",
        up: "",
        down: "",
        kind: Kind::Text,
        tasks: ANOMALY,
    },
    Spec {
        key: "embedding_dim",
        label: "Tamanho do vetor",
        group: "Semelhança",
        hint: "Quantos números descrevem cada imagem. Mais guarda mais detalhes; menos deixa a busca mais rápida e o \
               índice menor.",
        up: "Mais números por imagem: guarda mais detalhes, e o índice fica maior e a busca mais lenta.",
        down: "Menos números: busca mais rápida e índice menor, e parecidas podem se confundir.",
        kind: Kind::Int { min: 16, max: 2048 },
        tasks: SIMILARITY,
    },
    Spec {
        key: "metric_loss",
        label: "Perda",
        group: "Semelhança",
        hint: "Como o treino afasta as imagens de pastas diferentes: ArcFace (margem no ângulo) ou CosFace (margem \
               no cosseno). As duas funcionam bem; o ArcFace é o mais usado.",
        up: "",
        down: "",
        kind: Kind::Choice(METRIC_LOSSES),
        tasks: SIMILARITY,
    },
    Spec {
        key: "margin",
        label: "Margem",
        group: "Semelhança",
        hint: "Quanto o treino exige de distância entre pastas diferentes. Maior separa mais, mas demora mais para \
               aprender.",
        up: "O treino exige mais distância entre pastas diferentes: separa mais, e aprende mais devagar.",
        down: "Exige menos: aprende mais rápido, e pastas parecidas ficam mais perto.",
        kind: Kind::Float { min: 0.0, max: 1.0, decimals: 2 },
        tasks: SIMILARITY,
    },
    Spec {
        key: "scale",
        label: "Escala",
        group: "Semelhança",
        hint: "Multiplica as semelhanças antes da perda. O padrão serve para quase tudo; mais alto com muitas pastas.",
        up: "As diferenças pesam mais na perda: ajuda com muitas pastas, e pode deixar o treino instável.",
        down: "As diferenças pesam menos: treino mais calmo, e pode separar menos.",
        kind: Kind::Float { min: 1.0, max: 128.0, decimals: 0 },
        tasks: SIMILARITY,
    },
    Spec {
        key: "calibrate",
        label: "Calibrar a confiança",
        group: "Resultado e ONNX",
        hint: "No fim, ajusta a confiança na validação para ela ser honesta (90% quer dizer acertar 9 em 10). Não \
               muda a resposta. Precisa de pelo menos 20 imagens de validação.",
        up: "A confiança fica honesta (90% acerta 9 em 10); a resposta não muda.",
        down: "A confiança fica a do modelo, que costuma ser otimista demais.",
        kind: Kind::Bool,
        tasks: CLS,
    },
    Spec {
        key: "tta",
        label: "Média com o espelho (TTA)",
        group: "Resultado e ONNX",
        hint: "A resposta é a média da imagem e da imagem espelhada, na validação e no ONNX. Costuma acertar um pouco \
               mais, mas o ONNX fica duas vezes mais lento. Não use com textos ou quando o lado importa.",
        up: "A resposta é a média com a imagem espelhada: um pouco mais certa, e o ONNX fica duas vezes mais lento.",
        down: "Uma passada só: o ONNX na velocidade normal.",
        kind: Kind::Bool,
        tasks: CLS,
    },
    Spec {
        key: "onnx_precision",
        label: "Precisão do ONNX",
        group: "Resultado e ONNX",
        hint: "16 bits: o arquivo com metade do tamanho, quase sem mudar a resposta (acelera em GPU; na CPU fica \
               parecido). 8 bits: um quarto do tamanho, calibrado com imagens do projeto, mas pode errar mais e a \
               velocidade depende do processador. O Lerdo confere contra o de 32 bits e mostra quanto mudou; o de \
               32 bits fica na pasta do treino.",
        up: "",
        down: "",
        kind: Kind::Choice(PRECISIONS),
        tasks: IMAGES,
    },
    Spec {
        key: "tiles",
        label: "Testar em ladrilhos",
        group: "Teste em ladrilhos",
        hint: "Na aba Testar (e no predict do MCP), a imagem grande também é cortada em pedaços sobrepostos, cada um \
               visto no tamanho do modelo, e as caixas se juntam. Acha objetos pequenos em fotos grandes; fica mais \
               lento. Não muda o treino nem o ONNX.",
        up: "A imagem também é testada em pedaços: acha objetos pequenos em fotos grandes, e o teste fica mais lento.",
        down: "Só a imagem inteira, no tamanho do modelo.",
        kind: Kind::Bool,
        tasks: BOXES,
    },
    Spec {
        key: "tile_size",
        label: "Lado do ladrilho (px)",
        group: "Teste em ladrilhos",
        hint: "O lado de cada pedaço, em pixels da imagem original. Menor acha objetos menores, com mais pedaços.",
        up: "Pedaços maiores: menos pedaços, mais rápido, e objetos pequenos ficam menores ainda.",
        down: "Pedaços menores: acha objetos menores, e são mais pedaços (mais lento).",
        kind: Kind::Int { min: 128, max: 4096 },
        tasks: BOXES,
    },
    Spec {
        key: "tile_overlap",
        label: "Sobreposição",
        group: "Teste em ladrilhos",
        hint: "Quanto um pedaço cobre do vizinho (0,2: 20%), para um objeto na divisa aparecer inteiro num deles.",
        up: "Os pedaços se cobrem mais: um objeto na divisa aparece inteiro, e são mais pedaços.",
        down: "Menos sobreposição: menos pedaços, e um objeto na divisa pode sair cortado.",
        kind: Kind::Float { min: 0.0, max: 0.5, decimals: 2 },
        tasks: BOXES,
    },
    Spec {
        key: "annotate_min_px",
        label: "Menor caixa (pixels)",
        group: "Anotação",
        hint: "Na aba Anotar, uma caixa nova com um lado menor que isso (em pixels da imagem, não da tela) é tomada \
               por um clique sem querer e não é criada. Suba se os cliques para escolher uma caixa viram caixas \
               minúsculas; baixe para objetos muito pequenos.",
        up: "Caixas pequenas viram clique sem querer: evita caixas minúsculas, e objetos muito pequenos não dão para desenhar.",
        down: "Aceita caixas menores: dá para marcar objetos minúsculos, e um clique solto pode virar caixa.",
        kind: Kind::Int { min: 1, max: 64 },
        tasks: DRAW_BOXES,
    },
    Spec {
        key: "annotate_next",
        label: "Seguir depois de \"sem objetos\"",
        group: "Anotação",
        hint: "Na aba Anotar, marcar uma imagem como sem objetos (a tecla E) já leva à próxima ainda não vista. \
               Desligado, fica na mesma imagem.",
        up: "\"Sem objetos\" já leva à próxima imagem não vista.",
        down: "Fica na mesma imagem depois de \"sem objetos\".",
        kind: Kind::Bool,
        tasks: ANNOTATE,
    },
    Spec {
        key: "assist_model",
        label: "Modelo da anotação assistida",
        group: "Anotação",
        hint: "O botão da varinha na aba Anotar: um clique no objeto e o SAM (Segment Anything) faz o contorno (ou a caixa justa). O modelo vem do Hugging Face na primeira vez. SAM base: o equilíbrio. SlimSAM: bem menor e mais rápido, com bordas menos caprichadas. SAM large: o mais preciso do SAM 1, pesado (melhor com uma GPU). SAM 2.1 (Meta, Apache 2.0): a versão nova, com bordas melhores e mais rápida que o SAM 1 do mesmo tamanho; o tiny já vai bem.",
        up: "",
        down: "",
        kind: Kind::Choice(ASSIST_MODELS),
        tasks: ASSIST,
    },
    Spec {
        key: "suggest_source",
        label: "De onde vêm as sugestões",
        group: "Sugestões na anotação",
        hint: "Quem desenha as caixas sugeridas do botão Sugerir (você aceita ou corrige; nada é gravado sem aceitar). Automático: o modelo do projeto, se já houver um treino; senão o OWLv2. O modelo do projeto é o mais certeiro depois do primeiro treino. OWLv2 e Grounding DINO acham objetos pelo texto em inglês de cada classe (a pergunta, na aba Anotar), sem treino: servem para começar. Os dois rodam no computador (licença Apache 2.0) e baixam cerca de 600 MB na primeira vez. Nos testes, o OWLv2 errou menos a classe; o Grounding DINO acha quase tudo, mas troca mais as classes parecidas. SAM 3 (Meta, licença SAM, que permite o uso comercial com condições): acha pelo texto e já dá o contorno, por isso é a fonte da segmentação; o repositório é fechado (aceite os termos no site do Hugging Face e grave o token na página Datasets prontos) e baixa 3,4 GB. Qwen3-VL 2B (Alibaba, Apache 2.0): um modelo de visão e linguagem que responde as caixas pelo texto; entende descrições longas (\"a caixa amassada\"), baixa 4,3 GB e leva segundos por imagem. Nos pontos-chave: ViTPose (as pessoas e os 17 pontos do corpo, Apache 2.0) para um projeto de 17 pontos, e o MediaPipe (Google, Apache 2.0) para o rosto (478 pontos) e a mão (21 pontos); o MediaPipe se instala à parte na primeira vez.",
        up: "",
        down: "",
        kind: Kind::Choice(SUGGEST_SOURCES),
        tasks: SUGGEST,
    },
    Spec {
        key: "suggest_threshold",
        label: "Confiança mínima",
        group: "Sugestões na anotação",
        hint: "Uma caixa sugerida com confiança abaixo disso não aparece. Os modelos por texto dão notas baixas (0,2 a 0,5 já é um acerto); o modelo do projeto dá notas altas, e 0,5 costuma ir bem nele. Baixe se faltam objetos; suba se aparecem caixas demais.",
        up: "Aparecem menos caixas sugeridas, as mais certas: menos lixo, e alguns objetos ficam sem sugestão.",
        down: "Aparecem mais caixas: acha mais objetos, e mais sugestões erradas para descartar.",
        kind: Kind::Float { min: 0.01, max: 0.99, decimals: 2 },
        tasks: SUGGEST,
    },
    Spec {
        key: "suggest_batch",
        label: "Imagens adiantadas",
        group: "Sugestões na anotação",
        hint: "Além da imagem na tela, o Sugerir já prepara as próximas ainda não vistas (as sugestões delas aparecem ao chegar nelas). Carregar o modelo leva alguns segundos: em lote, cada imagem sai em menos de meio segundo. 0: só a imagem da tela.",
        up: "Prepara mais imagens de uma vez: depois de esperar uma vez, as próximas já chegam prontas.",
        down: "Prepara menos imagens; 0: só a da tela (espera o modelo carregar a cada pedido).",
        kind: Kind::Int { min: 0, max: 200 },
        tasks: SUGGEST,
    },
    Spec {
        key: "suggest_max",
        label: "Caixas por imagem",
        group: "Sugestões na anotação",
        hint: "No máximo quantas caixas sugeridas por imagem (ficam as de maior confiança). Suba para fotos com muitos objetos.",
        up: "Cabem mais sugestões por imagem: bom para fotos cheias de objetos.",
        down: "Ficam só as sugestões de maior confiança.",
        kind: Kind::Int { min: 1, max: 500 },
        tasks: SUGGEST,
    },
    Spec {
        key: "suggest_measure",
        label: "Imagens para medir",
        group: "Sugestões na anotação",
        hint: "O Medir (aba Anotar) pede sugestões em até tantas imagens já anotadas, espalhadas pela pasta, e compara com as suas caixas: quantas sugestões estão certas, quantas caixas foram achadas e qual confiança mínima acerta mais. Mais imagens dão um número mais firme e levam mais tempo.",
        up: "Mede em mais imagens: o número fica mais firme, e a medição demora mais.",
        down: "Mede em menos imagens: sai mais rápido, e o número varia mais.",
        kind: Kind::Int { min: 5, max: 500 },
        tasks: SUGGEST,
    },
    Spec {
        key: "motion_pose",
        label: "Pontos do corpo",
        group: "Movimento",
        hint: "De onde vêm os pontos de cada pessoa, quadro a quadro. ViTPose: os 17 pontos do COCO (nariz, olhos, ombros, cotovelos, pulsos, quadris, joelhos, tornozelos), sobre as pessoas achadas pelo RT-DETR; os dois são Apache 2.0 e baixam do Hugging Face na primeira vez (cerca de 520 MB o base). Um projeto de pontos-chave do Lerdo: os pontos dele (escolha o projeto na aba Trechos). Os pontos de cada vídeo ficam guardados: mudar a fonte refaz a leitura.",
        up: "",
        down: "",
        kind: Kind::Choice(crate::motion::POSE_SOURCES),
        tasks: MOTION,
    },
    Spec {
        key: "motion_fps",
        label: "Quadros por segundo",
        group: "Movimento",
        hint: "Quantos quadros de cada segundo de vídeo viram pontos. 10 pega bem andar, pegar e acenar; movimentos muito rápidos pedem mais.",
        up: "Pega movimentos mais rápidos; a leitura dos vídeos demora mais (os pontos saem de cada quadro).",
        down: "A leitura fica mais rápida; movimentos rápidos podem escapar entre dois quadros.",
        kind: Kind::Float { min: 2.0, max: 30.0, decimals: 1 },
        tasks: MOTION,
    },
    Spec {
        key: "motion_window",
        label: "Janela (s)",
        group: "Movimento",
        hint: "Quantos segundos a rede vê de uma vez. Precisa caber o movimento inteiro (pegar um produto leva 1 a 2 s). Uma janela é do movimento quando um trecho marcado cobre pelo menos metade dela.",
        up: "Cabem movimentos mais longos; trechos curtos passam a cobrir menos da janela.",
        down: "Responde mais rápido e pega movimentos curtos; os longos ficam cortados.",
        kind: Kind::Float { min: 0.5, max: 10.0, decimals: 1 },
        tasks: MOTION,
    },
    Spec {
        key: "motion_stride",
        label: "Passo entre janelas (s)",
        group: "Movimento",
        hint: "De quanto em quanto tempo começa uma janela nova. Menor dá mais exemplos para treinar (sobrepostos) e um teste mais fino.",
        up: "Menos janelas: o treino e o teste ficam mais leves.",
        down: "Mais janelas (mais exemplos e um teste mais fino), com mais tempo de treino.",
        kind: Kind::Float { min: 0.1, max: 5.0, decimals: 1 },
        tasks: MOTION,
    },
    Spec {
        key: "motion_mirror",
        label: "Espelhar no treino",
        group: "Movimento",
        hint: "Cada janela também entra espelhada (o lado esquerdo troca com o direito): o movimento feito com a outra mão conta. Desligue se o lado importa.",
        up: "O modelo aprende o movimento dos dois lados.",
        down: "O lado do movimento conta (a mão direita é diferente da esquerda).",
        kind: Kind::Bool,
        tasks: MOTION,
    },
    Spec {
        key: "motion_clip",
        label: "Treinar o modelo de clipe",
        group: "Movimento",
        hint: "Além do esqueleto, um segundo modelo que vê os recortes da pessoa (8 quadros da janela): confirma o que o esqueleto aponta olhando a imagem (a mão com o produto, por exemplo). É mais pesado, então só roda nas janelas que o esqueleto aponta. Usa a rede de imagem da classificação (MobileNetV4, Apache 2.0).",
        up: "Um segundo ONNX (<nome>.clip.onnx) confirma os movimentos pela imagem: menos alarme falso, treino mais longo.",
        down: "Só o esqueleto: o treino e o teste ficam leves.",
        kind: Kind::Bool,
        tasks: MOTION,
    },
    Spec {
        key: "motion_clip_epochs",
        label: "Épocas do clipe",
        group: "Movimento",
        hint: "Quantas passadas o modelo de clipe dá pelos recortes.",
        up: "Aprende mais com os recortes; demora mais.",
        down: "Mais rápido; pode aprender menos.",
        kind: Kind::Int { min: 3, max: 50 },
        tasks: MOTION,
    },
    Spec {
        key: "motion_threshold",
        label: "Confiança mínima no teste",
        group: "Movimento",
        hint: "No teste (aba Câmera), uma janela só conta como movimento quando a rede dá pelo menos essa confiança.",
        up: "Menos alertas, os mais certos.",
        down: "Mais alertas, com mais alarmes falsos.",
        kind: Kind::Float { min: 0.05, max: 0.99, decimals: 2 },
        tasks: MOTION,
    },
    Spec {
        key: "motion_dtw",
        label: "Distância da referência",
        group: "Movimento",
        hint: "A comparação com uma referência (os trechos marcados como referência na aba Trechos), sem treino: cada janela é comparada com o movimento gravado pelo DTW (que aceita o mesmo movimento mais rápido ou mais devagar). Abaixo dessa distância, a janela parece com a referência. A distância é a diferença média dos pontos, na escala da altura da pessoa.",
        up: "Aceita movimentos menos parecidos com a referência: mais alertas.",
        down: "Só os bem parecidos com a referência.",
        kind: Kind::Float { min: 0.02, max: 2.0, decimals: 2 },
        tasks: MOTION,
    },
    Spec {
        key: "tab_split",
        label: "Separar a validação",
        group: "Tabela",
        hint: "Aleatória: 20% das linhas, sorteadas. Pela coluna de data: a validação fica com as linhas mais recentes, \
               para o modelo não prever o passado olhando o futuro (use quando as linhas são do tempo). Por uma \
               coluna de grupo: as linhas do mesmo cliente ou da mesma máquina ficam todas de um lado, para a \
               validação medir clientes que o modelo nunca viu. Escolha a coluna em Coluna da separação.",
        up: "",
        down: "",
        kind: Kind::Choice(TABLE_SPLITS),
        tasks: TABLE,
    },
    Spec {
        key: "tab_split_column",
        label: "Coluna da separação",
        group: "Tabela",
        hint: "A coluna da data ou do grupo, quando a separação não é aleatória (vazio: a primeira coluna de data).",
        up: "",
        down: "",
        kind: Kind::Text,
        tasks: TABLE,
    },
    Spec {
        key: "tab_cv",
        label: "Validação cruzada",
        group: "Tabela",
        hint: "A tabela é dividida em 5 partes, e cada uma serve de validação uma vez. O acerto fica mais confiável \
               em tabelas pequenas, e o treino demora 5 vezes mais. O modelo final é treinado com tudo.",
        up: "O acerto é a média de 5 validações: mais confiável em tabelas pequenas, e o treino demora 5 vezes mais.",
        down: "Uma validação só: o treino mais rápido.",
        kind: Kind::Bool,
        tasks: TABLE,
    },
    Spec {
        key: "tab_balance",
        label: "Equilibrar as classes",
        group: "Tabela",
        hint: "Quando uma classe é rara (a fraude, o defeito), o modelo pode aprender a nunca responder ela. \
               Automático: dá mais peso à classe rara quando a diferença é grande. Só vale quando a coluna \
               a prever é uma categoria.",
        up: "",
        down: "",
        kind: Kind::Choice(TABLE_BALANCES),
        tasks: TABLE,
    },
    Spec {
        key: "tab_impute",
        label: "Vazios nos números",
        group: "Tabela",
        hint: "O que entra no lugar de um número vazio: a mediana da coluna, a média ou zero. As árvores \
               (LightGBM e XGBoost) usam o vazio como está e não precisam disso; vale para a rede neural e \
               para os padrões.",
        up: "",
        down: "",
        kind: Kind::Choice(TABLE_IMPUTES),
        tasks: TABLE_PREP,
    },
    Spec {
        key: "tab_rare",
        label: "Categorias raras",
        group: "Tabela",
        hint: "As categorias que aparecem em menos que essa fração das linhas viram \"outras\" (0,01 é 1%). \
               Evita que um valor visto duas vezes vire uma coluna inteira do modelo.",
        up: "Mais categorias viram \"outras\": o modelo fica mais simples e perde os detalhes das raras.",
        down: "Mais categorias ficam com o nome delas; 0 guarda todas.",
        kind: Kind::Float { min: 0.0, max: 0.2, decimals: 3 },
        tasks: TABLE_PREP,
    },
    Spec {
        key: "fc_horizon",
        label: "Horizonte",
        group: "Série",
        hint: "Quantos passos à frente prever: 7 numa série por dia é a semana que vem; 24 numa por hora, o dia \
               seguinte. O Chronos-Bolt prevê até 64.",
        up: "Prevê mais longe, com a faixa mais larga: quanto mais longe, menos certo.",
        down: "Prevê mais perto, com mais acerto.",
        kind: Kind::Int { min: 1, max: 365 },
        tasks: FORECAST,
    },
    Spec {
        key: "fc_window",
        label: "Janela",
        group: "Série",
        hint: "Quantos valores do passado o LightGBM e o ingênuo olham para prever (0: 4 vezes o horizonte, no \
               mínimo dois ciclos). O Chronos olha sempre até 512.",
        up: "Vê padrões mais longos; precisa de uma série mais comprida e treina mais devagar.",
        down: "Olha só o passado recente: serve para séries curtas.",
        kind: Kind::Int { min: 0, max: 512 },
        tasks: FORECAST,
    },
    Spec {
        key: "fc_season",
        label: "Ciclo",
        group: "Série",
        hint: "De quantos em quantos passos o padrão se repete (0: o do intervalo, 7 nos dias, 24 nas horas, 12 nos \
               meses). É o que o ingênuo repete e a régua do MASE.",
        up: "Um ciclo mais longo (52 semanas num ano): o ingênuo repete um trecho maior do passado.",
        down: "Um ciclo mais curto: o ingênuo repete o passado mais recente.",
        kind: Kind::Int { min: 0, max: 512 },
        tasks: FORECAST,
    },
    Spec {
        key: "fc_fill",
        label: "Vazios na série",
        group: "Série",
        hint: "O que entra num dia (ou hora, mês) que não está na tabela: o valor anterior, a reta entre os \
               vizinhos ou zero (para vendas: dia sem venda é zero).",
        up: "",
        down: "",
        kind: Kind::Choice(FORECAST_FILLS),
        tasks: FORECAST,
    },
    Spec {
        key: "fc_aggregate",
        label: "Datas repetidas",
        group: "Série",
        hint: "Quando a tabela tem várias linhas no mesmo dia (uma por venda), elas viram uma: a soma (o total \
               do dia) ou a média (uma medição).",
        up: "",
        down: "",
        kind: Kind::Choice(FORECAST_AGGREGATES),
        tasks: FORECAST,
    },
    Spec {
        key: "fc_backtests",
        label: "Validações no fim",
        group: "Série",
        hint: "Quantas vezes o fim da série vira validação: o modelo vê a série até um ponto e prevê o horizonte \
               seguinte, recuando um horizonte a cada vez. O erro fica mais confiável com mais vezes.",
        up: "O erro fica mais confiável; o treino demora mais e a série precisa ser mais longa.",
        down: "O treino mais rápido, com o erro medido num pedaço só.",
        kind: Kind::Int { min: 1, max: 10 },
        tasks: FORECAST,
    },
    Spec {
        key: "fc_holidays",
        label: "Feriados",
        group: "Série",
        hint: "Os feriados nacionais (com o Carnaval e o Corpus Christi) viram uma coluna do calendário do \
               LightGBM, nas séries por dia ou por hora.",
        up: "",
        down: "",
        kind: Kind::Choice(FORECAST_HOLIDAYS),
        tasks: FORECAST,
    },
    Spec {
        key: "pt_mode",
        label: "Procurar",
        group: "Padrões",
        hint: "Os grupos (as linhas parecidas juntas), as linhas estranhas (as que fogem do normal) ou os \
               dois. Com os dois, os grupos são achados sem as estranhas, e cada estranha fica no grupo mais perto.",
        up: "",
        down: "",
        kind: Kind::Choice(PATTERN_MODES),
        tasks: PATTERNS,
    },
    Spec {
        key: "pt_groups",
        label: "Número de grupos",
        group: "Padrões",
        hint: "Quantos grupos separar (0: o Lerdo testa de 2 a 10 e fica com o de maior silhueta, mostrada no \
               gráfico do Treino).",
        up: "Grupos menores e mais parecidos por dentro; com grupos demais, um grupo de verdade se parte em dois.",
        down: "Grupos maiores e mais misturados.",
        kind: Kind::Int { min: 0, max: 50 },
        tasks: PATTERNS,
    },
    Spec {
        key: "pt_scale",
        label: "Escala dos números",
        group: "Padrões",
        hint: "Os grupos medem distâncias: sem a escala, a coluna de números grandes (a renda em reais) manda \
               sozinha e as outras (a idade) quase não contam. Padronizar deixa todas com o mesmo peso.",
        up: "",
        down: "",
        kind: Kind::Choice(PATTERN_SCALES),
        tasks: PATTERNS,
    },
    Spec {
        key: "pt_outliers",
        label: "Modelo das linhas estranhas",
        group: "Padrões",
        hint: "O Isolation Forest isola cada linha com cortes ao acaso: a estranha se isola com poucos cortes. O \
               autoencoder aprende a refazer as linhas normais e dá nota alta à que ele não consegue refazer \
               (usa as épocas e a taxa do Treino).",
        up: "",
        down: "",
        kind: Kind::Choice(PATTERN_OUTLIERS),
        tasks: PATTERNS,
    },
    Spec {
        key: "pt_contamination",
        label: "Linhas estranhas esperadas (%)",
        group: "Padrões",
        hint: "Quantas linhas, em %, você espera que fujam do normal: a nota acima da qual a linha vira \
               estranha fica nesse ponto. A nota de cada linha não muda, só o corte.",
        up: "Mais linhas marcadas como estranhas: acha mais casos e traz mais alarmes falsos.",
        down: "Só as mais estranhas: menos alarmes falsos e alguns casos passam.",
        kind: Kind::Float { min: 0.1, max: 50.0, decimals: 1 },
        tasks: PATTERNS,
    },
];

/// A opção pelo nome.
pub fn spec(key: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|s| s.key == key)
}

/// As opções que valem para a tarefa, na ordem da tela.
pub fn for_task(task: Task) -> Vec<&'static Spec> {
    SPECS.iter().filter(|s| s.tasks.contains(&task)).collect()
}

/// A dica de uma opção (vazio se não existe).
pub fn hint(key: &str) -> &'static str {
    spec(key).map_or("", |s| s.hint)
}

/// O valor de uma opção em JSON.
pub fn get(advanced: &Advanced, key: &str) -> Value {
    serde_json::to_value(advanced).ok().and_then(|v| v.get(key).cloned()).unwrap_or(Value::Null)
}

/// O valor como a tela mostra ("Sim", "0,5", "Pesar a perda", "vazio").
pub fn text(spec: &Spec, value: &Value) -> String {
    match (&spec.kind, value) {
        (Kind::Bool, Value::Bool(b)) => if *b { "ligado" } else { "desligado" }.into(),
        (Kind::Int { .. }, v) => v.as_i64().map_or_else(String::new, |n| n.to_string()),
        (Kind::Float { decimals, .. }, v) => v.as_f64().map_or_else(String::new, |x| {
            let text = format!("{x:.*}", *decimals as usize);
            let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
            text.replace('.', ",")
        }),
        (Kind::Choice(options), v) => {
            let key = v.as_str().unwrap_or_default();
            options.iter().find(|(k, _)| *k == key).map_or(key.to_string(), |(_, t)| (*t).to_string())
        }
        (Kind::Run, Value::String(s)) if s.is_empty() => "nenhum".into(),
        (_, Value::String(s)) if s.is_empty() => "vazio".into(),
        (_, Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

/// "Mixup (padrão: 0)": o nome com o padrão da tarefa.
pub fn label_with_default(spec: &Spec, task: Task) -> String {
    format!("{} (padrão: {})", spec.label, text(spec, &get(&Advanced::defaults(task), spec.key)))
}

/// O valor `value` da opção é diferente do padrão da tarefa (os números com folga para o
/// arredondamento da tela).
pub fn is_changed(spec: &Spec, task: Task, value: &Value) -> bool {
    let default = get(&Advanced::defaults(task), spec.key);
    match (value.as_f64(), default.as_f64()) {
        (Some(a), Some(b)) => (a - b).abs() > 1e-9_f64.max(b.abs() * 1e-6),
        _ => *value != default,
    }
}

/// As opções da tarefa que estão fora do padrão.
pub fn changed(advanced: &Advanced, task: Task) -> Vec<&'static Spec> {
    for_task(task).into_iter().filter(|s| is_changed(s, task, &get(advanced, s.key))).collect()
}

/// Confere e ajusta um valor para a opção (números presos na faixa; escolhas e tipos conferidos).
pub fn check(spec: &Spec, value: &Value) -> Result<Value, String> {
    let wrong = || format!("Valor inválido para {} ({}): {value}", spec.key, spec.label);
    Ok(match &spec.kind {
        Kind::Bool => Value::Bool(value.as_bool().ok_or_else(wrong)?),
        Kind::Int { min, max } => {
            let n = value.as_f64().ok_or_else(wrong)?;
            json!((n.round() as i64).clamp(*min, *max))
        }
        Kind::Float { min, max, .. } => {
            let x = value.as_f64().filter(|x| x.is_finite()).ok_or_else(wrong)?;
            json!(x.clamp(*min, *max))
        }
        Kind::Choice(options) => {
            let text = value.as_str().ok_or_else(wrong)?.trim();
            let found = options.iter().find(|(k, t)| k.eq_ignore_ascii_case(text) || t.eq_ignore_ascii_case(text));
            let keys: Vec<&str> = options.iter().map(|(k, _)| *k).collect();
            json!(found.ok_or_else(|| format!("{} aceita: {}", spec.key, keys.join(", ")))?.0)
        }
        Kind::Folder => {
            let text = value.as_str().ok_or_else(wrong)?.trim().trim_matches('"').to_string();
            if !text.is_empty() && !std::path::Path::new(&text).is_dir() {
                return Err(format!("A pasta não existe: {text}"));
            }
            json!(text)
        }
        Kind::Run | Kind::Text => json!(value.as_str().map_or_else(|| value.to_string(), |s| s.trim().to_string())),
    })
}

/// Muda as opções `changes` (nome → valor) em `advanced`, conferindo cada uma. As que não
/// existem ou não valem para a tarefa voltam como erro, e nada muda.
pub fn apply(advanced: &mut Advanced, task: Task, changes: &Map<String, Value>) -> Result<Vec<String>, String> {
    let mut all = serde_json::to_value(&*advanced).map_err(|e| e.to_string())?;
    let mut changed = Vec::new();
    for (key, value) in changes {
        let spec = spec(key).ok_or_else(|| format!("Opção desconhecida: {key}. Veja list_options."))?;
        if !spec.tasks.contains(&task) {
            return Err(format!("A opção {key} não vale para {}.", task.label()));
        }
        all[key] = check(spec, value)?;
        changed.push(key.clone());
    }
    *advanced = serde_json::from_value(all).map_err(|e| e.to_string())?;
    Ok(changed)
}

/// As opções de uma tarefa para o MCP: o nome, o grupo, o tipo e a faixa, o padrão, o valor
/// atual e a dica.
pub fn docs(task: Task, current: &Advanced) -> Value {
    let defaults = Advanced::defaults(task);
    let list: Vec<Value> = for_task(task)
        .into_iter()
        .map(|s| {
            let (kind, extra) = match &s.kind {
                Kind::Bool => ("boolean", json!({})),
                Kind::Int { min, max } => ("integer", json!({ "minimum": min, "maximum": max })),
                Kind::Float { min, max, .. } => ("number", json!({ "minimum": min, "maximum": max })),
                Kind::Choice(options) => ("choice", json!({ "choices": options.iter().map(|(k, t)| json!({ "value": k, "label": t })).collect::<Vec<_>>() })),
                Kind::Folder => ("folder", json!({ "note": "um caminho de pasta; vazio desliga" })),
                Kind::Run => ("run", json!({ "note": "o `started` de um treino do projeto (list_runs); vazio: nenhum" })),
                Kind::Text => ("text", json!({})),
            };
            let mut item = json!({
                "key": s.key, "label": s.label, "group": s.group, "type": kind,
                "default": get(&defaults, s.key), "value": get(current, s.key), "hint": s.hint,
                "up": s.up, "down": s.down,
            });
            if let (Some(item), Some(extra)) = (item.as_object_mut(), extra.as_object()) {
                item.extend(extra.clone());
            }
            item
        })
        .collect();
    Value::Array(list)
}

/// O esquema JSON das opções de todas as tarefas, para a ferramenta do MCP.
pub fn schema() -> Value {
    let mut properties = Map::new();
    for s in SPECS {
        let tasks: Vec<&str> = s.tasks.iter().map(|t| t.key()).collect();
        let description = format!("{} [{}; tarefas: {}] {}", s.label, s.group, tasks.join(", "), s.hint);
        let schema = match &s.kind {
            Kind::Bool => json!({ "type": "boolean" }),
            Kind::Int { min, max } => json!({ "type": "integer", "minimum": min, "maximum": max }),
            Kind::Float { min, max, .. } => json!({ "type": "number", "minimum": min, "maximum": max }),
            Kind::Choice(options) => json!({ "type": "string", "enum": options.iter().map(|(k, _)| *k).collect::<Vec<_>>() }),
            Kind::Folder | Kind::Run | Kind::Text => json!({ "type": "string" }),
        };
        let mut schema = schema;
        schema["description"] = json!(description);
        properties.insert(s.key.to_string(), schema);
    }
    json!({ "type": "object", "properties": properties, "additionalProperties": false })
}
