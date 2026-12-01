//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/novo_projeto.rs"]
pub mod novo_projeto;

#[path = "../src/forms/projeto.rs"]
pub mod projeto;

#[path = "../src/forms/ambiente.rs"]
pub mod ambiente;

#[path = "../src/forms/framiniatura.rs"]
pub mod framiniatura;

#[path = "../src/forms/fracaixa.rs"]
pub mod fracaixa;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.form_show", aylis::prelude::instances::form_handler(FrmPrincipal::form_show));
    ui.register_handler("frmPrincipal.form_close_query", aylis::prelude::instances::form_handler(FrmPrincipal::form_close_query));
    ui.register_handler("frmPrincipal.btnNovo_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnNovo_click));
    ui.register_handler("frmPrincipal.btnAmbiente_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAmbiente_click));
    ui.register_handler("frmPrincipal.btnExcluir_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnExcluir_click));
    ui.register_handler("frmPrincipal.lvProjetos_change", aylis::prelude::instances::form_handler(FrmPrincipal::lvProjetos_change));
    ui.register_handler("frmPrincipal.lvProjetos_item_click", aylis::prelude::instances::form_handler(FrmPrincipal::lvProjetos_item_click));
    ui.register_handler("frmPrincipal.esVazio_action", aylis::prelude::instances::form_handler(FrmPrincipal::esVazio_action));
    ui.register_form_class("frmNovoProjeto", FrmNovoProjeto::bind);
    ui.register_handler("frmNovoProjeto.btnCriar_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnCriar_click));
    ui.register_handler("frmNovoProjeto.btnCancelar_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnCancelar_click));
    ui.register_handler("frmNovoProjeto.rgTipo_change", aylis::prelude::instances::form_handler(FrmNovoProjeto::rgTipo_change));
    ui.register_handler("frmNovoProjeto.btnPastaBase_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnPastaBase_click));
    ui.register_handler("frmNovoProjeto.rgFormato_change", aylis::prelude::instances::form_handler(FrmNovoProjeto::rgFormato_change));
    ui.register_handler("frmNovoProjeto.btnImagens_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnImagens_click));
    ui.register_handler("frmNovoProjeto.btnAnotacoes_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnAnotacoes_click));
    ui.register_handler("frmNovoProjeto.btnClasses_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnClasses_click));
    ui.register_handler("frmNovoProjeto.dlgPasta_select", aylis::prelude::instances::form_handler(FrmNovoProjeto::dlgPasta_select));
    ui.register_handler("frmNovoProjeto.dlgArquivo_select", aylis::prelude::instances::form_handler(FrmNovoProjeto::dlgArquivo_select));
    ui.register_form_class("frmProjeto", FrmProjeto::bind);
    ui.register_handler("frmProjeto.tcProjeto_change", aylis::prelude::instances::form_handler(FrmProjeto::tcProjeto_change));
    ui.register_handler("frmProjeto.btnVerificar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnVerificar_click));
    ui.register_handler("frmProjeto.btnParar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnParar_click));
    ui.register_handler("frmProjeto.btnTreinar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnTreinar_click));
    ui.register_handler("frmProjeto.btnAbrirPasta_click", aylis::prelude::instances::form_handler(FrmProjeto::btnAbrirPasta_click));
    ui.register_handler("frmProjeto.cbFiltro_change", aylis::prelude::instances::form_handler(FrmProjeto::cbFiltro_change));
    ui.register_handler("frmProjeto.pgGaleria_change", aylis::prelude::instances::form_handler(FrmProjeto::pgGaleria_change));
    ui.register_handler("frmProjeto.btnEscolherTeste_click", aylis::prelude::instances::form_handler(FrmProjeto::btnEscolherTeste_click));
    ui.register_handler("frmProjeto.btnTestarAmostra_click", aylis::prelude::instances::form_handler(FrmProjeto::btnTestarAmostra_click));
    ui.register_handler("frmProjeto.cbMetricaComp_change", aylis::prelude::instances::form_handler(FrmProjeto::cbMetricaComp_change));
    ui.register_handler("frmProjeto.cdsTreinos_after_scroll", aylis::prelude::instances::form_handler(FrmProjeto::cdsTreinos_after_scroll));
    ui.register_handler("frmProjeto.dlgTeste_select", aylis::prelude::instances::form_handler(FrmProjeto::dlgTeste_select));
    ui.register_form_class("frmAmbiente", FrmAmbiente::bind);
    ui.register_handler("frmAmbiente.form_show", aylis::prelude::instances::form_handler(FrmAmbiente::form_show));
    ui.register_handler("frmAmbiente.form_close_query", aylis::prelude::instances::form_handler(FrmAmbiente::form_close_query));
    ui.register_handler("frmAmbiente.btnPreparar_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnPreparar_click));
    ui.register_form_class("fraMiniatura", FraMiniatura::bind);
    ui.register_form_class("fraCaixa", FraCaixa::bind);
}
