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
    ui.register_handler("frmPrincipal.lvProjetos_item_click", aylis::prelude::instances::form_handler(FrmPrincipal::lvProjetos_item_click));
    ui.register_handler("frmPrincipal.esVazio_action", aylis::prelude::instances::form_handler(FrmPrincipal::esVazio_action));
    ui.register_form_class("frmNovoProjeto", FrmNovoProjeto::bind);
    ui.register_handler("frmNovoProjeto.dlgPasta_select", aylis::prelude::instances::form_handler(FrmNovoProjeto::dlgPasta_select));
    ui.register_handler("frmNovoProjeto.dlgArquivo_select", aylis::prelude::instances::form_handler(FrmNovoProjeto::dlgArquivo_select));
    ui.register_handler("frmNovoProjeto.btnCriar_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnCriar_click));
    ui.register_handler("frmNovoProjeto.btnCancelar_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnCancelar_click));
    ui.register_handler("frmNovoProjeto.rgTipo_change", aylis::prelude::instances::form_handler(FrmNovoProjeto::rgTipo_change));
    ui.register_handler("frmNovoProjeto.btnPastaBase_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnPastaBase_click));
    ui.register_handler("frmNovoProjeto.rgFormato_change", aylis::prelude::instances::form_handler(FrmNovoProjeto::rgFormato_change));
    ui.register_handler("frmNovoProjeto.btnImagens_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnImagens_click));
    ui.register_handler("frmNovoProjeto.btnAnotacoes_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnAnotacoes_click));
    ui.register_handler("frmNovoProjeto.btnClasses_click", aylis::prelude::instances::form_handler(FrmNovoProjeto::btnClasses_click));
    ui.register_form_class("frmProjeto", FrmProjeto::bind);
    ui.register_handler("frmProjeto.tcProjeto_change", aylis::prelude::instances::form_handler(FrmProjeto::tcProjeto_change));
    ui.register_handler("frmProjeto.btnSalvarProjeto_click", aylis::prelude::instances::form_handler(FrmProjeto::btnSalvarProjeto_click));
    ui.register_handler("frmProjeto.btnDesfazerProjeto_click", aylis::prelude::instances::form_handler(FrmProjeto::btnDesfazerProjeto_click));
    ui.register_handler("frmProjeto.btnExcluir_click", aylis::prelude::instances::form_handler(FrmProjeto::btnExcluir_click));
    ui.register_handler("frmProjeto.btnVerificar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnVerificar_click));
    ui.register_handler("frmProjeto.btnAbrirCaminho_click", aylis::prelude::instances::form_handler(FrmProjeto::btnAbrirCaminho_click));
    ui.register_handler("frmProjeto.btnPastaBase_click", aylis::prelude::instances::form_handler(FrmProjeto::btnPastaBase_click));
    ui.register_handler("frmProjeto.rgFormato_change", aylis::prelude::instances::form_handler(FrmProjeto::rgFormato_change));
    ui.register_handler("frmProjeto.btnImagens_click", aylis::prelude::instances::form_handler(FrmProjeto::btnImagens_click));
    ui.register_handler("frmProjeto.btnAnotacoes_click", aylis::prelude::instances::form_handler(FrmProjeto::btnAnotacoes_click));
    ui.register_handler("frmProjeto.btnClasses_click", aylis::prelude::instances::form_handler(FrmProjeto::btnClasses_click));
    ui.register_handler("frmProjeto.btnOnnxDir_click", aylis::prelude::instances::form_handler(FrmProjeto::btnOnnxDir_click));
    ui.register_handler("frmProjeto.cbFiltro_change", aylis::prelude::instances::form_handler(FrmProjeto::cbFiltro_change));
    ui.register_handler("frmProjeto.pgGaleria_change", aylis::prelude::instances::form_handler(FrmProjeto::pgGaleria_change));
    ui.register_handler("frmProjeto.chkCopias_change", aylis::prelude::instances::form_handler(FrmProjeto::chkCopias_change));
    ui.register_handler("frmProjeto.btnNovaCopia_click", aylis::prelude::instances::form_handler(FrmProjeto::btnNovaCopia_click));
    ui.register_handler("frmProjeto.btnDuplicarCopia_click", aylis::prelude::instances::form_handler(FrmProjeto::btnDuplicarCopia_click));
    ui.register_handler("frmProjeto.btnRemoverCopia_click", aylis::prelude::instances::form_handler(FrmProjeto::btnRemoverCopia_click));
    ui.register_handler("frmProjeto.lvCopias_change", aylis::prelude::instances::form_handler(FrmProjeto::lvCopias_change));
    ui.register_handler("frmProjeto.nbFiltro_change", aylis::prelude::instances::form_handler(FrmProjeto::nbFiltro_change));
    ui.register_handler("frmProjeto.cbEspelhar_change", aylis::prelude::instances::form_handler(FrmProjeto::cbEspelhar_change));
    ui.register_handler("frmProjeto.edtCantos_change", aylis::prelude::instances::form_handler(FrmProjeto::edtCantos_change));
    ui.register_handler("frmProjeto.chkPretoBranco_change", aylis::prelude::instances::form_handler(FrmProjeto::chkPretoBranco_change));
    ui.register_handler("frmProjeto.btnOutraImagem_click", aylis::prelude::instances::form_handler(FrmProjeto::btnOutraImagem_click));
    ui.register_handler("frmProjeto.cbDesempenho_change", aylis::prelude::instances::form_handler(FrmProjeto::cbDesempenho_change));
    ui.register_handler("frmProjeto.btnParar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnParar_click));
    ui.register_handler("frmProjeto.btnTreinar_click", aylis::prelude::instances::form_handler(FrmProjeto::btnTreinar_click));
    ui.register_handler("frmProjeto.btnAbrirPasta_click", aylis::prelude::instances::form_handler(FrmProjeto::btnAbrirPasta_click));
    ui.register_handler("frmProjeto.btnEscolherTeste_click", aylis::prelude::instances::form_handler(FrmProjeto::btnEscolherTeste_click));
    ui.register_handler("frmProjeto.btnTestarAmostra_click", aylis::prelude::instances::form_handler(FrmProjeto::btnTestarAmostra_click));
    ui.register_handler("frmProjeto.cbMetricaComp_change", aylis::prelude::instances::form_handler(FrmProjeto::cbMetricaComp_change));
    ui.register_handler("frmProjeto.cdsTreinos_after_scroll", aylis::prelude::instances::form_handler(FrmProjeto::cdsTreinos_after_scroll));
    ui.register_handler("frmProjeto.dlgTeste_select", aylis::prelude::instances::form_handler(FrmProjeto::dlgTeste_select));
    ui.register_handler("frmProjeto.dlgProjeto_select", aylis::prelude::instances::form_handler(FrmProjeto::dlgProjeto_select));
    ui.register_form_class("frmAmbiente", FrmAmbiente::bind);
    ui.register_handler("frmAmbiente.form_show", aylis::prelude::instances::form_handler(FrmAmbiente::form_show));
    ui.register_handler("frmAmbiente.form_close_query", aylis::prelude::instances::form_handler(FrmAmbiente::form_close_query));
    ui.register_handler("frmAmbiente.btnPreparar_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnPreparar_click));
    ui.register_handler("frmAmbiente.chkMcp_change", aylis::prelude::instances::form_handler(FrmAmbiente::chkMcp_change));
    ui.register_handler("frmAmbiente.nbPortaMcp_change", aylis::prelude::instances::form_handler(FrmAmbiente::nbPortaMcp_change));
    ui.register_handler("frmAmbiente.btnClaudeDesktop_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnClaudeDesktop_click));
    ui.register_form_class("fraMiniatura", FraMiniatura::bind);
    ui.register_form_class("fraCaixa", FraCaixa::bind);
}
