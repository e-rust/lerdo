//! A cadeia de modelos: a detecção (ou a segmentação, ou os pontos-chave) acha o objeto, e o
//! recorte de cada caixa vai para o modelo de outro projeto: a classificação, os vários rótulos,
//! a semelhança ou a anomalia (achar o rosto e dizer quem é). Nos pontos-chave, o recorte pode
//! ser endireitado antes: os dois pontos escolhidos ficam na horizontal (os olhos de um rosto).
//!
//! A escolha fica no projeto (`Project::chain`); o teste (a aba Testar e o `predict` do MCP)
//! manda o segundo ONNX no job, e o worker (`predict.py`) responde o resultado de cada caixa.

use serde_json::{Value, json};

use crate::store::{self, Chain, Project, Task};

/// As tarefas que recebem um recorte (uma resposta por imagem).
pub const TASKS: [Task; 4] = [Task::Classification, Task::MultiLabel, Task::Similarity, Task::Anomaly];

/// Quantas caixas por imagem passam pelo segundo modelo, no máximo (as de maior confiança).
pub const MAX_BOXES: usize = 20;

/// O projeto pode começar uma cadeia (o primeiro modelo acha caixas).
pub fn starts(project: &Project) -> bool {
    project.task.boxes()
}

/// Os projetos que podem receber os recortes: das tarefas de uma resposta e com um treino pronto.
pub fn candidates(project: &Project) -> Vec<Project> {
    let mut list: Vec<Project> =
        store::list().into_iter().filter(|p| p.id != project.id && TASKS.contains(&p.task) && p.trained_onnx().is_some()).collect();
    list.sort_by_key(|p| p.name.to_lowercase());
    list
}

/// Os dois pontos de "1-2" (contados a partir de 1) como índices (de 0). Vazio: `None`.
/// `count`: quantos pontos o projeto tem, para conferir.
pub fn parse_align(text: &str, count: Option<usize>) -> Result<Option<(usize, usize)>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = text.split(['-', ',', ' ', ';']).filter(|p| !p.is_empty()).collect();
    let wrong = || format!("\"{text}\": escreva os dois pontos assim: 1-2.");
    let [a, b] = parts.as_slice() else { return Err(wrong()) };
    let (a, b): (usize, usize) = (a.parse().map_err(|_| wrong())?, b.parse().map_err(|_| wrong())?);
    if a == 0 || b == 0 || a == b {
        return Err(wrong());
    }
    if let Some(n) = count
        && (a > n || b > n)
    {
        return Err(format!("O projeto tem {n} pontos: escolha dois de 1 a {n}."));
    }
    Ok(Some((a - 1, b - 1)))
}

/// A parte do job do teste com o segundo modelo (`None`: sem cadeia). Erro: o projeto escolhido
/// sumiu, ainda não treinou ou os pontos não servem.
pub fn job(project: &Project, chain: &Chain) -> Result<Option<Value>, String> {
    if chain.project.is_empty() || !starts(project) {
        return Ok(None);
    }
    let next = store::list()
        .into_iter()
        .find(|p| p.id == chain.project)
        .ok_or("O projeto da cadeia não existe mais: escolha outro na aba Testar.")?;
    if !TASKS.contains(&next.task) {
        return Err(format!("{} é de {}: a cadeia precisa de classificação, vários rótulos, semelhança ou anomalia.", next.name, next.task.label()));
    }
    let onnx = next.trained_onnx().ok_or_else(|| format!("{} ainda não tem um modelo treinado.", next.name))?;
    let align = if project.task == Task::Keypoints {
        let count = crate::annotate::schema(project).names.len();
        parse_align(&chain.align, (count > 0).then_some(count))?
    } else {
        None
    };
    Ok(Some(json!({
        "onnx": onnx,
        "name": next.name,
        "task": next.task.key(),
        "margin": chain.margin.clamp(0.0, 1.0),
        "align": align.map(|(a, b)| json!([a, b])),
        "max_boxes": MAX_BOXES,
    })))
}
