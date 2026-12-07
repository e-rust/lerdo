# Baixa para `runtime\` (onde a IDE do Aylis põe o Lerdo.exe) o FFmpeg que o Lerdo carrega na hora
# de importar vídeos e que não fica no repositório: o FFmpeg 7.1 LGPL "shared" do
# BtbN/FFmpeg-Builds (sem x264 e sem nada GPL), numa versão fixa com o hash conferido.
#
#   .\scripts\obter-dependencias.ps1

$ErrorActionPreference = "Stop"
$raiz = Split-Path $PSScriptRoot -Parent
$runtime = Join-Path $raiz "runtime"
New-Item -ItemType Directory -Force $runtime | Out-Null

# FFmpeg 7.1 (avformat-61, avcodec-61, avutil-59, swscale-8: as versões que rust\src\ffi espera;
# a avcodec usa a swresample-5). Versão datada (a "latest" do BtbN só tem as séries novas).
$url = "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-07-31-14-10/ffmpeg-n7.1.5-12-g1fdbca85aa-win64-lgpl-shared-7.1.zip"
$sha256 = "0F376F96FB38554CCEFB1B2AE9C7C6A7B351F0E60A372B38262C320E8392C5D0"
$dlls = @("avformat-61.dll", "avcodec-61.dll", "avutil-59.dll", "swscale-8.dll", "swresample-5.dll")
$tmp = Join-Path ([IO.Path]::GetTempPath()) "lerdo-ffmpeg-$PID"
New-Item -ItemType Directory -Force $tmp | Out-Null
try {
    Write-Host "Baixando $url"
    $zip = Join-Path $tmp "ffmpeg.zip"
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
    $hash = (Get-FileHash $zip -Algorithm SHA256).Hash
    if ($hash -ne $sha256) { throw "SHA256 do pacote não confere: $hash" }
    Write-Host "SHA256 do pacote: $hash"
    Expand-Archive $zip -DestinationPath $tmp
    $bin = Get-ChildItem $tmp -Recurse -Directory -Filter bin | Select-Object -First 1
    if (-not $bin) { throw "o pacote não tem a pasta bin" }
    foreach ($d in $dlls) {
        $src = Join-Path $bin.FullName $d
        if (-not (Test-Path $src)) { throw "o pacote não tem $d (a versão do FFmpeg mudou?)" }
        Copy-Item $src $runtime -Force
    }
    # A licença vai junto das DLLs (a publicação leva as duas).
    Copy-Item (Join-Path $bin.Parent.FullName "LICENSE.txt") (Join-Path $runtime "FFMPEG-LICENSE.txt") -Force
    Write-Host "FFmpeg LGPL em $runtime" -ForegroundColor Green
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
