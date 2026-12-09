//! Os eventos do form fraTreino: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Treino: as opções, o processo do Python, o gráfico e o ONNX gerado.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Instant;

use serde_json::{Value, json};

use crate::eta::Eta;
use crate::generated::{ChartSeries, FraTreino, FrmProjeto};
use crate::runs::{self, METRICS_FILE};
use crate::store::{self, LastRun, Task, ms_text};
use crate::worker::{self, Output, Process, num, text};
use crate::{pyenv, scan, session};

/// Quantas linhas de log a tela guarda.
const LOG_LINES: usize = 500;

/// Uma curva do gráfico: a chave da métrica no evento do worker, o nome e o eixo.
struct Curve {
    key: &'static str,
    label: &'static str,
    right: bool,
}

// O nome de cada curva diz para que lado é melhor: ↓ menor, ↑ maior.
const CLASSIFICATION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "val_acc", label: "Acurácia ↑", right: true },
];

const DETECTION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "map50_95", label: "mAP 50-95 ↑", right: true },
    Curve { key: "map50", label: "mAP 50 ↑", right: true },
];

/// Os eixos do gráfico, na dica do título dele.
pub fn how_to_read(task: Task) -> String {
    let right = match task {
        Task::Classification => "a acurácia",
        Task::MultiLabel | Task::Detection | Task::Segmentation | Task::Keypoints => "o mAP",
        Task::Anomaly => "o AUROC e o F1 (a anomalia treina numa passada só)",
        Task::Similarity => "o acerto da busca",
        Task::Motion => "o acerto e o F1 das janelas de tempo (o F1 sem o \"nada\")",
        Task::Tabular => "o acerto e o F1 (numa categoria) ou o R² (num número)",
        Task::Forecast => "nada (a curva é a do LightGBM; o resultado de cada modelo sai no registro, pelo MASE)",
        Task::Patterns => {
            return "Embaixo: o número de grupos testado (de 2 a 10).\n\
                    Direita: a silhueta de cada número, de −1 a 1 (↑ maior separa melhor; o Lerdo fica com a maior).\n\
                    Só com as linhas estranhas e o autoencoder: a perda por época, como numa rede."
                .to_string();
        }
    };
    format!(
        "Embaixo: a época (uma passada por todas as imagens).\n\
         Esquerda: a perda (↓ menor é melhor).\n\
         Direita: {right} na validação, de 0 a 1 (↑ maior é melhor).\n\
         Pare o mouse num item da legenda para saber o que ele é."
    )
}

/// O que é a curva `key`, na dica do item dela na legenda. `metric`: a última época, para dizer
/// de que é feita a perda.
pub fn explain(key: &str, task: Task, metric: Option<&Value>) -> String {
    let get = |key| metric.and_then(|v| num(v, key)).map(|x| store::decimal(x, 2));
    let scale = match (task, get("loss_guess"), get("loss_floor")) {
        (Task::Classification, Some(guess), Some(floor)) => {
            format!("\nNeste projeto, {guess} é o mesmo que chutar e {floor} é o mínimo possível.")
        }
        _ => String::new(),
    };
    match key {
        "train_loss" => {
            let parts = match (get("train_loss"), get("loss_class"), get("loss_position"), get("loss_overlap")) {
                (Some(total), Some(class), Some(position), Some(overlap)) => {
                    format!("\nNa última época: {total} = {class} (objeto) + {position} (posição) + {overlap} (encaixe da caixa).")
                }
                _ => String::new(),
            };
            format!("O erro do modelo nas imagens de treino, em pontos, sem unidade. Menor é melhor.{scale}{parts}")
        }
        "val_loss" => format!(
            "O erro nas imagens de validação, que não entram no treino. Menor é melhor.\n\
             Se ela sobe enquanto a do treino cai, o modelo está decorando as imagens.{scale}"
        ),
        "val_acc" => "A parte das imagens de validação com a categoria certa: 1 = acertou todas. Maior é melhor.".into(),
        "map50_95" => "O acerto na validação, exigindo caixas cada vez mais justas (encaixe de 50% a 95%). \
                       Vai de 0 a 1; maior é melhor."
            .into(),
        "map50" => "O acerto na validação, valendo a caixa com pelo menos 50% de encaixe. Vai de 0 a 1; maior é melhor.\n\
                    Não mede a confiança das caixas: veja na aba Testar."
            .into(),
        "val_map" => "A média, por rótulo, da precisão ao ordenar as imagens pela confiança (mAP). Vai de 0 a 1; maior é melhor.".into(),
        "val_f1" => "O equilíbrio entre não inventar rótulos e não esquecer nenhum, no limiar escolhido. Vai de 0 a 1; maior é melhor.".into(),
        "mask_map50_95" | "mask_map50" => "O acerto do contorno na validação: a sobreposição da máscara prevista com a anotada \
                                           (de 50% a 95%, ou pelo menos 50%). Vai de 0 a 1; maior é melhor."
            .into(),
        "kp_map50_95" | "kp_map50" => "O acerto dos pontos na validação (pela distância de cada ponto ao anotado, \
                                       relativa ao tamanho do objeto). Vai de 0 a 1; maior é melhor."
            .into(),
        "auroc" => "A chance de uma imagem com defeito ter nota maior que uma boa: 1 = separa todas; 0,5 = chute.\n\
                    Só aparece com imagens de defeito numa subpasta (o resto é \"boa\")."
            .into(),
        "f1" => "O equilíbrio entre achar os defeitos e não acusar peças boas, no limiar escolhido. Vai de 0 a 1.".into(),
        "val_recall1" => "A parte das imagens de validação cujo vizinho mais parecido é da mesma categoria. Maior é melhor.".into(),
        "val_recall5" => "A parte das imagens de validação com algum dos 5 vizinhos da mesma categoria. Maior é melhor.".into(),
        "val_map_r" => "A ordem da busca: quanto das R imagens mais parecidas (R = quantas há da categoria) são da \
                        mesma categoria. Vai de 0 a 1; maior é melhor."
            .into(),
        _ => String::new(),
    }
}

const MULTILABEL_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "val_map", label: "mAP ↑", right: true },
    Curve { key: "val_f1", label: "F1 ↑", right: true },
];

const SEGMENTATION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "mask_map50_95", label: "mAP do contorno 50-95 ↑", right: true },
    Curve { key: "mask_map50", label: "mAP do contorno 50 ↑", right: true },
    Curve { key: "map50", label: "mAP da caixa 50 ↑", right: true },
];

const KEYPOINT_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "kp_map50_95", label: "mAP dos pontos 50-95 ↑", right: true },
    Curve { key: "kp_map50", label: "mAP dos pontos 50 ↑", right: true },
    Curve { key: "map50", label: "mAP da caixa 50 ↑", right: true },
];

const ANOMALY_CURVES: &[Curve] = &[
    Curve { key: "auroc", label: "AUROC ↑", right: true },
    Curve { key: "f1", label: "F1 ↑", right: true },
];

const SIMILARITY_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_recall1", label: "Acerto no 1º vizinho ↑", right: true },
    Curve { key: "val_recall5", label: "Acerto nos 5 vizinhos ↑", right: true },
    Curve { key: "val_map_r", label: "mAP@R ↑", right: true },
];

const MOTION_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_acc", label: "Acerto das janelas ↑", right: true },
    Curve { key: "val_f1", label: "F1 dos movimentos ↑", right: true },
];

fn curves(task: Task) -> &'static [Curve] {
    match task {
        Task::Classification => CLASSIFICATION_CURVES,
        Task::MultiLabel => MULTILABEL_CURVES,
        Task::Detection => DETECTION_CURVES,
        Task::Segmentation => SEGMENTATION_CURVES,
        Task::Keypoints => KEYPOINT_CURVES,
        Task::Anomaly => ANOMALY_CURVES,
        Task::Similarity => SIMILARITY_CURVES,
        Task::Motion => MOTION_CURVES,
        Task::Tabular => TABULAR_CURVES,
        Task::Forecast => FORECAST_CURVES,
        Task::Patterns => PATTERN_CURVES,
    }
}

/// Padrões: a silhueta por número de grupos (ou a perda do autoencoder, sem os grupos).
const PATTERN_CURVES: &[Curve] = &[
    Curve { key: "silhouette", label: "Silhueta ↑", right: true },
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
];

/// Série: a perda (de quantil, na escala de cada janela) do LightGBM da mediana, por rodada.
const FORECAST_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
];

/// Tabela: a perda por rodada (nas árvores) ou por época (na rede); à direita, o acerto e o F1
/// numa categoria, o R² num número (a curva que não vem fica de fora).
const TABULAR_CURVES: &[Curve] = &[
    Curve { key: "train_loss", label: "Perda no treino ↓", right: false },
    Curve { key: "val_loss", label: "Perda na validação ↓", right: false },
    Curve { key: "val_acc", label: "Acerto ↑", right: true },
    Curve { key: "val_f1", label: "F1 ↑", right: true },
    Curve { key: "val_r2", label: "R² ↑", right: true },
];

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    process: Option<Process>,
    /// O começo do treino em andamento e a estimativa do fim.
    clock: Option<Instant>,
    /// Os segundos que ele já tinha treinado antes de parar e retomar.
    before: f64,
    eta: Eta,
    /// A época do último passo (na detecção a métrica de uma época chega no meio da seguinte).
    epoch: f64,
    stopping: bool,
    /// O worker já disse como terminou (`done` ou `error`).
    finished: bool,
    log: VecDeque<String>,
    /// O número de cada época no eixo X.
    epochs: Vec<String>,
    /// Os valores de cada curva, na ordem de `curves`.
    values: Vec<Vec<f64>>,
    /// Quais curvas já receberam algum valor.
    seen: Vec<bool>,
    /// A última época, para as dicas da legenda.
    metric: Option<Value>,
    /// Os eventos da legenda já estão ligados, e o item (a série) sob o mouse.
    legend_bound: bool,
    legend: usize,
    /// A pasta do treino em andamento (onde as métricas ficam gravadas).
    run_dir: Option<PathBuf>,
    /// A velocidade do ONNX medida no fim do treino em andamento (`avg_ms`, `avg_model_ms`,
    /// `images`, `device`), gravada no `run.json` dele.
    speed: Option<Value>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraTreino {
    /// A dica de cada item da legenda: o gráfico só tem uma, então o `lblLegenda` (vazio) vai para
    /// cima do item sob o mouse com a dica dele, e repassa o clique (que esconde a curva).
    fn bind_legend(&mut self, ui: &mut Ui) {
        if std::mem::replace(&mut self.data.legend_bound, true) {
            return;
        }
        let form = self.form.id;
        ui.on(self.chtMetricas.id, "on_pointer_move", move |ui, _, args| {
            if let EventArgs::Pointer(e) = args {
                let at = e.position;
                ui.with_form(form, move |f: &mut FraTreino, ui| f.legend_hint(ui, at));
            }
        });
        ui.on(self.lblLegenda.id, "on_click", move |ui, _, _| {
            ui.with_form(form, |f: &mut FraTreino, ui| {
                let index = f.data.legend;
                if let Some(chart) = ui.get_mut::<aylis::prelude::Chart>(f.chtMetricas.id) {
                    let hidden = chart.data().get(index).is_some_and(|s| s.hidden);
                    chart.set_series_visible(index, hidden);
                }
                ui.request_repaint();
            });
        });
    }

    fn legend_hint(&mut self, ui: &mut Ui, at: PointF) {
        let items = ui.get_mut::<aylis::prelude::Chart>(self.chtMetricas.id).map(|c| c.legend_items()).unwrap_or_default();
        let item = items.into_iter().find(|(r, _)| r.contains(at));
        self.lblLegenda.set_visible(ui, item.is_some());
        let Some((rect, index)) = item else { return };
        let task = session::task();
        // As séries do gráfico são só as curvas que já têm valor.
        let curve = curves(task).iter().zip(&self.data.seen).filter(|(_, seen)| **seen).nth(index);
        let hint = curve.map(|(c, _)| explain(c.key, task, self.data.metric.as_ref())).unwrap_or_default();
        self.data.legend = index;
        self.lblLegenda.set_left(ui, f64::from(rect.x));
        self.lblLegenda.set_top(ui, f64::from(rect.y));
        self.lblLegenda.set_width(ui, f64::from(rect.width));
        self.lblLegenda.set_height(ui, f64::from(rect.height));
        self.lblLegenda.set_hint(ui, hint);
    }

    /// As opções e o último treino do projeto recém-aberto.
    pub fn load(&mut self, ui: &mut Ui) {
        self.bind_legend(ui);
        let project = session::project();
        let models = store::models(project.task);
        let labels: Vec<&str> = models.iter().map(|m| m.label).collect();
        self.cbModelo.set_items(ui, &labels);
        let sizes: Vec<String> =
            store::IMAGE_SIZES.iter().map(|s| if *s == 0 { "O do modelo".into() } else { format!("{s} px") }).collect();
        self.cbTamanhoImagem.set_items(ui, &sizes);
        self.show_settings(ui, &project.train);

        self.show_onnx(ui);
        self.clear_run(ui);
        self.lblEtapa.set_text(ui, "Pronto para treinar.");
        self.show_last_run(ui);
    }

    /// Treinar só com os dados conferidos e sem outro treino em andamento.
    pub fn update_buttons(&mut self, ui: &mut Ui) {
        let running = session::training();
        self.btnTreinar.set_enabled(ui, !running && session::data_ok());
        // Com um treino parado no meio, o Parar vira Retomar.
        let resume = !running && runs::can_resume(&session::project());
        self.btnParar.set_text(ui, if resume { "Retomar" } else { "Parar" });
        self.btnParar.set_icon(ui, if resume { "fluent:arrow-clockwise" } else { "fluent:record-stop" });
        self.btnParar.set_enabled(ui, running || (resume && session::data_ok()));
        self.gbTreino.set_enabled(ui, !running);
    }

    /// O treino começou ou terminou: a página avisa as outras abas e a lista de projetos.
    fn notify(&mut self, ui: &mut Ui) {
        self.update_buttons(ui);
        ui.with_form(self.form.id, |f: &mut FrmProjeto, ui| f.training_changed(ui));
    }

    /// O gráfico, o log das épocas e a situação do último treino, lidos do `metrics.jsonl`
    /// que ele gravou (os treinos de antes desse arquivo ficam só com a situação).
    fn show_last_run(&mut self, ui: &mut Ui) {
        let Some(run) = session::project().last_run.clone() else { return };
        let path = session::project().run_dir(run.started).join(METRICS_FILE);
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                if let Ok(v) = serde_json::from_str::<Value>(line) {
                    self.on_metric(ui, &v);
                }
            }
            let lines: Vec<&str> = self.data.log.iter().map(String::as_str).collect();
            self.memLog.set_text(ui, lines.join("\n"));
        }
        let when = store::ago(run.started);
        let status = match run.status.as_str() {
            "done" => format!("concluído {when}"),
            "failed" => format!("falhou {when}"),
            "stopped" => format!("parado {when}"),
            _ => format!("interrompido {when}"),
        };
        let summary = if run.summary.is_empty() { String::new() } else { format!(" · {}", run.summary) };
        self.lblEtapa.set_text(ui, format!("Último treino: {status}{summary}"));
        if let Some(total) = runs::total_seconds(&session::project(), run.started) {
            self.lblTempo.set_text(ui, format!("Tempo total: {}", runs::duration(total)));
        }
        // Um treino parado fica com a barra na época em que estava.
        if run.status == "done" {
            self.pbTreino.set_value(ui, 1.0);
        }
    }

    /// O botão que abre a pasta do ONNX, com o caminho dele na dica.
    fn show_onnx(&mut self, ui: &mut Ui) {
        let project = session::project();
        let onnx = project.trained_onnx().or_else(|| Some(project.onnx_path()).filter(|p| p.is_file()));
        self.btnAbrirPasta.set_enabled(ui, onnx.is_some());
        let hint = onnx.map(|p| format!("{}\nAo lado: o .json com as classes e o pré-processamento.", p.display()));
        self.btnAbrirPasta.set_hint(ui, hint.unwrap_or_default());
    }

    /// Limpa o gráfico, o log e a barra para um treino novo.
    fn clear_run(&mut self, ui: &mut Ui) {
        let n = curves(session::task()).len();
        self.data.epochs.clear();
        self.data.metric = None;
        self.lblLegenda.set_visible(ui, false);
        self.data.values = vec![Vec::new(); n];
        self.data.seen = vec![false; n];
        self.data.log.clear();
        self.data.finished = false;
        self.data.stopping = false;
        self.data.speed = None;
        self.data.epoch = 0.0;
        self.lblTempo.set_text(ui, "");
        self.chtMetricas.set_series(ui, &[]);
        self.chtMetricas.set_labels(ui, &Vec::<String>::new());
        self.memLog.set_text(ui, "");
        self.lblComoLer.set_hint(ui, how_to_read(session::task()));
        self.pbTreino.set_value(ui, 0.0);
    }

    /// O que está na tela vira as opções de treino do projeto.
    fn read_settings(&self, ui: &Ui) -> store::TrainSettings {
        let models = store::models(session::task());
        let model = usize::try_from(self.cbModelo.item_index(ui)).ok().and_then(|i| models.get(i)).unwrap_or(&models[0]);
        let device = usize::try_from(self.cbDispositivo.item_index(ui)).ok().and_then(|i| store::DEVICES.get(i)).unwrap_or(&"auto");
        store::TrainSettings {
            model: model.key.to_string(),
            epochs: self.nbEpocas.value(ui).round().max(1.0) as u32,
            batch_size: self.nbLote.value(ui).round().max(1.0) as u32,
            lr: self.nbTaxa.value(ui).max(1e-7),
            device: device.to_string(),
            auto: self.cbDesempenho.item_index(ui) != 1,
            workers: self.nbProcessos.value(ui).round().max(0.0) as u32,
            cache: usize::try_from(self.cbMemoria.item_index(ui))
                .ok()
                .and_then(|i| store::CACHES.get(i))
                .unwrap_or(&"auto")
                .to_string(),
            image_size: usize::try_from(self.cbTamanhoImagem.item_index(ui))
                .ok()
                .and_then(|i| store::IMAGE_SIZES.get(i).copied())
                .unwrap_or(0),
            patience: self.nbParar.value(ui).round().max(0.0) as u32,
            validate_every: self.nbValidar.value(ui).round().max(1.0) as u32,
            full_precision: self.cbPrecisao.item_index(ui) == 1,
            accumulate: self.nbSomarLotes.value(ui).round().max(1.0) as u32,
            save_memory: self.cbEconomia.item_index(ui) == 1,
            default_augment: false,
            // As opções avançadas mudam na aba Avançado (e pelo MCP), não aqui.
            advanced: session::project().train.advanced.clone(),
        }
    }

    /// O job.json que o worker lê (veja `trainer/lerdo_trainer`).
    fn job(&self, run_dir: &std::path::Path) -> Value {
        let project = session::project();
        let p = &project;
        let t = &p.train;
        let data = p.data.job(p.task);
        // No automático o worker escolhe (0 e `auto`).
        let (batch, workers, cache) = if t.auto { (0, 0, "auto") } else { (t.batch_size, t.workers, t.cache.as_str()) };
        let precision = if !t.auto && t.full_precision { 32 } else { 16 };
        let mut train = json!({
            "epochs": t.epochs, "batch_size": batch, "lr": t.lr, "device": t.device, "workers": workers,
            "img_size": t.image_size, "patience": t.patience, "validate_every": t.validate_every,
            "precision": precision,
        });
        if p.task.boxes() {
            // O RF-DETR soma os lotes antes de cada passo: com 4, o lote efetivo fica 4x maior.
            train["size"] = json!(t.model);
            train["grad_accum_steps"] = json!(if t.auto { 4 } else { t.accumulate });
            train["save_memory"] = json!(!t.auto && t.save_memory);
        } else {
            train["model"] = json!(t.model);
            train["cache"] = json!(cache);
        }
        // As opções avançadas da tarefa (as outras não vão: o job mostra só o que vale).
        for spec in crate::options::for_task(p.task) {
            train[spec.key] = crate::options::get(&t.advanced, spec.key);
        }
        json!({
            "task": p.task.key(),
            "out_dir": run_dir,
            "onnx_path": p.onnx_path(),
            "data": data,
            "train": train,
            "base_models": store::base_models_dir(),
            "models_cache": store::app_dir().join("models"),
            "copies": if p.copies.enabled { json!(p.copies.active()) } else { Value::Null },
        })
    }

    /// O que falta para começar (ou retomar) um treino.
    fn check_ready() -> Result<(), String> {
        if !pyenv::status().is_some_and(|s| s.ready) || !pyenv::python_exe().is_file() {
            return Err("Prepare o ambiente de treino antes (botão Ambiente, na tela principal).".into());
        }
        if session::training() {
            return Err("Já há um treino em andamento.".into());
        }
        Ok(())
    }

    fn start(&mut self, ui: &mut Ui) -> Result<(), String> {
        Self::check_ready()?;
        if session::task().table() {
            pyenv::tables_ready()?;
        }
        let train = self.read_settings(ui);
        session::change(|p| p.train = train);
        let started = store::now();
        let run_dir: PathBuf = session::project().run_dir(started);
        std::fs::create_dir_all(&run_dir).map_err(|e| format!("Não foi possível criar {}: {e}", run_dir.display()))?;
        let mut job = self.job(&run_dir);
        let project = session::project();
        if project.task == Task::Motion {
            // De onde vêm os pontos do corpo, e o cache deles (a leitura dos vídeos é a parte cara).
            job["pose"] = crate::motion::pose_job(&project)?;
            job["pose_cache"] = json!(crate::motion::pose_cache(&project));
        }
        self.launch(ui, started, run_dir, &job, false)
    }

    /// Segue o último treino, parado no meio, da última época gravada e com as opções dele.
    fn resume(&mut self, ui: &mut Ui) -> Result<(), String> {
        Self::check_ready()?;
        let project = session::project();
        let started = project.last_run.as_ref().ok_or("Não há um treino para retomar.")?.started;
        let run_dir = project.run_dir(started);
        let text = std::fs::read_to_string(run_dir.join("job.json")).map_err(|e| format!("Não foi possível ler o treino parado: {e}"))?;
        let mut job: Value = serde_json::from_str(&text).map_err(|e| format!("Não foi possível ler o treino parado: {e}"))?;
        job["resume"] = json!(true);
        job["onnx_path"] = json!(project.onnx_path());
        self.launch(ui, started, run_dir, &job, true)
    }

    /// Abre o Python com o `job` e liga a tela nele. `resume`: o gráfico e o log continuam.
    fn launch(&mut self, ui: &mut Ui, started: u64, run_dir: PathBuf, job: &Value, resume: bool) -> Result<(), String> {
        let job_path = run_dir.join("job.json");
        let job = serde_json::to_string_pretty(job).map_err(|e| e.to_string())?;
        std::fs::write(&job_path, job).map_err(|e| format!("Não foi possível gravar o job: {e}"))?;
        crate::trainer::install()?;

        let mut cmd = pyenv::python();
        cmd.args(["-m", crate::trainer::PACKAGE, "train", "--job"]).arg(&job_path).current_dir(&run_dir);
        let (process, rx) = worker::spawn(cmd).map_err(|e| format!("Não foi possível iniciar o Python: {e}"))?;

        session::change(|p| p.last_run = Some(LastRun { started, status: "running".into(), ..Default::default() }));
        session::project().save()?;
        session::set_running(Some(session::project().id));
        self.data.process = Some(process);
        self.data.before = 0.0;
        if resume {
            self.data.finished = false;
            self.data.stopping = false;
            self.data.speed = None;
            self.data.before = runs::total_seconds(&session::project(), started).unwrap_or(0) as f64;
        } else {
            self.clear_run(ui);
        }
        self.data.run_dir = Some(run_dir);
        self.data.clock = Some(Instant::now());
        // Sem um treino anterior para saber quanto o ONNX leva, uns 10 segundos.
        self.data.eta = Eta::new(runs::export_seconds(&session::project()).unwrap_or(10) as f64);
        self.tmTempo.set_enabled(ui, true);
        self.show_time(ui);
        self.lblEtapa.set_text(ui, "Iniciando o Python...");
        self.notify(ui);

        let poster = ui.poster();
        let form = self.form.id;
        worker::forward(rx, move |batch| {
            poster.post_to(form, move |ui| {
                ui.with_form(form, move |f: &mut FraTreino, ui| f.on_output(ui, batch));
            });
        });
        Ok(())
    }

    /// Começa o treino do projeto aberto, como o botão Treinar.
    pub fn agent_start(&mut self, ui: &mut Ui) -> Result<Value, String> {
        if !session::data_ok() && session::listing().is_none() {
            // A conferência dos dados roda numa thread: aqui confere já, para não treinar dados quebrados.
            let summary = scan::scan(&session::project());
            if !summary.ok {
                return Err(format!("Os dados do projeto têm um problema:\n{}", summary.text));
            }
        }
        self.start(ui)?;
        let started = session::project().last_run.as_ref().map_or(0, |r| r.started);
        Ok(json!({ "started": started, "run_dir": self.data.run_dir }))
    }

    /// Para o treino em andamento, como o botão Parar.
    pub fn agent_stop(&mut self, ui: &mut Ui) -> Result<Value, String> {
        let process = self.data.process.clone().ok_or("Nenhum treino em andamento.")?;
        self.data.stopping = true;
        self.lblEtapa.set_text(ui, "Parando...");
        process.kill();
        Ok(json!({ "stopped": session::project().name }))
    }

    /// A etapa, a barra e o fim do log, se o projeto `id` é o aberto.
    pub fn agent_progress(&self, ui: &Ui, id: &str) -> Value {
        if session::project().id != id {
            return Value::Null;
        }
        let tail: Vec<&String> = self.data.log.iter().rev().take(30).collect();
        json!({
            "running": self.data.process.is_some(),
            "stage": self.lblEtapa.text(ui),
            "progress": self.pbTreino.value(ui),
            "elapsed_seconds": self.data.process.is_some().then(|| self.elapsed().round()),
            "remaining_seconds": self.data.process.as_ref().and_then(|_| self.data.eta.remaining(self.elapsed())).map(f64::round),
            "log_tail": tail.into_iter().rev().collect::<Vec<_>>(),
        })
    }

    /// Os segundos desde o começo do treino em andamento.
    fn elapsed(&self) -> f64 {
        self.data.clock.map_or(0.0, |c| self.data.before + c.elapsed().as_secs_f64())
    }

    /// O tempo que passou e o que falta (a cada segundo, pelo `tmTempo`).
    fn show_time(&mut self, ui: &mut Ui) {
        if self.data.clock.is_none() {
            return;
        }
        let elapsed = self.elapsed();
        let left = match self.data.eta.remaining(elapsed).map(|s| s.round() as u64) {
            None => "calculando...".to_string(),
            Some(0) => "terminando...".to_string(),
            Some(s) => format!("cerca de {}", runs::duration(s)),
        };
        self.lblTempo.set_text(ui, format!("Decorrido: {} · Restante: {left}", runs::duration(elapsed as u64)));
    }

    fn push_log(&mut self, line: String) {
        self.data.log.push_back(line);
        while self.data.log.len() > LOG_LINES {
            self.data.log.pop_front();
        }
    }

    fn on_output(&mut self, ui: &mut Ui, batch: Vec<Output>) {
        let mut log_changed = false;
        for out in batch {
            match out {
                Output::Line(line) => {
                    self.push_log(line);
                    log_changed = true;
                }
                Output::Event(event) => {
                    self.on_event(ui, &event);
                    log_changed = true;
                }
                Output::Exit(code) => {
                    self.on_exit(ui, code);
                    log_changed = true;
                }
            }
        }
        if log_changed {
            let text: Vec<&str> = self.data.log.iter().map(String::as_str).collect();
            self.memLog.set_text(ui, text.join("\n"));
            // O fim do log à vista: o `go_to_line` rola mesmo sem o foco (o `caret_line` não rola).
            let last = self.data.log.len().saturating_sub(1);
            if let Some(memo) = ui.get_mut::<aylis::prelude::Memo>(self.memLog.id) {
                memo.go_to_line(last);
            }
        }
    }

    fn on_event(&mut self, ui: &mut Ui, v: &Value) {
        match v.get("type").and_then(Value::as_str).unwrap_or_default() {
            "stage" => {
                let message = text(v, "message");
                self.push_log(format!("== {message}"));
                self.lblEtapa.set_text(ui, message);
                if text(v, "stage") == "export" {
                    self.data.eta.finishing(self.elapsed());
                    self.pbTreino.set_value(ui, 0.97);
                }
            }
            "resume" => {
                // As épocas depois do ponto gravado são refeitas.
                let done = num(v, "epoch").unwrap_or(0.0);
                self.data.eta.resumed(done);
                let keep = self.data.epochs.iter().take_while(|e| e.parse::<f64>().is_ok_and(|e| e <= done)).count();
                self.data.epochs.truncate(keep);
                self.data.values.iter_mut().for_each(|values| values.truncate(keep));
                self.data.epoch = done;
                if let Some(dir) = &self.data.run_dir {
                    runs::keep_epochs(dir, done);
                }
                self.push_log(format!("== Retomando depois da época {done}"));
            }
            // Série no tempo e Padrões: a linha "== Prever ..." (ou "== Procurar ...") que vem logo
            // depois já diz tudo.
            "dataset" if v.get("series").is_some() || v.get("mode").is_some() => {}
            "dataset" if v.get("columns").is_some() => {
                // Tabela: a coluna a prever, quantas colunas entram e as linhas de cada lado.
                let columns = v.get("columns").and_then(Value::as_array).map_or(0, Vec::len);
                let classes = v.get("classes").and_then(Value::as_array).map_or(0, Vec::len);
                let what = if classes > 0 { format!("{classes} categorias") } else { "um número".to_string() };
                self.push_log(format!(
                    "Dados: prever \"{}\" ({what}) com {columns} colunas; {} linhas para treinar e {} para validar.",
                    text(v, "target"),
                    crate::tables::thousands(v.get("train").and_then(Value::as_u64).unwrap_or(0)),
                    crate::tables::thousands(v.get("val").and_then(Value::as_u64).unwrap_or(0))
                ));
            }
            // A importância das colunas (tabela): fica na pasta do treino, para o Testar e o MCP.
            "importance" => {
                if let Some(dir) = &self.data.run_dir {
                    let _ = std::fs::write(dir.join(runs::IMPORTANCE_FILE), v.to_string());
                }
                for line in runs::importance_lines(v) {
                    self.push_log(line);
                }
            }
            "dataset" => {
                let classes = v.get("classes").and_then(Value::as_array).map_or(0, Vec::len);
                self.push_log(format!(
                    "Dados: {classes} classes, {} imagens para treinar e {} para validar.",
                    v.get("train").and_then(Value::as_u64).unwrap_or(0),
                    v.get("val").and_then(Value::as_u64).unwrap_or(0)
                ));
            }
            "progress" => {
                let (epoch, epochs) = (num(v, "epoch").unwrap_or(1.0), num(v, "epochs").unwrap_or(1.0).max(1.0));
                let (step, steps) = (num(v, "step").unwrap_or(0.0), num(v, "steps").unwrap_or(1.0).max(1.0));
                self.data.epoch = epoch;
                self.data.eta.progress(self.elapsed(), epoch, epochs, step / steps);
                self.pbTreino.set_value(ui, ((epoch - 1.0 + step / steps) / epochs * 0.95).clamp(0.0, 0.95));
                let loss = num(v, "loss").map_or(String::new(), |l| format!(" · perda {}", store::decimal(l, 4)));
                self.lblEtapa.set_text(ui, format!("Época {epoch}/{epochs} · passo {step}/{steps}{loss}"));
            }
            // O resultado por classe (a matriz de confusão, a precisão e o recall de cada uma):
            // fica na pasta do treino, para a aba Testar e o MCP.
            "per_class" => {
                if let Some(dir) = &self.data.run_dir {
                    let _ = std::fs::write(dir.join(runs::PER_CLASS_FILE), v.to_string());
                }
                for line in runs::per_class_lines(v) {
                    self.push_log(line);
                }
            }
            "metric" => {
                self.data.eta.epoch_done(self.elapsed(), num(v, "epoch").unwrap_or(0.0), num(v, "epochs").unwrap_or(1.0));
                self.on_metric(ui, v);
                if let Some(dir) = &self.data.run_dir {
                    use std::io::Write;
                    let file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(METRICS_FILE));
                    if let Ok(mut file) = file {
                        let _ = writeln!(file, "{v}");
                    }
                }
            }
            "done" => {
                self.data.finished = true;
                let onnx = text(v, "onnx");
                let percent = |key: &str, name: &str| num(v, key).map(|a| format!("{name} {}%", store::decimal(a * 100.0, 1)));
                let summary = match session::task() {
                    Task::Classification => percent("val_acc", "acurácia"),
                    Task::MultiLabel => num(v, "val_map").map(|m| format!("mAP {}", store::decimal(m, 3))),
                    Task::Detection => self.best("map50").map(|m| format!("mAP50 {}", store::decimal(m, 3))),
                    Task::Segmentation => self.best("mask_map50").map(|m| format!("mAP50 do contorno {}", store::decimal(m, 3))),
                    Task::Keypoints => self.best("kp_map50").map(|m| format!("mAP50 dos pontos {}", store::decimal(m, 3))),
                    Task::Anomaly => num(v, "auroc").map(|m| format!("AUROC {}", store::decimal(m, 3))),
                    Task::Similarity => percent("val_recall1", "acerto no 1º vizinho"),
                    Task::Motion => percent("val_f1", "F1 dos movimentos"),
                    Task::Tabular => percent("val_f1", "F1").or_else(|| num(v, "val_r2").map(|r| format!("R² {}", store::decimal(r, 3)))),
                    Task::Forecast => num(v, "mase").map(|m| format!("MASE {}", store::decimal(m, 3))),
                    Task::Patterns => {
                        let mut parts = Vec::new();
                        if let (Some(k), Some(s)) = (num(v, "groups"), num(v, "silhouette")) {
                            parts.push(format!("{k} grupos, silhueta {}", store::decimal(s, 2)));
                        }
                        if let Some(n) = num(v, "outliers") {
                            parts.push(format!("{} linhas estranhas", crate::tables::thousands(n as u64)));
                        }
                        if let Some(auc) = num(v, "auc") {
                            parts.push(format!("AUC {}", store::decimal(auc, 3)));
                        }
                        (!parts.is_empty()).then(|| parts.join(" · "))
                    }
                }
                .unwrap_or_default();
                // A velocidade medida no fim (vazia se não deu para medir) entra no resumo.
                let speed = v.get("speed").filter(|s| s.get("avg_ms").is_some()).cloned();
                let summary = match speed.as_ref().and_then(|s| num(s, "avg_ms")) {
                    Some(ms) if summary.is_empty() => format!("{} por imagem", ms_text(ms)),
                    Some(ms) => format!("{summary} · {} por imagem", ms_text(ms)),
                    None => summary,
                };
                self.data.speed = speed;
                self.pbTreino.set_value(ui, 1.0);
                self.lblEtapa.set_text(ui, format!("Pronto: o ONNX foi gerado · {summary}"));
                // O treino terminou, mas o modelo não aprendeu (acurácia no nível do chute).
                let warning = text(v, "warning");
                if !warning.is_empty() {
                    self.lblEtapa.set_text(ui, "Pronto, mas o modelo não aprendeu: veja o aviso.");
                    self.push_log(format!("== Aviso: {warning}"));
                    let _ = message_dlg(ui, &warning, DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
                }
                session::change_run(|run| {
                    run.status = "done".into();
                    run.onnx = onnx;
                    run.summary = summary;
                });
                self.show_onnx(ui);
            }
            "error" => {
                self.data.finished = true;
                let message = text(v, "message");
                for line in text(v, "detail").lines() {
                    self.push_log(line.to_string());
                }
                self.lblEtapa.set_text(ui, format!("Falhou: {message}"));
                session::change_run(|run| {
                    run.status = if self.data.stopping { "stopped".into() } else { "failed".into() };
                });
                if !self.data.stopping {
                    let _ = message_dlg(ui, &format!("O treino falhou.\n\n{message}"), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
                }
            }
            _ => {}
        }
    }

    fn best(&self, key: &str) -> Option<f64> {
        let i = curves(session::task()).iter().position(|c| c.key == key)?;
        if !self.data.seen.get(i).copied().unwrap_or(false) {
            return None;
        }
        self.data.values[i].iter().copied().fold(None, |best, v| Some(best.map_or(v, |b: f64| b.max(v))))
    }

    /// Fim de uma época: uma coluna nova no gráfico.
    fn on_metric(&mut self, ui: &mut Ui, v: &Value) {
        let (epoch, epochs) = (num(v, "epoch").unwrap_or(0.0), num(v, "epochs").unwrap_or(1.0).max(1.0));
        self.data.epochs.push(format!("{epoch}"));
        let defs = curves(session::task());
        let mut parts = Vec::new();
        for (i, curve) in defs.iter().enumerate() {
            let value = num(v, curve.key);
            if let Some(x) = value {
                // As épocas antes da primeira validação ficam com o valor dela.
                if !std::mem::replace(&mut self.data.seen[i], true) {
                    self.data.values[i].fill(x);
                }
                // No log, sem a seta do sentido (ela é para a legenda do gráfico).
                // Só a inicial vai a minúscula ("Perda" → "perda"), e não numa sigla ("mAP").
                let label = curve.label.trim_end_matches(['↓', '↑']).trim_end();
                let mut chars = label.chars();
                let name = match (chars.next(), chars.next()) {
                    (Some(first), Some(second)) if second.is_lowercase() => {
                        format!("{}{}", first.to_lowercase(), &label[first.len_utf8()..])
                    }
                    _ => label.to_string(),
                };
                parts.push(format!("{name} {}", store::decimal(x, 4)));
            }
            // Sem o valor nesta época: repete o anterior, para as curvas ficarem do mesmo tamanho.
            let fill = value.or_else(|| self.data.values[i].last().copied()).unwrap_or(0.0);
            self.data.values[i].push(fill);
        }
        let series: Vec<ChartSeries> = defs
            .iter()
            .enumerate()
            .filter(|(i, _)| self.data.seen[*i])
            .map(|(i, c)| ChartSeries {
                name: c.label.to_string(),
                values: self.data.values[i].clone(),
                right_axis: c.right,
                ..Default::default()
            })
            .collect();
        self.chtMetricas.set_labels(ui, &self.data.epochs);
        self.chtMetricas.set_series(ui, &series);
        self.data.metric = Some(v.clone());
        // A métrica atrasada não volta a barra nem a etapa, que já estão na época seguinte.
        // Nas árvores de uma tabela são rodadas (a rede da tabela também conta assim, para ler igual).
        let unit = if session::task().table() { "Rodada" } else { "Época" };
        // Padrões: cada ponto é um número de grupos testado.
        if session::task() == Task::Patterns && v.get("silhouette").is_some() {
            self.lblEtapa.set_text(ui, format!("Testando {epoch} grupos"));
            self.push_log(format!("{epoch} grupos: {}", parts.join(" · ")));
            return;
        }
        if epoch >= self.data.epoch {
            self.pbTreino.set_value(ui, (epoch / epochs * 0.95).clamp(0.0, 0.95));
            self.lblEtapa.set_text(ui, format!("{unit} {epoch}/{epochs} concluída"));
        }
        self.push_log(format!("{unit} {epoch}/{epochs}: {}", parts.join(" · ")));
    }

    /// O processo terminou: grava como foi e libera a tela.
    fn on_exit(&mut self, ui: &mut Ui, code: Option<i32>) {
        self.data.process = None;
        self.tmTempo.set_enabled(ui, false);
        self.lblTempo.set_text(ui, format!("Tempo total: {}", runs::duration(self.elapsed() as u64)));
        session::set_running(None);
        if !self.data.finished {
            let (status, message) = if self.data.stopping {
                ("stopped", "Treino parado.".to_string())
            } else {
                ("failed", format!("O Python terminou sem concluir (código {}).", code.map_or("?".into(), |c| c.to_string())))
            };
            self.lblEtapa.set_text(ui, message.clone());
            self.push_log(format!("== {message}"));
            session::change_run(|run| {
                run.status = status.into();
            });
        }
        if let Err(e) = session::project().save() {
            self.push_log(e);
        }
        let project = session::project();
        if let Some(run) = &project.last_run {
            runs::write_end(&project, run.started, &run.status, self.data.speed.take(), self.elapsed());
        }
        self.notify(ui);
    }

    /// Para o treino em andamento ou retoma o que parou no meio.
    pub fn btnParar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        let Some(process) = &self.data.process else { return self.resume(ui) };
        self.data.stopping = true;
        self.lblEtapa.set_text(ui, "Parando...");
        process.kill();
        Ok(())
    }

    pub fn btnTreinar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        if !runs::can_resume(&session::project()) {
            return self.start(ui);
        }
        let form = self.form.id;
        let question = "O último treino parou no meio e ainda dá para retomar.\n\nComeçar outro do zero? O parado não poderá mais ser retomado.";
        let _ = message_dlg(ui, question, DlgKind::Confirmation, &[ModalResult::Yes, ModalResult::No], move |ui, answer| {
            if answer == ModalResult::Yes {
                ui.with_form(form, |f: &mut FraTreino, ui| {
                    if let Err(e) = f.start(ui) {
                        let _ = message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
                    }
                });
            }
        });
        Ok(())
    }

    pub fn btnAbrirPasta_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = (ui, sender);
        // A pasta do ONNX do último treino (a pasta escolhida pode ter mudado depois dele).
        let last = session::project().trained_onnx().and_then(|p| p.parent().map(PathBuf::from));
        let dir = last.unwrap_or_else(|| session::project().onnx_dir());
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(dir);
        let _ = cmd.spawn();
    }

    pub fn cbDesempenho_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.show_performance(ui);
        self.mark_changed(ui);
    }

    /// As opções do desempenho só aparecem no manual.
    fn show_performance(&mut self, ui: &mut Ui) {
        // A tabela não tem imagens: sem o tamanho, a validação por época, o desempenho e a
        // memória das imagens. As árvores contam rodadas; a rede, épocas.
        let table = session::task().table();
        self.lyTamanhoImagem.set_visible(ui, !table);
        self.lyValidar.set_visible(ui, !table);
        self.lyDesempenho.set_visible(ui, !table);
        let rounds = match session::task() {
            Task::Forecast => "Rodadas (do LightGBM)",
            Task::Patterns => "Épocas (do autoencoder)",
            _ if table => "Rodadas (épocas na rede)",
            _ => "Épocas",
        };
        self.lblEpocas.set_text(ui, rounds);
        self.chtMetricas.set_title(
            ui,
            if session::task() == Task::Patterns {
                "A silhueta por número de grupos"
            } else if table {
                "Métricas por rodada"
            } else {
                "Métricas por época"
            },
        );
        if table {
            self.lyLoteProcessos.set_visible(ui, false);
            self.lyMemoria.set_visible(ui, false);
            self.lySomarEconomia.set_visible(ui, false);
            self.gbTreino.set_height(ui, 360.0);
            return;
        }
        let manual = self.cbDesempenho.item_index(ui) == 1;
        let classification = session::task() == Task::Classification;
        self.lyPrecisao.set_visible(ui, manual);
        self.lyLoteProcessos.set_visible(ui, manual);
        // O RF-DETR lê as imagens do disco a cada época; a classificação não soma lotes.
        self.lyMemoria.set_visible(ui, manual && classification);
        self.lySomarEconomia.set_visible(ui, manual && !classification);
        // 48: o Restaurar os padrões embaixo dos campos.
        self.gbTreino.set_height(ui, if manual { 568.0 } else { 424.0 });
    }

    pub fn tmTempo_timer(&mut self, ui: &mut Ui, sender: crate::generated::Timer) {
        let _ = sender;
        self.show_time(ui);
    }

    /// Os campos do treino na ordem da tela: o rótulo e o botão de voltar ao padrão de cada um.
    fn fields(&self) -> [(Field, crate::generated::Label, crate::generated::Button); 14] {
        [
            (Field::Model, self.lblModelo, self.btnModeloPadrao),
            (Field::Epochs, self.lblEpocas, self.btnEpocasPadrao),
            (Field::Lr, self.lblTaxa, self.btnTaxaPadrao),
            (Field::ImageSize, self.lblTamanhoImagem, self.btnTamanhoImagemPadrao),
            (Field::Device, self.lblDispositivo, self.btnDispositivoPadrao),
            (Field::Patience, self.lblParar, self.btnPararPadrao),
            (Field::ValidateEvery, self.lblValidar, self.btnValidarPadrao),
            (Field::Auto, self.lblDesempenho, self.btnDesempenhoPadrao),
            (Field::Precision, self.lblPrecisao, self.btnPrecisaoPadrao),
            (Field::Batch, self.lblLote, self.btnLotePadrao),
            (Field::Workers, self.lblProcessos, self.btnProcessosPadrao),
            (Field::Cache, self.lblMemoria, self.btnMemoriaPadrao),
            (Field::Accumulate, self.lblSomarLotes, self.btnSomarLotesPadrao),
            (Field::SaveMemory, self.lblEconomia, self.btnEconomiaPadrao),
        ]
    }

    /// Mostra as opções `t` nos campos (o modelo, os números e as listas).
    fn show_settings(&mut self, ui: &mut Ui, t: &store::TrainSettings) {
        let models = store::models(session::task());
        let model = models.iter().position(|m| m.key == t.model).unwrap_or(0);
        self.cbModelo.set_item_index(ui, model as i64);
        self.nbEpocas.set_value(ui, f64::from(t.epochs));
        self.nbLote.set_value(ui, f64::from(t.batch_size));
        self.nbTaxa.set_value(ui, t.lr);
        let device = store::DEVICES.iter().position(|d| *d == t.device).unwrap_or(0);
        self.cbDispositivo.set_item_index(ui, device as i64);
        self.cbDesempenho.set_item_index(ui, i64::from(!t.auto));
        self.nbProcessos.set_value(ui, f64::from(t.workers));
        let cache = store::CACHES.iter().position(|c| *c == t.cache).unwrap_or(0);
        self.cbMemoria.set_item_index(ui, cache as i64);
        let size = store::IMAGE_SIZES.iter().position(|s| *s == t.image_size).unwrap_or(0);
        self.cbTamanhoImagem.set_item_index(ui, size as i64);
        self.nbParar.set_value(ui, f64::from(t.patience));
        self.nbValidar.set_value(ui, f64::from(t.validate_every));
        self.cbPrecisao.set_item_index(ui, i64::from(t.full_precision));
        self.nbSomarLotes.set_value(ui, f64::from(t.accumulate));
        self.cbEconomia.set_item_index(ui, i64::from(t.save_memory));
        self.show_performance(ui);
        self.mark_changed(ui);
    }

    /// Marca os campos fora do padrão da tarefa: o rótulo em destaque e o botão de voltar ao
    /// padrão (a dica diz qual é). O Restaurar os padrões só fica ligado com algum fora.
    fn mark_changed(&mut self, ui: &mut Ui) {
        let task = session::task();
        let now = self.read_settings(ui);
        let defaults = store::TrainSettings::defaults(task);
        let mut any = false;
        for (field, label, button) in self.fields() {
            let changed = field.differs(&now, &defaults);
            any |= changed;
            label.set_text_color(ui, handles::ColorRef::token(if changed { "primary" } else { "text" }));
            label.set_font_weight(ui, changed.then_some(FontWeight::SemiBold));
            button.set_visible(ui, changed);
            button.set_hint(ui, format!("Voltar ao padrão: {}", field.text(&defaults, task)));
        }
        self.btnTreinoPadroes.set_enabled(ui, any);
    }

    pub fn btnCampoPadrao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let Some((field, _, _)) = self.fields().into_iter().find(|(_, _, b)| b.id == sender.id) else { return };
        let mut settings = self.read_settings(ui);
        field.restore(&mut settings, &store::TrainSettings::defaults(session::task()));
        self.show_settings(ui, &settings);
    }

    pub fn cbCampo_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        self.mark_changed(ui);
    }

    pub fn nbCampo_change(&mut self, ui: &mut Ui, sender: crate::generated::NumberBox, value: f64) {
        let _ = (sender, value);
        self.mark_changed(ui);
    }

    pub fn btnTreinoPadroes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        self.show_settings(ui, &store::TrainSettings::defaults(session::task()));
    }
}

/// Um campo da aba Treino, para comparar com o padrão e voltar a ele.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Model,
    Epochs,
    Lr,
    ImageSize,
    Device,
    Patience,
    ValidateEvery,
    Auto,
    Precision,
    Batch,
    Workers,
    Cache,
    Accumulate,
    SaveMemory,
}

impl Field {
    pub const ALL: [Field; 14] = [
        Field::Model,
        Field::Epochs,
        Field::Lr,
        Field::ImageSize,
        Field::Device,
        Field::Patience,
        Field::ValidateEvery,
        Field::Auto,
        Field::Precision,
        Field::Batch,
        Field::Workers,
        Field::Cache,
        Field::Accumulate,
        Field::SaveMemory,
    ];

    /// O campo em `a` é diferente do de `b` (a taxa, com folga para o arredondamento da tela).
    pub fn differs(self, a: &store::TrainSettings, b: &store::TrainSettings) -> bool {
        match self {
            Field::Model => a.model != b.model,
            Field::Epochs => a.epochs != b.epochs,
            Field::Lr => (a.lr - b.lr).abs() > b.lr.abs() * 1e-6,
            Field::ImageSize => a.image_size != b.image_size,
            Field::Device => a.device != b.device,
            Field::Patience => a.patience != b.patience,
            Field::ValidateEvery => a.validate_every != b.validate_every,
            Field::Auto => a.auto != b.auto,
            Field::Precision => a.full_precision != b.full_precision,
            Field::Batch => a.batch_size != b.batch_size,
            Field::Workers => a.workers != b.workers,
            Field::Cache => a.cache != b.cache,
            Field::Accumulate => a.accumulate != b.accumulate,
            Field::SaveMemory => a.save_memory != b.save_memory,
        }
    }

    /// Copia o campo de `from` para `to`.
    pub fn restore(self, to: &mut store::TrainSettings, from: &store::TrainSettings) {
        match self {
            Field::Model => to.model = from.model.clone(),
            Field::Epochs => to.epochs = from.epochs,
            Field::Lr => to.lr = from.lr,
            Field::ImageSize => to.image_size = from.image_size,
            Field::Device => to.device = from.device.clone(),
            Field::Patience => to.patience = from.patience,
            Field::ValidateEvery => to.validate_every = from.validate_every,
            Field::Auto => to.auto = from.auto,
            Field::Precision => to.full_precision = from.full_precision,
            Field::Batch => to.batch_size = from.batch_size,
            Field::Workers => to.workers = from.workers,
            Field::Cache => to.cache = from.cache.clone(),
            Field::Accumulate => to.accumulate = from.accumulate,
            Field::SaveMemory => to.save_memory = from.save_memory,
        }
    }

    /// O valor do campo como a tela mostra ("30", "0,0005", "Automático").
    pub fn text(self, t: &store::TrainSettings, task: Task) -> String {
        let yes_no = |b: bool| if b { "Sim" } else { "Não" }.to_string();
        match self {
            Field::Model => store::models(task).iter().find(|m| m.key == t.model).map_or(t.model.clone(), |m| m.label.to_string()),
            Field::Epochs => t.epochs.to_string(),
            Field::Lr => {
                let text = format!("{:.7}", t.lr);
                text.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
            }
            Field::ImageSize => if t.image_size == 0 { "o do modelo".into() } else { format!("{} px", t.image_size) },
            Field::Device => match t.device.as_str() {
                "gpu" => "GPU".into(),
                "cpu" => "CPU".into(),
                _ => "Automático".into(),
            },
            Field::Patience => t.patience.to_string(),
            Field::ValidateEvery => t.validate_every.to_string(),
            Field::Auto => if t.auto { "Automático".into() } else { "Manual".into() },
            Field::Precision => if t.full_precision { "32 bits".into() } else { "16 bits".into() },
            Field::Batch => t.batch_size.to_string(),
            Field::Workers => t.workers.to_string(),
            Field::Cache => match t.cache.as_str() {
                "gpu" => "Memória da GPU".into(),
                "ram" => "Memória do computador".into(),
                "disk" => "Arquivo temporário no disco".into(),
                _ => "Automático".into(),
            },
            Field::Accumulate => t.accumulate.to_string(),
            Field::SaveMemory => yes_no(t.save_memory),
        }
    }
}
