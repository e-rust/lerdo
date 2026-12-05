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

#[path = "../src/forms/fradados.rs"]
pub mod fradados;

#[path = "../src/forms/fragaleria.rs"]
pub mod fragaleria;

#[path = "../src/forms/fracopias.rs"]
pub mod fracopias;

#[path = "../src/forms/fratreino.rs"]
pub mod fratreino;

#[path = "../src/forms/fratestar.rs"]
pub mod fratestar;

#[path = "../src/forms/fracomparar.rs"]
pub mod fracomparar;

#[path = "../src/forms/frazoom.rs"]
pub mod frazoom;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.form_show", aylis::prelude::instances::form_handler(FrmPrincipal::form_show));
    ui.register_handler("frmPrincipal.form_close_query", aylis::prelude::instances::form_handler(FrmPrincipal::form_close_query));
    ui.register_handler("frmPrincipal.btnNovo_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnNovo_click));
    ui.register_handler("frmPrincipal.btnAmbiente_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAmbiente_click));
    ui.register_handler("frmPrincipal.lvProjetos_item_click", aylis::prelude::instances::form_handler(FrmPrincipal::lvProjetos_item_click));
    ui.register_handler("frmPrincipal.tcPaginas_key_down", aylis::prelude::instances::form_handler(FrmPrincipal::tcPaginas_key_down));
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
    ui.register_form_class("frmAmbiente", FrmAmbiente::bind);
    ui.register_handler("frmAmbiente.form_show", aylis::prelude::instances::form_handler(FrmAmbiente::form_show));
    ui.register_handler("frmAmbiente.form_close_query", aylis::prelude::instances::form_handler(FrmAmbiente::form_close_query));
    ui.register_handler("frmAmbiente.btnPreparar_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnPreparar_click));
    ui.register_handler("frmAmbiente.chkMcp_change", aylis::prelude::instances::form_handler(FrmAmbiente::chkMcp_change));
    ui.register_handler("frmAmbiente.nbPortaMcp_change", aylis::prelude::instances::form_handler(FrmAmbiente::nbPortaMcp_change));
    ui.register_handler("frmAmbiente.btnClaudeDesktop_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnClaudeDesktop_click));
    ui.register_handler("frmAmbiente.chkMcpFora_change", aylis::prelude::instances::form_handler(FrmAmbiente::chkMcpFora_change));
    ui.register_handler("frmAmbiente.btnCopiarMcp_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnCopiarMcp_click));
    ui.register_handler("frmAmbiente.btnNovaChaveMcp_click", aylis::prelude::instances::form_handler(FrmAmbiente::btnNovaChaveMcp_click));
    ui.register_form_class("fraMiniatura", FraMiniatura::bind);
    ui.register_form_class("fraCaixa", FraCaixa::bind);
    ui.register_form_class("fraDados", FraDados::bind);
    ui.register_handler("fraDados.btnSalvarProjeto_click", aylis::prelude::instances::form_handler(FraDados::btnSalvarProjeto_click));
    ui.register_handler("fraDados.btnDesfazerProjeto_click", aylis::prelude::instances::form_handler(FraDados::btnDesfazerProjeto_click));
    ui.register_handler("fraDados.btnVerificar_click", aylis::prelude::instances::form_handler(FraDados::btnVerificar_click));
    ui.register_handler("fraDados.btnExcluir_click", aylis::prelude::instances::form_handler(FraDados::btnExcluir_click));
    ui.register_handler("fraDados.btnAbrirCaminho_click", aylis::prelude::instances::form_handler(FraDados::btnAbrirCaminho_click));
    ui.register_handler("fraDados.btnPastaBase_click", aylis::prelude::instances::form_handler(FraDados::btnPastaBase_click));
    ui.register_handler("fraDados.rgFormato_change", aylis::prelude::instances::form_handler(FraDados::rgFormato_change));
    ui.register_handler("fraDados.btnImagens_click", aylis::prelude::instances::form_handler(FraDados::btnImagens_click));
    ui.register_handler("fraDados.btnAnotacoes_click", aylis::prelude::instances::form_handler(FraDados::btnAnotacoes_click));
    ui.register_handler("fraDados.btnClasses_click", aylis::prelude::instances::form_handler(FraDados::btnClasses_click));
    ui.register_handler("fraDados.btnOnnxDir_click", aylis::prelude::instances::form_handler(FraDados::btnOnnxDir_click));
    ui.register_handler("fraDados.dlgProjeto_select", aylis::prelude::instances::form_handler(FraDados::dlgProjeto_select));
    ui.register_form_class("fraGaleria", FraGaleria::bind);
    ui.register_handler("fraGaleria.cbFiltro_change", aylis::prelude::instances::form_handler(FraGaleria::cbFiltro_change));
    ui.register_handler("fraGaleria.pgGaleria_change", aylis::prelude::instances::form_handler(FraGaleria::pgGaleria_change));
    ui.register_form_class("fraCopias", FraCopias::bind);
    ui.register_handler("fraCopias.chkCopias_change", aylis::prelude::instances::form_handler(FraCopias::chkCopias_change));
    ui.register_handler("fraCopias.btnNovaCopia_click", aylis::prelude::instances::form_handler(FraCopias::btnNovaCopia_click));
    ui.register_handler("fraCopias.btnDuplicarCopia_click", aylis::prelude::instances::form_handler(FraCopias::btnDuplicarCopia_click));
    ui.register_handler("fraCopias.btnRemoverCopia_click", aylis::prelude::instances::form_handler(FraCopias::btnRemoverCopia_click));
    ui.register_handler("fraCopias.lvCopias_change", aylis::prelude::instances::form_handler(FraCopias::lvCopias_change));
    ui.register_handler("fraCopias.nbFiltro_change", aylis::prelude::instances::form_handler(FraCopias::nbFiltro_change));
    ui.register_handler("fraCopias.cbEspelhar_change", aylis::prelude::instances::form_handler(FraCopias::cbEspelhar_change));
    ui.register_handler("fraCopias.edtCantos_change", aylis::prelude::instances::form_handler(FraCopias::edtCantos_change));
    ui.register_handler("fraCopias.chkPretoBranco_change", aylis::prelude::instances::form_handler(FraCopias::chkPretoBranco_change));
    ui.register_handler("fraCopias.btnOutraImagem_click", aylis::prelude::instances::form_handler(FraCopias::btnOutraImagem_click));
    ui.register_form_class("fraTreino", FraTreino::bind);
    ui.register_handler("fraTreino.cbDesempenho_change", aylis::prelude::instances::form_handler(FraTreino::cbDesempenho_change));
    ui.register_handler("fraTreino.btnTreinar_click", aylis::prelude::instances::form_handler(FraTreino::btnTreinar_click));
    ui.register_handler("fraTreino.btnParar_click", aylis::prelude::instances::form_handler(FraTreino::btnParar_click));
    ui.register_handler("fraTreino.btnAbrirPasta_click", aylis::prelude::instances::form_handler(FraTreino::btnAbrirPasta_click));
    ui.register_handler("fraTreino.tmTempo_timer", aylis::prelude::instances::form_handler(FraTreino::tmTempo_timer));
    ui.register_form_class("fraTestar", FraTestar::bind);
    ui.register_handler("fraTestar.btnEscolherTeste_click", aylis::prelude::instances::form_handler(FraTestar::btnEscolherTeste_click));
    ui.register_handler("fraTestar.btnTestarAmostra_click", aylis::prelude::instances::form_handler(FraTestar::btnTestarAmostra_click));
    ui.register_handler("fraTestar.dlgTeste_select", aylis::prelude::instances::form_handler(FraTestar::dlgTeste_select));
    ui.register_form_class("fraComparar", FraComparar::bind);
    ui.register_handler("fraComparar.cbMetricaComp_change", aylis::prelude::instances::form_handler(FraComparar::cbMetricaComp_change));
    ui.register_handler("fraComparar.cdsTreinos_after_scroll", aylis::prelude::instances::form_handler(FraComparar::cdsTreinos_after_scroll));
    ui.register_form_class("fraZoom", FraZoom::bind);
}
