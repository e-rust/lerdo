<p align="center">
  <img src="docs/images/icone.png" alt="Ícone do Lerdo" width="160" height="160">
</p>

# Lerdo

Treino de **classificação** e de **detecção** (retângulos) em imagens, com o modelo pronto em
**ONNX** no fim. Feito com o [Aylis](../aylis); o treino usa só bibliotecas de licença livre
(Apache 2.0), sem a AGPL do Ultralytics.

## Telas

**1. Início**: os projetos e o ambiente (a placa e o PyTorch).

![Início: a lista de projetos e o ambiente](docs/images/inicio.webp)

**2. Projeto**: o nome, onde estão as imagens e os labels, e onde o `.onnx` é salvo.

![Projeto: os dados do projeto e as pastas](docs/images/projeto.webp)

**3. Galeria**: as imagens do projeto, com as caixas da anotação.

![Galeria: as imagens do projeto com as caixas](docs/images/galeria.webp)

**4. Cópias**: as receitas de filtros que geram cópias das imagens de treino, com a prévia.

![Cópias: as receitas de filtros e a prévia](docs/images/copias.webp)

**5. Treino**: o modelo e os parâmetros, as métricas por época, o log e a velocidade do ONNX.

![Treino: as métricas por época e o log](docs/images/treino.webp)

**6. Testar**: o ONNX rodando nas imagens, com a confiança de cada caixa e o tempo de cada uma.

![Testar: o ONNX nas imagens, com a confiança e o tempo](docs/images/testar.webp)

**7. Comparar**: os treinos lado a lado (com os ms por imagem), para acertar os parâmetros.

![Comparar: os treinos lado a lado](docs/images/comparar.webp)

**8. Ambiente**: a placa, o Python portátil e o servidor MCP.

![Ambiente: a placa, o Python e o servidor MCP](docs/images/ambiente.webp)

## Como usar

1. **Ambiente** (uma vez): escolha a placa (AMD, NVIDIA ou só CPU) e clique em **Preparar**. O
   Lerdo baixa um Python portátil, o PyTorch da placa, o timm e o RF-DETR para a pasta `python`
   ao lado do executável (alguns GB): o Python em `python
untime`, e ao lado o worker, os pesos
   baixados e o `env.json`. Nada é instalado no sistema. Se a pasta do executável não aceita
   gravar (em `Arquivos de Programas`), o ambiente fica em `%USERPROFILE%\.lerdo\python-env`;
   `LERDO_PYTHON` escolhe outra pasta.
2. **Novo projeto**: dê um nome e escolha o tipo.
   - **Classificação**: a pasta base com uma subpasta por categoria (`base\gato\*.jpg`,
     `base\cachorro\*.jpg`). Se houver `train\` e `val\` (ou `valid\`) dentro, essa divisão é
     usada; senão, 20% de cada categoria vão para a validação.
   - **Detecção**: a pasta das imagens e os retângulos, em **YOLO** (um `.txt` por imagem,
     `classe cx cy w h` de 0 a 1, com `classes.txt`, `obj.names` ou `data.yaml` para os nomes)
     ou em **COCO** (um `.json`).
3. **Projeto** (aba): o nome, onde estão as imagens, os labels e os nomes das classes, e a pasta
   onde o `.onnx` é salvo (vazio: a pasta `onnx` do projeto), com **Escolher...** e o botão que
   abre cada pasta no Explorer. **Salvar** grava (com outras pastas, os dados são conferidos de
   novo); embaixo ficam o resumo dos dados e os botões **Verificar os dados** e **Excluir
   projeto**.
4. **Galeria** (aba): as imagens do projeto, 48 por página, filtradas por categoria, com as
   caixas desenhadas na detecção; clicar numa mostra a imagem grande ao lado.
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
6. **Treino** (aba): escolha o modelo e as épocas. Em **Desempenho**, o automático (o padrão)
   escolhe o lote, os processos e onde as imagens ficam conforme a máquina; o manual deixa
   escolher, e também a precisão dos cálculos (16 ou 32 bits) e, na detecção, quantos lotes somar
   antes de cada ajuste e se economiza memória da GPU. Dá para mudar ainda o tamanho da imagem no
   modelo, parar quando não há melhora e validar só a cada tantas épocas. O gráfico mostra a perda e a
   acurácia (ou o mAP) por época; o botão Parar interrompe, e o Retomar, no lugar dele,
   segue da última época gravada (mesmo depois de fechar o app). No fim, o ONNX pronto roda em até
   20 imagens da validação e o tempo médio por imagem (na CPU, pelo ONNX Runtime) vira uma
   métrica do treino: aparece no resumo e na coluna **ms/imagem** da aba Comparar.
7. **Testar** (aba): roda o ONNX gerado (pelo ONNX Runtime, como um programa de fora rodaria)
   em imagens escolhidas ou em 24 sorteadas do projeto. Na classificação, mostra a resposta e
   se acertou; na detecção, as caixas com a confiança (a "Confiança mínima" filtra). Cada
   imagem mostra o tempo dela (o caminho inteiro e só o modelo) e o fim, a média. Com
   **Testar também as cópias**, cada imagem é testada também em cada receita da aba Cópias,
   para ver se o modelo aguenta as variações.
8. **Comparar** (aba): os treinos lado a lado (o resultado, a perda, o tempo de treino e a
   velocidade do ONNX), para acertar os parâmetros.
9. **ONNX**: um arquivo só (os pesos dentro), por padrão em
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
| `list_runs` | Os treinos de um projeto, com o resultado e os ms por imagem |
| `train`, `training_status`, `stop_training` | Começa um treino (modelo, épocas, lote, taxa, placa), acompanha e para |
| `predict` | Roda o ONNX do projeto em imagens (ou numa amostra do projeto), com o tempo |
| `environment` | O estado do ambiente (a placa, o PyTorch) |

- **Claude Desktop**: o botão **Adicionar ao Claude Desktop** põe o Lerdo no
  `claude_desktop_config.json` (o resto do arquivo fica como está); reinicie o Claude Desktop.
  Ele chama `Lerdo.exe --mcp-stdio --port <porta>`, uma ponte entre o stdio e o servidor que
  abre o Lerdo se ele estiver fechado.
- **Claude Code**: `claude mcp add --transport http lerdo http://127.0.0.1:47811/mcp`.
- **De outra máquina**: marque **Aceitar conexões de outras máquinas**. O servidor passa a
  escutar na rede, em `http://<IP desta máquina>:<porta>/mcp`, e quem vem de fora manda a chave
  de acesso no cabeçalho `Authorization: Bearer <chave>` (da própria máquina, a chave não é
  pedida). **Copiar comando** copia o `claude mcp add` com o IP e a chave; **Nova chave** troca a
  chave, e quem usava a antiga deixa de conectar. Na primeira vez, o Windows pode pedir para
  liberar o Lerdo no firewall. A conexão é HTTP sem criptografia: use numa rede de confiança.

## Os modelos

| Tarefa | Modelos | Licença do código e dos pesos |
|---|---|---|
| Classificação | MobileNetV4 Small, EfficientNet-B0, ConvNeXt Tiny ([timm](https://github.com/huggingface/pytorch-image-models)) | Apache 2.0; os pesos vêm de treinos no ImageNet, que tem termos próprios: confira o cartão de cada modelo antes de uso comercial |
| Detecção | RF-DETR Nano, Small, Medium, Large ([Roboflow](https://github.com/roboflow/rf-detr)) | Apache 2.0 (os outros tamanhos do RF-DETR têm licença da Roboflow e ficam de fora) |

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

## Organização

| Caminho | O que é |
|---|---|
| `Lerdo.aylisproj`, `forms/` | O projeto e as telas (mexa pela IDE do Aylis) |
| `rust/src/forms/` | O código de cada tela; na página do projeto, cada aba é um frame (`fra*.rs`) |
| `rust/src/session.rs` | O projeto aberto, que as abas dividem |
| `rust/src/store.rs` | Os projetos no disco |
| `rust/src/scan.rs` | A conferência dos dados antes do treino |
| `rust/src/gallery.rs` | As imagens do projeto (categorias e caixas) e o desenho da grade e das caixas |
| `rust/src/pyenv.rs` | O Python portátil e as bibliotecas (versões fixas) |
| `rust/src/worker.rs` | O processo do Python e os eventos dele |
| `rust/src/mcp.rs` | O servidor MCP, a ponte stdio e a entrada no Claude Desktop |
| `trainer/lerdo_trainer/` | O treino em Python (embutido no executável e gravado na pasta do app ao abrir) |
| `trainer/lerdo_trainer/perf.py` | O desempenho automático (o lote, os processos e a memória) |
| `models/base/` | Os pesos base (pré-treinados) de onde o treino parte, pelo Git LFS: os três do timm e os quatro tamanhos do RF-DETR (Roboflow), todos Apache 2.0. A release não leva esses arquivos. O treino usa o arquivo daqui (ou de `models\base` ao lado do executável, se existir); senão baixa da fonte padrão (Hugging Face ou Roboflow) e, se ela falhar ou não responder em 15 segundos, desta pasta no GitHub, guardando em `%USERPROFILE%\.lerdo\models`. Os nomes são `<nome do timm>.safetensors` e `rf-detr-<tamanho>.pth` (o Large é `rf-detr-large-2026.pth`) |

O worker conversa com o app pela saída padrão: cada linha `@@lerdo {json}` é um evento
(`stage`, `progress`, `metric`, `done`, `error`...); o resto é o log das bibliotecas.

## GPU AMD no Windows

O PyTorch com ROCm para Windows vem dos arquivos da AMD (ROCm 7.2.1, PyTorch 2.9.1, Python 3.12)
e pede o driver **Adrenalin 26.2.2** ou mais novo. Se a GPU falhar, o ambiente avisa e o treino
roda na CPU.
