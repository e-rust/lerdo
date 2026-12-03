//! As receitas da aba Cópias: o recorte e os projetos gravados antes dele.

use lerdo::store::{Recipe, TrainSettings};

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
}
