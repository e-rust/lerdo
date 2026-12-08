//! Os campos fora do padrão (marcados na tela) e o voltar ao padrão, no Treino e no Avançado.

use lerdo::generated::fratreino::Field;
use lerdo::options;
use lerdo::store::{Advanced, Task, TrainSettings};
use serde_json::{Map, json};

/// Um valor de treino com todos os campos diferentes do padrão.
fn all_changed(task: Task) -> TrainSettings {
    let d = TrainSettings::defaults(task);
    let other_model = lerdo::store::models(task).iter().map(|m| m.key).find(|k| *k != d.model).unwrap_or("outro");
    TrainSettings {
        model: other_model.into(),
        epochs: d.epochs + 1,
        lr: d.lr * 2.0,
        image_size: if d.image_size == 0 { 512 } else { 0 },
        device: "cpu".into(),
        patience: d.patience + 3,
        validate_every: d.validate_every + 1,
        auto: !d.auto,
        full_precision: !d.full_precision,
        batch_size: d.batch_size + 1,
        workers: d.workers + 2,
        cache: "disk".into(),
        accumulate: d.accumulate + 1,
        save_memory: !d.save_memory,
        ..d
    }
}

#[test]
fn cada_campo_do_treino_marca_e_volta_ao_padrao() {
    for task in Task::ALL {
        let defaults = TrainSettings::defaults(task);
        for field in Field::ALL {
            assert!(!field.differs(&defaults, &defaults), "{field:?} marcado no padrão ({task:?})");
            assert!(!field.text(&defaults, task).is_empty(), "{field:?} sem texto do padrão");
        }
        let mut changed = all_changed(task);
        for field in Field::ALL {
            assert!(field.differs(&changed, &defaults), "{field:?} não marcado fora do padrão ({task:?})");
            field.restore(&mut changed, &defaults);
            assert!(!field.differs(&changed, &defaults), "{field:?} não voltou ao padrão ({task:?})");
        }
    }
}

#[test]
fn taxa_arredondada_pela_tela_continua_no_padrao() {
    let defaults = TrainSettings::defaults(Task::Classification);
    let shown = TrainSettings { lr: defaults.lr * (1.0 + 1e-9), ..defaults.clone() };
    assert!(!Field::Lr.differs(&shown, &defaults));
    assert_eq!(Field::Lr.text(&defaults, Task::Classification), "0,0005");
}

#[test]
fn opcoes_avancadas_fora_do_padrao() {
    for task in Task::ALL {
        let mut advanced = Advanced::defaults(task);
        assert!(options::changed(&advanced, task).is_empty(), "{task:?}: opção marcada no padrão");
        // Muda a primeira opção numérica da tarefa: só ela fica marcada.
        let Some(spec) = options::for_task(task).into_iter().find(|s| options::get(&advanced, s.key).is_number()) else {
            continue;
        };
        let value = options::get(&advanced, spec.key).as_f64().unwrap();
        let mut changes = Map::new();
        changes.insert(spec.key.into(), json!(value + 1.0));
        options::apply(&mut advanced, task, &changes).unwrap();
        let now = options::get(&advanced, spec.key);
        if options::is_changed(spec, task, &now) {
            let marked: Vec<_> = options::changed(&advanced, task).iter().map(|s| s.key).collect();
            assert_eq!(marked, vec![spec.key], "{task:?}");
        }
    }
}
