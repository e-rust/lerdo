# runtime

O runtime de desenvolvimento (o `output` do projeto do Aylis): a IDE põe aqui o `Lerdo.exe` que
compila, ao lado das DLLs do FFmpeg que ele carrega ao importar vídeos. Só este README vai para o
repositório; o resto, `scripts\obter-dependencias.ps1` baixa. A publicação leva as DLLs e a
licença ao lado do exe (`publish.windows.files`).

| Arquivo | O que é |
|---|---|
| `avformat-61`, `avcodec-61`, `avutil-59`, `swscale-8`, `swresample-5` (`.dll`) | FFmpeg 7.1, versão **LGPL** *shared* do [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) |
| `FFMPEG-LICENSE.txt` | A licença que vem no pacote |

**Licença:** essa versão do FFmpeg é LGPL (versão 3 ou posterior), sem x264 nem nada GPL. Por ser
carregado como DLL, o Lerdo pode ter qualquer licença; quem distribui as DLLs tem de dizer onde
está o código-fonte do FFmpeg (o BtbN publica o de cada versão, e o FFmpeg em
<https://ffmpeg.org/download.html>) e deixar trocá-las (as DLLs ficam soltas ao lado do exe).
