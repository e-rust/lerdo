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

**2. Treino**: o modelo e os parâmetros, as métricas por época e o log.

![Treino: as métricas por época e o log](docs/images/treino.webp)

**3. Galeria**: as imagens do projeto, com as caixas da anotação.

![Galeria: as imagens do projeto com as caixas](docs/images/galeria.webp)

**4. Testar**: o ONNX rodando nas imagens, com a confiança de cada caixa.

![Testar: o ONNX nas imagens, com a confiança de cada caixa](docs/images/testar.webp)

**5. Comparar**: os treinos lado a lado, para acertar os parâmetros.

![Comparar: os treinos lado a lado](docs/images/comparar.webp)

## Como usar

1. **Ambiente** (uma vez): escolha a placa (AMD, NVIDIA ou só CPU) e clique em **Preparar**. O
   Lerdo baixa um Python portátil, o PyTorch da placa, o timm e o RF-DETR para
   `%USERPROFILE%\.lerdo` (alguns GB). Nada é instalado no sistema.
2. **Novo projeto**: dê um nome e escolha o tipo.
   - **Classificação**: a pasta base com uma subpasta por categoria (`base\gato\*.jpg`,
     `base\cachorro\*.jpg`). Se houver `train\` e `val\` (ou `valid\`) dentro, essa divisão é
     usada; senão, 20% de cada categoria vão para a validação.
   - **Detecção**: a pasta das imagens e os retângulos, em **YOLO** (um `.txt` por imagem,
     `classe cx cy w h` de 0 a 1, com `classes.txt`, `obj.names` ou `data.yaml` para os nomes)
     ou em **COCO** (um `.json`).
3. **Treino** (aba): escolha o modelo, as épocas e o lote. O gráfico mostra a perda e a
   acurácia (ou o mAP) por época; o botão Parar interrompe.
4. **Galeria** (aba): as imagens do projeto, 48 por página, filtradas por categoria, com as
   caixas desenhadas na detecção; clicar numa mostra a imagem grande ao lado.
5. **Testar** (aba): roda o ONNX gerado (pelo ONNX Runtime, como um programa de fora rodaria)
   em imagens escolhidas ou em 24 sorteadas do projeto. Na classificação, mostra a resposta e
   se acertou; na detecção, as caixas com a confiança (a "Confiança mínima" filtra).
6. **ONNX**: fica em `%USERPROFILE%\.lerdo\projects\<id>\onnx\<nome>.onnx`, com um `.json`
   ao lado (as classes e o pré-processamento da entrada).

Tudo acontece na janela principal: a barra lateral tem os projetos e o ambiente, e a área da
direita mostra a página escolhida (o projeto, o novo projeto ou o ambiente).

## Os modelos

| Tarefa | Modelos | Licença do código e dos pesos |
|---|---|---|
| Classificação | MobileNetV4 Small, EfficientNet-B0, ConvNeXt Tiny ([timm](https://github.com/huggingface/pytorch-image-models)) | Apache 2.0; os pesos vêm de treinos no ImageNet, que tem termos próprios: confira o cartão de cada modelo antes de uso comercial |
| Detecção | RF-DETR Nano, Small, Medium, Large ([Roboflow](https://github.com/roboflow/rf-detr)) | Apache 2.0 (os outros tamanhos do RF-DETR têm licença da Roboflow e ficam de fora) |

**As imagens nunca são recortadas nem mudam de proporção** (no treino, na validação e no ONNX):
o Lerdo usa *letterbox*. A imagem inteira é reduzida até o lado maior ter o tamanho do modelo,
fica no centro do quadrado, e o que sobra vira cinza 114 (`"resize": "letterbox"` e `"pad": 114`
no `.json`). No treino, a variação fica no que não corta nem deforma: o espelho (metade das vezes)
e, na classificação, brilho, contraste e saturação; na detecção, também o quadrado inteiro em
tamanhos variados.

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
| `rust/src/forms/` | O código de cada tela |
| `rust/src/store.rs` | Os projetos no disco |
| `rust/src/scan.rs` | A conferência dos dados antes do treino |
| `rust/src/gallery.rs` | As imagens do projeto (categorias e caixas) e o desenho da grade e das caixas |
| `rust/src/pyenv.rs` | O Python portátil e as bibliotecas (versões fixas) |
| `rust/src/worker.rs` | O processo do Python e os eventos dele |
| `trainer/lerdo_trainer/` | O treino em Python (embutido no executável e gravado na pasta do app ao abrir) |
| `models/base/` | Os pesos base (pré-treinados) de onde o treino parte, pelo Git LFS: EfficientNet-B0 (`timm/efficientnet_b0.ra_in1k`, Apache 2.0) e RF-DETR Nano (Roboflow, Apache 2.0). O treino usa o arquivo daqui (ou de `models\base` ao lado do executável) no lugar de baixar; um modelo que não estiver aqui é baixado da internet como antes (`<nome do timm>.safetensors` ou `rf-detr-<tamanho>.pth`) |

O worker conversa com o app pela saída padrão: cada linha `@@lerdo {json}` é um evento
(`stage`, `progress`, `metric`, `done`, `error`...); o resto é o log das bibliotecas.

## GPU AMD no Windows

O PyTorch com ROCm para Windows vem dos arquivos da AMD (ROCm 7.2.1, PyTorch 2.9.1, Python 3.12)
e pede o driver **Adrenalin 26.2.2** ou mais novo. Se a GPU falhar, o ambiente avisa e o treino
roda na CPU.
