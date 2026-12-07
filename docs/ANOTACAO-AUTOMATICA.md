# Anotação com ajuda de modelos locais: análise

A pergunta: dá para um modelo de visão rodando na própria máquina sugerir as caixas (e os
pontos-chave) para a pessoa só conferir na aba Anotar? **Dá**, e quase tudo já cabe no ambiente
do Lerdo. Este documento diz como, com quais modelos, com que licença e em que ordem fazer.

Situação em 5 de dezembro de 2026. Licenças e versões mudam: confira o arquivo de licença de
cada modelo antes de embutir no Lerdo.

## O que já temos

- **O ambiente Python** do Lerdo (o mesmo do treino) já tem o `transformers` 5.24.1, que traz
  prontos o Grounding DINO, o MM-Grounding-DINO, o OWLv2, o Florence-2, o SAM 2, o SAM 3, o
  ViTPose e o Qwen3-VL (conferido: as classes existem na versão instalada). Nenhuma biblioteca
  nova para começar; só os pesos, baixados uma vez para o cache do ambiente.
- **A placa** desta máquina: AMD Radeon RX 9070 XT, 16 GB, PyTorch 2.9.1 com ROCm 7.2.1.
- **O teste do ONNX** (`predict`) e o **aprendizado ativo** (a dúvida de cada imagem): o próprio
  modelo do projeto já sabe sugerir caixas e dizer onde tem mais dúvida.
- **A aba Anotar e as ferramentas do MCP** (`set_annotations` e as outras): o lugar onde a
  sugestão aparece e é aceita.

Atenção: o `transformers` não está fixado no `constraints.txt` (veio como dependência do RF-DETR).
Antes de depender dele, fixar a versão, como as outras bibliotecas.

## A regra: sugestão não é anotação

O modelo **sugere**; só a pessoa (ou o agente, pelo MCP) **aceita**. Uma caixa sugerida aparece
tracejada, com a confiança, e não grava o `.txt` até ser aceita: a imagem continua "não anotada".
Assim a regra que já vale (imagem sem `.txt` fica fora do treino) protege o treino de sugestões
erradas que ninguém viu. O risco conhecido da pré-anotação é a pessoa aceitar tudo sem olhar; por
isso a confiança fica à vista e as de confiança baixa vêm desmarcadas.

## Os caminhos

### 1. O próprio modelo do projeto (auto-treino)

Depois de umas 20 a 50 imagens anotadas à mão, um treino curto do RF-DETR já sugere as caixas nas
outras. A pessoa corrige, treina de novo, e as sugestões melhoram a cada volta. As imagens com mais
dúvida vêm primeiro (é o aprendizado ativo que o Lerdo já calcula).

- Licença: a do RF-DETR (Apache 2.0), que o Lerdo já usa.
- Bom para: objetos do domínio do usuário (uma peça, um defeito, um produto), que nenhum modelo
  genérico conhece pelo nome.
- Não serve para: a primeira imagem (precisa das primeiras anotações).
- Custo: quase nada de código novo: o `predict` já devolve as caixas no formato da anotação.

### 2. Detecção por texto (vocabulário aberto)

O nome da classe (de preferência em inglês: "screw", "person holding a box") vira a pergunta, e o
modelo devolve as caixas de tudo que bate. Serve para começar do zero.

| Modelo | Licença | Observação |
|---|---|---|
| Grounding DINO (tiny, base) | Apache 2.0 | O mais usado para pré-anotar por texto; bom recall, aceita frases. A versão 1.6 Pro é paga (API) e fica de fora. |
| MM-Grounding-DINO | Apache 2.0 (OpenMMLab; confirmar) | Retreino aberto do Grounding DINO, em geral um pouco melhor. |
| OWLv2 | Apache 2.0 (Google; confirmar no repositório) | Também aceita uma imagem de exemplo em vez do texto (veja o caminho 3). |
| Florence-2 (base, large) | MIT | Pequeno (até 0,77 B), faz detecção, legenda e "ache isto" num modelo só. |
| SAM 3 | SAM License (própria da Meta) | Texto ou exemplo → máscara, caixa e um número para cada objeto que bate. É o mais forte dos abertos. Permite uso comercial, mas com restrições (uso militar, armas, espionagem e partes sancionadas), exige repassar a licença junto e a Meta pode mudar os termos. Não é Apache: precisa de aceite do usuário. |

- Bom para: objetos comuns (pessoa, carro, caixa, garrafa, mão).
- Fraco para: classes específicas sem nome comum; o resultado depende muito de como a pergunta é
  escrita.

### 3. Por exemplo visual (sem nome)

A pessoa desenha **uma** caixa e o modelo acha os outros iguais na mesma imagem (e nas outras).

- SAM 3 com exemplos (a licença acima).
- OWLv2 com uma imagem de exemplo (Apache 2.0).

É o caminho natural para "a peça X" ou "o defeito Y": o que não tem nome, mas tem cara.

### 4. Ajustar a caixa com um clique (SAM 2)

A pessoa clica no objeto (ou desenha uma caixa folgada) e o SAM 2 devolve o contorno; a caixa justa
sai dele. É o mesmo passo que a anotação de **contornos** (segmentação) vai precisar, então serve
às duas abas.

- Licença: SAM 2 e SAM 2.1, código e pesos em Apache 2.0.
- No `transformers`: `Sam2Model`, com cliques positivos e negativos e caixas.

### 5. Modelos que leem a imagem e respondem (VLMs)

Um modelo de linguagem com visão responde a pedidos livres ("marque cada mão segurando um
produto") com as caixas em JSON.

| Modelo | Licença | Observação |
|---|---|---|
| Qwen3-VL 2B, 4B, 8B | Apache 2.0 (confirmar no cartão de cada tamanho) | Devolve `bbox_2d` e também pontos. O 4B cabe folgado nos 16 GB; o 8B em 16 bits passa de 16 GB (só quantizado). |
| Qwen2.5-VL 3B, 7B | Apache 2.0 nos tamanhos pequenos (confirmar) | A geração anterior, também no `transformers`. |
| Moondream | Moondream 2 antigo: Apache 2.0. Os pesos novos: Moondream License 1.0, com restrições | Tem "detect" e "point". Evitar os pesos novos sem ler a licença. |

- Bom para: pedidos com contexto que um detector por texto não entende.
- Fraco para: caixas justas; é lento (segundos por imagem); é o menos previsível.
- Uso no Lerdo: opção avançada, não o padrão.

### Fora de questão

- **YOLO-World e os modelos da Ultralytics**: AGPL-3.0, que obrigaria o Lerdo inteiro a ser AGPL.
- **Modelos com licença só para pesquisa** (a IDEA License 1.0 de alguns projetos da IDEA
  Research, por exemplo): não servem para um app que pode ser usado comercialmente.
- **Serviços na nuvem**: o pedido é local, e as imagens do usuário não saem da máquina.

## Pontos-chave automáticos

Aqui não existe um "detecta qualquer ponto de qualquer coisa" maduro e com licença livre. Por caso:

| Caso | Modelo | Licença | Como entra |
|---|---|---|---|
| Corpo humano (17 pontos do COCO) | ViTPose (`VitPoseForPoseEstimation` no `transformers`) | Código Apache 2.0; os pesos treinados no COCO (anotações CC BY 4.0). Confirmar no cartão dos pesos | Precisa das caixas das pessoas antes (de um detector do caminho 2). Serve ao caso do movimento suspeito. |
| Rosto (até 478 pontos) | MediaPipe Face Landmarker | Apache 2.0 | Roda na CPU; uma biblioteca nova (`mediapipe`). O usuário escolhe quais pontos quer (olhos, nariz, boca) e o Lerdo traduz. Serve aos casos de rosto e prova de vida. |
| Mão (21 pontos) | MediaPipe Hand Landmarker | Apache 2.0 | Idem; serve para "mão segurando produto". |
| Objetos quaisquer | X-Pose, CapeX (pesquisa: pontos de qualquer categoria por texto ou exemplo) | Não confirmadas; projetos da IDEA costumam ser só para pesquisa | Acompanhar. Na prática, o caminho 1: depois das primeiras imagens marcadas à mão, o modelo de pontos-chave do próprio projeto sugere nas outras. |
| Pontos pedidos por texto | Qwen3-VL (pontos) | Apache 2.0 (confirmar) | Funciona para pontos óbvios ("a ponta do nariz"); impreciso para pontos finos. |

## Como entraria no Lerdo

**Feito (5 de dezembro de 2026):** os itens 1 a 5, com o modelo do projeto, o OWLv2 e o
Grounding DINO. Diferenças do plano abaixo:

- clicar numa sugestão já a aceita (depois ela se ajusta como qualquer caixa); **Descartar** some
  com as da imagem;
- a pergunta de cada classe fica em `prompts.json`, na pasta do projeto (o nome da classe → o
  texto), e acompanha a classe quando ela é renomeada;
- o grupo do Avançado se chama "Sugestões na anotação": a fonte (Automático = o modelo do projeto
  se já treinou, senão o OWLv2), a confiança mínima (0,2), quantas imagens não vistas adiantar
  (10) e o máximo de caixas por imagem (50). A GPU é usada sempre que há, menos com um treino
  rodando (aí a CPU);
- o Grounding DINO devolve às vezes a imagem inteira como um objeto: caixas maiores que 90% da
  imagem ficam de fora;
- sem tela de aceite: os dois modelos são Apache 2.0, e a dica da opção avisa dos ~600 MB da
  primeira vez. A tela de aceite volta com o SAM 3.

O item 6 também: o botão **Medir** (e `measure_suggestions` no MCP) pede sugestões em até 30
imagens já anotadas (a opção "Imagens para medir"), espalhadas pela pasta, e mostra a precisão,
o recall e o F1 no limiar das opções, o limiar com o melhor F1 e o recall sem olhar a classe. No
projeto de formas, com 38 imagens anotadas (76 caixas), no limiar 0,2:

| Fonte | Certas | Achadas | F1 | Sem olhar a classe | Por imagem |
|---|---|---|---|---|---|
| Modelo do projeto (já viu as imagens) | 97% | 100% | 99% | — | 237 ms (CPU) |
| OWLv2 | 99% | 96% | 97% | — | 386 ms (GPU) |
| Grounding DINO | 84% | 84% | 84% | 99% achadas | 367 ms (GPU) |

O transformers ficou preso na versão 5.24.1 (a que o RF-DETR 1.12.1 aceita e em que as duas
fontes por texto foram testadas).

Depois entraram, no mesmo Sugerir e no MCP: o **SAM 3** por texto (`facebook/sam3`, caixas e
contornos; os pesos pedem o aceite dos termos da Meta no Hugging Face e o token em Chaves de
acesso), o **Qwen3-VL 2B** (`Qwen/Qwen3-VL-2B-Instruct`, Apache 2.0; cerca de 13 s por imagem na
RX 9070 XT, 5 classes no teste do projeto "cppe 5"), o **ViTPose** (os 17 pontos do corpo) e o
**MediaPipe** (rosto e mão, instalado à parte na primeira vez). A varinha ganhou o **SAM 2.1**
(tiny a large: cerca de 3 s para abrir e 30 ms por clique no tiny).

Observado no teste: o MediaPipe não achou rostos nem mãos nas fotos do "cppe 5" (pessoas de
máscara, viseira e luvas); ele espera o rosto e a mão à mostra. O SAM 3 não foi medido aqui
(os pesos são fechados e o teste não tinha o aceite).

Falta: a confiança mínima para vir marcada, o tamanho da imagem no modelo, Florence-2 e a
sugestão por exemplo visual.

1. **Aba Anotar: botão "Sugerir"**, para esta imagem ou para as não anotadas, com a fonte
   escolhida. As sugestões aparecem tracejadas, com a confiança. Os comandos:
   - **Aceitar** (Enter) e **Aceitar todas**;
   - clicar numa sugestão para ajustá-la antes de aceitar;
   - Delete descarta.
2. **A pergunta de cada classe**: ao lado do nome, uma descrição para o detector (em inglês),
   gravada no projeto. O nome em português continua sendo o da classe.
3. **Avançado, grupo "Anotação automática"**, cada opção com o padrão à vista e a dica:
   - a fonte: o modelo do projeto, Grounding DINO, OWLv2, Florence-2, SAM 3 ou Qwen3-VL;
   - a confiança mínima para sugerir e a confiança mínima para vir marcada;
   - o máximo de caixas por imagem;
   - o tamanho da imagem no modelo;
   - "usar a GPU".
4. **O worker Python ganha o comando `suggest`**, como o `predict`: roda a fonte escolhida e devolve
   as caixas no formato da anotação.
   - Os pesos são baixados na primeira vez para o cache do ambiente. Antes, o Lerdo mostra o
     tamanho e a licença e pede o aceite (obrigatório no SAM 3).
5. **MCP: `suggest_annotations`** (uma imagem, uma lista ou as não anotadas, a fonte e as
   perguntas). Devolve as sugestões sem gravar; o agente confere e grava com `set_annotations`.
6. **Medir a fonte.** Nas imagens já anotadas, comparar as sugestões com as anotações: precisão e
   recall de cada fonte para este projeto. A pessoa escolhe a fonte pelo número, não pelo nome.

## Recursos e riscos

- **Memória**: Grounding DINO, OWLv2 e Florence-2 cabem com folga nos 16 GB. O SAM 3 (cerca de
  0,85 B de parâmetros) também. Dos VLMs, até uns 4 B a 16 bits; o 8B só quantizado.
- **AMD (ROCm)**: o OWLv2, o Grounding DINO e o Florence-2 rodaram nesta placa sem ajuste (veja
  o protótipo). O SAM 2, o SAM 3, o ViTPose e o Qwen3-VL ainda não foram testados nela. Sem GPU,
  todos rodam na CPU, mais devagar.
- **Velocidade**: os detectores por texto ficaram abaixo de meio segundo por imagem (o protótipo);
  dos VLMs se esperam segundos, ainda sem medir.
- **Qualidade**: os modelos genéricos acertam bem objetos comuns e mal o domínio específico. Por
  isso o caminho 1 (o modelo do projeto) é o que mais rende a longo prazo, e os outros servem para
  começar.
- **Licenças**: Apache 2.0 e MIT entram sem atrito. O SAM 3 pede aceite e repasse da licença. AGPL
  e licenças só de pesquisa ficam de fora.
- **Privacidade**: tudo local; nenhuma imagem sai da máquina.

## Ordem recomendada

1. **Sugestão pelo modelo do projeto** (caminho 1): sem dependência nova, sem licença nova, e fecha
   o ciclo anotar → treinar → sugerir → corrigir.
2. **OWLv2 por texto e por exemplo** (caminhos 2 e 3), com o Grounding DINO como alternativa:
   começar um projeto do zero com objetos comuns. Os dois já rodam na placa AMD (veja o protótipo).
3. **SAM 2: um clique vira caixa justa** (caminho 4), feito junto da anotação de contornos.
4. **SAM 3 por texto e por exemplo** (caminhos 2 e 3), com a tela de aceite da licença.
5. **Pontos**: ViTPose para o corpo, MediaPipe para rosto e mão.
6. **VLM (Qwen3-VL)** como opção avançada.

## Protótipo (5 de dezembro de 2026)

Os três detectores por texto rodaram nas 40 imagens do projeto de teste "Formas (anotar)" (80
caixas de quadrados e círculos, já anotadas), na AMD Radeon RX 9070 XT com ROCm, em 32 bits, pelo
`transformers` do próprio ambiente do Lerdo, sem nenhuma biblioteca nova. As perguntas foram
"square" e "circle". A conta: uma caixa certa tem IoU de 0,5 ou mais com a de verdade e a mesma
classe; as caixas repetidas saem antes (NMS); o limiar é o que dá o melhor F1.

| Modelo | Pesos | Precisão | Recall | Sem olhar a classe (precisão / recall) | Tempo por imagem |
|---|---|---|---|---|---|
| OWLv2 base (`google/owlv2-base-patch16-ensemble`) | 593 MB | 0,99 | 0,96 | 0,99 / 0,96 | 386 ms |
| Grounding DINO tiny (`IDEA-Research/grounding-dino-tiny`) | 659 MB | 0,86 | 0,85 | 1,00 / 0,99 | 366 ms |
| Florence-2 base (`florence-community/Florence-2-base`) | 447 MB | 0 | 0 | 0 / 0 | 154 ms |

O que isso diz:

- **Rodam na placa AMD**, sem ajuste: carregam em segundos (depois do primeiro download) e levam
  menos de meio segundo por imagem.
- **OWLv2** foi o melhor: quase todas as caixas certas, com a classe certa, num limiar de 0,2.
- **Grounding DINO** achou praticamente todos os objetos, com as caixas no lugar, mas trocou
  quadrado por círculo em cerca de 14% delas. Na aba Anotar isso se corrige com uma tecla (1 a 9);
  mesmo assim, poupa o desenho das caixas.
- **Florence-2 base** não serviu para estas imagens: devolveu a imagem inteira como "circle" ou
  "nenhum objeto". Fica fora da primeira versão; o Florence-2 large, maior, não foi testado.
- **Cuidado com o que isso não diz**: as imagens são sintéticas (formas simples em fundo liso).
  Em fotos reais, com objetos comuns, a literatura mostra esses modelos bons em recall e
  dependentes de como a pergunta é escrita. Em objetos do domínio do usuário, piores. Medir em
  cada projeto é parte da proposta (o item 6 de "Como entraria no Lerdo").
- **Detalhes para a implementação**:
  - o NMS é obrigatório: o Grounding DINO devolve a mesma caixa uma vez por pergunta;
  - o OWLv2 completa a imagem até um quadrado, então as caixas vêm nesse quadrado e precisam
    ser convertidas para a imagem;
  - no Windows sem o modo de desenvolvedor, o cache do Hugging Face não usa links e avisa
    (só ocupa um pouco mais de disco): silenciar com `HF_HUB_DISABLE_SYMLINKS_WARNING`.

O script do protótipo mede qualquer pasta já anotada em YOLO. Ele fica fora do repositório; a
versão de verdade é o comando `suggest` do worker e a medição da fonte.

Com isso, a ordem recomendada fica: o modelo do projeto; o **OWLv2 como padrão** da sugestão por
texto e por exemplo, com o Grounding DINO como alternativa; depois o SAM 2 e o resto.
