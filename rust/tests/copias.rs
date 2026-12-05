//! As receitas da aba Cópias: o recorte e os projetos gravados antes dele.

use lerdo::store::{DataSource, Project, Recipe, Task, TrainSettings};

#[test]
fn recorte_no_rotulo_e_neutro_ignorado() {
    let crop = Recipe { crop_min: 50.0, crop_max: 60.0, crop_anchor: "topo".into(), ..Recipe::default() };
    assert!(crop.is_active());
    assert_eq!(crop.label(), "recorte 50–60% · topo");
    // O lugar do recorte sozinho não muda nada.
    assert!(!Recipe { crop_anchor: "base".into(), ..Recipe::default() }.is_active());
    assert!(!Recipe::default().is_active());
}

#[test]
fn projeto_antigo_abre_sem_os_campos_novos() {
    let recipe: Recipe = serde_json::from_str(r#"{"rotate": 45.0, "gray": true}"#).unwrap();
    assert_eq!((recipe.crop_min, recipe.crop_max), (100.0, 100.0));
    let train: TrainSettings = serde_json::from_str(r#"{"model": "nano", "batch_size": 4}"#).unwrap();
    assert!(train.auto && train.cache == "auto" && train.default_augment);
    assert_eq!((train.image_size, train.patience, train.validate_every, train.accumulate), (0, 0, 1, 4));
}

#[test]
fn projeto_novo_ja_vem_com_copias() {
    let labels = |task| {
        let p = Project::new("a".into(), task, DataSource::default());
        assert!(p.copies.enabled);
        p.copies.active().iter().map(|r| r.label()).collect::<Vec<_>>()
    };
    assert_eq!(labels(Task::Detection), ["espelho horizontal", "tamanho 60–100%"]);
    assert_eq!(
        labels(Task::Classification),
        ["espelho horizontal", "brilho +20% · contraste +20% · saturação +20%", "brilho -20% · contraste -20% · saturação -20%"]
    );
}

#[test]
fn projeto_antigo_troca_a_variacao_por_copias_uma_vez() {
    let mut old: Project = serde_json::from_str(r#"{"task": "detection", "train": {"model": "nano"}}"#).unwrap();
    assert!(old.convert_default_augment());
    assert_eq!(old.copies.recipes.len(), 2);
    // Quem apagar as cópias depois fica sem elas.
    old.copies.recipes.clear();
    let mut saved: Project = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert!(!saved.convert_default_augment() && saved.copies.recipes.is_empty());
    // A variação desligada e as cópias do usuário ficam como estão.
    let mut off: Project = serde_json::from_str(r#"{"train": {"default_augment": false}}"#).unwrap();
    assert!(!off.convert_default_augment() && off.copies.recipes.is_empty());
    let mut own: Project = serde_json::from_str(r#"{"copies": {"enabled": true, "recipes": [{"rotate": 45.0}]}}"#).unwrap();
    assert!(own.convert_default_augment() && own.copies.recipes.len() == 1 && own.copies.recipes[0].rotate == 45.0);
}
