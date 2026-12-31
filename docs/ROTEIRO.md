# Roteiro do Lerdo: o que falta

O Lerdo treina e exporta bem quando os dados já chegam prontos (as pastas por categoria, o YOLO,
o COCO, o CSV). O que falta é o caminho inteiro **dentro** dele: preparar os dados, ligar os
modelos uns aos outros e testar o resultado num vídeo de verdade. Este documento lista o que
falta, na ordem em que faz sentido fazer: cada etapa usa a anterior.

O Lerdo é para treinar e testar modelos, não para rodar em produção: o ONNX sai pronto para o
programa que vai usá-lo, e o Lerdo não avisa nenhum outro sistema (VMS, alarme, integrador).

Vale para tudo: o padrão de cada opção fica visível na tela e pode ser mudado (com a dica de cada
uma), e o MCP faz tudo o que a tela faz.

Legenda: **feito**, **em andamento**, **a fazer**.

## 1. Preparar os dados (anotar dentro do Lerdo)

Hoje as anotações vêm de outro programa. Sem elas, nenhuma tarefa com caixas, contornos ou pontos
começa do zero.

| Item | Situação | O que é |
|---|---|---|
| Anotar caixas (detecção) | feito | Aba **Anotar**: desenhar, mover, redimensionar e apagar retângulos; a classe pelo clique ou pelos números; "sem objetos" marca a imagem como vista; grava YOLO na hora. Um projeto de detecção começa só com a pasta das imagens. |
| Ferramentas do MCP para anotar | feito | `list_images`, `get_annotations`, `set_annotations`, `edit_classes` e `create_project` com `format: annotate`: um agente anota ou revisa as caixas. |
| Imagem anotada × não vista | feito | Uma imagem sem `.txt` não foi vista e fica fora do treino (antes contava como "sem objetos"). |
| Anotar com ajuda do modelo do projeto | feito | Botão **Sugerir** na aba Anotar: com um treino pronto, o modelo sugere as caixas (tracejadas) e você aceita ou corrige. **Medir** compara as sugestões com as imagens já anotadas. Também pelo MCP (`suggest_annotations`, `measure_suggestions`). **Duvidosas** (o aprendizado ativo): o modelo olha as imagens não vistas e a Próxima não anotada segue da mais duvidosa para a menos; pelo MCP, `rank_doubtful`. |
| Anotar com modelos de visão locais | feito | No mesmo Sugerir e no Medir: OWLv2 e Grounding DINO pelo texto em inglês de cada classe; SAM 3 pelo texto (caixas e contornos; os pesos pedem o aceite dos termos da Meta e o token do Hugging Face); Qwen3-VL 2B (visão e linguagem, mais lento); ViTPose (os 17 pontos do corpo) e MediaPipe (rosto e mão) nos pontos-chave. A **varinha** com o SAM, o SlimSAM ou o SAM 2.1 (tiny a large). Falta: a sugestão por exemplo visual (uma caixa desenhada como modelo). Análise, licenças e ordem em [ANOTACAO-AUTOMATICA.md](ANOTACAO-AUTOMATICA.md). |
| Buscar datasets prontos | feito | Página **Datasets prontos** e `search_datasets` no MCP: o Hugging Face e bases conhecidas, com a licença e o selo de uso comercial. **Baixar e criar projeto** (e `download_dataset` no MCP): baixa do Hugging Face, com uma amostra equilibrada se quiser, converte para pastas, YOLO ou COCO e cria o projeto. Também as máscaras de segmentação (os polígonos) e os pontos-chave dos datasets em parquet. **Chaves de acesso**: o token do Hugging Face (os datasets com aceite de termos), o Roboflow Universe e o Kaggle na busca e no download (o zip extraído e convertido). O Roboflow e o Kaggle foram testados sem rede (as respostas e os zips de exemplo): a primeira busca com uma chave de verdade pode mostrar um campo que a API mudou. |
| Desfazer e refazer na anotação | feito | Ctrl+Z e Ctrl+Y nas caixas, nos contornos e nos pontos da imagem. |
| Anotar contornos (segmentação) | feito | Polígono ponto a ponto, com os vértices móveis; e a varinha (o SAM): o clique no objeto (Shift+clique: não é do objeto; arrastar: uma caixa em volta) e o contorno sai sozinho, para aceitar com Enter. Os pesos do SAM vêm do Hugging Face na primeira vez. |
| Anotar pontos-chave | feito | Os nomes dos pontos e o esqueleto definidos no projeto; marcar cada ponto e a visibilidade dele. |
| Rotular por categoria e vários rótulos | feito | **Rotular** na Galeria: mover as escolhidas para outra categoria (ou uma nova) e trocar os rótulos do CSV; o filtro por categoria. |
| Editar anotações COCO | feito | A aba Anotar grava no próprio `.json` do COCO (as caixas, os contornos e os pontos). |
| Importar vídeos | feito | Os quadros na taxa escolhida, pelo FFmpeg LGPL (carregado como no NoOBS), na Galeria e no MCP (`import_videos`); a validação é separada por vídeo. O vídeo gravado em pé pelo celular sai em pé (a rotação gravada no arquivo). Nos projetos COCO, um quadro entra no `.json` quando é anotado. |
| Divisão por grupo | feito | Aba Avançado, **Separar a validação por**: o vídeo (os quadros `<vídeo>__<segundos>s`), a subpasta ou o começo do nome (`<grupo>_...`, como a pessoa, o lote ou a câmera). Um grupo inteiro vai para o treino ou para a validação. |

## 2. Ligar os modelos

Cada projeto gera um ONNX. Vários casos pedem um depois do outro.

| Item | Situação | O que é |
|---|---|---|
| Recortar e passar adiante | feito | A detecção acha o objeto, o recorte vai para a classificação ou para a semelhança (por exemplo: achar o rosto e dizer quem é). Na aba Testar, **Depois, cada caixa vai para**; no MCP, o `chain` do `predict` e do `update_project`. |
| Alinhar pelos pontos-chave | feito | Endireitar o recorte pelos pontos (os olhos de um rosto) antes do segundo modelo. |
| Testar a cadeia inteira | feito | A aba Testar roda os modelos ligados e mostra a resposta de cada caixa e o tempo da cadeia. |

## 3. Movimento (vídeo)

| Item | Situação | O que é |
|---|---|---|
| Tarefa Movimento | feito | A sequência do esqueleto (os pontos do ViTPose ou de um projeto de pontos-chave) e da caixa ao longo de alguns segundos, por pessoa, vira uma classe de movimento: uma TCN pequena em ONNX. Também no MCP (`create_project`, `list_segments`, `edit_segments`, `train`). |
| Rastreamento | feito | O mesmo número para o mesmo objeto entre os quadros, na aba Câmera (pela sobreposição das caixas, do tipo SORT, sem o filtro de Kalman). |
| Marcar trechos no vídeo | feito | A aba **Trechos**: o vídeo, a barra de tempo com os trechos, Começo e Fim, a classe e se é referência; "Vídeo sem movimento" marca o vídeo todo como `nada`. |
| Modelo de clipe | feito | A confirmação pelo recorte da pessoa em 8 quadros (MobileNetV4), só quando a rede dos pontos acha um movimento; um segundo ONNX, ligado na opção "Modelo de clipe". |
| Comparar com uma referência | feito | Um trecho marcado como referência e a distância de cada janela a ele (DTW), sem treino, na aba Câmera (o limite nas opções). |
| Alertas por hora | feito | O teste num vídeo longo conta os alertas por hora, para medir o falso alarme (aba Câmera e `watch_video` no MCP). |

## 4. Testar no vídeo e na câmera

| Item | Situação | O que é |
|---|---|---|
| Testar num vídeo ou numa câmera | feito | Aba **Câmera**: o vídeo gravado, o endereço RTSP/HTTP ou a webcam; o modelo do projeto (e a cadeia) a cada quadro escolhido, e o alerta quando um objeto da regra (as classes, a resposta da cadeia, os segundos em cena, o intervalo) fica em cena. É um teste do modelo: nada é avisado a outro sistema. |
| Revisão por uma pessoa | feito | Cada alerta é conferido por uma pessoa, e os errados viram dados para treinar de novo. Na aba Câmera, **Confirmar** e **Descartar** em cada alerta (com a foto); no MCP, `list_alerts` e `review_alert`. |

## 5. Tabelas

| Item | Situação | O que é |
|---|---|---|
| Tabela, Série no tempo e Padrões | feito | Três tarefas para dados de tabela (CSV, Excel, Parquet, SQLite): prever uma coluna, prever os próximos passos de cada série com a faixa, achar os grupos e as linhas fora do normal. A aba Dados, o Testar de cada uma, os datasets de tabela (Hugging Face, OpenML, Kaggle, bases conhecidas) e as ferramentas `inspect_table`, `predict_table` e `explain` no MCP. O plano e as decisões estão em [TABELAS.md](TABELAS.md). |
| Colunas calculadas e filtros | feito | Na aba Dados: as partes de uma data (ano, mês, dia, dia da semana...) e as contas com as colunas viram colunas novas, que a previsão calcula sozinha numa tabela nova; os filtros tiram do treino as linhas com ruído ou erradas. Também no MCP (`update_project`). |
| Outros bancos | feito | DuckDB (`.duckdb`), PostgreSQL e MySQL (o endereço `postgresql://` ou `mysql://`) pelo mesmo caminho do SQLite, só leitura; a senha fica nas chaves do Lerdo (`bancos.json`), nunca no projeto. |
| Juntar, repetidas, contas e filtros novos | feito | Na aba Dados: juntar colunas de outra tabela pela chave, tirar as linhas repetidas (e o aviso das respostas que brigam), as contas com `se`, `faixa` e as funções de texto, os filtros com **e o de cima**, `não contém` e `é um de`. |
| Corte no ONNX, pesos das classes e aviso de dados mudados | feito | O ponto de corte (e os pesos das classes, com três ou mais) vai dentro do ONNX: o `label` já sai com ele. Com três classes ou mais, o peso de cada classe e os de melhor F1 médio. A aba Dados e o Testar avisam quando a tabela mudou desde o último treino. |
| Texto livre, porquê e ponto de corte | feito | Uma coluna de frases entra pelas palavras (TF-IDF dentro do ONNX); o Testar diz por que cada previsão saiu assim; nas duas classes, o ponto de corte com a precisão e a revocação de cada um. |

## 6. Casos discutidos

Como cada caso usa as etapas acima:

- **Pontos do rosto**: pontos-chave (etapa 1, anotar pontos; o MediaPipe sugere os do rosto).
- **Quem é a pessoa**: semelhança, com o rosto recortado e alinhado (etapa 2).
- **Prova de vida**: classificação por tipo de ataque, com as cópias que não apagam o moiré;
  a aproximação conferida pelos pontos do rosto e por uma homografia; o desafio (piscar, virar)
  no programa, quadro a quadro.
- **Movimento suspeito em loja**: detecção da pessoa e da "mão com produto", pontos do corpo,
  rastreamento e a tarefa Movimento (etapas 1, 3 e 4). Com poucos vídeos, comece pelas
  referências (DTW) e pela revisão dos alertas; a rede treinada precisa de dezenas de trechos
  por classe, de pessoas e ângulos diferentes, para passar do acaso. O Lerdo treina e testa os modelos; quem
  os roda nas câmeras da loja é outro programa.

Reconhecimento facial e câmeras de loja lidam com dados pessoais (biométricos, no caso do rosto):
pedem base legal na LGPD, aviso às pessoas e revisão humana das decisões.

## 7. O código próprio e o Aylis (visto na 0.35.0)

O que passou a ser do Aylis, e a parte que continua do Lerdo:

- **Servidor MCP** (`rust/src/mcp.rs`): o transporte HTTP é o `aylis::mcp::http`. Ficam as
  ferramentas, a ponte stdio (a do Aylis só fala com o app aberto; a do Lerdo também o abre) e o
  registro no Claude Desktop.
- **Caixas, contornos e pontos** (`rust/src/overlay.rs`): o `set_overlay` do `ImageView`, nas
  miniaturas e na imagem grande.
- **Zoom da imagem** (`frazoom.rs` e `fraanotar.rs`): o do `Image`. Na imagem grande, a roda, o
  arrasto e os dois cliques são dele; na aba Anotar, o mouse desenha as caixas e o código move a
  vista (`set_view`, `zoom_at`).
- **Processos do treino** (`rust/src/worker.rs`): o `spawn_helper`. O treino e os filhos dele acabam
  junto com o app, também quando ele cai. Fica a leitura da saída em linhas e eventos.
- **Placas de vídeo**: a função `aylis::gpus`.
- **Parâmetros na URL** (`with_query` em `rust/src/net.rs`): o `query` do `HttpRequest`.

Continua próprio:

- **FFmpeg** (`rust/src/video.rs`, `rust/src/ffi/ffmpeg.rs`): os quadros de um vídeo a cada N
  segundos, a partir do arquivo, e os formatos que o Aylis não abre.

Falta conferir no app: o download do Python e as buscas no Roboflow e no Kaggle (precisam das
chaves).
