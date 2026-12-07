//! A anotação dentro do Lerdo (a aba Anotar e o MCP): onde ficam as anotações, as classes e os
//! pontos-chave, ler e gravar as formas de uma imagem, e a conta do desenho (do mouse à imagem).
//!
//! Vale para a detecção (caixas), a segmentação (contornos) e os pontos-chave, em YOLO (um `.txt`
//! por imagem, as classes num `classes.txt` ou `data.yaml`) ou em COCO (um `.json` só).
//!
//! YOLO: uma imagem com `.txt` foi vista (o arquivo vazio diz "sem objetos"); sem `.txt`, ainda
//! não. COCO: vista é a que está na lista `images` do `.json`. Com `skip_unseen` no projeto, as
//! não vistas ficam fora do treino (no COCO, ficam fora de qualquer jeito).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::gallery::{self, NormBox};
use crate::scan;
use crate::store::{AnnFormat, Project, Task};
use crate::zoom::Zoom;

/// O que se anota em cada imagem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Caixas (detecção).
    #[default]
    Boxes,
    /// Contornos (segmentação); a caixa sai do contorno.
    Polygons,
    /// Uma caixa e os pontos de cada objeto (pontos-chave).
    Points,
}

pub fn kind(project: &Project) -> Kind {
    kind_of(project.task).unwrap_or(Kind::Boxes)
}

/// O que se anota numa tarefa (`None`: a tarefa não usa a aba Anotar).
pub fn kind_of(task: Task) -> Option<Kind> {
    match task {
        Task::Detection => Some(Kind::Boxes),
        Task::Segmentation => Some(Kind::Polygons),
        Task::Keypoints => Some(Kind::Points),
        _ => None,
    }
}

fn is_coco(project: &Project) -> bool {
    project.data.format == AnnFormat::Coco
}

/// A aba Anotar vale para o projeto? Detecção, segmentação e pontos-chave, em YOLO ou COCO.
pub fn check(project: &Project) -> Result<(), String> {
    if !matches!(project.task, Task::Detection | Task::Segmentation | Task::Keypoints) {
        return Err(format!(
            "A aba Anotar vale para a detecção, a segmentação e os pontos-chave. Em {}, as imagens vão para as pastas de cada categoria pela Galeria.",
            project.task.label().to_lowercase()
        ));
    }
    if !Path::new(&project.data.images).is_dir() {
        return Err(format!("A pasta das imagens não existe: {}", project.data.images));
    }
    if is_coco(project) {
        if project.data.annotations.trim().is_empty() {
            return Err("Escolha o arquivo .json do COCO na aba Projeto.".into());
        }
        let text = std::fs::read_to_string(&project.data.annotations)
            .map_err(|e| format!("Não foi possível ler o COCO {}: {e}", project.data.annotations))?;
        let coco: Value = serde_json::from_str(&text).map_err(|e| format!("O COCO não é um JSON válido: {e}"))?;
        if !coco.is_object() {
            return Err("O COCO não é um objeto JSON (com images, annotations e categories).".into());
        }
    }
    Ok(())
}

fn is_yaml(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"))
}

/// A pasta dos `.txt`: a escolhida; senão a `labels` ao lado das imagens; senão a das imagens
/// (a mesma regra da leitura e do treino).
pub fn labels_dir(project: &Project) -> PathBuf {
    let images = PathBuf::from(&project.data.images);
    if !project.data.labels.is_empty() {
        return PathBuf::from(&project.data.labels);
    }
    images.parent().map(|p| p.join("labels")).filter(|p| p.is_dir()).unwrap_or(images)
}

/// O arquivo das classes no YOLO: o escolhido, o achado perto dos dados ou um `classes.txt` novo
/// na pasta dos `.txt` (`data.yaml` nos pontos-chave, que guardam lá os pontos).
pub fn classes_path(project: &Project) -> PathBuf {
    let labels = labels_dir(project);
    let fresh = if kind(project) == Kind::Points { "data.yaml" } else { "classes.txt" };
    scan::names_file(project, Path::new(&project.data.images), &labels).unwrap_or_else(|| labels.join(fresh))
}

/// Onde as anotações desta imagem ficam (o `.txt` no YOLO, o `.json` no COCO).
pub fn storage_path(project: &Project, image: &Path) -> PathBuf {
    if is_coco(project) {
        PathBuf::from(&project.data.annotations)
    } else {
        label_path(project, image)
    }
}

pub fn classes(project: &Project) -> Vec<String> {
    if is_coco(project) {
        return load_coco(project).map(|c| categories(&c).into_iter().map(|(_, n)| n).collect()).unwrap_or_default();
    }
    gallery::read_names(&classes_path(project))
}

/// O nome de uma classe ou de um ponto, novo ou renomeado, conferido contra os que já existem
/// (`except`: o que está sendo renomeado). Num `data.yaml`, sem os sinais da sintaxe dele.
fn valid_name(names: &[String], name: &str, except: Option<usize>, yaml: bool, what: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(format!("Dê um nome {what}."));
    }
    if name.contains(['\n', '\r']) {
        return Err("O nome é uma linha só.".into());
    }
    if yaml && name.contains([',', '"', '\'', '[', ']', '{', '}', '\\', '#']) {
        return Err("No data.yaml o nome não pode ter vírgula, aspas, colchetes, chaves, \\ nem #.".into());
    }
    if names.iter().enumerate().any(|(i, n)| Some(i) != except && n.eq_ignore_ascii_case(name)) {
        return Err(format!("Já há {name}."));
    }
    Ok(name.to_string())
}

/// Uma lista de nomes no formato do YAML em linha (`["a", "b"]`).
fn yaml_list(names: &[String]) -> String {
    serde_json::to_string(names).unwrap_or_else(|_| "[]".into()).replace("\",\"", "\", \"")
}

/// Troca (ou tira, com `None`) uma chave do nível de cima de um YAML, com as linhas dela, e
/// deixa o resto como está. Sem a chave, ela vai para o fim.
pub fn yaml_set(text: &str, key: &str, value: Option<&str>) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let prefix = format!("{key}:");
    let start = lines.iter().position(|l| l.starts_with(&prefix) && !l.starts_with(' '));
    let mut out: Vec<String> = Vec::new();
    match start {
        Some(start) => {
            let mut end = start + 1;
            while end < lines.len() {
                let l = lines[end];
                if l.trim().is_empty() || l.starts_with([' ', '\t', '-']) {
                    end += 1;
                } else {
                    break;
                }
            }
            // As linhas em branco do fim do bloco ficam (separam as chaves).
            while end > start + 1 && lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            out.extend(lines[..start].iter().map(|s| s.to_string()));
            if let Some(v) = value {
                out.push(format!("{key}: {v}"));
            }
            out.extend(lines[end..].iter().map(|s| s.to_string()));
        }
        None => {
            out.extend(lines.iter().map(|s| s.to_string()));
            if let Some(v) = value {
                out.push(format!("{key}: {v}"));
            }
        }
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

fn write_classes(project: &Project, names: &[String]) -> Result<(), String> {
    let path = classes_path(project);
    if is_yaml(&path) {
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        return write_file(&path, &yaml_set(&old, "names", Some(&yaml_list(names))));
    }
    let mut text = names.join("\n");
    text.push('\n');
    write_file(&path, &text)
}

/// Acrescenta uma classe no fim (o número dela é o índice devolvido).
pub fn add_class(project: &Project, name: &str) -> Result<usize, String> {
    check(project)?;
    let mut names = classes(project);
    let yaml = !is_coco(project) && is_yaml(&classes_path(project));
    let name = valid_name(&names, name, None, yaml, "à classe")?;
    if is_coco(project) {
        let mut coco = load_coco(project)?;
        let id = categories(&coco).iter().map(|(id, _)| *id).max().unwrap_or(0) + 1;
        let mut category = json!({ "id": id, "name": name, "supercategory": "" });
        if kind(project) == Kind::Points {
            let schema = schema(project);
            category["keypoints"] = json!(schema.names);
            category["skeleton"] = json!(schema.skeleton.iter().map(|(a, b)| [a + 1, b + 1]).collect::<Vec<_>>());
        }
        array_mut(&mut coco, "categories").push(category);
        save_coco(project, &coco)?;
        return Ok(names.len());
    }
    names.push(name);
    write_classes(project, &names)?;
    Ok(names.len() - 1)
}

/// Troca o nome de uma classe (as caixas guardam o número: nada mais muda).
pub fn rename_class(project: &Project, index: usize, name: &str) -> Result<(), String> {
    check(project)?;
    let mut names = classes(project);
    if index >= names.len() {
        return Err(format!("Não há a classe {index}."));
    }
    let yaml = !is_coco(project) && is_yaml(&classes_path(project));
    let new = valid_name(&names, name, Some(index), yaml, "à classe")?;
    let old = std::mem::replace(&mut names[index], new.clone());
    if is_coco(project) {
        let mut coco = load_coco(project)?;
        let id = categories(&coco)[index].0;
        for c in array_mut(&mut coco, "categories").iter_mut() {
            if c.get("id").and_then(Value::as_i64) == Some(id) {
                c["name"] = json!(new);
            }
        }
        save_coco(project, &coco)?;
    } else {
        write_classes(project, &names)?;
    }
    let mut all = prompts(project);
    if let Some(text) = all.remove(&old) {
        all.insert(names[index].clone(), text);
        save_prompts(project, &all)?;
    }
    Ok(())
}

/// O `.txt` de uma imagem (com as subpastas da pasta das imagens).
pub fn label_path(project: &Project, image: &Path) -> PathBuf {
    let images = Path::new(&project.data.images);
    let rel = image.strip_prefix(images).unwrap_or_else(|_| Path::new(image.file_name().unwrap_or_default()));
    labels_dir(project).join(rel.with_extension("txt"))
}

/// As perguntas em inglês de cada classe (para os modelos que acham objetos por texto): o nome
/// da classe → o texto, em `prompts.json` na pasta do projeto. Sem pergunta, vale o nome.
pub fn prompts_path(project: &Project) -> PathBuf {
    project.dir().join("prompts.json")
}

pub fn prompts(project: &Project) -> BTreeMap<String, String> {
    std::fs::read_to_string(prompts_path(project)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// A pergunta de cada classe, na ordem das classes (sem pergunta: o nome da classe).
pub fn prompt_list(project: &Project, names: &[String]) -> Vec<String> {
    let saved = prompts(project);
    names.iter().map(|n| saved.get(n).cloned().unwrap_or_else(|| n.clone())).collect()
}

/// Muda a pergunta de uma classe (vazio ou igual ao nome: volta a usar o nome).
pub fn set_prompt(project: &Project, class: &str, text: &str) -> Result<(), String> {
    let text = text.trim();
    if text.contains(['\n', '\r']) {
        return Err("A pergunta é uma linha só.".into());
    }
    let mut all = prompts(project);
    if text.is_empty() || text == class {
        all.remove(class);
    } else {
        all.insert(class.to_string(), text.to_string());
    }
    save_prompts(project, &all)
}

fn save_prompts(project: &Project, all: &BTreeMap<String, String>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(all).map_err(|e| e.to_string())?;
    write_file(&prompts_path(project), &text)
}

// ---- Os pontos-chave ----

/// Os pontos de cada objeto: os nomes, na ordem, e as ligações do esqueleto (a partir de 0).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Schema {
    pub names: Vec<String>,
    pub skeleton: Vec<(usize, usize)>,
}

/// Os números de uma linha de YAML (`[17, 3]`, `[[0, 1], [1, 2]]`).
fn numbers(text: &str) -> Vec<usize> {
    text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

/// O bloco de uma chave do nível de cima de um YAML: o resto da linha dela e as linhas de dentro.
fn yaml_block<'a>(text: &'a str, key: &str) -> Option<(String, Vec<&'a str>)> {
    let prefix = format!("{key}:");
    let mut lines = text.lines().skip_while(|l| !(l.starts_with(&prefix) && !l.starts_with(' ')));
    let first = lines.next()?;
    let rest = first[prefix.len()..].trim().to_string();
    let inner = lines.take_while(|l| l.trim().is_empty() || l.starts_with([' ', '\t', '-'])).filter(|l| !l.trim().is_empty()).collect();
    Some((rest, inner))
}

/// Uma lista de textos do YAML, em linha (`[a, "b"]`) ou em linhas (`- a`); um mapa por classe
/// (`{0: [...]}`, como o Ultralytics grava) vale pela primeira lista.
fn yaml_strings(rest: &str, inner: &[&str]) -> Vec<String> {
    let clean = |s: &str| s.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
    let rest = rest.trim();
    if let Some(open) = rest.find('[') {
        let close = rest[open..].find(']').map_or(rest.len(), |c| open + c);
        return rest[open + 1..close].split(',').map(clean).filter(|s| !s.is_empty()).collect();
    }
    let mut out = Vec::new();
    for line in inner {
        let t = line.trim();
        if let Some(item) = t.strip_prefix('-') {
            out.push(clean(item));
        } else if let Some((_, v)) = t.split_once(':') {
            let v = v.trim();
            if v.starts_with('[') {
                return yaml_strings(v, &[]);
            }
        }
    }
    out
}

/// Os pontos do projeto: no YOLO, o `kpt_shape`, o `kpt_names` e o `skeleton` do `data.yaml`; no
/// COCO, a categoria com mais pontos nomeados. Sem nomes, `ponto_1`, `ponto_2`...
pub fn schema(project: &Project) -> Schema {
    if is_coco(project) {
        let Ok(coco) = load_coco(project) else { return Schema::default() };
        let cats = coco.get("categories").and_then(Value::as_array).cloned().unwrap_or_default();
        let best = cats.iter().max_by_key(|c| c.get("keypoints").and_then(Value::as_array).map_or(0, Vec::len));
        let mut names: Vec<String> = best
            .and_then(|c| c.get("keypoints")?.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        let used = coco
            .get("annotations")
            .and_then(Value::as_array)
            .map_or(0, |a| a.iter().filter_map(|x| x.get("keypoints")?.as_array().map(|k| k.len() / 3)).max().unwrap_or(0));
        while names.len() < used {
            names.push(format!("ponto_{}", names.len() + 1));
        }
        let skeleton = best
            .and_then(|c| c.get("skeleton")?.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|p| {
                let p = p.as_array()?;
                Some((p.first()?.as_u64()?.checked_sub(1)? as usize, p.get(1)?.as_u64()?.checked_sub(1)? as usize))
            })
            .collect();
        return Schema { names, skeleton };
    }
    let path = classes_path(project);
    if !is_yaml(&path) {
        return Schema::default();
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let count = yaml_block(&text, "kpt_shape").and_then(|(rest, _)| numbers(&rest).first().copied()).unwrap_or(0);
    let mut names = yaml_block(&text, "kpt_names").map(|(rest, inner)| yaml_strings(&rest, &inner)).unwrap_or_default();
    names.truncate(count);
    while names.len() < count {
        names.push(format!("ponto_{}", names.len() + 1));
    }
    let skeleton = yaml_block(&text, "skeleton")
        .map(|(rest, inner)| {
            let all = format!("{rest} {}", inner.join(" "));
            numbers(&all).chunks(2).filter(|c| c.len() == 2 && c[0] < count && c[1] < count).map(|c| (c[0], c[1])).collect()
        })
        .unwrap_or_default();
    Schema { names, skeleton }
}

/// Quantos números cada ponto tem no `.txt` (3: x, y e a visibilidade; 2: só x e y).
fn point_dims(project: &Project) -> usize {
    let path = classes_path(project);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    yaml_block(&text, "kpt_shape").and_then(|(rest, _)| numbers(&rest).get(1).copied()).filter(|d| *d == 2).unwrap_or(3)
}

/// A troca de cada ponto pelo do outro lado no espelho (`olho_esquerdo` ↔ `olho_direito`), para
/// as cópias espelhadas; `None` se nenhum nome tem lado.
pub fn flip_index(names: &[String]) -> Option<Vec<usize>> {
    const SIDES: &[(&str, &str)] = &[("left", "right"), ("esquerdo", "direito"), ("esquerda", "direita"), ("esq", "dir"), ("l", "r")];
    let tokens: Vec<Vec<String>> = names
        .iter()
        .map(|n| n.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric() && !c.is_alphabetic()).filter(|t| !t.is_empty()).map(str::to_string).collect())
        .collect();
    let joined: Vec<String> = tokens.iter().map(|t| t.join("_")).collect();
    let mut flip: Vec<usize> = (0..names.len()).collect();
    let mut found = false;
    for (i, words) in tokens.iter().enumerate() {
        for (a, b) in SIDES {
            let hits = words.iter().filter(|w| w == a || w == b).count();
            if hits != 1 {
                continue;
            }
            let other: Vec<String> = words.iter().map(|w| if w == a { b.to_string() } else if w == b { a.to_string() } else { w.clone() }).collect();
            if let Some(j) = joined.iter().position(|n| *n == other.join("_")).filter(|j| *j != i) {
                flip[i] = j;
                found = true;
            }
            break;
        }
    }
    found.then_some(flip)
}

/// Grava os pontos do projeto. Pontos só se acrescentam no fim (os já anotados guardam a posição
/// de cada um): tirar um apagaria a anotação dele em todas as imagens.
pub fn set_schema(project: &Project, new: &Schema) -> Result<(), String> {
    check(project)?;
    let old = schema(project);
    if new.names.len() < old.names.len() {
        return Err("Um ponto não pode sair: as imagens anotadas guardam a posição de cada um. Renomeie-o.".into());
    }
    let yaml = !is_coco(project);
    let mut names: Vec<String> = Vec::new();
    for (i, n) in new.names.iter().enumerate() {
        let n = valid_name(&names, n, None, yaml, "ao ponto").map_err(|e| format!("Ponto {}: {e}", i + 1))?;
        names.push(n);
    }
    let count = names.len();
    if let Some((a, b)) = new.skeleton.iter().find(|(a, b)| *a >= count || *b >= count || a == b) {
        return Err(format!("A ligação {}-{} não liga dois pontos diferentes que existem.", a + 1, b + 1));
    }
    if is_coco(project) {
        let mut coco = load_coco(project)?;
        let skeleton: Vec<[usize; 2]> = new.skeleton.iter().map(|(a, b)| [a + 1, b + 1]).collect();
        for c in array_mut(&mut coco, "categories").iter_mut() {
            c["keypoints"] = json!(names);
            c["skeleton"] = json!(skeleton);
        }
        return save_coco(project, &coco);
    }
    let path = classes_path(project);
    if !is_yaml(&path) {
        return Err(format!(
            "Os pontos ficam num data.yaml, e as classes deste projeto vêm de {}. Escolha um data.yaml na aba Projeto.",
            path.display()
        ));
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let dims = point_dims(project);
    let pairs: Vec<String> = new.skeleton.iter().map(|(a, b)| format!("[{a}, {b}]")).collect();
    let mut text = yaml_set(&text, "kpt_shape", Some(&format!("[{count}, {dims}]")));
    text = yaml_set(&text, "kpt_names", Some(&yaml_list(&names)));
    text = yaml_set(&text, "skeleton", Some(&format!("[{}]", pairs.join(", "))));
    let flip = flip_index(&names).map(|f| format!("[{}]", f.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")));
    text = yaml_set(&text, "flip_idx", flip.as_deref());
    if yaml_block(&text, "names").is_none() {
        text = yaml_set(&text, "names", Some("[]"));
    }
    write_file(&path, &text)
}

// ---- Ler e gravar ----

/// A imagem já foi vista (tem o `.txt`, mesmo vazio; no COCO, está na lista de imagens).
pub fn seen(project: &Project, image: &Path) -> bool {
    if is_coco(project) {
        return load_coco(project).is_ok_and(|c| coco_image(project, &c, image).is_some());
    }
    label_path(project, image).is_file()
}

/// O `seen` de muitas imagens (o COCO é lido uma vez só).
pub fn seen_all(project: &Project, images: &[PathBuf]) -> Vec<bool> {
    if !is_coco(project) {
        return images.iter().map(|i| seen(project, i)).collect();
    }
    let Ok(coco) = load_coco(project) else { return vec![false; images.len()] };
    let names = coco_names(project, &coco);
    images.iter().map(|i| names.contains(&normalized(project, i))).collect()
}

/// As formas de uma imagem (`None`: ainda não vista). As classes dão o nome de cada uma.
pub fn read(project: &Project, image: &Path, names: &[String]) -> Option<Vec<NormBox>> {
    let mut boxes = if is_coco(project) {
        let coco = load_coco(project).ok()?;
        read_coco(project, &coco, image, names)?
    } else {
        let text = std::fs::read_to_string(label_path(project, image)).ok()?;
        let count = if kind(project) == Kind::Points { schema(project).names.len() } else { 0 };
        parse_kind(&text, names, kind(project), count)
    };
    if kind(project) == Kind::Points {
        let skeleton: gallery::Skeleton = std::sync::Arc::new(schema(project).skeleton);
        for b in &mut boxes {
            b.skeleton = skeleton.clone();
        }
    }
    Some(boxes)
}

/// As linhas `classe cx cy w h` (0..1) do YOLO.
pub fn parse(text: &str, names: &[String]) -> Vec<NormBox> {
    parse_kind(text, names, Kind::Boxes, 0)
}

/// A caixa que cerca o contorno.
pub fn fit_polygon(b: &mut NormBox) {
    if b.polygon.is_empty() {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in &b.polygon {
        (x0, y0, x1, y1) = (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y));
    }
    (b.x, b.y, b.w, b.h) = (x0, y0, x1 - x0, y1 - y0);
}

/// O contorno de uma caixa (os quatro cantos), para uma caixa sem contorno na segmentação.
fn rect_polygon(b: &NormBox) -> Vec<(f32, f32)> {
    vec![(b.x, b.y), (b.x + b.w, b.y), (b.x + b.w, b.y + b.h), (b.x, b.y + b.h)]
}

/// As linhas de um `.txt` do YOLO: `classe cx cy w h` (caixas), `classe x1 y1 x2 y2 ...`
/// (contornos; uma linha de caixa vira o retângulo) ou `classe cx cy w h x y v ...` (pontos, com
/// `count` pontos: os que faltam ficam fora, `v` 0).
pub fn parse_kind(text: &str, names: &[String], kind: Kind, count: usize) -> Vec<NormBox> {
    text.lines()
        .filter_map(|line| {
            let v: Vec<f32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if v.len() < 5 {
                return None;
            }
            let class = v[0] as usize;
            let mut b = NormBox { label: class_name(names, class), class, ..NormBox::default() };
            if kind == Kind::Polygons && v.len() >= 7 && (v.len() - 1) % 2 == 0 {
                b.polygon = v[1..].chunks(2).map(|c| (c[0], c[1])).collect();
                fit_polygon(&mut b);
                return Some(b);
            }
            (b.x, b.y, b.w, b.h) = (v[1] - v[3] / 2.0, v[2] - v[4] / 2.0, v[3], v[4]);
            if kind == Kind::Polygons {
                b.polygon = rect_polygon(&b);
            }
            if kind == Kind::Points {
                let rest = &v[5..];
                let dims = if count > 0 && rest.len() == count * 2 { 2 } else { 3 };
                let mut points: Vec<(f32, f32, f32)> = rest
                    .chunks(dims)
                    .filter(|c| c.len() >= 2)
                    .map(|c| {
                        let vis = if dims == 3 { c[2] } else if c[0] == 0.0 && c[1] == 0.0 { 0.0 } else { 2.0 };
                        if vis > 0.0 { (c[0], c[1], vis) } else { (0.0, 0.0, 0.0) }
                    })
                    .collect();
                points.resize(count.max(points.len()), (0.0, 0.0, 0.0));
                b.points = points;
            }
            Some(b)
        })
        .collect()
}

pub fn class_name(names: &[String], class: usize) -> String {
    names.get(class).cloned().unwrap_or_else(|| format!("classe_{class}"))
}

/// O texto do `.txt` das caixas: uma por linha, `classe cx cy w h`.
pub fn format(boxes: &[NormBox]) -> String {
    format_kind(boxes, Kind::Boxes, 0, 3)
}

/// O texto do `.txt` no formato de cada tipo (veja `parse_kind`).
pub fn format_kind(boxes: &[NormBox], kind: Kind, count: usize, dims: usize) -> String {
    let mut out = String::new();
    for b in boxes {
        match kind {
            Kind::Boxes => out.push_str(&format!("{} {:.6} {:.6} {:.6} {:.6}\n", b.class, b.x + b.w / 2.0, b.y + b.h / 2.0, b.w, b.h)),
            Kind::Polygons => {
                let polygon = if b.polygon.len() >= 3 { b.polygon.clone() } else { rect_polygon(b) };
                out.push_str(&b.class.to_string());
                for (x, y) in polygon {
                    out.push_str(&format!(" {:.6} {:.6}", x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
                }
                out.push('\n');
            }
            Kind::Points => {
                out.push_str(&format!("{} {:.6} {:.6} {:.6} {:.6}", b.class, b.x + b.w / 2.0, b.y + b.h / 2.0, b.w, b.h));
                for k in 0..count.max(b.points.len()) {
                    let (x, y, v) = b.points.get(k).copied().unwrap_or((0.0, 0.0, 0.0));
                    let (x, y) = if v > 0.0 { (x, y) } else { (0.0, 0.0) };
                    if dims == 2 {
                        out.push_str(&format!(" {x:.6} {y:.6}"));
                    } else {
                        out.push_str(&format!(" {x:.6} {y:.6} {}", v.round() as i64));
                    }
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Grava as formas da imagem (vazio: "sem objetos"; a imagem passa a contar como vista).
pub fn write(project: &Project, image: &Path, boxes: &[NormBox]) -> Result<(), String> {
    if is_coco(project) {
        let mut coco = load_coco(project)?;
        write_coco(project, &mut coco, image, boxes)?;
        return save_coco(project, &coco);
    }
    let kind = kind(project);
    let (count, dims) = if kind == Kind::Points { (schema(project).names.len(), point_dims(project)) } else { (0, 3) };
    write_file(&label_path(project, image), &format_kind(boxes, kind, count, dims))
}

/// Grava num arquivo ao lado e troca: um erro no meio não deixa o arquivo pela metade.
fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Não foi possível criar a pasta {}: {e}", dir.display()))?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, text).map_err(|e| format!("Não foi possível gravar {}: {e}", path.display()))?;
    std::fs::rename(&part, path).map_err(|e| format!("Não foi possível gravar {}: {e}", path.display()))
}

// ---- O COCO ----

fn load_coco(project: &Project) -> Result<Value, String> {
    let path = &project.data.annotations;
    let text = std::fs::read_to_string(path).map_err(|e| format!("Não foi possível ler o COCO {path}: {e}"))?;
    let mut coco: Value = serde_json::from_str(&text).map_err(|e| format!("O COCO não é um JSON válido: {e}"))?;
    if !coco.is_object() {
        return Err("O COCO não é um objeto JSON.".into());
    }
    for key in ["images", "annotations", "categories"] {
        if !coco.get(key).is_some_and(Value::is_array) {
            coco[key] = json!([]);
        }
    }
    Ok(coco)
}

/// Grava o COCO (com recuo se o arquivo é pequeno: um COCO grande fica compacto).
fn save_coco(project: &Project, coco: &Value) -> Result<(), String> {
    let small = std::fs::metadata(&project.data.annotations).map_or(true, |m| m.len() < 20_000_000);
    let text = if small { serde_json::to_string_pretty(coco) } else { serde_json::to_string(coco) }.map_err(|e| e.to_string())?;
    write_file(Path::new(&project.data.annotations), &text)
}

fn array_mut<'a>(coco: &'a mut Value, key: &str) -> &'a mut Vec<Value> {
    if !coco.get(key).is_some_and(Value::is_array) {
        coco[key] = json!([]);
    }
    coco[key].as_array_mut().expect("array")
}

/// As categorias (id, nome) na ordem dos ids: o índice é a classe.
fn categories(coco: &Value) -> Vec<(i64, String)> {
    let mut out: Vec<(i64, String)> = coco
        .get("categories")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|c| Some((c.get("id")?.as_i64()?, c.get("name")?.as_str()?.to_string()))).collect())
        .unwrap_or_default();
    out.sort();
    out
}

/// O caminho da imagem como o COCO guarda (`file_name`): relativo à pasta das imagens, com `/`.
fn coco_file_name(project: &Project, image: &Path) -> String {
    let images = Path::new(&project.data.images);
    let rel = image.strip_prefix(images).unwrap_or_else(|_| Path::new(image.file_name().unwrap_or_default()));
    rel.to_string_lossy().replace('\\', "/")
}

/// A forma de comparar uma imagem com os `file_name` do COCO (o caminho, ou só o nome).
fn normalized(project: &Project, image: &Path) -> String {
    coco_file_name(project, image).to_lowercase()
}

/// Os `file_name` do COCO, como `normalized` (com o nome sozinho também, como a galeria acha).
fn coco_names(project: &Project, coco: &Value) -> std::collections::HashSet<String> {
    let images = Path::new(&project.data.images);
    let mut out = std::collections::HashSet::new();
    for img in coco.get("images").and_then(Value::as_array).into_iter().flatten() {
        let Some(name) = img.get("file_name").and_then(Value::as_str) else { continue };
        let full = images.join(name);
        if full.is_file() {
            out.insert(normalized(project, &full));
        } else if let Some(base) = Path::new(name).file_name() {
            out.insert(normalized(project, &images.join(base)));
        }
    }
    out
}

/// A posição da imagem na lista `images` do COCO e o id dela.
fn coco_image(project: &Project, coco: &Value, image: &Path) -> Option<(usize, i64)> {
    let images = Path::new(&project.data.images);
    let wanted = normalized(project, image);
    coco.get("images")?.as_array()?.iter().enumerate().find_map(|(i, img)| {
        let name = img.get("file_name")?.as_str()?;
        let full = images.join(name);
        let path = if full.is_file() { full } else { images.join(Path::new(name).file_name()?) };
        (normalized(project, &path) == wanted).then(|| img.get("id")?.as_i64().map(|id| (i, id)))?
    })
}

/// O tamanho da imagem: o do COCO, senão o do arquivo.
fn coco_size(coco: &Value, index: usize, image: &Path) -> Option<(u32, u32)> {
    let img = &coco["images"][index];
    match (img.get("width").and_then(Value::as_u64), img.get("height").and_then(Value::as_u64)) {
        (Some(w), Some(h)) if w > 0 && h > 0 => Some((w as u32, h as u32)),
        _ => gallery::image_size(image),
    }
}

fn read_coco(project: &Project, coco: &Value, image: &Path, names: &[String]) -> Option<Vec<NormBox>> {
    let (index, id) = coco_image(project, coco, image)?;
    let (w, h) = coco_size(coco, index, image)?;
    let (fw, fh) = (w as f32, h as f32);
    let cats = categories(coco);
    let kind = kind(project);
    let count = if kind == Kind::Points { schema(project).names.len() } else { 0 };
    let floats = |v: Option<&Value>| -> Vec<f32> { v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect()).unwrap_or_default() };
    let mut out = Vec::new();
    for ann in coco.get("annotations").and_then(Value::as_array).into_iter().flatten() {
        if ann.get("image_id").and_then(Value::as_i64) != Some(id) {
            continue;
        }
        let Some(class) = ann.get("category_id").and_then(Value::as_i64).and_then(|c| cats.iter().position(|(id, _)| *id == c)) else { continue };
        let bbox = floats(ann.get("bbox"));
        if bbox.len() != 4 {
            continue;
        }
        let mut b = NormBox { label: class_name(names, class), class, x: bbox[0] / fw, y: bbox[1] / fh, w: bbox[2] / fw, h: bbox[3] / fh, ..NormBox::default() };
        if kind == Kind::Polygons {
            let biggest = ann.get("segmentation").and_then(Value::as_array).and_then(|parts| parts.iter().map(|p| floats(Some(p))).max_by_key(Vec::len)).unwrap_or_default();
            b.polygon = biggest.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0] / fw, c[1] / fh)).collect();
            if b.polygon.len() < 3 {
                b.polygon = rect_polygon(&b);
            }
        }
        if kind == Kind::Points {
            let raw = floats(ann.get("keypoints"));
            let mut points: Vec<(f32, f32, f32)> =
                raw.chunks(3).filter(|c| c.len() == 3).map(|c| if c[2] > 0.0 { (c[0] / fw, c[1] / fh, c[2]) } else { (0.0, 0.0, 0.0) }).collect();
            points.resize(count.max(points.len()), (0.0, 0.0, 0.0));
            b.points = points;
        }
        out.push(b);
    }
    Some(out)
}

/// A área de um contorno (em pixels), pela fórmula do laço.
fn polygon_area(points: &[(f32, f32)]) -> f32 {
    let n = points.len();
    (0..n).map(|i| points[i].0 * points[(i + 1) % n].1 - points[(i + 1) % n].0 * points[i].1).sum::<f32>().abs() / 2.0
}

fn round2(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}

fn write_coco(project: &Project, coco: &mut Value, image: &Path, boxes: &[NormBox]) -> Result<(), String> {
    let cats = categories(coco);
    if let Some(b) = boxes.iter().find(|b| b.class >= cats.len()) {
        return Err(format!("A classe {} não existe no COCO.", b.class));
    }
    let (index, id) = match coco_image(project, coco, image) {
        Some(found) => found,
        None => {
            let (w, h) = gallery::image_size(image).ok_or_else(|| format!("Não foi possível ler o tamanho de {}", image.display()))?;
            let id = coco["images"].as_array().map_or(0, |a| a.iter().filter_map(|i| i.get("id")?.as_i64()).max().unwrap_or(0)) + 1;
            let list = array_mut(coco, "images");
            list.push(json!({ "id": id, "file_name": coco_file_name(project, image), "width": w, "height": h }));
            (list.len() - 1, id)
        }
    };
    let (w, h) = coco_size(coco, index, image).ok_or_else(|| format!("Não foi possível ler o tamanho de {}", image.display()))?;
    let (fw, fh) = (w as f32, h as f32);
    let kind = kind(project);
    // Uma máscara RLE não vira contorno sem perder detalhe: a imagem fica como está.
    let rle = coco["annotations"].as_array().into_iter().flatten().any(|a| {
        a.get("image_id").and_then(Value::as_i64) == Some(id) && a.get("segmentation").is_some_and(Value::is_object)
    });
    if rle && kind == Kind::Polygons {
        return Err("Esta imagem tem máscaras RLE no COCO: a aba Anotar não as edita (perderiam detalhe).".into());
    }
    let count = if kind == Kind::Points { schema(project).names.len() } else { 0 };
    let mut next = coco["annotations"].as_array().map_or(0, |a| a.iter().filter_map(|x| x.get("id")?.as_i64()).max().unwrap_or(0)) + 1;
    let list = array_mut(coco, "annotations");
    list.retain(|a| a.get("image_id").and_then(Value::as_i64) != Some(id));
    for b in boxes {
        let mut b = b.clone();
        if kind == Kind::Polygons {
            if b.polygon.len() < 3 {
                b.polygon = rect_polygon(&b);
            }
            fit_polygon(&mut b);
        }
        let bbox = [round2(b.x * fw), round2(b.y * fh), round2(b.w * fw), round2(b.h * fh)];
        let mut ann = json!({ "id": next, "image_id": id, "category_id": cats[b.class].0, "bbox": bbox, "area": round2(b.w * fw * b.h * fh), "iscrowd": 0 });
        next += 1;
        match kind {
            Kind::Polygons => {
                let px: Vec<(f32, f32)> = b.polygon.iter().map(|(x, y)| (x * fw, y * fh)).collect();
                let flat: Vec<f64> = px.iter().flat_map(|(x, y)| [round2(*x), round2(*y)]).collect();
                ann["segmentation"] = json!([flat]);
                ann["area"] = json!(round2(polygon_area(&px)));
            }
            Kind::Points => {
                let mut flat = Vec::new();
                let mut visible = 0;
                for k in 0..count.max(b.points.len()) {
                    let (x, y, v) = b.points.get(k).copied().unwrap_or((0.0, 0.0, 0.0));
                    if v > 0.0 {
                        visible += 1;
                        flat.extend([round2(x * fw), round2(y * fh), f64::from(v.round())]);
                    } else {
                        flat.extend([0.0, 0.0, 0.0]);
                    }
                }
                ann["keypoints"] = json!(flat);
                ann["num_keypoints"] = json!(visible);
            }
            Kind::Boxes => {}
        }
        list.push(ann);
    }
    Ok(())
}

/// Tira a imagem do COCO (volta a "não vista"), com as anotações dela.
fn forget_coco(project: &Project, coco: &mut Value, image: &Path) {
    let Some((index, id)) = coco_image(project, coco, image) else { return };
    array_mut(coco, "images").remove(index);
    array_mut(coco, "annotations").retain(|a| a.get("image_id").and_then(Value::as_i64) != Some(id));
}

/// Um projeto novo para anotar dentro do Lerdo: os `.txt` e o arquivo das classes na pasta do
/// projeto (um `data.yaml` nos pontos-chave, que guarda os pontos), e as imagens ainda não vistas
/// fora do treino.
pub fn prepare_new(project: &mut Project) -> Result<(), String> {
    let labels = project.dir().join("labels");
    std::fs::create_dir_all(&labels).map_err(|e| format!("Não foi possível criar {}: {e}", labels.display()))?;
    let classes = if project.task == Task::Keypoints { labels.join("data.yaml") } else { labels.join("classes.txt") };
    if !classes.is_file() {
        write_file(&classes, if project.task == Task::Keypoints { "names: []\n" } else { "" })?;
    }
    project.data.format = AnnFormat::Yolo;
    project.data.labels = labels.display().to_string();
    project.data.classes = classes.display().to_string();
    project.data.skip_unseen = true;
    Ok(())
}

// ---- A conta do desenho ----

/// Onde a imagem aparece na área (em pixels da área): a folha ampliada pelo zoom, com a imagem
/// inteira dentro dela (`contain`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mapping {
    pub origin: (f32, f32),
    pub size: (f32, f32),
}

impl Mapping {
    pub fn new(area: (f32, f32), view: Zoom, image: (u32, u32)) -> Option<Self> {
        let (iw, ih) = (image.0 as f32, image.1 as f32);
        if area.0 <= 0.0 || area.1 <= 0.0 || iw <= 0.0 || ih <= 0.0 {
            return None;
        }
        let sheet = (area.0 * view.scale, area.1 * view.scale);
        let fit = (sheet.0 / iw).min(sheet.1 / ih);
        let size = (iw * fit, ih * fit);
        let origin = (view.x + (sheet.0 - size.0) / 2.0, view.y + (sheet.1 - size.1) / 2.0);
        Some(Self { origin, size })
    }

    /// Um ponto da área em 0..1 da imagem (sem prender: fora da imagem passa de 0..1).
    pub fn to_norm(&self, p: (f32, f32)) -> (f32, f32) {
        ((p.0 - self.origin.0) / self.size.0, (p.1 - self.origin.1) / self.size.1)
    }

    pub fn to_area(&self, n: (f32, f32)) -> (f32, f32) {
        (self.origin.0 + n.0 * self.size.0, self.origin.1 + n.1 * self.size.1)
    }

    /// `px` pixels da área em 0..1 da imagem, em x e em y.
    pub fn tolerance(&self, px: f32) -> (f32, f32) {
        (px / self.size.0, px / self.size.1)
    }
}

/// Que parte da caixa o mouse pegou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Move,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// A borda ou o canto da caixa perto de `p` (`tol`: a distância, em 0..1 da imagem).
fn edge(b: &NormBox, p: (f32, f32), tol: (f32, f32)) -> Option<Handle> {
    let (x0, y0, x1, y1) = (b.x, b.y, b.x + b.w, b.y + b.h);
    let inside_x = p.0 >= x0 - tol.0 && p.0 <= x1 + tol.0;
    let inside_y = p.1 >= y0 - tol.1 && p.1 <= y1 + tol.1;
    if !inside_x || !inside_y {
        return None;
    }
    let (left, right) = ((p.0 - x0).abs() <= tol.0, (p.0 - x1).abs() <= tol.0);
    let (top, bottom) = ((p.1 - y0).abs() <= tol.1, (p.1 - y1).abs() <= tol.1);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => Handle::TopLeft,
        (_, true, true, _) => Handle::TopRight,
        (true, _, _, true) => Handle::BottomLeft,
        (_, true, _, true) => Handle::BottomRight,
        (true, ..) => Handle::Left,
        (_, true, ..) => Handle::Right,
        (_, _, true, _) => Handle::Top,
        (.., true) => Handle::Bottom,
        _ => return None,
    })
}

fn contains(b: &NormBox, p: (f32, f32)) -> bool {
    p.0 >= b.x && p.0 <= b.x + b.w && p.1 >= b.y && p.1 <= b.y + b.h
}

/// A caixa e a parte dela em `p`: primeiro as bordas da selecionada (para redimensionar), depois
/// as bordas e o miolo das outras (a menor primeiro: uma caixa dentro da outra continua alcançável).
pub fn hit(boxes: &[NormBox], selected: Option<usize>, p: (f32, f32), tol: (f32, f32)) -> Option<(usize, Handle)> {
    if let Some(i) = selected.filter(|i| *i < boxes.len()) {
        if let Some(h) = edge(&boxes[i], p, tol) {
            return Some((i, h));
        }
        if contains(&boxes[i], p) {
            return Some((i, Handle::Move));
        }
    }
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|a, b| (boxes[*a].w * boxes[*a].h).total_cmp(&(boxes[*b].w * boxes[*b].h)));
    order.into_iter().find(|i| contains(&boxes[*i], p)).map(|i| (i, Handle::Move))
}

/// A caixa `b` com a parte `handle` arrastada de `d` (em 0..1), presa na imagem. Passar uma
/// borda por cima da outra vira a caixa (o canto de cima vira o de baixo).
pub fn drag(b: &NormBox, handle: Handle, d: (f32, f32)) -> NormBox {
    let mut out = b.clone();
    if handle == Handle::Move {
        out.x = (b.x + d.0).clamp(0.0, 1.0 - b.w);
        out.y = (b.y + d.1).clamp(0.0, 1.0 - b.h);
        return out;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (b.x, b.y, b.x + b.w, b.y + b.h);
    use Handle::*;
    if matches!(handle, Left | TopLeft | BottomLeft) {
        x0 += d.0;
    }
    if matches!(handle, Right | TopRight | BottomRight) {
        x1 += d.0;
    }
    if matches!(handle, Top | TopLeft | TopRight) {
        y0 += d.1;
    }
    if matches!(handle, Bottom | BottomLeft | BottomRight) {
        y1 += d.1;
    }
    (out.x, out.y, out.w, out.h) = from_corners((x0, y0), (x1, y1));
    out
}

/// A caixa entre dois pontos quaisquer (0..1), presa na imagem: x, y, largura e altura.
pub fn from_corners(a: (f32, f32), b: (f32, f32)) -> (f32, f32, f32, f32) {
    let clamp = |v: f32| v.clamp(0.0, 1.0);
    let (x0, x1) = (clamp(a.0.min(b.0)), clamp(a.0.max(b.0)));
    let (y0, y1) = (clamp(a.1.min(b.1)), clamp(a.1.max(b.1)));
    (x0, y0, x1 - x0, y1 - y0)
}

/// O cursor de cada parte da caixa.
pub fn cursor(handle: Option<Handle>) -> aylis::prelude::CursorShape {
    use aylis::prelude::CursorShape as C;
    match handle {
        None => C::Crosshair,
        Some(Handle::Move) => C::Move,
        Some(Handle::Left | Handle::Right) => C::ResizeHorizontal,
        Some(Handle::Top | Handle::Bottom) => C::ResizeVertical,
        Some(Handle::TopLeft | Handle::BottomRight) => C::ResizeNwSe,
        Some(Handle::TopRight | Handle::BottomLeft) => C::ResizeNeSw,
    }
}

// ---- Contornos e pontos ----

/// O ponto está dentro do contorno (regra par-ímpar)?
pub fn inside_polygon(poly: &[(f32, f32)], p: (f32, f32)) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

/// A distância "em tolerâncias" (1: na borda da tolerância) entre dois pontos.
fn reach(a: (f32, f32), b: (f32, f32), tol: (f32, f32)) -> f32 {
    (((a.0 - b.0) / tol.0.max(f32::EPSILON)).powi(2) + ((a.1 - b.1) / tol.1.max(f32::EPSILON)).powi(2)).sqrt()
}

/// O vértice mais perto de `p`, dentro da tolerância.
pub fn near_vertex(poly: &[(f32, f32)], p: (f32, f32), tol: (f32, f32)) -> Option<usize> {
    poly.iter().enumerate().map(|(i, v)| (i, reach(*v, p, tol))).filter(|(_, d)| *d <= 1.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

/// O lado do contorno perto de `p` (o lado `i` vai do vértice `i` ao seguinte) e o ponto dele
/// mais perto de `p`, para pôr um vértice novo ali.
pub fn near_edge(poly: &[(f32, f32)], p: (f32, f32), tol: (f32, f32)) -> Option<(usize, (f32, f32))> {
    let n = poly.len();
    if n < 2 {
        return None;
    }
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx * dx + dy * dy;
            let t = if len > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
            let q = (a.0 + t * dx, a.1 + t * dy);
            (i, q, reach(q, p, tol))
        })
        .filter(|(_, _, d)| *d <= 1.0)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(i, q, _)| (i, q))
}

/// O ponto-chave marcado (visível ou escondido) mais perto de `p`, dentro da tolerância.
pub fn near_point(points: &[(f32, f32, f32)], p: (f32, f32), tol: (f32, f32)) -> Option<usize> {
    points
        .iter()
        .enumerate()
        .filter(|(_, k)| k.2 > 0.0)
        .map(|(i, k)| (i, reach((k.0, k.1), p, tol)))
        .filter(|(_, d)| *d <= 1.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// O contorno com `p` dentro (o menor primeiro: um dentro do outro continua alcançável).
pub fn hit_polygon(boxes: &[NormBox], p: (f32, f32)) -> Option<usize> {
    let mut order: Vec<usize> = (0..boxes.len()).filter(|i| inside_polygon(&boxes[*i].polygon, p)).collect();
    order.sort_by(|a, b| (boxes[*a].w * boxes[*a].h).total_cmp(&(boxes[*b].w * boxes[*b].h)));
    order.first().copied()
}

/// O objeto inteiro (a caixa, o contorno e os pontos) andado de `d`, sem sair da imagem.
pub fn shift_shape(b: &NormBox, d: (f32, f32)) -> NormBox {
    let dx = d.0.clamp(-b.x, 1.0 - b.x - b.w);
    let dy = d.1.clamp(-b.y, 1.0 - b.y - b.h);
    let mut out = b.clone();
    out.x += dx;
    out.y += dy;
    for v in &mut out.polygon {
        *v = (v.0 + dx, v.1 + dy);
    }
    for k in &mut out.points {
        if k.2 > 0.0 {
            *k = (k.0 + dx, k.1 + dy, k.2);
        }
    }
    out
}

/// Fecha um contorno sendo desenhado: tira os vértices repetidos em seguida (o duplo clique põe
/// dois) e pede pelo menos três.
pub fn close_polygon(points: &[(f32, f32)], tol: (f32, f32)) -> Option<Vec<(f32, f32)>> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    for p in points {
        if out.last().is_none_or(|last| reach(*last, *p, tol) > 0.5) {
            out.push(*p);
        }
    }
    while out.len() > 3 && reach(out[0], *out.last().expect("len"), tol) <= 0.5 {
        out.pop();
    }
    (out.len() >= 3).then_some(out)
}

/// O próximo ponto a marcar num objeto: o primeiro ainda fora a partir de `from` (dando a volta).
pub fn next_point(b: &NormBox, count: usize, from: usize) -> Option<usize> {
    (0..count).map(|k| (from + k) % count.max(1)).find(|k| b.points.get(*k).is_none_or(|p| p.2 <= 0.0))
}

/// Um caminho SVG pelos pontos (em pixels) e o retângulo que ele ocupa: o `Path` do Aylis estica
/// o caminho para o controle, então o controle vai no retângulo e o caminho começa em 0, 0.
/// `pieces`: os trechos (um contorno, ou as ligações do esqueleto); `closed` fecha cada um.
pub fn svg_path(pieces: &[Vec<(f32, f32)>], closed: bool) -> Option<((f32, f32, f32, f32), String)> {
    let all: Vec<(f32, f32)> = pieces.iter().flatten().copied().collect();
    if all.is_empty() {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in &all {
        (x0, y0, x1, y1) = (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y));
    }
    let mut data = String::new();
    for piece in pieces.iter().filter(|p| p.len() >= 2) {
        for (i, (x, y)) in piece.iter().enumerate() {
            data.push_str(&format!("{}{:.1} {:.1} ", if i == 0 { "M" } else { "L" }, x - x0, y - y0));
        }
        if closed {
            data.push_str("Z ");
        }
    }
    (!data.is_empty()).then(|| ((x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0)), data.trim_end().to_string()))
}

// ---- Desfazer e refazer ----

/// O estado de uma imagem antes de uma mudança: as caixas e se já tinha sido vista.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub image: PathBuf,
    pub boxes: Vec<NormBox>,
    pub seen: bool,
}

/// Quantas mudanças o desfazer guarda.
pub const HISTORY_MAX: usize = 200;

/// O desfazer e o refazer da aba Anotar (Ctrl+Z e Ctrl+Y), entre as imagens do projeto.
#[derive(Default)]
pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl History {
    /// Guarda o estado de antes de uma mudança nova (o refazer se perde).
    pub fn record(&mut self, before: Snapshot) {
        self.undo.push(before);
        if self.undo.len() > HISTORY_MAX {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// A imagem que o próximo desfazer muda.
    pub fn undo_image(&self) -> Option<&Path> {
        self.undo.last().map(|s| s.image.as_path())
    }

    pub fn redo_image(&self) -> Option<&Path> {
        self.redo.last().map(|s| s.image.as_path())
    }

    /// Volta uma mudança: `now` é o estado de agora da imagem dela (vai para o refazer).
    pub fn undo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let back = self.undo.pop()?;
        self.redo.push(now);
        Some(back)
    }

    pub fn redo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let back = self.redo.pop()?;
        self.undo.push(now);
        Some(back)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Volta a imagem ao estado guardado: grava as formas ou, se ela não tinha sido vista, tira o
/// `.txt` (o arquivo que a mudança criou; no COCO, a imagem sai da lista).
pub fn restore(project: &Project, state: &Snapshot) -> Result<(), String> {
    if state.seen {
        return write(project, &state.image, &state.boxes);
    }
    if is_coco(project) {
        let mut coco = load_coco(project)?;
        forget_coco(project, &mut coco, &state.image);
        return save_coco(project, &coco);
    }
    let path = label_path(project, &state.image);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Não foi possível desfazer em {}: {e}", path.display())),
    }
}
