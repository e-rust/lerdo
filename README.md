<p align="center">
  <img src="docs/images/icone.png" alt="Ícone do Lerdo" width="160" height="160">
</p>

# Lerdo

Treino de modelos de imagem, com o modelo pronto em **ONNX** no fim: **classificação**,
**vários rótulos**, **detecção** (retângulos), **segmentação** (contornos), **pontos-chave**,
**anomalia** (treina só com peças boas), **semelhança** (busca por imagens parecidas) e
**movimento** (o que cada pessoa faz num vídeo, pelos pontos do corpo), e de **tabela**
(um CSV, um Excel, um Parquet, um SQLite, um DuckDB ou um PostgreSQL ou MySQL): **tabela** (prever uma coluna), **série no tempo**
(os próximos dias de cada série, com a faixa) e **padrões** (os grupos e as linhas fora do
normal). Feito
com o [Aylis](../aylis); o treino usa só bibliotecas de licença livre (Apache 2.0), sem a AGPL
do Ultralytics.

A filosofia: **o padrão funciona e está à vista**. Cada opção avançada mostra o padrão ao lado
do nome e tem uma dica do que faz; dá para mudar qualquer uma na tela ou pelo MCP (um agente
cria, configura, treina e testa os projetos como na tela).

## Telas

**1. Início**: os projetos e o ambiente (a placa e o PyTorch).

![Início: a lista de projetos e o ambiente](docs/images/inicio.webp)

**2. Datasets prontos**: bases de imagens já anotadas no Hugging Face, no Roboflow, no Kaggle e em
bases conhecidas, com a licença, se pode ser usada num produto comercial e uma prévia das imagens;
nas tarefas de tabela, as tabelas do Hugging Face, do OpenML, do Kaggle e as bases conhecidas
(Adult, California Housing, ETTh1, Wholesale Customers, Credit Card Fraud).
**Baixar e criar projeto** traz a base e monta o projeto; as chaves do Roboflow, do Kaggle e o token
do Hugging Face ficam em **Chaves de acesso**.

![Datasets prontos: a busca, a licença e a prévia das imagens](docs/images/datasets.webp)

![Datasets prontos com a tarefa Tabela: as bases conhecidas e as do Hugging Face](docs/images/datasets-tabelas.webp)

**3. Projeto**: o nome, onde estão as imagens e os labels, e onde o `.onnx` é salvo.

Ajuda dos campos: o **?** no alto da barra lateral (ou o **F1**) liga o modo de ajuda. O cursor
ganha um "?", o campo sob o mouse fica destacado e o clique nele abre um cartão com o que o campo
é e o que muda ao subir ou baixar o valor (ou ao ligar e desligar); nas opções do Avançado, também
o padrão e a faixa. O clique não mexe no campo, e Esc sai do modo.

![Projeto: os dados do projeto e as pastas](docs/images/projeto.webp)

As abas seguem a ordem do trabalho, e só aparecem as que servem ao tipo do projeto: a Anotar só
onde há caixas, contornos ou pontos, e o Movimento troca a Galeria, a Anotar, as Cópias e o Testar
pela Trechos.

**Dados** (nas tarefas de tabela, no lugar da Galeria, da Anotar e das Cópias): a coluna a
prever, cada coluna com o tipo descoberto (número, categoria, data, texto, identificador), os
vazios, os valores diferentes e o gráfico, os avisos (a coluna que entrega a resposta, a classe
rara) e as primeiras linhas. Uma data num formato que não se adivinha (`20240315`, `15-mar-24`)
ganha o formato escrito na coluna (`aaaammdd`, `dd-mmm-aa`).

![Dados: as colunas, o tipo de cada uma e o gráfico da coluna](docs/images/dados.webp)

**Colunas calculadas**: colunas novas feitas das outras, no fim da tabela. As partes de uma data
(ano, trimestre, mês, semana do ano, dia, dia da semana, fim de semana, hora) viram
`quando_ano`, `quando_dia_semana`...; uma conta usa os nomes das colunas (`preco / area_m2`,
`log(renda)`, `[valor total] - desconto`, e `fim - inicio` dá os dias entre duas datas). A conta
também decide e junta texto: `se(idade < 18, "menor", "adulto")`, `faixa(renda, 2000, 5000)`
("menos de 2000", "2000 a 5000", "5000 ou mais"), `se(cidade = "Recife" e plano = "premium", 1, 0)`,
`minusculas(nome)`, `inicio(cep, 2)`, `contem(obs, "urgente")`, `tamanho(obs)`, `cidade + "/" + uf`
(também `texto`, `numero`, `maiusculas`, `fim`, `troca` e `vazio`). Elas entram
no treino como as outras, e o Testar numa tabela nova as calcula sozinho. Uma conta que usa a
coluna a prever ganha um aviso (ela entregaria a resposta).

![Dados: as colunas calculadas da data](docs/images/dados-calculadas.webp)

**Filtros**: tiram do treino as linhas com ruído ou com dados errados. Cada filtro tira as linhas
em que a coluna é `=`, `≠`, `<`, `≤`, `>`, `≥` um valor, `contém` ou `não contém` um texto, `é um de`
uma lista (`a; b; c`) ou `está vazia`; um número compara como número, uma data como data. Uma linha
sai se algum filtro a pegar (um **ou** o outro); marcado **e o de cima**, o filtro só tira as linhas
que o de cima também pega (`loja = teste` **e** `valor < 0`). A lista diz quantas linhas cada um tira. Os
filtros valem no treino e no Testar na tabela do projeto; numa tabela nova, todas as linhas
recebem a previsão.

![Dados: os filtros e quantas linhas cada um tira](docs/images/dados-filtros.webp)

**Juntar tabelas**: traz colunas de outra tabela (um arquivo ou um banco) pela chave, como o PROCV
do Excel: cada linha ganha as colunas da linha de lá com a mesma chave (`cliente` = `codigo`); sem
par, ficam vazias, e uma chave repetida lá vale a primeira. A lista diz quantas linhas acharam par.
A junção vale no treino e no Testar numa tabela nova, e vem antes das colunas calculadas e dos
filtros (eles podem usar as colunas trazidas).

**Tirar as linhas repetidas**: a aba Dados avisa quando há linhas iguais em todas as colunas (uma
cópia cai no treino e outra na validação, e o acerto sai melhor do que é) e quando linhas iguais nas
colunas de entrada têm respostas diferentes; a caixa tira as cópias.

**Texto livre**: uma coluna de frases (um comentário, uma descrição) entra no treino pelas palavras
(as mais comuns, pesadas pelo TF-IDF), por dentro do ONNX: passe o texto como está.

**Bancos**: além do SQLite, um arquivo DuckDB (`.duckdb`) ou o endereço de um PostgreSQL ou MySQL
(`postgresql://usuario@servidor:5432/banco`, `mysql://usuario@servidor:3306/banco`), com a tabela ou
uma consulta (`SELECT ...`, só leitura). A senha vai na linha **Senha do banco** da aba Dados e fica só
neste computador, com as chaves do Lerdo (`~/.lerdo/keys/bancos.json`); o projeto guarda só o
endereço. Numa máquina que já tinha o Ambiente pronto, o **Preparar de novo** instala as bibliotecas
dos bancos.

![Dados: juntar as colunas de outra tabela, os filtros e as repetidas](docs/images/dados-juntar.webp)

**4. Galeria**: as imagens do projeto, com as caixas da anotação.

![Galeria: as imagens do projeto com as caixas](docs/images/galeria.webp)

**5. Anotar**: as caixas (ou os contornos e os pontos) desenhadas no próprio Lerdo, com as
classes, o desfazer e as sugestões de um modelo.

![Anotar: as caixas e as classes da imagem](docs/images/anotar.webp)

**Trechos** (no Movimento): cada vídeo da pasta, com o começo, o fim e a classe de cada movimento.

![Trechos: o vídeo e os trechos marcados](docs/images/trechos.webp)

**6. Cópias**: as receitas de filtros que geram cópias das imagens de treino, com a prévia.

![Cópias: as receitas de filtros e a prévia](docs/images/copias.webp)

**7. Avançado**: as opções do treino que valem para a tarefa, por grupo, cada uma com o padrão
no nome; o modo de ajuda (o **?** da barra lateral) diz o que cada uma faz, o que muda ao subir ou
baixar, o padrão e a faixa. Fica antes do Treino: as opções são escolhidas antes de treinar.

A opção fora do padrão fica com o nome em destaque e um ↺ ao lado, que a volta ao padrão;
**Restaurar os padrões** volta todas.

![Avançado: as opções com o padrão e uma marcada fora dele](docs/images/avancado.webp)

**8. Treino**: o modelo e os parâmetros, as métricas por época, o log e a velocidade do ONNX.
Como no Avançado, o campo fora do padrão da tarefa fica marcado, com o ↺ para voltar só ele, e
**Restaurar os padrões** volta todos.

![Treino: os parâmetros, com as épocas fora do padrão, as métricas por época e o log](docs/images/treino.webp)

**9. Testar**: o ONNX rodando nas imagens, com a confiança de cada caixa e o tempo de cada uma.

![Testar: o ONNX nas imagens, com a confiança e o tempo](docs/images/testar.webp)

Na anomalia, cada imagem vem com a nota e o mapa de onde ela foge das peças boas; com **Mais
duvidosas primeiro**, as que o modelo mais hesita vêm no começo.

![Testar na anomalia: o mapa de calor e a dúvida](docs/images/testar-anomalia.webp)

Numa **tabela**, o Testar roda o ONNX nas linhas da validação (ou noutra tabela com as mesmas
colunas): a previsão de cada linha com a confiança, o acerto ou o erro, a matriz de confusão (ou o
previsto × real) e quanto cada coluna pesa. **Salvar com as previsões...** grava o CSV.

![Testar numa tabela: a previsão de cada linha e o peso das colunas](docs/images/testar-tabela.webp)

A coluna **por quê** diz as três colunas que mais puxaram aquela previsão, com quanto cada uma
mudou a chance da classe prevista (ou o número): `renda = 1.200 (+18%)`, `plano = básico (+9%)`;
num texto livre, a palavra que mais pesou: `comentario: "quebrado" (+70%)`. A conta troca a coluna
pelo valor típico do treino (a mediana, a categoria mais comum, o texto vazio) e mede a diferença.

Numa categoria de **duas classes**, o **ponto de corte** diz a partir de que chance o modelo
responde a classe rara (a "positiva"): abaixo de 0,5, avisa mais e erra mais para o lado do aviso
(acha mais fraudes, com mais alarmes falsos); acima, avisa menos. A linha diz, na validação, quanto
ele avisa, quantos dos avisados eram (a precisão) e quantos dos que eram ele acha (a revocação).
**O de melhor F1** escolhe o corte do melhor equilíbrio. O corte fica no `.json` e dentro do
próprio ONNX (o `label` já sai com ele), continua no próximo treino e vale no Testar, no Salvar e no
MCP.

Com **três classes ou mais**, a mesma linha mostra o **peso das classes** (`alto = 2,8; baixo = 0,5;
médio = 1`): a resposta é a classe de maior chance × peso, e um peso maior faz o modelo responder
mais aquela classe (acha mais casos dela, com mais alarmes falsos). **O de melhor F1** escolhe os
pesos do melhor F1 médio na validação. Os pesos também vão para o `.json` e para dentro do ONNX.

Quando a tabela muda depois do treino (linhas novas, outro conteúdo, outros ajustes da aba Dados),
a aba Dados e o Testar na validação avisam: o modelo não viu os dados de agora, e as linhas da
validação podem não ser mais as mesmas.

![Testar: o porquê de cada previsão e o ponto de corte](docs/images/testar-porque.webp)

Na **série no tempo**, o gráfico mostra o fim de cada série, a última validação e o futuro com a
faixa (de 10% a 90%), e o erro comparado com repetir a última estação (o MASE).

![Testar numa série: o real, a previsão e a faixa](docs/images/testar-serie.webp)

Nos **padrões**, cada linha ganha o grupo e a nota (quanto foge do normal), as estranhas primeiro,
com o **por quê** (a coluna que puxou a nota); ao lado, o mapa das linhas e o que cada grupo tem de
diferente.

![Testar nos padrões: os grupos, as estranhas e o mapa](docs/images/testar-padroes.webp)

**10. Comparar**: os treinos lado a lado (com os ms por imagem), para acertar os parâmetros.

![Comparar: os treinos lado a lado](docs/images/comparar.webp)

**11. Câmera**: o teste do modelo num vídeo gravado ou numa câmera (RTSP), com os alertas da regra
para uma pessoa revisar (Confirmar ou Descartar).

**12. Ambiente**: a placa, o Python portátil e o servidor MCP.

![Ambiente: a placa, o Python e o servidor MCP](docs/images/ambiente.webp)

## Como usar

1. **Ambiente** (uma vez): escolha a placa (AMD, NVIDIA ou só CPU) e clique em **Preparar**. O
   Lerdo baixa um Python portátil, o PyTorch da placa, o timm e o RF-DETR para a pasta `python`
   ao lado do executável (alguns GB): o Python em `python\runtime`, e ao lado o worker, os pesos
   baixados e o `env.json`. Nada é instalado no sistema. Se a pasta do executável não aceita
   gravar (em `Arquivos de Programas`), o ambiente fica em `%USERPROFILE%\.lerdo\python-env`;
   `LERDO_PYTHON` escolhe outra pasta.
2. **Novo projeto**: dê um nome e escolha o tipo.
   - **Classificação**: a pasta base com uma subpasta por categoria (`base\gato\*.jpg`,
     `base\cachorro\*.jpg`). Se houver `train\` e `val\` (ou `valid\`) dentro, essa divisão é
     usada; senão, 20% de cada categoria vão para a validação.
   - **Vários rótulos**: a pasta das imagens e um CSV `arquivo,rotulos`, com os rótulos de cada
     imagem separados por `;` ou `|` (uma imagem pode ter nenhum, um ou vários).
   - **Detecção**: a pasta das imagens e os retângulos, em **YOLO** (um `.txt` por imagem,
     `classe cx cy w h` de 0 a 1, com `classes.txt`, `obj.names` ou `data.yaml` para os nomes)
     ou em **COCO** (um `.json`). Sem anotações ainda, escolha **Anotar no Lerdo**: basta a
     pasta das imagens, e o projeto abre na aba Anotar.
   - **Segmentação**: como a detecção, com os contornos: YOLO-seg (`classe x1 y1 x2 y2 ...`) ou
     COCO com `segmentation` (polígonos ou RLE).
   - **Pontos-chave**: YOLO-pose (`kpt_shape`, `skeleton` e `flip_idx` no `data.yaml`) ou COCO
     com `keypoints` e o `skeleton` da categoria. Um ponto fora da imagem vira invisível; no
     espelho, os pontos da esquerda e da direita trocam (pelo `flip_idx` ou pelos nomes).
   - **Anomalia**: a pasta base com as peças boas numa subpasta `boa` (ou `normal`, `ok`,
     `good`). Outras subpastas, com defeitos, são opcionais: servem só para medir o acerto e
     escolher o limiar. O modelo (PatchCore) aprende só com as boas, numa passada.
   - **Semelhança**: a pasta base com uma subpasta por item (um produto, uma peça, uma pessoa).
     O modelo aprende um vetor por imagem (ArcFace ou CosFace) e, no fim, grava o índice de
     todas as imagens ao lado do ONNX: o teste mostra as mais parecidas e o voto delas.
   - **Movimento**: a pasta dos vídeos (mp4, mkv, mov, avi, webm; as subpastas também). Não
     há anotação pronta: a aba **Trechos** (no lugar da Galeria e da Anotar) toca cada vídeo e
     marca o começo e o fim de cada movimento com a classe (andar, pular, pegar...). O tempo
     fora dos trechos de um vídeo revisto é a classe `nada`; **Vídeo sem movimento** marca um
     vídeo inteiro assim. Um trecho marcado como **referência** serve para comparar sem treino
     (DTW). Os trechos ficam no `trechos.json` da pasta do projeto.
     - Os pontos do corpo de cada pessoa vêm do **ViTPose** (os 17 pontos do COCO, Apache 2.0;
       as pessoas achadas pelo RT-DETR, Apache 2.0) ou de um projeto de pontos-chave treinado no
       Lerdo (o combo na aba Trechos). Cada pessoa é seguida entre os quadros e a janela dos
       últimos segundos (os pontos, a caixa e a velocidade) vira a entrada de uma rede temporal
       pequena (TCN), que sai em ONNX. Os pontos de cada vídeo ficam em cache.
     - Opcional: o **modelo de clipe** (MobileNetV4 sobre o recorte da pessoa em 8 quadros) só
       confirma o que a rede dos pontos achou. É mais pesado e vai num segundo ONNX ao lado.
     - Os primeiros pesos (ViTPose e RT-DETR, cerca de 450 MB) vêm do Hugging Face no primeiro
       treino.
   - **Tabela**, **Série no tempo** e **Padrões**: o arquivo da tabela (`.csv`, `.xlsx`,
     `.parquet`, SQLite ou DuckDB) ou o endereço de um PostgreSQL ou MySQL, com a tabela ou uma
     consulta `SELECT ... JOIN ...` (o banco é aberto só para leitura) e a coluna a prever (nos padrões, a coluna **só para medir**: as linhas
     estranhas já conhecidas, que ficam fora do treino). O **Preparar** do Ambiente instala as
     bibliotecas das tabelas (scikit-learn, LightGBM, XGBoost, skl2onnx, DuckDB, psycopg, PyMySQL; o Chronos-Bolt para as
     séries baixa os pesos no primeiro treino).
     - **Tabela**: categoria ou número, pelo LightGBM, o XGBoost ou uma rede pequena; o **Automático** treina os candidatos e fica com o melhor na validação.
     - **Série no tempo**: a data, o valor e, se houver várias, a coluna da série (uma loja, um
       produto). Prevê o horizonte escolhido com a faixa de 10% a 90% (o LightGBM de quantis, o
       Chronos-Bolt ou o ingênuo sazonal), validando nas últimas janelas de cada série.
     - **Padrões**: os grupos (k-means ou mistura gaussiana, o número escolhido pela silhueta) e
       as linhas estranhas (Isolation Forest ou um autoencoder), com o mapa (PCA). As estranhas
       saem antes de achar os grupos, para não virarem um grupo só delas.
   **Datasets prontos** (na barra lateral): procura bases de imagens já anotadas para começar
   um modelo, no Hugging Face (a API pública, sem conta; os mais baixados primeiro), numa lista
   de bases conhecidas (Open Images, COCO, Oxford-IIIT Pet, VisA, MVTec AD, ImageNet, Pascal VOC,
   CIFAR) e, com a chave de cada um, no **Roboflow Universe** e no **Kaggle**. Filtre pela tarefa e pelo texto (em inglês acha mais).
   Nas tarefas **Tabela**, **Série no tempo** e **Padrões**, a busca traz tabelas: as do Hugging Face, as do
   **OpenML** (sem conta, pelo nome do dataset, como `adult` ou `wholesale customers`), as do Kaggle e as
   bases conhecidas (Adult, California Housing, ETTh1, Wholesale Customers, Credit Card Fraud). A tabela
   vem inteira, num arquivo só, e o projeto já sai com a coluna a prever que a fonte sugere. Cada base mostra a licença e
   um selo de uso comercial:
   - **sim** (MIT, Apache, CC BY, CC0...): pode usar num produto, dando o crédito onde a licença
     pede;
   - **com condições** (CC BY-SA, ODbL, OpenRAIL, GPL...): pode, seguindo as condições (por
     exemplo, uma base derivada sai com a mesma licença);
   - **não** (CC BY-NC e as de pesquisa): só para testar ou estudar;
   - **confira** (sem licença declarada, ou "other"): leia a página; sem licença, o padrão é não
     poder usar.

   **Só os que permitem uso comercial** deixa só os dois primeiros. A licença é a que o autor
   declarou; imagens coletadas da internet podem ter direitos próprios. **Abrir a página do
   dataset** abre a página dele no navegador.

   **Chaves de acesso** grava, só neste computador, o token do Hugging Face (libera os datasets
   com aceite de termos que a sua conta aceitou; ele fica no `token` do `HF_HOME`, o mesmo do
   `hf auth login`), a chave da API do Roboflow e a entrada do Kaggle (o `usuario:chave` do
   `kaggle.json`, o arquivo colado inteiro ou o token `KGAT_...`). Os campos abrem vazios (a
   chave gravada não aparece); um campo em branco fica como está e `-` tira a chave. Também valem
   as variáveis `HF_TOKEN`, `ROBOFLOW_API_KEY`, `KAGGLE_USERNAME`/`KAGGLE_KEY` e o
   `~/.kaggle/kaggle.json`.

   **Baixar e criar projeto** (o Hugging Face, o Roboflow e o Kaggle) confere o dataset e mostra o
   que vem: a tarefa, as classes, quantas imagens e o tamanho. Escolha **Imagens no máximo**
   (0: o dataset inteiro; um dataset grande começa com 1000) e **Baixar e criar**: o Lerdo baixa
   só o que precisa, converte e cria o projeto, que abre pronto para treinar.
   - Formatos: o parquet do Hugging Face (classificação, vários rótulos, detecção, segmentação
     e pontos-chave), anotações
     COCO, anotações YOLO e uma pasta por classe. A classificação vira uma pasta por classe, a
     detecção vira YOLO (`images/`, `labels/` e `classes.txt`), a segmentação YOLO-seg (o maior
     pedaço de cada máscara em polígono), os pontos-chave YOLO-pose (com o `data.yaml`) e o COCO
     fica COCO.
   - Com um limite, a amostra é equilibrada entre as classes e o parquet é lido aos pedaços
     direto do servidor (sem baixar o arquivo inteiro). O parquet vem em grupos de linhas: uma
     amostra pequena baixa pelo menos um grupo, e o tamanho mostrado é uma estimativa.
   - Os arquivos ficam em `%USERPROFILE%\.lerdo\datasets\<autor>__<nome>`, com a página e a
     licença no `FONTE.txt`. **Parar** interrompe o download.
   - Imagens cujo tamanho real não é o que o dataset declara ficam de fora (as caixas não
     bateriam), e o aviso do fim diz quantas.
   - No **Roboflow**, a versão do projeto é exportada (YOLOv8; uma pasta por classe na
     classificação) e baixada num zip; no **Kaggle**, o zip do dataset inteiro. O zip é
     extraído, o formato (COCO, YOLO ou uma pasta por classe) é reconhecido e convertido como os
     do Hugging Face, e o zip e a extração são apagados no fim. O limite de imagens vale para o
     que entra no projeto: o zip vem inteiro. Um dataset do Kaggle sem imagens num desses
     formatos (só um CSV, por exemplo) é recusado com a lista dos tipos de arquivo que tinha.
   - Os datasets que pedem aceite dos termos no Hugging Face baixam depois de aceitar na página
     e gravar o token. As bases conhecidas se baixam pela página delas.
3. **Projeto** (aba): o nome, onde estão as imagens, os labels e os nomes das classes, e a pasta
   onde o `.onnx` é salvo (vazio: a pasta `onnx` do projeto), com **Escolher...** e o botão que
   abre cada pasta no Explorer. **Salvar** grava (com outras pastas, os dados são conferidos de
   novo); embaixo ficam o resumo dos dados e os botões **Verificar os dados** e **Excluir
   projeto** (a pasta do projeto vai para a Lixeira).
4. **Galeria** (aba): as imagens do projeto, 48 por página, filtradas por categoria, com as
   caixas desenhadas na detecção; clicar numa mostra a imagem grande ao lado.
   **Rotular** (nos projetos com uma pasta por categoria e nos vários rótulos): escolha as imagens e a categoria de
   destino (ou **Nova categoria...**) para mover os arquivos entre as pastas, ou troque os
   rótulos do CSV; Enter aplica e Esc volta. A conferência dos dados e a galeria releem ao sair.
   **Importar vídeos...** tira imagens de vídeos (mp4, mkv, mov, avi, webm...): escolha os
   arquivos e, no cartão, **um quadro a cada** quantos segundos, o **lado maior** das imagens
   (a imagem diminui inteira, sem cortar nem esticar; 0 é o tamanho do vídeo) e, nas tarefas com
   uma pasta por categoria, a **categoria** (uma que existe ou uma nova). Nas outras, os quadros
   vão para a pasta das imagens, para anotar. Cada quadro é gravado como
   `<vídeo>__<segundos>s.jpg`, o andamento aparece no alto da galeria e **Parar** guarda o que já
   saiu. Com `train\` e `val\` separados à mão, os quadros entram no `train\`. O vídeo gravado
   em pé pelo celular sai em pé (a rotação gravada no arquivo). Num projeto COCO, um quadro entra
   no `.json` quando é anotado.
   No treino, os quadros de um mesmo vídeo ficam juntos: o vídeo inteiro vai para o treino ou
   para a validação (quadros vizinhos são quase iguais, e a validação mediria memória). Com um
   vídeo só, a validação fica com o trecho final dele, com um quadro de folga. Sem quadros de
   vídeo, a divisão é a de sempre. Em Avançado, **Separar a validação por** troca o grupo: o
   vídeo (o padrão), a subpasta ou o começo do nome do arquivo (`<grupo>_...`, como a pessoa, o
   lote ou a câmera). Um grupo inteiro vai para o treino ou para a validação.
   **Anotar** (aba, na detecção, na segmentação e nos pontos-chave): os retângulos, os contornos
   e os pontos de cada imagem, feitos no próprio Lerdo.
   - Crie as classes ao lado (o nome e **Adicionar**; **Renomear** troca o nome sem mexer nas
     caixas, que guardam o número da classe).
   - Arraste na imagem para desenhar uma caixa da classe escolhida. Clique numa caixa para
     selecioná-la: arraste o miolo para mover, as bordas e os cantos para mudar o tamanho, e
     clique noutra classe (ou tecle 1 a 9) para trocar a dela. **Delete** apaga.
   - A roda do mouse amplia, o botão direito arrastando move a imagem ampliada, e dois cliques
     voltam à imagem inteira.
   - **Anterior**, **Próxima** (A/D ou as setas) e **Próxima não anotada** (N) andam pelas
     imagens; **Sem objetos** (E) marca a imagem como vista e vazia.
   - **Ctrl+Z** desfaz e **Ctrl+Y** (ou Ctrl+Shift+Z) refaz, imagem por imagem.
   - **Contornos** (segmentação): clique ponto a ponto; clicar no primeiro ponto, dois cliques
     ou Enter fecham, Backspace tira o último e Esc cancela. Os vértices de um contorno pronto
     se arrastam.
   - **Pontos-chave**: defina os pontos ao lado (o nome e +, na ordem) e o esqueleto; marque
     cada ponto com um clique (arraste para mudar), **V** troca entre visível e escondido e
     **X** tira o ponto que não aparece.
   - **Varinha** (W, na detecção e na segmentação): a anotação assistida pelo SAM (Segment
     Anything, Apache 2.0). Clique no objeto (de novo para incluir uma parte, Shift+clique para
     tirar, ou arraste uma caixa em volta) e o contorno sai sozinho; Enter aceita (na detecção,
     a caixa em volta dele) e Esc limpa. O modelo (Avançado, grupo Anotação: SAM base,
     SlimSAM, mais leve, SAM large ou o **SAM 2.1** tiny, small, base+ e large, Apache 2.0) vem
     do Hugging Face na primeira vez (cerca de 375 MB o SAM base, 40 MB o SlimSAM, 150 MB o
     SAM 2.1 tiny) e fica aberto enquanto a varinha estiver ligada.
   - **Duvidosas** (o botão "?", depois de um treino): o modelo olha até 300 imagens não vistas
     e a **Próxima não anotada** passa a seguir da mais duvidosa para a menos (as caixas com a
     confiança perto de 50%): é o aprendizado ativo, que ensina mais por imagem anotada.
   - Cada mudança grava na hora o `.txt` do YOLO (na pasta dos labels; num projeto **Anotar no
     Lerdo**, na pasta do projeto) ou, num projeto COCO, o próprio `.json`. Uma imagem sem `.txt` ainda não foi vista: com **Só as
     imagens anotadas entram no treino** (aba Projeto; ligado nos projetos Anotar no Lerdo),
     ela fica fora do treino em vez de contar como "sem objetos".
   - Em Avançado, grupo Anotação: o menor tamanho de uma caixa nova (um clique sem querer não
     vira caixa) e se **Sem objetos** já leva à próxima não anotada.
   - **Sugerir** (S) pede caixas a um modelo para esta imagem e para as próximas não anotadas.
     Elas aparecem tracejadas, com a confiança; nada é gravado sem aceitar. Clique numa para
     aceitá-la, ou **Aceitar todas** (Enter); **Descartar** some com elas.
     - De onde vêm (Avançado, grupo Sugestões na anotação): o **modelo do projeto**, depois do
       primeiro treino; ou, sem treino, o **OWLv2** ou o **Grounding DINO**, que acham objetos
       pelo texto em inglês de cada classe (o campo abaixo das classes; vazio usa o nome).
     - Também pelo texto: o **SAM 3** (caixas e, na segmentação, os contornos; os pesos pedem o
       aceite dos termos da Meta no Hugging Face e o token em Chaves de acesso) e o **Qwen3-VL
       2B** (um modelo de visão e linguagem, Apache 2.0, cerca de 4 GB; mais lento, uns 13 s por
       imagem na GPU, mas entende pedidos mais longos).
     - Nos pontos-chave: o **ViTPose** (os 17 pontos do corpo do COCO, para um projeto com 17
       pontos) e o **MediaPipe** (o rosto, 478 pontos, e a mão, 21 pontos, Apache 2.0; instalado
       na primeira vez numa pasta à parte, `extras\mediapipe`). Na segmentação, o SAM 3.
     - O padrão (Automático) é o modelo do projeto se já houver um treino, senão o OWLv2 (na
       segmentação, o SAM 3; nos pontos-chave, o ViTPose).
     - Os modelos por texto rodam no computador e baixam os pesos na primeira vez (cerca de
       600 MB o OWLv2 e o Grounding DINO). Com um treino rodando, eles vão para a CPU.
   - **Medir** (ao lado da pergunta em inglês) pede sugestões nas imagens já anotadas e compara
     com as suas caixas: quantas sugestões estão certas, quantas caixas foram achadas, qual
     confiança mínima acerta mais e se a fonte troca as classes. Serve para escolher a fonte, a
     confiança e a pergunta pelo número. O modelo do projeto já viu as imagens do treino, então
     o número dele sai otimista.
5. **Cópias** (aba): uma lista de receitas de filtros. Cada linha gera uma cópia a mais de cada
   imagem de treino, com os efeitos da linha somados: recortar (sobra de X% a Y% de cada lado,
   de um lugar sorteado ou fixo; na detecção, sempre com as caixas inteiras), girar (o quadro cresce para a imagem
   caber inteira, sem cortar, e os cantos levam a cor escolhida), espelhar, brilho, contraste,
   saturação, matiz, gama, preto e branco, desfoque, nitidez, ruído, compressão JPEG e
   tamanho (a imagem menor dentro do quadro, com cinza em volta). Na
   detecção as caixas acompanham o giro e o espelho. A prévia ao lado mostra uma imagem real
   do projeto passada por cada linha, pelo mesmo código do treino (`augment.py`); "Outra
   imagem" sorteia outra. A validação fica com as imagens como são. Um projeto novo já vem com
   cópias prontas: o espelho horizontal e, na classificação, também uma mais clara e uma mais
   escura (brilho, contraste e saturação em +20% e -20%), ou, na detecção, uma menor (60 a 100% do
   tamanho). Mude ou remova as que não servirem (com
   textos e documentos, remova o espelho); cada cópia a mais deixa a época mais longa.
6. **Avançado** (aba): as opções que valem para a tarefa, cada uma com o padrão ao lado do nome
   e o cartão do modo de ajuda (o que faz e o que muda ao subir ou baixar). A mudança grava na hora e vale no próximo treino;
   **Restaurar os padrões** volta tudo. As opções:

   | Grupo | Opções | Tarefas |
   |---|---|---|
   | Regularização | média dos pesos (EMA), Mixup, CutMix, suavização do rótulo, decaimento dos pesos | classificação, vários rótulos |
   | Ajuste fino | épocas só com a última camada, taxa menor nas camadas de baixo, aquecimento | classificação, vários rótulos |
   | Categorias desbalanceadas | automático, pesar a perda ou sortear equilibrado | classificação, vários rótulos |
   | Destilação | um treino anterior do projeto como professor, o peso e a temperatura | classificação, vários rótulos |
   | Pseudo-rótulos | uma pasta de imagens sem rótulo: as de confiança alta entram no treino | classificação, vários rótulos |
   | Vários rótulos | afinar o limiar de cada rótulo na validação, ou um limiar só | vários rótulos |
   | Anomalia | tamanho do banco de memória, camadas, vizinhos, percentil do limiar, suavização do mapa | anomalia |
   | Semelhança | tamanho do vetor, perda (ArcFace/CosFace), margem e escala | semelhança |
   | Resultado e ONNX | calibrar a confiança (temperatura), teste com espelho (TTA), precisão do ONNX (FP32, FP16 ou INT8) | classificação, vários rótulos |
   | Teste em ladrilhos | testar em pedaços da imagem (objetos pequenos em fotos grandes), o tamanho e a sobreposição | detecção, segmentação, pontos-chave |
   | Validação | separar a validação por vídeo, subpasta ou começo do nome (o grupo inteiro de um lado só) | todas menos a semelhança |
   | Anotação | o menor tamanho de uma caixa nova, ir para a próxima depois de "sem objetos"; o modelo da varinha (SAM base, SlimSAM, SAM large ou SAM 2.1) | detecção (a varinha também na segmentação) |
   | Sugestões na anotação | de onde vêm as sugestões (automático, o modelo do projeto, OWLv2, Grounding DINO, SAM 3, Qwen3-VL, ViTPose, MediaPipe rosto ou mão), a confiança mínima, quantas imagens adiantar, o máximo por imagem e quantas imagens o Medir usa | detecção, segmentação, pontos-chave |
   | Movimento | a fonte dos pontos do corpo, quadros por segundo, o tamanho da janela e o passo, o espelho, o modelo de clipe e as épocas dele, a confiança do alerta e a distância máxima à referência (DTW) | movimento |

   Com FP16 ou INT8, o ONNX menor é conferido contra o de 32 bits (a concordância vai no `.json`)
   e o de 32 bits fica na pasta do treino (`model_fp32.onnx`). A velocidade do INT8 depende do processador:
   o tempo medido no fim do treino diz se valeu.
7. **Treino** (aba): escolha o modelo e as épocas. Em **Desempenho**, o automático (o padrão)
   escolhe o lote, os processos e onde as imagens ficam conforme a máquina; o manual deixa
   escolher, e também a precisão dos cálculos (16 ou 32 bits) e, na detecção, quantos lotes somar
   antes de cada ajuste e se economiza memória da GPU. Dá para mudar ainda o tamanho da imagem no
   modelo, parar quando não há melhora e validar só a cada tantas épocas. O gráfico mostra a perda e a
   acurácia (ou o mAP) por época; o botão Parar interrompe, e o Retomar, no lugar dele,
   segue da última época gravada (mesmo depois de fechar o app). No fim, o ONNX pronto roda em até
   20 imagens da validação e o tempo médio por imagem (na CPU, pelo ONNX Runtime) vira uma
   métrica do treino: aparece no resumo e na coluna **ms/imagem** da aba Comparar. O log
   termina com o resultado por classe: a precisão, o recall e o F1 (ou o AP) de cada uma e, na
   classificação, a matriz de confusão (gravado também em `per_class.json`, na pasta do treino).
8. **Testar** (aba): roda o ONNX gerado (pelo ONNX Runtime, como um programa de fora rodaria)
   em imagens escolhidas, numa pasta inteira (**Testar uma pasta...**) ou em 24 sorteadas do
   projeto, e mostra se acertou. Conforme a tarefa: a categoria; os rótulos; as caixas com a
   confiança (a "Confiança mínima" filtra), com o contorno pintado na segmentação e os pontos
   ligados pelo esqueleto nos pontos-chave; a nota e o mapa de calor na anomalia; as imagens
   mais parecidas na semelhança. Cada imagem traz a **dúvida** do modelo (de 0 a 100%): com
   **Mais duvidosas primeiro**, as que mais ensinam se rotuladas vêm no começo (aprendizado
   ativo). Cada imagem mostra o tempo dela (o caminho inteiro e só o modelo) e o fim, a média.
   Com **Testar também as cópias**, cada imagem é testada também em cada receita da aba Cópias,
   para ver se o modelo aguenta as variações.
   **A cadeia** (detecção, segmentação e pontos-chave): em **Depois, cada caixa vai para**,
   escolha um projeto treinado de classificação, vários rótulos, semelhança ou anomalia. Cada
   caixa achada é recortada (com 10% de folga) e vai para o segundo modelo: achar o rosto e
   dizer quem é, achar a peça e dizer se tem defeito. Nos pontos-chave, **Endireitar pelos
   pontos** (como `1-2`) gira o recorte até a linha entre os dois pontos ficar reta (os olhos de
   um rosto). Cada caixa mostra a resposta ("Mask → Ana 92%"), e o tempo da cadeia entra no
   tempo da imagem. A escolha fica gravada no projeto e vale também na aba Câmera.
9. **Comparar** (aba): os treinos lado a lado (o resultado, a perda, o tempo de treino e a
   velocidade do ONNX), para acertar os parâmetros.
10. **Câmera** (aba, num projeto que acha caixas ou de movimento, depois de um treino): o teste do modelo num
   vídeo gravado (**Escolher vídeo...**), numa câmera pelo endereço (`rtsp://usuario:senha@camera/...`
   ou `http://...`) ou numa webcam (`0`). É para medir o modelo e achar o que treinar de novo, não
   para vigiar em produção: o Lerdo não avisa nenhum outro sistema.
   - A cada **Analisar a cada** segundos de vídeo, o modelo (e a cadeia da aba Testar, se houver)
     roda no quadro, e cada objeto ganha um número que o segue entre os quadros (o rastreamento
     pela sobreposição das caixas).
   - A regra do alerta: as **classes** (vazio: todas), a **resposta** da cadeia (vazio:
     qualquer), quantos segundos seguidos o objeto fica em cena (**depois de**) e o
     **intervalo** sem outro alerta da mesma classe. Um alerta por objeto.
   - Cada alerta vem com a hora, a confiança e a foto com a caixa, e fica na lista do projeto
     (`camera\alerts.jsonl`, as fotos em `camera\<análise>\`).
   - Todo alerta é para uma pessoa revisar: **Confirmar** ou **Descartar** (o mesmo botão de novo
     desfaz). Os descartados são bons para treinar de novo. O fim de um vídeo diz os alertas por
     hora, para medir o falso alarme.
   - Ao vivo, roda até **Parar**; a câmera que cai é reaberta.
   - Num projeto de **movimento**: os pontos de cada pessoa a cada quadro, a janela dos últimos
     segundos de cada uma pela rede do treino (e confirmada pelo modelo de clipe, se houver) e a
     comparação com as referências marcadas (DTW, sem treino: dá para testar antes de treinar).
     A regra usa só as classes e o intervalo; a foto mostra a pessoa durante o movimento.
   Gravar e testar pessoas em câmeras lida com dados pessoais (biométricos, no caso do rosto): pede
   base legal na LGPD, aviso às pessoas e revisão humana das decisões.
11. **ONNX**: um arquivo só (os pesos dentro), por padrão em
   `%USERPROFILE%\.lerdo\projects\<id>\onnx\<nome>.onnx`, com um `.json` ao lado (as classes e
   o pré-processamento da entrada).

Tudo acontece na janela principal: a barra lateral tem os projetos e o ambiente, e a área da
direita mostra a página escolhida (o projeto, o novo projeto ou o ambiente).

## Servidor MCP (Claude e outros agentes)

Em **Ambiente**, **Ligar o servidor** abre um servidor MCP (Streamable HTTP), por padrão só na máquina, em
`http://127.0.0.1:<porta>/mcp` (a porta padrão é 47811 e muda no campo ao lado). Um agente pode:

| Ferramenta | O que faz |
|---|---|
| `list_projects`, `get_project` | Os projetos e os dados de cada um (a conferência das imagens) |
| `create_project`, `update_project` | Cria um projeto de qualquer tarefa e muda o nome, os dados, a pasta do ONNX, os parâmetros, as opções avançadas e as cópias; nas tabelas, também os tipos, as colunas fora do treino, o formato das datas, as colunas calculadas, os filtros, as junções e as repetidas |
| `list_options` | As opções avançadas da tarefa do projeto, com o padrão, o valor atual, a faixa, a dica e o que muda ao subir ou baixar cada uma |
| `field_help` | O texto do modo de ajuda dos outros campos (Treino, Cópias, Testar, Projeto, Novo projeto, Ambiente, Anotar, Importar vídeos): o que cada um é e o que muda ao subir ou baixar |
| `list_runs` | Os treinos de um projeto, com o resultado e os ms por imagem |
| `train`, `training_status`, `stop_training` | Começa um treino (modelo, épocas, lote, taxa, placa e as opções avançadas), acompanha (com o resultado por classe) e para |
| `predict` | Roda o ONNX do projeto em imagens, numa pasta ou numa amostra do projeto, com o tempo e a dúvida de cada uma; com `chain`, cada caixa passa pelo modelo de outro projeto (a cadeia, que `update_project` também grava) |
| `suggest_labeling` | Aprendizado ativo: as imagens de uma pasta em que o modelo tem mais dúvida, para rotular primeiro |
| `rank_doubtful` | As imagens não vistas da mais duvidosa para a menos (o Duvidosas da aba Anotar), e a tela passa a seguir essa ordem |
| `list_images`, `get_annotations`, `set_annotations`, `edit_classes` | A anotação, como a aba Anotar (caixas, contornos e pontos-chave, em YOLO ou COCO): as imagens anotadas e as não, as caixas de cada uma (de 0 a 1 ou em pixels) e as classes. `create_project` com `format: annotate` começa um projeto sem anotações |
| `suggest_annotations` | Caixas, contornos ou pontos sugeridos (o modelo do projeto, OWLv2, Grounding DINO, SAM 3, Qwen3-VL, ViTPose, MediaPipe), sem gravar: o agente confere e grava com `set_annotations`. As perguntas em inglês de cada classe mudam em `edit_classes` (`prompts`) |
| `measure_suggestions` | Mede uma ou mais fontes nas imagens já anotadas: precisão, recall e F1 no limiar das opções, o melhor limiar e o recall sem olhar a classe |
| `import_videos` | Tira imagens de vídeos para o projeto, como o **Importar vídeos...** da Galeria (o intervalo, o lado maior e a categoria) |
| `inspect_table` | Lê uma tabela (a de um projeto ou um arquivo) como a aba Dados: as colunas com o tipo, os vazios, os avisos, a coluna a prever sugerida, as primeiras linhas, se os dados servem para a tarefa, quantas linhas cada filtro tira, quantas acharam par em cada junção, quantas repetidas saíram e se a tabela mudou desde o último treino |
| `predict_table` | Roda o ONNX de um projeto de tabela: a previsão de cada linha (com o acerto e as métricas, se houver a resposta; `validation`: só a validação), a previsão das séries com a faixa, ou o grupo, a nota e o porquê de cada linha nos padrões; o porquê de cada previsão na tabela; `threshold` muda o ponto de corte (duas classes) e `weights` o peso das classes (três ou mais); `save` grava o CSV |
| `explain` | O que o modelo de tabela aprendeu: o peso de cada coluna, as métricas, o erro da série ou o que cada grupo tem de diferente e o normal de cada coluna |
| `search_datasets` | Procura datasets prontos (Hugging Face, OpenML nas tarefas de tabela, bases conhecidas e, com a chave, Roboflow Universe e Kaggle) pelo texto e pela tarefa, com a licença e se pode usar comercialmente (`commercial`: yes, conditions, no, unknown); `download_id` é o que passar ao `download_dataset` |
| `download_dataset` | Baixa um dataset (Hugging Face, OpenML, Roboflow, Kaggle ou uma base conhecida de tabela) e cria o projeto, como o **Baixar e criar projeto** (`max_images`: 1000 por padrão, 0 o inteiro; `plan`: true só mostra o que viria, sem baixar) |
| `list_segments`, `edit_segments` | Os vídeos e os trechos de um projeto de movimento, como a aba Trechos: juntar e apagar trechos e marcar um vídeo como revisto |
| `watch_video` | Roda o modelo num vídeo gravado como a aba Câmera: o rastreamento, a regra e os alertas (com a foto), e os alertas por hora |
| `list_alerts`, `review_alert` | Os alertas da aba Câmera com a revisão de cada um, e a revisão (confirmado ou descartado) que o usuário decidiu |
| `environment` | O estado do ambiente (a placa, o PyTorch) |

A tela acompanha o que o agente faz: um projeto criado aparece na lista e uma opção mudada
aparece na aba Avançado na hora.

- **Claude Desktop**: o botão **Adicionar ao Claude Desktop** põe o Lerdo no
  `claude_desktop_config.json` (o resto do arquivo fica como está); reinicie o Claude Desktop.
  Ele chama `Lerdo.exe --mcp-stdio --port <porta>`, uma ponte entre o stdio e o servidor que
  abre o Lerdo se ele estiver fechado.
- **Claude Code**: `claude mcp add --transport http lerdo http://127.0.0.1:47811/mcp`.
- **De outra máquina**: marque **Aceitar conexões de outras máquinas**. O servidor passa a
  escutar na rede, em `http://<IP desta máquina>:<porta>/mcp`, e qualquer máquina da rede
  conecta, sem chave. **Copiar comando** copia o `claude mcp add` com o IP. Na primeira vez, o
  Windows pode pedir para liberar o Lerdo no firewall. Quem conecta pode listar os projetos,
  treinar e testar o ONNX: use só numa rede de confiança.

## Os modelos

| Tarefa | Modelos | Licença do código e dos pesos |
|---|---|---|
| Classificação | MobileNetV4 Small, EfficientNet-B0, ConvNeXt Tiny ([timm](https://github.com/huggingface/pytorch-image-models)) | Apache 2.0; os pesos vêm de treinos no ImageNet, que tem termos próprios: confira o cartão de cada modelo antes de uso comercial |
| Vários rótulos | os mesmos da classificação, com uma saída sigmoide por rótulo | como na classificação |
| Detecção | RF-DETR Nano, Small, Medium, Large ([Roboflow](https://github.com/roboflow/rf-detr)) | Apache 2.0 (os outros tamanhos do RF-DETR têm licença da Roboflow e ficam de fora) |
| Segmentação | RF-DETR-Seg Nano, Small, Medium, Large, XLarge, 2XLarge | Apache 2.0 (todos os tamanhos da segmentação) |
| Pontos-chave | RF-DETR Keypoint (prévia) | Apache 2.0 |
| Anomalia | PatchCore sobre Wide ResNet-50, EfficientNet-B0 ou MobileNetV4 Small (timm) | Apache 2.0 (o método é implementado no Lerdo); os pesos como na classificação |
| Semelhança | os mesmos da classificação, com uma projeção e a perda ArcFace ou CosFace | como na classificação |
| Tabela | LightGBM, XGBoost e uma rede pequena (PyTorch); o preparo das colunas (scikit-learn) dentro do ONNX (skl2onnx) | MIT, Apache 2.0 e BSD |
| Série no tempo | LightGBM de quantis, [Chronos-Bolt](https://huggingface.co/amazon/chronos-bolt-small) (Amazon) e o ingênuo sazonal | MIT e Apache 2.0 |
| Padrões | k-means, mistura gaussiana, Isolation Forest e PCA (scikit-learn) e um autoencoder (PyTorch) | BSD |
| Movimento | uma TCN pequena sobre os pontos do corpo (ViTPose ou um projeto de pontos-chave); o clipe opcional sobre o MobileNetV4 Small | o código é do Lerdo; ViTPose e RT-DETR Apache 2.0; o MobileNetV4 como na classificação |

**As imagens nunca são recortadas nem mudam de proporção** (no treino, na validação e no ONNX; só
uma cópia com o filtro de recorte, pedida na aba Cópias, sai cortada):
o Lerdo usa *letterbox*. A imagem inteira é reduzida até o lado maior ter o tamanho do modelo,
fica no centro do quadrado, e o que sobra vira cinza 114 (`"resize": "letterbox"` e `"pad": 114`
no `.json`).

O ONNX da **classificação** recebe `input` `[lote, 3, H, W]` (a imagem em letterbox, RGB, 0..1,
normalizada com a média e o desvio do `.json`) e devolve `probabilities` `[lote, classes]`.

O ONNX da **detecção** (RF-DETR) recebe a imagem em letterbox no tamanho do `.json` (RGB,
normalização do ImageNet) e devolve `dets` (caixas `cx, cy, w, h` de 0 a 1 **no quadrado**) e
`labels` (logits: aplique a sigmoide). Para voltar à imagem original, tire o deslocamento das
faixas e divida pela escala do letterbox (a aba Testar faz isso em
`trainer/lerdo_trainer/predict.py`). Não precisa de NMS.

As outras tarefas recebem a mesma entrada da classificação (ou da detecção, nas do RF-DETR):

| Tarefa | Saída do ONNX |
|---|---|
| Vários rótulos | `probabilities` `[lote, rótulos]` já com a sigmoide; o limiar de cada rótulo vai no `.json` |
| Segmentação | `dets` e `labels` como na detecção, mais `masks` (logits por caixa: sigmoide e limiar 0,5) |
| Pontos-chave | `dets` e `labels`, mais `keypoints` `[lote, consultas, classes·K, 8]`; os nomes dos pontos e o esqueleto vão no `.json` |
| Anomalia | `score` `[lote]` (acima do limiar do `.json` é anomalia) e `map` (o mapa de calor) |
| Semelhança | `embedding` `[lote, dimensão]` normalizado (compare pelo produto escalar); as imagens de referência vão em `<nome>.index.npz` ao lado |
| Movimento | outra entrada: `input` `[lote, quadros, atributos]` (a janela de uma pessoa: os pontos, a caixa e a velocidade, como em `window_features` de `motion.py`) e `probabilities` `[lote, classes]`; o `.json` diz a fonte dos pontos, a taxa e a janela. O clipe, se houver, em `<nome>.clip.onnx` |

Com o ONNX em FP16 ou INT8, a entrada e a saída continuam em float32.

Os ONNX de **tabela** recebem **uma entrada por coluna**, com o nome dela (`[N, 1]`: texto nas
categorias, float32 nos números) e fazem o preparo por dentro (os vazios, as categorias, a
escala): passe as colunas como estão na tabela. O `.json` ao lado diz as colunas e as métricas.
As colunas calculadas são entradas como as outras: o `derived` do `.json` diz como calcular cada
uma (a parte da data ou a conta), e o `joins` diz as tabelas juntadas (sem a senha), para quem
usa o ONNX fora do Lerdo. Uma coluna de texto livre é uma entrada de texto como as categorias. Numa
categoria, o `label` do ONNX já sai com o ponto de corte (duas classes, o `threshold` do `.json`) ou
com os pesos das classes (três ou mais, o `class_weights`): o ONNX calcula
`argmax(probabilities × class_weights)`, e o Lerdo regrava os pesos no ONNX quando o corte muda.

| Tarefa | Saída do ONNX |
|---|---|
| Tabela | categoria: `label` e `probabilities` `[N, classes]` (as classes no `.json`); número: `value` `[N, 1]` |
| Série no tempo | `forecast` `[N, horizonte, quantis]` (os quantis no `.json`); a entrada é a janela dos últimos valores de cada série e o calendário, como em `forecast.py` |
| Padrões | `group` (o grupo, na ordem do `.json`), `group_scores`, `map` (o ponto do mapa) e `score` (a nota: acima do `threshold` do `.json`, estranha) |

## Organização

| Caminho | O que é |
|---|---|
| `Lerdo.aylisproj`, `forms/` | O projeto e as telas (mexa pela IDE do Aylis) |
| `rust/src/forms/` | O código de cada tela; na página do projeto, cada aba é um frame (`fra*.rs`) |
| `rust/src/session.rs` | O projeto aberto, que as abas dividem |
| `rust/src/store.rs` | Os projetos no disco, as tarefas e os dados de cada uma |
| `rust/src/options.rs` | As opções avançadas: o padrão, a faixa, a dica e o grupo de cada uma (a aba Avançado e o MCP leem daqui) |
| `rust/src/help.rs` | O modo de ajuda (o cursor com "?", o campo sob o mouse pelo `tag_string`) e o texto de cada campo das telas (o das opções vem do `options.rs`) |
| `rust/src/datasets.rs` | A busca de datasets prontos (a API do Hugging Face e as bases conhecidas), a leitura de cada licença (se deixa o uso comercial) e o download que cria o projeto |
| `rust/src/tables.rs`, `rust/src/forms/fratabela.rs`, `fratestetabela.rs` | As tabelas: o `inspect`, a aba Dados e o Testar das três tarefas |
| `trainer/lerdo_trainer/tabdata.py`, `tabular.py`, `tabonnx.py`, `forecast.py`, `patterns.py` | A leitura das tabelas (os tipos, as datas, as junções, os bancos) e o treino da Tabela, da Série no tempo e dos Padrões |
| `trainer/lerdo_trainer/tabhub.py` | O download das tabelas (Hugging Face, OpenML, Kaggle e as bases conhecidas) |
| `docs/TABELAS.md` | O plano e as decisões das tarefas de tabela |
| `trainer/lerdo_trainer/hubdata.py` | O download de um dataset do Hugging Face (o comando `dataset` do worker): o plano, a amostra e a conversão para pastas, YOLO ou COCO |
| `rust/src/keys.rs`, `rust/src/extsets.rs`, `trainer/lerdo_trainer/extdata.py` | As chaves de acesso, a busca no Roboflow Universe e no Kaggle e o download do zip deles (extraído e convertido pelo `hubdata.py`) |
| `rust/src/motion.rs`, `rust/src/forms/fratrechos.rs`, `trainer/lerdo_trainer/motion.py` e `pose.py` | O Movimento: os trechos, a aba Trechos, os pontos do corpo (ViTPose ou um projeto), o treino, o clipe, o DTW e a Câmera |
| `rust/src/video.rs` | A importação de vídeos: os quadros, o nome de cada um e a pasta de cada tarefa |
| `rust/src/ffi/` | O FFmpeg carregado na hora pelas DLLs (copiado do NoOBS: `mod.rs` com a macro `dll_api!` e `ffmpeg.rs`) |
| `scripts/obter-dependencias.ps1`, `runtime/README.md` | Baixa o FFmpeg LGPL para a `runtime\` (versão fixa, hash conferido) e diz a licença |
| `trainer/lerdo_trainer/groups.py` | A divisão entre treino e validação por grupo (o vídeo, a subpasta ou o começo do nome) |
| `rust/src/labeling.rs` | Rotular pela Galeria: mover entre as pastas das categorias e trocar os rótulos do CSV |
| `rust/src/assist.rs` e `trainer/lerdo_trainer/segment.py` | A varinha: o worker `segment` (o SAM fica aberto e responde cada clique) |
| `rust/src/chain.rs` | A cadeia: o recorte de cada caixa para o modelo de outro projeto (e o giro pelos pontos-chave) |
| `rust/src/watch.rs` e `trainer/lerdo_trainer/watch.py` | A aba Câmera: o worker `watch` (o vídeo ou o RTSP pelo OpenCV, o rastreamento, a regra e a foto), a lista dos alertas e a revisão |
| `rust/src/overlay.rs` | As caixas, o contorno e os pontos-chave desenhados por cima das imagens |
| `rust/src/annotate.rs` | A anotação: os `.txt` e as classes (e as perguntas em inglês de cada uma), e a conta do desenho (do mouse à imagem, as alças da caixa) |
| `rust/src/suggest.rs` e `trainer/lerdo_trainer/suggest.py` | As sugestões: o comando `suggest` do worker (o modelo do projeto, OWLv2, Grounding DINO, SAM 3, Qwen3-VL, ViTPose, MediaPipe) e a leitura dos eventos para a aba Anotar e o MCP |
| `docs/ROTEIRO.md` | O que falta no Lerdo, em etapas |
| `docs/ANOTACAO-AUTOMATICA.md` | A análise de modelos de visão locais para sugerir caixas e pontos na anotação |
| `rust/src/scan.rs` | A conferência dos dados antes do treino |
| `rust/src/gallery.rs` | As imagens do projeto (categorias e caixas) e o desenho da grade e das caixas |
| `rust/src/pyenv.rs` | O Python portátil e as bibliotecas (versões fixas) |
| `rust/src/net.rs` | Os pedidos HTTP das threads de trabalho (as buscas, as prévias, o Python), pelo HTTP do Aylis |
| `rust/src/worker.rs` | O processo do Python e os eventos dele |
| `rust/src/mcp.rs` | O servidor MCP, a ponte stdio e a entrada no Claude Desktop |
| `trainer/lerdo_trainer/` | O treino em Python (embutido no executável e gravado na pasta do app ao abrir) |
| `trainer/lerdo_trainer/perf.py` | O desempenho automático (o lote, os processos e a memória) |
| `trainer/lerdo_trainer/anomaly.py`, `similarity.py` | A anomalia (PatchCore) e a semelhança (vetores com ArcFace/CosFace) |
| `trainer/lerdo_trainer/predict_shapes.py` | O teste da segmentação e dos pontos-chave |
| `models/base/` | Os pesos base (pré-treinados) de onde o treino parte, pelo Git LFS: os três do timm e os quatro tamanhos do RF-DETR (Roboflow), todos Apache 2.0. A release não leva esses arquivos. O treino usa o arquivo daqui (ou de `models\base` ao lado do executável, se existir); senão baixa da fonte padrão (Hugging Face ou Roboflow) e, se ela falhar ou não responder em 15 segundos, desta pasta no GitHub, guardando em `%USERPROFILE%\.lerdo\models`. Os nomes são `<nome do timm>.safetensors` e `rf-detr-<tamanho>.pth` (o Large é `rf-detr-large-2026.pth`) |

O worker conversa com o app pela saída padrão: cada linha `@@lerdo {json}` é um evento
(`stage`, `progress`, `metric`, `done`, `error`...); o resto é o log das bibliotecas.

## FFmpeg (vídeos)

A importação de vídeos usa o FFmpeg 7.1 pelas DLLs, carregadas só na hora de importar, do mesmo
jeito que o NoOBS, mas na versão **LGPL** do [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds),
sem x264 nem nada GPL (a mesma que o Reflex usa). As DLLs ficam na pasta `runtime\` (ao lado do
executável no app publicado; na pasta do projeto ao compilar pela IDE) e **não vão para o Git**:
`avformat-61`, `avcodec-61`, `avutil-59`, `swscale-8` e `swresample-5` (cerca de 92 MB), com a
licença em `FFMPEG-LICENSE.txt`. Para obter, rode:

```powershell
.\scripts\obter-dependencias.ps1
```

O script baixa uma versão fixa e confere o SHA-256. Sem as DLLs, o resto do Lerdo funciona e o
**Importar vídeos...** avisa o que falta.

Licença: o FFmpeg dessa versão é LGPL (versão 3 ou posterior). Por ser carregado como DLL, ele
não impõe nada ao código do Lerdo. Quem distribuir o Lerdo com as DLLs tem de dizer onde está o
código-fonte do FFmpeg (o BtbN publica o de cada versão) e deixar o usuário trocá-las (elas ficam
soltas ao lado do exe). O `runtime\README.md` repete isso.

## GPU AMD no Windows

O PyTorch com ROCm para Windows vem dos arquivos da AMD (ROCm 7.2.1, PyTorch 2.9.1, Python 3.12)
e pede o driver **Adrenalin 26.2.2** ou mais novo. Se a GPU falhar, o ambiente avisa e o treino
roda na CPU.
