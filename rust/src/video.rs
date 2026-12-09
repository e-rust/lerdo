//! Treinar com vídeo: os quadros de cada vídeo viram imagens do projeto.
//!
//! O FFmpeg é carregado como no NoOBS, sob demanda pelo [`crate::ffi::ffmpeg`], mas na versão LGPL
//! do BtbN (sem nada GPL; `scripts\obter-dependencias.ps1` baixa as DLLs para a `runtime\`):
//! lê o vídeo inteiro em ordem, decodifica e guarda um quadro a cada
//! `every` segundos, em JPEG, sem cortar nem esticar (só reduz, se o lado maior passar do
//! limite). Cada quadro se chama `<vídeo>__<segundos>s.jpg`: o worker usa o que vem antes do
//! `__` como o grupo (`groups.py`), e os quadros de um vídeo caem todos no treino ou todos na
//! validação (quadros vizinhos são quase iguais: separados, a validação sairia otimista).
//! O vídeo em pé dos celulares vem deitado com a rotação ao lado (a matriz de exibição): os
//! quadros saem já girados, como o vídeo aparece no player.

use std::path::{Path, PathBuf};

use crate::ffi::ffmpeg::*;
use crate::store::{DataKind, Project};

/// As extensões aceitas como vídeo.
pub const EXTENSIONS: &[&str] = &["mp4", "mkv", "avi", "mov", "webm", "m4v", "wmv", "flv", "ts", "mts", "m2ts", "mpg", "mpeg", "3gp"];

/// O separador entre o nome do vídeo e o instante, no nome de cada quadro.
pub const SEPARATOR: &str = "__";

pub fn is_video(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// As DLLs do FFmpeg carregaram (ou o porquê, para mostrar ao usuário).
pub fn available() -> Result<(), String> {
    api().map(|_| ()).map_err(|e| {
        format!(
            "Faltam as DLLs do FFmpeg ao lado do Lerdo.exe ({LIB_AVFORMAT}, {LIB_AVCODEC}, {LIB_AVUTIL}, {LIB_SWSCALE} e swresample-5.dll, \
             da versão LGPL do FFmpeg 7.1; scripts\\obter-dependencias.ps1 baixa): {e}"
        )
    })
}

/// O que o vídeo tem.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub width: u32,
    pub height: u32,
    /// A duração (0: o arquivo não diz).
    pub seconds: f64,
    /// Os quadros por segundo (0: o arquivo não diz).
    pub fps: f64,
}

/// A largura e a altura em que o quadro aparece: a proporção do pixel (`sample_aspect_ratio`)
/// aplicada, e o lado maior reduzido a `max_side` (0: sem reduzir). Nunca corta nem estica.
pub fn output_size(width: u32, height: u32, sar: (i32, i32), max_side: u32) -> (u32, u32) {
    let (mut w, mut h) = (width as f64, height as f64);
    if sar.0 > 0 && sar.1 > 0 && sar.0 != sar.1 {
        w = w * sar.0 as f64 / sar.1 as f64;
    }
    if max_side > 0 && w.max(h) > max_side as f64 {
        let k = max_side as f64 / w.max(h);
        w *= k;
        h *= k;
    }
    // O par mais perto: o swscale converte melhor, e os codecs também gostam.
    let even = |v: f64| ((v / 2.0).round() as u32 * 2).max(2);
    (even(w), even(h))
}

/// O nome do arquivo de um quadro: `<vídeo>__<segundos>s.jpg` (o nome do vídeo sem o que o
/// Windows não aceita).
pub fn frame_name(video: &Path, seconds: f64) -> String {
    let stem = video.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "video".into());
    let clean: String = stem.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let clean = clean.replace(SEPARATOR, "_");
    format!("{clean}{SEPARATOR}{seconds:09.3}s.jpg")
}

/// O vídeo e o instante de um quadro, pelo nome (`None`: não é um quadro de vídeo).
pub fn parse_frame_name(file_name: &str) -> Option<(&str, f64)> {
    let stem = file_name.rsplit_once('.').map_or(file_name, |(s, _)| s);
    let (video, rest) = stem.rsplit_once(SEPARATOR)?;
    let seconds = rest.strip_suffix('s')?.parse::<f64>().ok()?;
    (!video.is_empty()).then_some((video, seconds))
}

/// Como tirar os quadros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Um quadro a cada tantos segundos.
    pub every: f64,
    /// O lado maior do quadro gravado (0: o tamanho do vídeo).
    pub max_side: u32,
    /// A qualidade do JPEG (1 a 100).
    pub quality: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self { every: 1.0, max_side: 1280, quality: 92 }
    }
}

/// Abre o vídeo e o decoder do primeiro stream de vídeo.
struct Opened {
    input: Input,
    index: u32,
    time_base: AVRational,
    decoder: CodecCtx,
    width: i32,
    height: i32,
    sar: (i32, i32),
    seconds: f64,
    fps: f64,
    /// A rotação gravada no arquivo, em graus no sentido horário (0, 90, 180 ou 270).
    rotation: u32,
}

/// A rotação (0, 90, 180 ou 270 graus, sentido horário) que a matriz de exibição pede, como o
/// `ffmpeg` gira sozinho (o `autorotate`). Uma matriz vazia não gira.
pub fn rotation_degrees(m: &[i32; 9]) -> u32 {
    let f = |v: i32| v as f64 / 65536.0;
    let s0 = f(m[0]).hypot(f(m[3]));
    let s1 = f(m[1]).hypot(f(m[4]));
    if s0 == 0.0 || s1 == 0.0 {
        return 0;
    }
    let theta = (f(m[1]) / s1).atan2(f(m[0]) / s0).to_degrees();
    let snapped = ((theta / 90.0).round() as i64).rem_euclid(4);
    snapped as u32 * 90
}

/// Gira a imagem RGB (3 bytes por ponto) em `degrees` no sentido horário (0, 90, 180 ou 270).
pub fn rotate_rgb(width: u32, height: u32, rgb: &[u8], degrees: u32) -> (u32, u32, Vec<u8>) {
    let (w, h) = (width as usize, height as usize);
    if degrees % 360 == 0 || w == 0 || h == 0 {
        return (width, height, rgb.to_vec());
    }
    let mut out = vec![0u8; rgb.len()];
    for y in 0..h {
        for x in 0..w {
            let to = match degrees % 360 {
                90 => x * h + (h - 1 - y),
                180 => (h - 1 - y) * w + (w - 1 - x),
                _ => (w - 1 - x) * h + y,
            };
            out[to * 3..to * 3 + 3].copy_from_slice(&rgb[(y * w + x) * 3..(y * w + x) * 3 + 3]);
        }
    }
    if degrees % 180 == 90 { (height, width, out) } else { (width, height, out) }
}

fn open(path: &Path) -> Result<Opened, String> {
    available()?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let input = Input::open(&path.to_string_lossy()).map_err(|rc| format!("Não abriu {name}: {}", av_err_str(rc)))?;
    if !input.find_stream_info() {
        return Err(format!("{name}: não deu para ler as faixas do arquivo."));
    }
    let index = unsafe { first_stream_of_type(input.ptr(), AVMEDIA_TYPE_VIDEO) }.ok_or_else(|| format!("{name} não tem vídeo."))?;
    let stream = input.stream(index).ok_or_else(|| format!("{name}: sem a faixa de vídeo."))?;
    let time_base = stream.time_base;
    let fps = if stream.avg_frame_rate.num > 0 && stream.avg_frame_rate.den > 0 {
        stream.avg_frame_rate.num as f64 / stream.avg_frame_rate.den as f64
    } else {
        0.0
    };
    let sar = (stream.sample_aspect_ratio.num, stream.sample_aspect_ratio.den);
    let par = unsafe { stream.codecpar.as_ref() }.ok_or_else(|| format!("{name}: sem os parâmetros do vídeo."))?;
    let (width, height) = (par.width, par.height);
    let rotation = unsafe { display_matrix(par) }.map(|m| rotation_degrees(&m)).unwrap_or(0);
    if width <= 0 || height <= 0 {
        return Err(format!("{name}: o vídeo não diz o tamanho."));
    }
    let decoder = CodecCtx::open_decoder_for(par, true).ok_or_else(|| format!("{name}: o FFmpeg não tem o decoder deste vídeo."))?;
    let seconds = unsafe { container_duration_us(input.ptr()) } as f64 / AV_TIME_BASE as f64;
    Ok(Opened { input, index, time_base, decoder, width, height, sar, seconds: seconds.max(0.0), fps, rotation })
}

/// O tamanho, a duração e os quadros por segundo do vídeo.
pub fn info(path: &Path) -> Result<Info, String> {
    let o = open(path)?;
    let (mut width, mut height) = output_size(o.width as u32, o.height as u32, o.sar, 0);
    if o.rotation % 180 == 90 {
        std::mem::swap(&mut width, &mut height);
    }
    Ok(Info { width, height, seconds: o.seconds, fps: o.fps })
}

/// O andamento de um vídeo: a fração lida (0 a 1, quando a duração é conhecida) e os quadros
/// gravados até agora. Devolver `false` para.
pub type Progress<'a> = &'a mut dyn FnMut(f64, usize) -> bool;

/// Converte os quadros para RGB no tamanho de saída (o conversor é refeito se o quadro muda de
/// tamanho ou de formato no meio do vídeo).
struct Converter {
    key: (i32, i32, i32),
    out: (u32, u32),
    sws: Option<Sws>,
    stride: usize,
    buffer: Vec<u8>,
}

impl Converter {
    fn rgb(&mut self, frame: &AVFrame, sar: (i32, i32), max_side: u32) -> Result<(u32, u32, Vec<u8>), String> {
        let key = (frame.width, frame.height, frame.format);
        if self.sws.is_none() || self.key != key {
            let sar = if frame.sample_aspect_ratio.num > 0 { (frame.sample_aspect_ratio.num, frame.sample_aspect_ratio.den) } else { sar };
            let out = output_size(frame.width as u32, frame.height as u32, sar, max_side);
            let sws = Sws::new(frame.width, frame.height, frame.format, out.0 as i32, out.1 as i32, AV_PIX_FMT_RGB24, SWS_AREA)
                .ok_or_else(|| format!("O swscale não converte o quadro ({}x{}, formato {}).", frame.width, frame.height, frame.format))?;
            self.key = key;
            self.out = out;
            self.sws = Some(sws);
            // O swscale prefere linhas alinhadas: a cópia compacta sai no fim.
            self.stride = (out.0 as usize * 3).div_ceil(64) * 64;
            self.buffer = vec![0u8; self.stride * out.1 as usize];
        }
        let (w, h) = self.out;
        let mut dst = [std::ptr::null_mut::<u8>(); 8];
        let mut dst_ls = [0i32; 8];
        dst[0] = self.buffer.as_mut_ptr();
        dst_ls[0] = self.stride as i32;
        let src: [*const u8; 8] = frame.data.map(|p| p as *const u8);
        self.sws.as_ref().expect("conversor").scale_raw(&src, &frame.linesize, frame.height, &dst, &dst_ls);
        let row = w as usize * 3;
        let mut rgb = Vec::with_capacity(row * h as usize);
        for y in 0..h as usize {
            rgb.extend_from_slice(&self.buffer[y * self.stride..y * self.stride + row]);
        }
        Ok((w, h, rgb))
    }
}

fn save_jpeg(path: &Path, width: u32, height: u32, rgb: &[u8], quality: u8) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("Não gravou {}: {e}", path.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, quality.clamp(1, 100))
        .encode(rgb, width, height, image::ExtendedColorType::Rgb8)
        .map_err(|e| format!("Não gravou {}: {e}", path.display()))
}

/// Tira os quadros de `video` para a pasta `dest` (criada se preciso): um a cada
/// `options.every` segundos, a partir do primeiro. Devolve os arquivos gravados.
pub fn extract(video: &Path, dest: &Path, options: &Options, progress: Progress) -> Result<Vec<PathBuf>, String> {
    if !(options.every > 0.0) {
        return Err("O intervalo entre os quadros precisa ser maior que zero.".into());
    }
    let o = open(video)?;
    let a = api()?;
    std::fs::create_dir_all(dest).map_err(|e| format!("Não criou a pasta {}: {e}", dest.display()))?;
    let mut packet = Packet::alloc().ok_or("Sem memória para o pacote.")?;
    let mut frame = Frame::alloc().ok_or("Sem memória para o quadro.")?;
    let mut converter = Converter { key: (0, 0, -1), out: (0, 0), sws: None, stride: 0, buffer: Vec::new() };
    let tb = o.time_base;
    let to_seconds = |ts: i64| if tb.den > 0 { ts as f64 * tb.num as f64 / tb.den as f64 } else { 0.0 };
    let mut first: Option<i64> = None;
    let mut next = 0.0f64;
    let mut written = Vec::new();
    let mut last_seen = 0.0f64;
    let mut stopped = false;

    // Os quadros que o decoder tem prontos: guarda os que passaram do próximo instante.
    let mut drain = |frame: &mut Frame, written: &mut Vec<PathBuf>, next: &mut f64, first: &mut Option<i64>, last_seen: &mut f64| -> Result<bool, String> {
        loop {
            if unsafe { (a.codec.avcodec_receive_frame)(o.decoder.ptr(), frame.ptr()) } != 0 {
                return Ok(true);
            }
            let mut ts = frame.pts;
            if ts == AV_NOPTS_VALUE {
                ts = frame.pkt_dts;
            }
            let t = if ts == AV_NOPTS_VALUE {
                // Sem tempo no quadro: conta pelos quadros por segundo.
                *last_seen + if o.fps > 0.0 { 1.0 / o.fps } else { 0.04 }
            } else {
                let start = *first.get_or_insert(ts);
                to_seconds(ts - start).max(0.0)
            };
            *last_seen = t;
            // Meio milissegundo de folga: 1/30 s somado não fecha conta exata.
            if t + 0.0005 >= *next {
                let (w, h, rgb) = converter.rgb(frame, o.sar, options.max_side)?;
                let (w, h, rgb) = if o.rotation == 0 { (w, h, rgb) } else { rotate_rgb(w, h, &rgb, o.rotation) };
                let path = dest.join(frame_name(video, t));
                save_jpeg(&path, w, h, &rgb, options.quality)?;
                written.push(path);
                while *next <= t + 0.0005 {
                    *next += options.every;
                }
            }
            frame.unref();
            let fraction = if o.seconds > 0.0 { (t / o.seconds).min(1.0) } else { 0.0 };
            if !progress(fraction, written.len()) {
                return Ok(false);
            }
        }
    };

    loop {
        if unsafe { (a.format.av_read_frame)(o.input.ptr(), packet.ptr()) } < 0 {
            // O fim: o decoder entrega o que ainda segura.
            unsafe { (a.codec.avcodec_send_packet)(o.decoder.ptr(), std::ptr::null()) };
            drain(&mut frame, &mut written, &mut next, &mut first, &mut last_seen)?;
            break;
        }
        let ours = packet.stream_index == o.index as i32;
        let sent = ours && unsafe { (a.codec.avcodec_send_packet)(o.decoder.ptr(), packet.ptr()) } == 0;
        packet.unref();
        if sent && !drain(&mut frame, &mut written, &mut next, &mut first, &mut last_seen)? {
            stopped = true;
            break;
        }
    }
    if stopped {
        return Err(format!("Parado: {} quadros gravados.", written.len()));
    }
    if written.is_empty() {
        return Err(format!("Nenhum quadro decodificado em {}.", video.display()));
    }
    Ok(written)
}

/// A pasta que recebe os quadros: a das imagens (detecção, segmentação, pontos-chave, vários
/// rótulos) ou a da categoria (classificação, anomalia, semelhança; em `train\` se o projeto
/// separa `train\` e `val\`).
pub fn destination(project: &Project, category: &str) -> Result<PathBuf, String> {
    match project.task.data() {
        DataKind::Videos => Err("O movimento usa os vídeos inteiros: marque os trechos na aba Trechos.".into()),
        DataKind::Table => Err("Um projeto de tabela não recebe quadros de vídeo.".into()),
        DataKind::Folders => {
            let category = category.trim();
            if category.is_empty() {
                return Err("Escolha a categoria dos quadros (a subpasta da pasta base).".into());
            }
            if category.contains(['/', '\\', ':']) || category == "." || category == ".." {
                return Err(format!("O nome da categoria não pode ter barra nem dois-pontos: {category}"));
            }
            let root = PathBuf::from(&project.data.dir);
            if !root.is_dir() {
                return Err(format!("A pasta base não existe: {}", root.display()));
            }
            let train = root.join("train");
            let base = if train.is_dir() && (root.join("val").is_dir() || root.join("valid").is_dir() || root.join("test").is_dir()) {
                train
            } else {
                root
            };
            Ok(base.join(category))
        }
        DataKind::Annotated | DataKind::Csv => {
            let images = PathBuf::from(&project.data.images);
            if !images.is_dir() {
                return Err(format!("A pasta das imagens não existe: {}", images.display()));
            }
            Ok(images)
        }
    }
}

/// As categorias que já existem (as subpastas onde os quadros entrariam), nas tarefas com uma
/// pasta por categoria; nas outras, nenhuma.
pub fn categories(project: &Project) -> Vec<String> {
    if project.task.data() != DataKind::Folders {
        return Vec::new();
    }
    destination(project, "x").ok().and_then(|p| p.parent().map(crate::scan::subdirs)).unwrap_or_default()
}

/// O resumo de uma importação.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    /// O nome de cada vídeo e os quadros dele (ou o erro).
    pub videos: Vec<(String, Result<usize, String>)>,
    pub dest: PathBuf,
}

impl Imported {
    pub fn frames(&self) -> usize {
        self.videos.iter().filter_map(|(_, r)| r.as_ref().ok()).sum()
    }

    /// Uma frase para a tela e para o MCP.
    pub fn describe(&self) -> String {
        let ok = self.videos.iter().filter(|(_, r)| r.is_ok()).count();
        let mut text = format!(
            "{} quadros de {} {} em {}.",
            self.frames(),
            ok,
            if ok == 1 { "vídeo" } else { "vídeos" },
            self.dest.display()
        );
        for (name, result) in &self.videos {
            if let Err(e) = result {
                text.push_str(&format!(" {name}: {e}"));
            }
        }
        text
    }
}

/// Importa os vídeos um depois do outro. `progress(vídeo, fração, quadros)` acompanha; devolver
/// `false` para (o que já foi gravado fica).
pub fn import(videos: &[PathBuf], dest: &Path, options: &Options, progress: &mut dyn FnMut(usize, f64, usize) -> bool) -> Imported {
    let mut out = Imported { videos: Vec::new(), dest: dest.to_path_buf() };
    for (index, video) in videos.iter().enumerate() {
        let name = video.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut keep_going = true;
        let result = extract(video, dest, options, &mut |fraction, frames| {
            keep_going = progress(index, fraction, frames);
            keep_going
        })
        .map(|files| files.len());
        out.videos.push((name, result));
        if !keep_going {
            break;
        }
    }
    out
}
