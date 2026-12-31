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

#[path = "../src/forms/fraopcao.rs"]
pub mod fraopcao;

#[path = "../src/forms/fragrupoopcoes.rs"]
pub mod fragrupoopcoes;

#[path = "../src/forms/fraavancado.rs"]
pub mod fraavancado;

#[path = "../src/forms/fraanotar.rs"]
pub mod fraanotar;

#[path = "../src/forms/datasets.rs"]
pub mod datasets;

#[path = "../src/forms/fraforma.rs"]
pub mod fraforma;

#[path = "../src/forms/fraponto.rs"]
pub mod fraponto;

#[path = "../src/forms/fracamera.rs"]
pub mod fracamera;

#[path = "../src/forms/fratrechos.rs"]
pub mod fratrechos;

#[path = "../src/forms/fratabela.rs"]
pub mod fratabela;

#[path = "../src/forms/fratestetabela.rs"]
pub mod fratestetabela;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.form_show", aylis::prelude::instances::form_handler(FrmPrincipal::form_show));
    ui.register_handler("frmPrincipal.form_close_query", aylis::prelude::instances::form_handler(FrmPrincipal::form_close_query));
    ui.register_handler("frmPrincipal.btnAjuda_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAjuda_click));
    ui.register_handler("frmPrincipal.btnNovo_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnNovo_click));
    ui.register_handler("frmPrincipal.btnDatasets_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnDatasets_click));
    ui.register_handler("frmPrincipal.btnAmbiente_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAmbiente_click));
    ui.register_handler("frmPrincipal.lvProjetos_item_click", aylis::prelude::instances::form_handler(FrmPrincipal::lvProjetos_item_click));
    ui.register_handler("frmPrincipal.tcPaginas_key_down", aylis::prelude::instances::form_handler(FrmPrincipal::tcPaginas_key_down));
    ui.register_handler("frmPrincipal.esVazio_action", aylis::prelude::instances::form_handler(FrmPrincipal::esVazio_action));
    ui.register_handler("frmPrincipal.pnlModoAjuda_click", aylis::prelude::instances::form_handler(FrmPrincipal::pnlModoAjuda_click));
    ui.register_handler("frmPrincipal.pnlModoAjuda_pointer_move", aylis::prelude::instances::form_handler(FrmPrincipal::pnlModoAjuda_pointer_move));
    ui.register_handler("frmPrincipal.pnlModoAjuda_key_down", aylis::prelude::instances::form_handler(FrmPrincipal::pnlModoAjuda_key_down));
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
    ui.register_handler("fraGaleria.btnImportarVideos_click", aylis::prelude::instances::form_handler(FraGaleria::btnImportarVideos_click));
    ui.register_handler("fraGaleria.btnPararImportacao_click", aylis::prelude::instances::form_handler(FraGaleria::btnPararImportacao_click));
    ui.register_handler("fraGaleria.pgGaleria_change", aylis::prelude::instances::form_handler(FraGaleria::pgGaleria_change));
    ui.register_handler("fraGaleria.btnRotular_click", aylis::prelude::instances::form_handler(FraGaleria::btnRotular_click));
    ui.register_handler("fraGaleria.cbCategoriaDestino_change", aylis::prelude::instances::form_handler(FraGaleria::cbCategoriaDestino_change));
    ui.register_handler("fraGaleria.edtRotulo_key_down", aylis::prelude::instances::form_handler(FraGaleria::edtRotulo_key_down));
    ui.register_handler("fraGaleria.dlgVideos_select", aylis::prelude::instances::form_handler(FraGaleria::dlgVideos_select));
    ui.register_handler("fraGaleria.nbIntervalo_change", aylis::prelude::instances::form_handler(FraGaleria::nbIntervalo_change));
    ui.register_handler("fraGaleria.cbCategoriaVideo_change", aylis::prelude::instances::form_handler(FraGaleria::cbCategoriaVideo_change));
    ui.register_handler("fraGaleria.edtCategoriaVideo_change", aylis::prelude::instances::form_handler(FraGaleria::edtCategoriaVideo_change));
    ui.register_handler("fraGaleria.btnImportarOk_click", aylis::prelude::instances::form_handler(FraGaleria::btnImportarOk_click));
    ui.register_handler("fraGaleria.btnImportarCancelar_click", aylis::prelude::instances::form_handler(FraGaleria::btnImportarCancelar_click));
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
    ui.register_handler("fraTreino.btnCampoPadrao_click", aylis::prelude::instances::form_handler(FraTreino::btnCampoPadrao_click));
    ui.register_handler("fraTreino.cbCampo_change", aylis::prelude::instances::form_handler(FraTreino::cbCampo_change));
    ui.register_handler("fraTreino.nbCampo_change", aylis::prelude::instances::form_handler(FraTreino::nbCampo_change));
    ui.register_handler("fraTreino.cbDesempenho_change", aylis::prelude::instances::form_handler(FraTreino::cbDesempenho_change));
    ui.register_handler("fraTreino.btnTreinoPadroes_click", aylis::prelude::instances::form_handler(FraTreino::btnTreinoPadroes_click));
    ui.register_handler("fraTreino.btnTreinar_click", aylis::prelude::instances::form_handler(FraTreino::btnTreinar_click));
    ui.register_handler("fraTreino.btnParar_click", aylis::prelude::instances::form_handler(FraTreino::btnParar_click));
    ui.register_handler("fraTreino.btnAbrirPasta_click", aylis::prelude::instances::form_handler(FraTreino::btnAbrirPasta_click));
    ui.register_handler("fraTreino.tmTempo_timer", aylis::prelude::instances::form_handler(FraTreino::tmTempo_timer));
    ui.register_form_class("fraTestar", FraTestar::bind);
    ui.register_handler("fraTestar.btnEscolherTeste_click", aylis::prelude::instances::form_handler(FraTestar::btnEscolherTeste_click));
    ui.register_handler("fraTestar.btnTestarAmostra_click", aylis::prelude::instances::form_handler(FraTestar::btnTestarAmostra_click));
    ui.register_handler("fraTestar.btnTestarPasta_click", aylis::prelude::instances::form_handler(FraTestar::btnTestarPasta_click));
    ui.register_handler("fraTestar.chkOrdenarDuvida_change", aylis::prelude::instances::form_handler(FraTestar::chkOrdenarDuvida_change));
    ui.register_handler("fraTestar.cbCadeia_change", aylis::prelude::instances::form_handler(FraTestar::cbCadeia_change));
    ui.register_handler("fraTestar.edtAlinhar_change", aylis::prelude::instances::form_handler(FraTestar::edtAlinhar_change));
    ui.register_handler("fraTestar.dlgTeste_select", aylis::prelude::instances::form_handler(FraTestar::dlgTeste_select));
    ui.register_handler("fraTestar.dlgPastaTeste_select", aylis::prelude::instances::form_handler(FraTestar::dlgPastaTeste_select));
    ui.register_form_class("fraComparar", FraComparar::bind);
    ui.register_handler("fraComparar.cbMetricaComp_change", aylis::prelude::instances::form_handler(FraComparar::cbMetricaComp_change));
    ui.register_handler("fraComparar.cdsTreinos_after_scroll", aylis::prelude::instances::form_handler(FraComparar::cdsTreinos_after_scroll));
    ui.register_form_class("fraZoom", FraZoom::bind);
    ui.register_handler("fraZoom.imgFoto_transform", aylis::prelude::instances::form_handler(FraZoom::imgFoto_transform));
    ui.register_form_class("fraOpcao", FraOpcao::bind);
    ui.register_handler("fraOpcao.dlgPastaOpcao_select", aylis::prelude::instances::form_handler(FraOpcao::dlgPastaOpcao_select));
    ui.register_handler("fraOpcao.btnOpcaoPadrao_click", aylis::prelude::instances::form_handler(FraOpcao::btnOpcaoPadrao_click));
    ui.register_handler("fraOpcao.btnPastaOpcao_click", aylis::prelude::instances::form_handler(FraOpcao::btnPastaOpcao_click));
    ui.register_handler("fraOpcao.chkValor_change", aylis::prelude::instances::form_handler(FraOpcao::chkValor_change));
    ui.register_handler("fraOpcao.cbValor_change", aylis::prelude::instances::form_handler(FraOpcao::cbValor_change));
    ui.register_handler("fraOpcao.edtValor_change", aylis::prelude::instances::form_handler(FraOpcao::edtValor_change));
    ui.register_handler("fraOpcao.nbValor_change", aylis::prelude::instances::form_handler(FraOpcao::nbValor_change));
    ui.register_form_class("fraGrupoOpcoes", FraGrupoOpcoes::bind);
    ui.register_form_class("fraAvancado", FraAvancado::bind);
    ui.register_handler("fraAvancado.btnRestaurarPadroes_click", aylis::prelude::instances::form_handler(FraAvancado::btnRestaurarPadroes_click));
    ui.register_form_class("fraAnotar", FraAnotar::bind);
    ui.register_handler("fraAnotar.btnAnterior_click", aylis::prelude::instances::form_handler(FraAnotar::btnAnterior_click));
    ui.register_handler("fraAnotar.btnProxima_click", aylis::prelude::instances::form_handler(FraAnotar::btnProxima_click));
    ui.register_handler("fraAnotar.btnProximaNaoAnotada_click", aylis::prelude::instances::form_handler(FraAnotar::btnProximaNaoAnotada_click));
    ui.register_handler("fraAnotar.btnSemObjetos_click", aylis::prelude::instances::form_handler(FraAnotar::btnSemObjetos_click));
    ui.register_handler("fraAnotar.btnSugerir_click", aylis::prelude::instances::form_handler(FraAnotar::btnSugerir_click));
    ui.register_handler("fraAnotar.btnDuvidosas_click", aylis::prelude::instances::form_handler(FraAnotar::btnDuvidosas_click));
    ui.register_handler("fraAnotar.btnAssistida_click", aylis::prelude::instances::form_handler(FraAnotar::btnAssistida_click));
    ui.register_handler("fraAnotar.btnDesfazer_click", aylis::prelude::instances::form_handler(FraAnotar::btnDesfazer_click));
    ui.register_handler("fraAnotar.btnRefazer_click", aylis::prelude::instances::form_handler(FraAnotar::btnRefazer_click));
    ui.register_handler("fraAnotar.lbClasses_change", aylis::prelude::instances::form_handler(FraAnotar::lbClasses_change));
    ui.register_handler("fraAnotar.btnAdicionarClasse_click", aylis::prelude::instances::form_handler(FraAnotar::btnAdicionarClasse_click));
    ui.register_handler("fraAnotar.edtClasse_key_down", aylis::prelude::instances::form_handler(FraAnotar::edtClasse_key_down));
    ui.register_handler("fraAnotar.btnRenomearClasse_click", aylis::prelude::instances::form_handler(FraAnotar::btnRenomearClasse_click));
    ui.register_handler("fraAnotar.edtPergunta_change", aylis::prelude::instances::form_handler(FraAnotar::edtPergunta_change));
    ui.register_handler("fraAnotar.btnMedir_click", aylis::prelude::instances::form_handler(FraAnotar::btnMedir_click));
    ui.register_handler("fraAnotar.lbPontos_change", aylis::prelude::instances::form_handler(FraAnotar::lbPontos_change));
    ui.register_handler("fraAnotar.btnRenomearPonto_click", aylis::prelude::instances::form_handler(FraAnotar::btnRenomearPonto_click));
    ui.register_handler("fraAnotar.btnAdicionarPonto_click", aylis::prelude::instances::form_handler(FraAnotar::btnAdicionarPonto_click));
    ui.register_handler("fraAnotar.edtPonto_key_down", aylis::prelude::instances::form_handler(FraAnotar::edtPonto_key_down));
    ui.register_handler("fraAnotar.btnEsqueleto_click", aylis::prelude::instances::form_handler(FraAnotar::btnEsqueleto_click));
    ui.register_handler("fraAnotar.edtEsqueleto_key_down", aylis::prelude::instances::form_handler(FraAnotar::edtEsqueleto_key_down));
    ui.register_handler("fraAnotar.lbCaixas_change", aylis::prelude::instances::form_handler(FraAnotar::lbCaixas_change));
    ui.register_handler("fraAnotar.btnApagarCaixa_click", aylis::prelude::instances::form_handler(FraAnotar::btnApagarCaixa_click));
    ui.register_handler("fraAnotar.btnAceitarSugestoes_click", aylis::prelude::instances::form_handler(FraAnotar::btnAceitarSugestoes_click));
    ui.register_handler("fraAnotar.btnDescartarSugestoes_click", aylis::prelude::instances::form_handler(FraAnotar::btnDescartarSugestoes_click));
    ui.register_form_class("frmDatasets", FrmDatasets::bind);
    ui.register_handler("frmDatasets.form_show", aylis::prelude::instances::form_handler(FrmDatasets::form_show));
    ui.register_handler("frmDatasets.btnBuscar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnBuscar_click));
    ui.register_handler("frmDatasets.cbTarefa_change", aylis::prelude::instances::form_handler(FrmDatasets::cbTarefa_change));
    ui.register_handler("frmDatasets.edtBusca_key_down", aylis::prelude::instances::form_handler(FrmDatasets::edtBusca_key_down));
    ui.register_handler("frmDatasets.chkComercial_change", aylis::prelude::instances::form_handler(FrmDatasets::chkComercial_change));
    ui.register_handler("frmDatasets.btnChaves_click", aylis::prelude::instances::form_handler(FrmDatasets::btnChaves_click));
    ui.register_handler("frmDatasets.btnAbrir_click", aylis::prelude::instances::form_handler(FrmDatasets::btnAbrir_click));
    ui.register_handler("frmDatasets.btnBaixar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnBaixar_click));
    ui.register_handler("frmDatasets.btnPararBaixar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnPararBaixar_click));
    ui.register_handler("frmDatasets.lvDatasets_item_click", aylis::prelude::instances::form_handler(FrmDatasets::lvDatasets_item_click));
    ui.register_handler("frmDatasets.btnBaixarAjuda_click", aylis::prelude::instances::form_handler(FrmDatasets::btnBaixarAjuda_click));
    ui.register_handler("frmDatasets.nbLimite_change", aylis::prelude::instances::form_handler(FrmDatasets::nbLimite_change));
    ui.register_handler("frmDatasets.btnBaixarOk_click", aylis::prelude::instances::form_handler(FrmDatasets::btnBaixarOk_click));
    ui.register_handler("frmDatasets.btnBaixarCancelar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnBaixarCancelar_click));
    ui.register_handler("frmDatasets.btnChavesAjuda_click", aylis::prelude::instances::form_handler(FrmDatasets::btnChavesAjuda_click));
    ui.register_handler("frmDatasets.btnChavesGravar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnChavesGravar_click));
    ui.register_handler("frmDatasets.btnChavesFechar_click", aylis::prelude::instances::form_handler(FrmDatasets::btnChavesFechar_click));
    ui.register_form_class("fraForma", FraForma::bind);
    ui.register_form_class("fraPonto", FraPonto::bind);
    ui.register_form_class("fraCamera", FraCamera::bind);
    ui.register_handler("fraCamera.btnCamVideo_click", aylis::prelude::instances::form_handler(FraCamera::btnCamVideo_click));
    ui.register_handler("fraCamera.btnCamAnalisar_click", aylis::prelude::instances::form_handler(FraCamera::btnCamAnalisar_click));
    ui.register_handler("fraCamera.opcao_change", aylis::prelude::instances::form_handler(FraCamera::opcao_change));
    ui.register_handler("fraCamera.btnCamConfirmar_click", aylis::prelude::instances::form_handler(FraCamera::btnCamConfirmar_click));
    ui.register_handler("fraCamera.btnCamDescartar_click", aylis::prelude::instances::form_handler(FraCamera::btnCamDescartar_click));
    ui.register_handler("fraCamera.lbCamAlertas_change", aylis::prelude::instances::form_handler(FraCamera::lbCamAlertas_change));
    ui.register_handler("fraCamera.dlgCamVideo_select", aylis::prelude::instances::form_handler(FraCamera::dlgCamVideo_select));
    ui.register_form_class("fraTrechos", FraTrechos::bind);
    ui.register_handler("fraTrechos.btnTreRevisto_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreRevisto_click));
    ui.register_handler("fraTrechos.lbTreVideos_change", aylis::prelude::instances::form_handler(FraTrechos::lbTreVideos_change));
    ui.register_handler("fraTrechos.cbTrePose_change", aylis::prelude::instances::form_handler(FraTrechos::cbTrePose_change));
    ui.register_handler("fraTrechos.btnTreIr_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreIr_click));
    ui.register_handler("fraTrechos.btnTreApagar_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreApagar_click));
    ui.register_handler("fraTrechos.btnTreInicio_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreInicio_click));
    ui.register_handler("fraTrechos.btnTreFim_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreFim_click));
    ui.register_handler("fraTrechos.btnTreAdicionar_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreAdicionar_click));
    ui.register_handler("fraTrechos.btnTreTocar_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreTocar_click));
    ui.register_handler("fraTrechos.btnTreVoltar_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreVoltar_click));
    ui.register_handler("fraTrechos.btnTreAvancar_click", aylis::prelude::instances::form_handler(FraTrechos::btnTreAvancar_click));
    ui.register_handler("fraTrechos.sbTreTempo_seek", aylis::prelude::instances::form_handler(FraTrechos::sbTreTempo_seek));
    ui.register_handler("fraTrechos.vpTreVideo_ready", aylis::prelude::instances::form_handler(FraTrechos::vpTreVideo_ready));
    ui.register_handler("fraTrechos.vpTreVideo_end", aylis::prelude::instances::form_handler(FraTrechos::vpTreVideo_end));
    ui.register_handler("fraTrechos.vpTreVideo_error", aylis::prelude::instances::form_handler(FraTrechos::vpTreVideo_error));
    ui.register_handler("fraTrechos.vpTreVideo_frame", aylis::prelude::instances::form_handler(FraTrechos::vpTreVideo_frame));
    ui.register_form_class("fraTabela", FraTabela::bind);
    ui.register_handler("fraTabela.cbAlvo_change", aylis::prelude::instances::form_handler(FraTabela::cbAlvo_change));
    ui.register_handler("fraTabela.btnTabelaLer_click", aylis::prelude::instances::form_handler(FraTabela::btnTabelaLer_click));
    ui.register_handler("fraTabela.cbDataSerie_change", aylis::prelude::instances::form_handler(FraTabela::cbDataSerie_change));
    ui.register_handler("fraTabela.cbColunaSerie_change", aylis::prelude::instances::form_handler(FraTabela::cbColunaSerie_change));
    ui.register_handler("fraTabela.btnSenhaGravar_click", aylis::prelude::instances::form_handler(FraTabela::btnSenhaGravar_click));
    ui.register_handler("fraTabela.btnCalculadas_click", aylis::prelude::instances::form_handler(FraTabela::btnCalculadas_click));
    ui.register_handler("fraTabela.btnFiltros_click", aylis::prelude::instances::form_handler(FraTabela::btnFiltros_click));
    ui.register_handler("fraTabela.btnJuntar_click", aylis::prelude::instances::form_handler(FraTabela::btnJuntar_click));
    ui.register_handler("fraTabela.chkRepetidas_change", aylis::prelude::instances::form_handler(FraTabela::chkRepetidas_change));
    ui.register_handler("fraTabela.cbCalcTipo_change", aylis::prelude::instances::form_handler(FraTabela::cbCalcTipo_change));
    ui.register_handler("fraTabela.btnCalcAcrescentar_click", aylis::prelude::instances::form_handler(FraTabela::btnCalcAcrescentar_click));
    ui.register_handler("fraTabela.btnCalcTirar_click", aylis::prelude::instances::form_handler(FraTabela::btnCalcTirar_click));
    ui.register_handler("fraTabela.cbFiltroCondicao_change", aylis::prelude::instances::form_handler(FraTabela::cbFiltroCondicao_change));
    ui.register_handler("fraTabela.btnFiltroAcrescentar_click", aylis::prelude::instances::form_handler(FraTabela::btnFiltroAcrescentar_click));
    ui.register_handler("fraTabela.btnFiltroTirar_click", aylis::prelude::instances::form_handler(FraTabela::btnFiltroTirar_click));
    ui.register_handler("fraTabela.btnJuntarProcurar_click", aylis::prelude::instances::form_handler(FraTabela::btnJuntarProcurar_click));
    ui.register_handler("fraTabela.btnJuntarAcrescentar_click", aylis::prelude::instances::form_handler(FraTabela::btnJuntarAcrescentar_click));
    ui.register_handler("fraTabela.btnJuntarTirar_click", aylis::prelude::instances::form_handler(FraTabela::btnJuntarTirar_click));
    ui.register_handler("fraTabela.cbTipoColuna_change", aylis::prelude::instances::form_handler(FraTabela::cbTipoColuna_change));
    ui.register_handler("fraTabela.btnFormatoData_click", aylis::prelude::instances::form_handler(FraTabela::btnFormatoData_click));
    ui.register_handler("fraTabela.chkUsarColuna_change", aylis::prelude::instances::form_handler(FraTabela::chkUsarColuna_change));
    ui.register_handler("fraTabela.cdsColunas_after_scroll", aylis::prelude::instances::form_handler(FraTabela::cdsColunas_after_scroll));
    ui.register_handler("fraTabela.dlgJuntarArquivo_select", aylis::prelude::instances::form_handler(FraTabela::dlgJuntarArquivo_select));
    ui.register_form_class("fraTesteTabela", FraTesteTabela::bind);
    ui.register_handler("fraTesteTabela.btnTesteValidacao_click", aylis::prelude::instances::form_handler(FraTesteTabela::btnTesteValidacao_click));
    ui.register_handler("fraTesteTabela.btnTesteArquivo_click", aylis::prelude::instances::form_handler(FraTesteTabela::btnTesteArquivo_click));
    ui.register_handler("fraTesteTabela.btnTesteSalvar_click", aylis::prelude::instances::form_handler(FraTesteTabela::btnTesteSalvar_click));
    ui.register_handler("fraTesteTabela.btnCorteAplicar_click", aylis::prelude::instances::form_handler(FraTesteTabela::btnCorteAplicar_click));
    ui.register_handler("fraTesteTabela.btnCorteMelhor_click", aylis::prelude::instances::form_handler(FraTesteTabela::btnCorteMelhor_click));
    ui.register_handler("fraTesteTabela.cbSerieTeste_change", aylis::prelude::instances::form_handler(FraTesteTabela::cbSerieTeste_change));
    ui.register_handler("fraTesteTabela.dlgTesteTabela_select", aylis::prelude::instances::form_handler(FraTesteTabela::dlgTesteTabela_select));
    ui.register_handler("fraTesteTabela.dlgSalvarPrevisoes_select", aylis::prelude::instances::form_handler(FraTesteTabela::dlgSalvarPrevisoes_select));
}
