# Plano: modelos de tabela no Lerdo

Hoje o Lerdo só treina com imagens e vídeos. Este plano acrescenta os **dados de tabela** (um CSV, um
Excel, um Parquet) em três tarefas novas. Em todas, o usuário dá a tabela e o Lerdo treina, mostra o
resultado e exporta o ONNX, como já faz com as imagens.

Legenda: **a fazer**, **em andamento**, **feito**.

| Fase | Tarefa nova (Novo projeto) | Pergunta que responde | Exemplo | Situação |
|---|---|---|---|---|
| 1 | **Tabela** | "Qual o valor desta coluna?" | o cliente que vai cancelar, o preço de um imóvel, a peça que vai falhar | feito |
| 2 | **Série no tempo** | "Quanto vai ser daqui a N dias?" | as vendas do mês que vem, o consumo de amanhã por loja | feito |
| 3 | **Padrões** | "Que grupos existem? O que foge do normal?" | separar clientes em grupos, achar compras suspeitas | feito |

As três ficam prontas antes da release, nesta ordem: cada fase usa o que a anterior deixou (a
leitura da tabela, a aba Dados, o ONNX com as colunas na entrada e as bibliotecas do Preparar).

## A base comum (antes das três fases)

### A tabela e os tipos das colunas

- Arquivos: `.csv` (o separador e a codificação descobertos sozinhos: `,` ou `;`, UTF-8 ou
  Latin-1, a vírgula decimal do Brasil), `.xlsx` (a primeira aba ou a escolhida), `.parquet` e
  **SQLite** (`.sqlite`, `.sqlite3`, `.db`).
- No **SQLite**, o Lerdo lista as tabelas e as visões do banco para escolher uma, ou aceita uma
  **consulta** (`SELECT ... JOIN ...`) quando os dados estão em várias tabelas. O resultado vira
  uma tabela como as outras. O banco é aberto **só para leitura** (`mode=ro`): nem uma consulta com
  `DELETE` muda nada. Vem do `sqlite3` da biblioteca padrão do Python, sem biblioteca nova.
- Como um banco recebe linhas novas, **cada treino guarda quantas linhas leu e uma marca dos dados**
  (um hash); o Comparar avisa quando dois treinos não viram os mesmos dados. Vale também para os
  arquivos, que podem ser trocados entre um treino e outro.
- O tipo de cada coluna é descoberto e pode ser trocado: **número**, **categoria**, **data**,
  **texto** (fica fora do treino nesta versão) e **identificador** (fica fora do treino).
- Uma **data** fica fora do modelo (ela serve para separar a validação pelo tempo e, na fase 2, é o
  eixo da série). Quando o arquivo traz a data num jeito que não dá para adivinhar (`20240315`,
  `15-mar-24`, `março/2024`), a aba Dados pede o **formato** da coluna, no jeito de quem escreve
  (`dd/mm/aaaa`, `aaaammdd`, `mmm/aa`, `dd/mm/aaaa hh:nn`; o mês por extenso vale em português e
  em inglês; quem preferir usa o `%d/%m/%Y` do Python). O formato vai com a fonte (`date_formats`)
  para o treino e o Testar; os valores que não seguem o formato ficam vazios e viram um aviso com
  quantos foram. O gráfico da coluna mostra quantas linhas há em cada dia, mês ou ano.
- A leitura é toda no Python (pandas + pyarrow), pelo comando novo `inspect`, para o Excel, o
  Parquet, o CSV e o SQLite saírem iguais. O Rust guarda só o caminho, a tabela ou a consulta e o
  que o `inspect` devolve: nenhum banco é aberto no código da tela (a regra do AGENTS.md).
- Depois desta versão, pelo mesmo caminho: DuckDB, PostgreSQL e MySQL (pedem bibliotecas a mais e o
  usuário e a senha guardados como as chaves de acesso).

### A aba Dados (as três tarefas)

No lugar da Galeria, um frame novo (`fratabela`):

- a **grade** com as primeiras linhas (a DataGrid com o ClientDataSet, como o Comparar);
- o **resumo das colunas**: o tipo, os vazios, os valores diferentes, o menor e o maior, e uma
  caixa para tirar a coluna do treino;
- o **gráfico** da coluna escolhida (as barras das categorias, o histograma dos números, a linha
  da série no tempo);
- os **avisos**: coluna quase toda vazia, coluna que é um ID, coluna que entrega a resposta
  (vazamento), classes muito desequilibradas, datas fora de ordem ou com buracos.

Abas que somem nas três tarefas: Galeria, Anotar, Cópias, Trechos e Câmera.

### O ONNX das tabelas

O ONNX recebe **uma entrada por coluna**, com o nome da coluna (texto nas categorias, número nas
outras), e faz o preparo por dentro: os vazios, as categorias viram números e a escala dos números.
O programa que usar o ONNX passa as colunas como estão na tabela, sem refazer o preparo. O `.json`
ao lado guarda as colunas, os tipos, as categorias e as métricas, como nos ONNX de imagem.

Como: o preparo é um `ColumnTransformer` do scikit-learn exportado pelo `skl2onnx`. Os modelos do
scikit-learn, do LightGBM e do XGBoost entram no mesmo pipeline (`skl2onnx` + `onnxmltools`); as
redes do PyTorch são exportadas pelo `torch.onnx` e juntadas ao grafo do preparo com
`onnx.compose.merge_models`. **Em todas as tarefas**, um teste confere que o ONNX dá a mesma
resposta que o Python em todas as linhas da validação.

Duas regras que a etapa 1 mostrou:

- **As árvores não usam a escala dos números.** O ONNX faz a conta da escala em float32 e o Python em
  float64: a diferença é pequena, mas põe uma linha do outro lado de um corte de árvore (no XGBoost,
  8 de 400 linhas com a probabilidade até 0,12 diferente). Sem a escala, a diferença cai para 1e-7.
  A escala fica para as redes e os modelos de distância (grupos, PCA), que precisam dela.
- **A conferência compara com a entrada em float32.** O Python roda o modelo com os números já
  arredondados para float32, como o ONNX recebe.

### O Preparar

O Preparar instala também `scikit-learn`, `lightgbm`, `xgboost`, `pandas`, `openpyxl`, `skl2onnx` e
`onnxmltools` (uns 150 MB). Versões testadas na etapa 1: scikit-learn 1.9.1, lightgbm 4.7.0,
xgboost 3.4.1, pandas 3.1.2, openpyxl 3.1.5, skl2onnx 1.20.0 e onnxmltools 1.16.0 (com o onnx 1.23.2
e o onnxruntime 1.32.0 que já vinham). Os pesos do Chronos (fase 2) são baixados no primeiro uso, como os
pesos base dos modelos de imagem. Quem já tem o Lerdo clica em Preparar de novo.

## Fase 1: Tabela (prever uma coluna)

### Como o usuário usa

1. **Novo projeto** → **Tabela**: o arquivo e a **coluna a prever** (a última é sugerida).
2. O Lerdo descobre se a resposta é **uma categoria** (sim/não, tipo A/B/C) ou **um número** (o
   preço, a temperatura); dá para trocar.
3. **Dados**: a tabela, o resumo e os avisos (a base comum).
4. **Avançado** e **Treino**: as opções e o modelo (ou **Automático**); as curvas por época, ou por
   rodada nas árvores, e o log.
5. **Testar**: abre outra tabela (ou usa a validação) e mostra a grade com a **previsão** e a
   **confiança** de cada linha; se a tabela tiver a resposta, marca os erros. **Salvar com as
   previsões** grava um CSV com as colunas novas.
6. **Padrões da previsão** (no Testar): a **importância de cada coluna** (quanto pesa na resposta),
   a matriz de confusão nas categorias e o gráfico previsto × real nos números.
7. **Comparar**: igual ao de hoje, com as métricas da tabela.

### Os modelos

| Modelo | Por quê |
|---|---|
| **LightGBM** (padrão) | Árvores: em tabelas costumam acertar mais que as redes e treinam em segundos na CPU |
| **XGBoost** | A outra árvore popular; às vezes ganha do LightGBM |
| **Rede neural (MLP, PyTorch)** | Usa a GPU; ganha quando a tabela é grande e tem muitas colunas |
| **Automático** | Treina os três e fica com o melhor na validação |

Ficam de fora desta versão: o TabPFN (a licença dos pesos para uso comercial precisa ser
conferida, e o download é grande) e o CatBoost.

### As métricas

- **Categoria**: o acerto, o F1 (a média por classe), a AUC (com duas classes) e a matriz de
  confusão (a `resultado_por_classe_com_a_matriz` que já existe).
- **Número**: o erro médio (MAE), a raiz do erro quadrático (RMSE) e o R² (quanto da variação o
  modelo explica).
- Na lista de projetos: "treinado há 2 dias, F1 91%" ou "R² 0,87".

### As opções do Avançado

| Opção | Padrão | O que faz |
|---|---|---|
| Separar a validação | aleatória (20%) | Aleatória, **pela coluna de data** (a validação fica com o fim, para não prever o passado com o futuro) ou **por uma coluna de grupo** (o cliente, a máquina) |
| Validação cruzada | desligada | 5 partes: o acerto fica mais confiável em tabelas pequenas, e o treino demora 5× |
| Equilibrar as classes | automático | Dá mais peso à classe rara (fraude, defeito) |
| Vazios nos números | a mediana | A mediana, a média ou zero (as árvores usam o vazio como está) |
| Categorias raras | juntar abaixo de 1% | Junta as categorias raras em "outras" |
| Taxa, rodadas, profundidade, folhas | as do LightGBM | Os parâmetros das árvores (o Treino mostra só os do modelo escolhido) |

## Fase 2: Série no tempo (prever o futuro)

### Como o usuário usa

1. **Novo projeto** → **Série no tempo**: o arquivo e a **coluna do valor**. Na aba **Dados**, a
   **coluna da data** e, se houver várias séries na mesma tabela (uma por loja, por máquina), a
   coluna que **separa as séries**. A data ilegível se acerta com o formato dela (como na Tabela).
2. O Lerdo descobre o **intervalo** (hora, dia, semana, mês) e avisa os buracos e as datas
   repetidas; dá para trocar.
3. **Dados**: a linha da série escolhida, o resumo e os avisos.
4. **Treino**: o modelo (o horizonte fica no Avançado). A validação é sempre o fim da série
   (os últimos horizontes, um de cada vez), nunca aleatória.
5. **Testar**: escolhe a série e vê o **gráfico** com o passado, a previsão e a **faixa de
   incerteza** (o Chart com a área entre duas séries): na última validação (o que o modelo previu
   sem ver) e depois do fim. Dá para prever a partir de uma tabela nova (os dados mais recentes) e
   salvar a previsão num CSV (a série, a data, a previsão e a faixa).
6. **Comparar**: os modelos lado a lado, pelo MASE do fim (a régua e o Chronos não têm rodadas).

### Os modelos

| Modelo | Por quê |
|---|---|
| **LightGBM com a janela** | A janela dos últimos valores (dividida pela média dela, para as séries de tamanhos diferentes caberem num modelo só), o passo à frente e o calendário (a hora, o dia da semana, o mês, o feriado) viram colunas. Três modelos de quantil (10%, 50% e 90%): o do meio é a previsão e os outros, a faixa |
| **Chronos-Bolt Small** (Amazon, Apache 2.0, PyTorch) | Já vem treinado em milhares de séries: prevê **sem treinar** e já dá a faixa (até 64 passos). Nem sempre ganha: numa série muito regular e sem ruído, o LightGBM e até a régua acertam mais; numa real (o ETTh1), ganhou dos dois |
| **Ingênuo sazonal** | Repete o último ciclo (a semana, o ano). Não é para usar: é a régua que os outros precisam vencer |
| **Automático** (padrão) | Mede os três no fim da série, fica com o de menor MASE e o treina de novo com a série inteira |

### O ONNX

- Todos saem com a mesma saída: `forecast` [lote, horizonte, 3] (os quantis 10%, 50% e 90%), na
  escala dos dados (a divisão pela média fica dentro do ONNX).
- **LightGBM**: as entradas `window` [lote, janela] e `calendar` [lote, horizonte, colunas do
  calendário]. Os três modelos de quantil num grafo só (um modelo para todos os passos, com o passo
  como coluna). O `.json` diz a janela, o intervalo, o horizonte, o ciclo e as colunas do
  calendário.
- **Ingênuo sazonal**: a entrada `window`; o grafo repete o último ciclo, com a faixa medida nos erros dele no passado.
- **Chronos-Bolt**: a entrada `context` [lote, 512] (o começo vazio é NaN). Exportado com a
  atenção "eager" do T5 e o `nanmean` trocado por uma soma; uns 190 MB.
- No fim, o ONNX é conferido contra o modelo na última validação e no futuro.

### As métricas

O erro médio (MAE), o erro percentual (sMAPE) e o **MASE** (quantas vezes o erro é menor que o do
ingênuo sazonal: abaixo de 1 o modelo ganhou da régua). A faixa é medida pela **cobertura** (quantos
valores reais caíram dentro dela; o certo é perto de 80%).

### As opções do Avançado

| Opção | Padrão | O que faz |
|---|---|---|
| Horizonte | 7 passos | Quantos passos à frente prever |
| Janela | 4 × o horizonte | Quantos valores do passado o modelo olha |
| Ciclo | o do intervalo (7 nos dias, 12 nos meses) | O ciclo do ingênuo sazonal e das médias |
| Vazios na série | repetir o anterior | Repetir o anterior, interpolar ou zero |
| Validações no fim | 3 | Quantas vezes o fim é usado como validação (o backtest), para o erro ficar mais confiável |
| Feriados | Brasil | Os feriados nacionais como coluna do calendário |

## Fase 3: Padrões (grupos e linhas fora do normal)

Uma tarefa só, porque as duas perguntas usam a mesma tabela sem resposta. O projeto escolhe o
**modo**: **Grupos**, **Fora do normal** ou os dois.

### Como o usuário usa

1. **Novo projeto** → **Padrões**: o arquivo e as colunas que entram (os IDs saem sozinhos).
2. **Dados**: a tabela, o resumo e os avisos.
3. **Treino**:
   - **Grupos**: o número de grupos, ou **Automático** (o Lerdo testa de 2 a 10 e fica com o que
     separa melhor, pela silhueta, mostrada num gráfico).
   - **Fora do normal**: a porcentagem esperada de linhas estranhas (o padrão é 1%).
4. **Testar**:
   - **Grupos**: o **mapa** das linhas em 2D (a dispersão do Chart, uma cor por grupo), o tamanho
     de cada grupo e **o que cada grupo tem de diferente** ("grupo 2: renda 3× a média, idade
     abaixo de 30"). Clicar num ponto mostra a linha.
   - **Fora do normal**: a grade com a **nota** de cada linha, das mais estranhas para as menos, e
     quais colunas puxaram a nota (como o Testar da anomalia de imagem, com "mais duvidosas
     primeiro").
   - Uma tabela nova recebe o grupo e a nota de cada linha, e **Salvar** grava o CSV.
5. **Comparar**: a silhueta e o tamanho dos grupos; nas linhas estranhas, a separação das notas.

### Os modelos

| Modo | Modelo | ONNX |
|---|---|---|
| Grupos | **k-means** (padrão) | `skl2onnx` |
| Grupos | **Mistura gaussiana** (os grupos podem ter formas e tamanhos diferentes; dá a chance de cada grupo) | `skl2onnx` |
| Fora do normal | **Isolation Forest** (padrão) | `skl2onnx` |
| Fora do normal | **Autoencoder (PyTorch)** (o mesmo jeito da anomalia de imagem; para tabelas grandes) | `torch.onnx` |
| Mapa 2D | **PCA** (só para o gráfico) | vai junto, para o mapa de linhas novas |

O HDBSCAN e o UMAP ficam de fora: não exportam para ONNX, e o UMAP pede bibliotecas pesadas.

Com os dois modos, as linhas estranhas saem primeiro e os grupos são achados **sem elas** (senão
1% de compras muito fora do normal vira um grupo só delas); depois, cada estranha fica no grupo
mais perto. O ONNX é um só, com o preparo dentro, e as saídas `group` (o grupo), `group_scores`
(a distância a cada centro ou a chance de cada grupo), `map` (o ponto do PCA) e `score` (a nota;
acima do `threshold` do `.json`, estranha). O `.json` guarda o que cada grupo tem de diferente e
o normal de cada coluna (a faixa de 1% a 99% dos números, a frequência das categorias), que diz o
"por quê" de cada linha estranha. No Testar, o gráfico de cima vira o mapa e o texto embaixo, os
grupos; a grade traz as estranhas primeiro.

### Sem resposta certa, como medir

- **Grupos**: a **silhueta** (de −1 a 1: perto de 1, os grupos são bem separados) e o tamanho de
  cada um (um grupo com quase tudo é um aviso).
- **Fora do normal**: se a tabela tiver uma coluna que marca as linhas estranhas de verdade (uma
  fraude conhecida), ela é usada **só para medir** (a AUC e a precisão nas mais estranhas), nunca no
  treino, como as pastas de defeito na anomalia de imagem.

### As opções do Avançado

| Opção | Padrão | O que faz |
|---|---|---|
| Número de grupos | automático (2 a 10) | Fixo ou escolhido pela silhueta |
| Escala dos números | padronizar | Padronizar, de 0 a 1, ou como estão (sem escala, a coluna de números grandes manda nos grupos) |
| Linhas estranhas esperadas | 1% | Onde fica o limiar da nota |
| Coluna só para medir | nenhuma | A coluna com as estranhas conhecidas |

## O que muda no código

### Python (`trainer/lerdo_trainer/`)

| Arquivo | Fase | O que faz |
|---|---|---|
| `tabdata.py` (novo) | base | Lê a tabela (CSV, Excel, Parquet e SQLite, com a lista das tabelas e a consulta), descobre os tipos, o resumo e os avisos (comando `inspect`), a marca dos dados; o preparo comum (`ColumnTransformer`) |
| `tabonnx.py` (novo) | base | A exportação com o preparo dentro, a junção com as redes e o teste de igualdade |
| `tabular.py` (novo) | 1 | O treino da Tabela: LightGBM, XGBoost, MLP e o Automático; a importância das colunas (a do modelo e a por permutação) |
| `forecast.py` (novo) | 2 | Os atrasos e o calendário, o LightGBM por passo, o Chronos-Bolt, o ingênuo sazonal e o backtest |
| `patterns.py` (novo) | 3 | k-means, mistura gaussiana, Isolation Forest, o autoencoder, o PCA e o "o que cada grupo tem de diferente" |
| `predict.py` | 1–3 | Rodar o ONNX numa tabela e devolver a previsão, a faixa, o grupo ou a nota de cada linha |
| `__main__.py` | 1–3 | `tabular`, `forecast` e `patterns` no `train`; o comando `inspect` |
| `tabhub.py` | 1–3 | Baixar tabelas do Hugging Face (os parquets do visualizador, juntados num só), do OpenML (o parquet, com a coluna a prever sugerida), do Kaggle (o maior arquivo de tabela do zip) e das bases conhecidas (`url:`, CSV ou zip, com `#coluna`) |

### Rust (`rust/src/`)

| Onde | O que muda |
|---|---|
| `store.rs` | `Task::Tabular`, `Task::Forecast` e `Task::Patterns`; `DataKind::Table`; o projeto ganha o arquivo (e, no SQLite, a tabela ou a consulta), os tipos das colunas e, por tarefa, a coluna a prever, as colunas da data/valor/série ou o modo dos padrões; os modelos e o padrão do treino de cada uma |
| `scan.rs` | Verificar os dados de uma tabela pelo `inspect` |
| `options.rs` | As opções das três tarefas, com o padrão e a faixa de cada uma |
| `runs.rs` | As métricas das três no histórico e no Comparar; as linhas lidas e a marca dos dados de cada treino, e o aviso quando dois treinos não viram os mesmos dados |
| `pyenv.rs` | As bibliotecas novas no Preparar |
| `datasets.rs` / `extsets.rs` | A busca de tabelas: Hugging Face (`tabular-classification`, `tabular-regression`, `time-series-forecasting`), Kaggle (já busca), **OpenML** (fonte nova, só de tabelas, sem chave) e as bases conhecidas (abaixo) |
| `mcp.rs` | `create_project` com as três tarefas, `inspect_table`, `predict_table` (a previsão, a faixa, o grupo ou a nota) e `explain` (a importância das colunas ou o que cada grupo tem) |
| `watch.rs`, `video.rs`, `gallery.rs` | Recusar as tabelas com uma mensagem clara, como já recusam o Movimento |

### Forms (pela IDE do Aylis)

| Form | Fase | O que muda |
|---|---|---|
| `novo_projeto` | 1–3 | Os três tipos; no SQLite, o combo das tabelas e o campo da consulta; os campos de cada tipo (a coluna a prever; a data, o valor e a série; as colunas e o modo) |
| `projeto` / `fradados` | 1–3 | O arquivo, as colunas com o tipo e "ignorar", e os campos da tarefa |
| `fratabela` (novo) | base | A aba Dados |
| `fratreino` | 1–3 | Os modelos de cada tarefa e os parâmetros do modelo escolhido; o horizonte (2); o número de grupos e as estranhas esperadas (3); o gráfico da silhueta (3) |
| `fratestar` | 1–3 | O modo tabela: a grade com a previsão e a confiança; o gráfico da série com a faixa; o mapa dos grupos e a grade das notas; salvar o CSV |
| `fracomparar` | 1–3 | As colunas das métricas de cada tarefa |

## Os dados de teste

**Gerados no próprio teste (sem rede)**, cada um com uma resposta conhecida:

| Fase | Tabela gerada | O teste confere |
|---|---|---|
| 1 | Categorias: a classe depende de duas colunas; números: `y = 3a − 2b + ruído` | O modelo acha a regra, a importância aponta `a` e `b`, o ONNX responde igual |
| 2 | Três séries diárias com tendência, ciclo semanal e ruído | O LightGBM e o Chronos ganham do ingênuo (MASE < 1), a faixa cobre perto de 80%, o ONNX responde igual |
| 3 | Três nuvens de pontos separadas e 1% de pontos longe delas | Acha 3 grupos sozinho, as estranhas ficam no topo da nota, o ONNX responde igual |

**Datasets de verdade, para olhar na tela** (as licenças conferidas antes de entrar nas bases
conhecidas):

| Fase | Dataset | O que prever ou achar |
|---|---|---|
| 1 | Adult (UCI, CC BY 4.0) | A renda (categoria) |
| 1 | California Housing (scikit-learn) | O preço (número) |
| 2 | ETT (ETDataset, CC BY-ND 4.0) ou Electricity Load (UCI, CC BY 4.0) | A carga das próximas horas |
| 2 | Air Passengers | O clássico de série mensal |
| 3 | Wholesale Customers (UCI, CC BY 4.0) | Os grupos de clientes |
| 3 | Credit Card Fraud (Kaggle, DbCL) | As compras estranhas (a fraude só para medir) |

## A ordem do trabalho

| Etapa | O que fica pronto | Como confere |
|---|---|---|
| 1. Base no Python (**feito**) | `tabdata.py` e `tabonnx.py`: ler (CSV, Excel, Parquet e SQLite), os tipos, o resumo, a marca dos dados, o preparo e a exportação | `pytest` com as tabelas geradas, gravadas nos quatro formatos (no SQLite, também uma consulta com JOIN e a recusa de escrever no banco) |
| 2. Preparar (**feito e conferido**: um ambiente já preparado só instala as bibliotecas novas, sem baixar o PyTorch de novo) | As bibliotecas novas no Python do Lerdo, com as versões fixas; o `env` diz se elas estão (o `tables` do `env.json`), e quem preparou antes é avisado para preparar de novo | Preparar numa pasta limpa |
| 3. Base no app (**feito e testado**; o Adult aberto e treinado no app na etapa 5) | `Task::Tabular` e `DataKind::Table`; o arquivo, a tabela ou a consulta e a coluna a prever no Novo projeto e na aba Projeto; o `inspect` na conferência (`tables.rs`); a aba Dados (`fratabela`); as opções da Tabela no Avançado. O treino ainda recusa com uma mensagem | `cargo test` (`tests/tabelas.rs`) + abrir o Adult no app |
| 4. Fase 1 no Python (**feito**) | `tabular.py` (LightGBM, XGBoost, a rede e o Automático; a separação aleatória, pela data ou por grupo; a validação cruzada; o peso da classe rara; a importância das colunas) e o `predict` da tabela (a previsão, a confiança e o CSV). O botão Treinar do app já treina a tabela | `pytest` (`test_tabular.py`): a regra, a importância e o ONNX igual |
| 5. Fase 1 no app (**feito e conferido**: o Adult, 48.842 linhas, F1 81,7% em 1 min 50 s no Automático; o California Housing, R² 0,852 em 10 s no LightGBM) | O Novo projeto, o Treino (por rodada, sem os campos das imagens), o Avançado, a aba Testar da tabela (`fratestetabela`: na validação, noutra tabela e salvar o CSV com as previsões; o peso das colunas, o previsto × real de um número e a matriz de uma categoria) e o Comparar (só as métricas que os treinos têm). Conferido pela tela com duas tabelas geradas: uma categoria rara num CSV brasileiro e um preço | Treinar o Adult e o California Housing pela tela |
| 6. Fase 2 no Python (**feito**) | `forecast.py` (o LightGBM, o Chronos-Bolt, o ingênuo e o backtest); a exportação do Chronos decidida (**conferida antes**: sai com a atenção "eager" do T5 e o `nanmean` trocado por uma soma; responde igual, com o lote variável) | `pytest`: MASE < 1, a cobertura e o ONNX igual |
| 7. Fase 2 no app (**feito e conferido**: três lojas pela tela, MASE 0,95 do LightGBM contra 1,24 da régua, em 1 min; o ETTh1, 17.420 horas, MASE 0,36 do Chronos contra 0,44 do LightGBM e 0,66 da régua, em 2 min 40 s) | A data e a série na aba Dados, as opções da Série no Avançado, o gráfico com a faixa no Testar (`fratestetabela`, no modo da série), prever outra tabela, o CSV e o Comparar pelo MASE | Treinar o ETT ou o Electricity pela tela |
| 8. Fase 3 no Python (**feito**) | `patterns.py` (os grupos, as estranhas, o PCA e as explicações) | `pytest`: 3 grupos, as estranhas no topo e o ONNX igual |
| 9. Fase 3 no app (**feito e conferido** com 3.030 clientes gerados pela tela: 3 grupos, silhueta 0,80, AUC 1,000 nas 30 fraudes conhecidas, em 20 s; falta o Wholesale e o Credit Card Fraud, na etapa 10) | O modo, o mapa dos grupos, a grade das notas e o gráfico da silhueta | O Wholesale e o Credit Card Fraud pela tela |
| 10. Datasets prontos (**feito**: o Wholesale baixado pela tela, da base conhecida, virou um projeto de Padrões e achou 2 grupos de 68% e 32%, a mesma divisão do canal real; o OpenML, o CSV direto e o Hugging Face conferidos pelo worker) | A busca e o download das tabelas (HF, OpenML, Kaggle) e as bases conhecidas | Baixar e treinar um de cada fonte, um de cada tarefa |
| 11. MCP (**feito**: um agente, só pelo MCP, leu a tabela com `inspect_table`, criou, treinou, previu e explicou um projeto de cada tarefa: a iris com 99% de acerto e a pétala pesando mais, o ETTh1 com o Chronos e MASE 0,17, e os clientes com 3 grupos e AUC 1,0 nas fraudes) | As ferramentas das três tarefas | Um agente cria, treina e testa um projeto de cada tarefa |
| 12. Fim | README, ROTEIRO, os prints de **todas** as telas e a release | **feito**: os prints novos (Dados, Datasets com tabelas, Testar da tabela, da série e dos padrões) e os refeitos, o README e o ROTEIRO com as tabelas, e a release 0.8.0 |

Os testes do treinador ficam em `trainer/tests` e rodam com o Python do ambiente de treino:
`runtime\python\runtime\python.exe -m pytest trainer\tests -q`.

Cada etapa termina com os testes passando e um commit. Os prints e a release só saem na etapa 12,
com tudo pronto.

## Depois da 0.8.0: colunas calculadas e filtros (**feito**)

Os pedidos: tirar o ano, o mês, o dia e o dia da semana de uma data para outra coluna, e tirar do
treino as linhas com ruído ou com dados errados.

- **Onde ficam**: no projeto, junto com o arquivo da tabela (`data.derived` e `data.filters`), e
  vão na `source` do job. O `tabdata.read_table` aplica os dois logo depois de ler (e do formato
  das datas): a aba Dados, o treino e o Testar na tabela do projeto veem a mesma tabela, e as
  linhas da validação continuam batendo com o Testar.
- **Colunas calculadas** (vêm no fim da tabela, com o tipo descoberto como as outras):
  - as partes de uma data: ano, trimestre, mês, semana do ano, dia, dia da semana (segunda,
    terça...), fim de semana (sim ou não) e hora. O nome é `<coluna>_ano`, `<coluna>_mes`...;
  - uma conta com as colunas: `preco / area_m2`, `[valor total] - desconto`, `log(renda)`,
    `data_fim - data_inicio` (os dias entre duas datas). Aceita `+ - * / // % **`, os parênteses e
    `abs`, `log`, `log10`, `exp`, `sqrt`, `round`, `min`, `max`; um nome com espaço vai entre
    colchetes. A conta é lida pelo `ast` do Python, sem `eval`.
- **Filtros**: cada um tira as linhas em que a coluna `=`, `≠`, `<`, `≤`, `>`, `≥` um valor,
  `contém` um texto ou `está vazia`. Um número compara como número (aceita a vírgula), uma data como
  data, o resto como texto. Uma linha sai se algum filtro a pegar. A aba Dados diz quantas linhas
  cada filtro tira (e, depois da 0.8.0, os filtros ganharam o **e**: veja abaixo).
- **Na previsão**: as colunas calculadas que o modelo usa vão no `.json` do ONNX (`derived`), e o
  `predict` as calcula numa tabela nova. O ONNX recebe a coluna calculada como uma entrada qualquer:
  o `.json` diz como calcular quem for usar o ONNX fora do Lerdo. Os filtros não valem para outra
  tabela (prever todas as linhas é o esperado).
- **Na tela**: dois botões na aba Dados, **Colunas calculadas...** e **Filtros...**, abrem um diálogo
  com a lista e o que acrescentar. Cada mudança grava o projeto e lê a tabela de novo.
- **No MCP**: o `update_project` recebe `derived` e `filters`; o `inspect_table` mostra o que os
  filtros tiraram.

## Depois da 0.8.0: juntar, repetidas, contas, texto, porquê, corte e bancos (**feito**)

A ordem da leitura (`tabdata.read_table`): ler (`read_raw`) → juntar (`apply_joins`) → o formato das
datas → as colunas calculadas → os filtros → tirar as repetidas. Tudo vale igual na aba Dados, no
treino e no Testar na tabela do projeto.

- **Juntar** (`data.joins`): `{path, table, left, right, columns}`, como o PROCV. As chaves são
  comparadas normalizadas (`7`, `"7"` e `7.0` são a mesma); uma chave repetida lá vale a primeira
  (com aviso); um nome que já existe aqui vira `coluna (tabela)`. O `.json` do ONNX guarda as junções
  (sem a senha), e o `predict` as aplica numa tabela nova que não as tenha.
- **Repetidas** (`data.dedupe`): tira as linhas iguais em todas as colunas. O `inspect` avisa as
  cópias (`duplicates`) e as linhas iguais nas entradas com respostas diferentes (`conflict`).
- **Filtros**: `with_previous` liga o filtro ao de cima com **e**; os grupos ligados entre si são
  somados com **ou** (antes, só havia o ou). Operadores novos: `not_contains` e `in` (`a; b; c`).
- **Contas**: o mesmo `ast`, agora com valores de tipo (número, data, texto, sim/não). `=` compara,
  `e`/`ou`/`não` ligam as condições, `≠ ≤ ≥ <>` também valem; funções `se`, `faixa`, `texto`,
  `numero`, `minusculas`, `maiusculas`, `inicio`, `fim`, `tamanho`, `contem`, `troca`, `vazio`;
  texto + texto junta. Um vazio numa comparação dá vazio (e o `se` também).
- **Texto livre** (tipo `text`): entra na Tabela (não nos Padrões) por um `TfidfVectorizer` (300
  palavras de 2 letras ou mais, com acento) no `ColumnTransformer`. O padrão das palavras é escrito
  por extenso (`[0-9A-Za-zÀ-ÖØ-öø-ÿ]{2,}`) e vai para o skl2onnx (`tokenexp`): o `\w` do re2 do
  onnxruntime não pega acentos, e as palavras sairiam diferentes. Um texto curto com três palavras
  ou mais (um comentário) é texto, não identificador.
- **Por quê** (Tabela): para cada linha, cada coluna é trocada pelo valor típico do treino
  (`reference` no `.json`: a mediana, a moda, o texto vazio) e a diferença na chance da classe
  prevista (ou no número) mede o peso; saem as três maiores. Num texto, a palavra que sozinha mais
  muda contra o texto vazio. Vai na coluna `por quê` da prévia e do CSV gravado.
- **Ponto de corte** (duas classes): `threshold` no `.json` = `{positive, value, best_f1, curve}`; a
  curva tem 19 cortes (0,05 a 0,95) com a precisão, a revocação, o F1 e a parte avisada na validação.
  O valor escolhido continua no próximo treino; o melhor F1 desempata pelo mais perto de 0,5. O app
  grava o valor no `.json` (`tables::set_threshold`) e o `predict` o aplica.
- **Bancos**: `.duckdb`/`.ddb` (duckdb, só leitura), `postgresql://` e `mysql://` (psycopg e PyMySQL,
  a sessão só leitura). A consulta precisa começar com `SELECT` ou `WITH`. A senha vem de
  `~/.lerdo/keys/bancos.json` (a chave `tipo://usuario@servidor:porta/banco`), posta na `source` pelo
  Rust na hora do job; o projeto e o `.json` do ONNX não a guardam. Os testes com servidor de verdade
  rodam com `LERDO_TEST_PG` e `LERDO_TEST_MYSQL`.
- **No MCP**: `update_project` recebe `joins` e `dedupe`; `inspect_table` diz as junções e as
  repetidas; `predict_table` aceita `threshold` e devolve o `por quê`.

## Depois da 0.8.1: o corte no ONNX, os pesos das classes e o aviso de dados mudados (**feito**)

- **O corte dentro do ONNX**: o ONNX de uma categoria ganha um `class_weights` (`[classes]`, float32)
  e o `label` passa a ser `ArgMax(probabilities × class_weights)`; o `label` original do modelo
  sai do grafo. Com duas classes, o ponto de corte `t` vira os pesos `1 − t` (a positiva) e `t`
  (a outra): `p ≥ t` ⇔ `p(1 − t) ≥ (1 − p)t`. O ONNX é conferido com os pesos 1 (a maior chance,
  como o Python) e depois recebe os pesos escolhidos. O Lerdo prevê com a mesma conta, em float32.
- **Mudar o corte ou os pesos**: o Testar manda o pedido (`cut`: `{"threshold": 0,3}` ou
  `{"weights": {"alto": 2}}`) no próprio `predict`, que grava o `.json` e o ONNX antes de prever
  (`tabular.apply_cut`, `tabonnx.set_class_weights`). Um ONNX antigo, sem `class_weights`, só tem
  o `.json` mudado.
- **Os pesos das classes** (três ou mais): `class_weights` no `.json` = `{labels, values, best,
  f1, best_f1, base_f1}`. Os de melhor F1 médio saem de uma busca uma classe por vez, pelos pesos
  de 0,25 a 4, três voltas (até 50 classes). Os pesos escolhidos continuam no próximo treino.
- **O aviso de dados mudados**: o `.json` do modelo guarda a marca da tabela do treino
  (`fingerprint`: as linhas, as colunas e o hash). A aba Dados (`tables::changed_since_training`), o
  `inspect_table` do MCP e o Testar na validação (`changed` no `predict` com `rows`) comparam com a
  tabela de agora. Os ajustes da aba Dados (junções, contas, filtros, repetidas) entram na marca.
- **Na aba Dados**: a tela repõe os valores das caixas ao reler a tabela, e o evento chegava como uma
  mudança (com um treino rodando, era um erro na tela; sem treino, gravava o projeto à toa). Uma
  mudança que não muda nada agora não grava nem reclama.
