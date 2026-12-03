
/// O form frmProjeto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmProjeto {
    pub form: Form,
    pub lyCabecalho: Layout,
    pub lblTitulo: Label,
    pub lblTipo: Label,
    pub tcProjeto: TabControl,
    pub tabProjeto: TabItem,
    pub sbProjeto: ScrollBox,
    pub pnlProjeto: Panel,
    pub lyProjetoBotoes: Layout,
    pub btnSalvarProjeto: Button,
    pub btnDesfazerProjeto: Button,
    pub btnExcluir: Button,
    pub btnVerificar: Button,
    pub lblNomeProj: Label,
    pub edtNome: Edit,
    pub lblTipoProj: Label,
    pub lyBaseProj: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBaseLinha: Layout,
    pub btnAbrirBase: Button,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub rgFormato: RadioGroup,
    pub lyImagensProj: Layout,
    pub lblImagens: Label,
    pub lyImagensLinha: Layout,
    pub btnAbrirImagens: Button,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lyAnotacoesProj: Layout,
    pub lblAnotacoes: Label,
    pub lyAnotacoesLinha: Layout,
    pub btnAbrirAnotacoes: Button,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lyClassesProj: Layout,
    pub lblClasses: Label,
    pub lyClassesLinha: Layout,
    pub btnAbrirClasses: Button,
    pub btnClasses: Button,
    pub edtClasses: Edit,
    pub lyOnnxProj: Layout,
    pub lblOnnxDestino: Label,
    pub lyOnnxLinha: Layout,
    pub btnAbrirOnnxDir: Button,
    pub btnOnnxDir: Button,
    pub edtOnnxDir: Edit,
    pub lblOnnxArquivo: Label,
    pub lblDadosProj: Label,
    pub tabGaleria: TabItem,
    pub lyGaleriaTopo: Layout,
    pub lblFiltro: Label,
    pub cbFiltro: ComboBox,
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub lyPrevia: Layout,
    pub imgPrevia: Image,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
    pub tabCopias: TabItem,
    pub lyCopiasTopo: Layout,
    pub chkCopias: CheckBox,
    pub btnNovaCopia: Button,
    pub btnDuplicarCopia: Button,
    pub btnRemoverCopia: Button,
    pub lblCopias: Label,
    pub lvCopias: ListView,
    pub pnlFiltros: Panel,
    pub lblCopiaSel: Label,
    pub sbFiltros: ScrollBox,
    pub lyRecorte: Layout,
    pub lblRecorte: Label,
    pub nbRecorteMin: NumberBox,
    pub nbRecorteMax: NumberBox,
    pub lyRecorteDe: Layout,
    pub lblRecorteDe: Label,
    pub cbRecorteDe: ComboBox,
    pub lyRecorteProp: Layout,
    pub lblRecorteProp: Label,
    pub cbRecorteProp: ComboBox,
    pub lyGirar: Layout,
    pub lblGirar: Label,
    pub nbGirar: NumberBox,
    pub lyCantos: Layout,
    pub lblCantos: Label,
    pub edtCantos: Edit,
    pub lyEspelhar: Layout,
    pub lblEspelhar: Label,
    pub cbEspelhar: ComboBox,
    pub lyBrilho: Layout,
    pub lblBrilho: Label,
    pub nbBrilho: NumberBox,
    pub lyContraste: Layout,
    pub lblContraste: Label,
    pub nbContraste: NumberBox,
    pub lySaturacao: Layout,
    pub lblSaturacao: Label,
    pub nbSaturacao: NumberBox,
    pub lyMatiz: Layout,
    pub lblMatiz: Label,
    pub nbMatiz: NumberBox,
    pub lyGama: Layout,
    pub lblGama: Label,
    pub nbGama: NumberBox,
    pub chkPretoBranco: CheckBox,
    pub lyDesfoque: Layout,
    pub lblDesfoque: Label,
    pub nbDesfoque: NumberBox,
    pub lyNitidez: Layout,
    pub lblNitidez: Label,
    pub nbNitidez: NumberBox,
    pub lyRuido: Layout,
    pub lblRuido: Label,
    pub nbRuido: NumberBox,
    pub lyJpeg: Layout,
    pub lblJpeg: Label,
    pub nbJpeg: NumberBox,
    pub lblFiltrosAjuda: Label,
    pub pnlPreviaCopias: Panel,
    pub lyPreviaCopiasTopo: Layout,
    pub btnOutraImagem: Button,
    pub lblPreviaCopias: Label,
    pub lblPreviaCopiasInfo: Label,
    pub sbPreviaCopias: ScrollBox,
    pub flowPreviaCopias: FlowLayout,
    pub tabTreino: TabItem,
    pub sbConfig: ScrollBox,
    pub gbTreino: GroupBox,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lyEpocasLote: Layout,
    pub lyEpocas: Layout,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lyLote: Layout,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lyTaxaDisp: Layout,
    pub lyTaxa: Layout,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lyDispositivo: Layout,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
    pub lyDesempenho: Layout,
    pub lyModoDesempenho: Layout,
    pub lblDesempenho: Label,
    pub cbDesempenho: ComboBox,
    pub lyProcessos: Layout,
    pub lblProcessos: Label,
    pub nbProcessos: NumberBox,
    pub lyMemoria: Layout,
    pub lblMemoria: Label,
    pub cbMemoria: ComboBox,
    pub chkVariacaoPadrao: CheckBox,
    pub lyAcoes: Layout,
    pub btnParar: Button,
    pub btnTreinar: Button,
    pub gbResultado: GroupBox,
    pub btnAbrirPasta: Button,
    pub lblOnnx: Label,
    pub lyDireita: Layout,
    pub lyProgresso: Layout,
    pub lblEtapa: Label,
    pub pbTreino: ProgressBar,
    pub chtMetricas: Chart,
    pub lblComoLer: Label,
    pub memLog: Memo,
    pub tabTestar: TabItem,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
    pub chkTesteGiro: CheckBox,
    pub lyLimiar: Layout,
    pub lblLimiar: Label,
    pub nbLimiar: NumberBox,
    pub lblTeste: Label,
    pub pnlPreviaTeste: Panel,
    pub lblPreviaTeste: Label,
    pub lblPreviaTesteDetalhe: Label,
    pub lyPreviaTeste: Layout,
    pub imgPreviaTeste: Image,
    pub sbTeste: ScrollBox,
    pub flowTeste: FlowLayout,
    pub tabComparar: TabItem,
    pub lyCompararTopo: Layout,
    pub lblMetricaComp: Label,
    pub cbMetricaComp: ComboBox,
    pub lblComparar: Label,
    pub chtComparar: Chart,
    pub dgTreinos: DataGrid,
    pub cdsTreinos: ClientDataSet,
    pub dsTreinos: DataSource,
    pub dlgTeste: OpenDialog,
    pub dlgPastaProj: OpenDialog,
    pub dlgArquivoProj: OpenDialog,
    pub data: super::projeto::Data,
}

/// Os componentes do frmProjeto sem o estado, para o código fora dos handlers
/// (`FrmProjeto::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmProjetoComponents {
    pub form: Form,
    pub lyCabecalho: Layout,
    pub lblTitulo: Label,
    pub lblTipo: Label,
    pub tcProjeto: TabControl,
    pub tabProjeto: TabItem,
    pub sbProjeto: ScrollBox,
    pub pnlProjeto: Panel,
    pub lyProjetoBotoes: Layout,
    pub btnSalvarProjeto: Button,
    pub btnDesfazerProjeto: Button,
    pub btnExcluir: Button,
    pub btnVerificar: Button,
    pub lblNomeProj: Label,
    pub edtNome: Edit,
    pub lblTipoProj: Label,
    pub lyBaseProj: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBaseLinha: Layout,
    pub btnAbrirBase: Button,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub rgFormato: RadioGroup,
    pub lyImagensProj: Layout,
    pub lblImagens: Label,
    pub lyImagensLinha: Layout,
    pub btnAbrirImagens: Button,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lyAnotacoesProj: Layout,
    pub lblAnotacoes: Label,
    pub lyAnotacoesLinha: Layout,
    pub btnAbrirAnotacoes: Button,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lyClassesProj: Layout,
    pub lblClasses: Label,
    pub lyClassesLinha: Layout,
    pub btnAbrirClasses: Button,
    pub btnClasses: Button,
    pub edtClasses: Edit,
    pub lyOnnxProj: Layout,
    pub lblOnnxDestino: Label,
    pub lyOnnxLinha: Layout,
    pub btnAbrirOnnxDir: Button,
    pub btnOnnxDir: Button,
    pub edtOnnxDir: Edit,
    pub lblOnnxArquivo: Label,
    pub lblDadosProj: Label,
    pub tabGaleria: TabItem,
    pub lyGaleriaTopo: Layout,
    pub lblFiltro: Label,
    pub cbFiltro: ComboBox,
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub lyPrevia: Layout,
    pub imgPrevia: Image,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
    pub tabCopias: TabItem,
    pub lyCopiasTopo: Layout,
    pub chkCopias: CheckBox,
    pub btnNovaCopia: Button,
    pub btnDuplicarCopia: Button,
    pub btnRemoverCopia: Button,
    pub lblCopias: Label,
    pub lvCopias: ListView,
    pub pnlFiltros: Panel,
    pub lblCopiaSel: Label,
    pub sbFiltros: ScrollBox,
    pub lyRecorte: Layout,
    pub lblRecorte: Label,
    pub nbRecorteMin: NumberBox,
    pub nbRecorteMax: NumberBox,
    pub lyRecorteDe: Layout,
    pub lblRecorteDe: Label,
    pub cbRecorteDe: ComboBox,
    pub lyRecorteProp: Layout,
    pub lblRecorteProp: Label,
    pub cbRecorteProp: ComboBox,
    pub lyGirar: Layout,
    pub lblGirar: Label,
    pub nbGirar: NumberBox,
    pub lyCantos: Layout,
    pub lblCantos: Label,
    pub edtCantos: Edit,
    pub lyEspelhar: Layout,
    pub lblEspelhar: Label,
    pub cbEspelhar: ComboBox,
    pub lyBrilho: Layout,
    pub lblBrilho: Label,
    pub nbBrilho: NumberBox,
    pub lyContraste: Layout,
    pub lblContraste: Label,
    pub nbContraste: NumberBox,
    pub lySaturacao: Layout,
    pub lblSaturacao: Label,
    pub nbSaturacao: NumberBox,
    pub lyMatiz: Layout,
    pub lblMatiz: Label,
    pub nbMatiz: NumberBox,
    pub lyGama: Layout,
    pub lblGama: Label,
    pub nbGama: NumberBox,
    pub chkPretoBranco: CheckBox,
    pub lyDesfoque: Layout,
    pub lblDesfoque: Label,
    pub nbDesfoque: NumberBox,
    pub lyNitidez: Layout,
    pub lblNitidez: Label,
    pub nbNitidez: NumberBox,
    pub lyRuido: Layout,
    pub lblRuido: Label,
    pub nbRuido: NumberBox,
    pub lyJpeg: Layout,
    pub lblJpeg: Label,
    pub nbJpeg: NumberBox,
    pub lblFiltrosAjuda: Label,
    pub pnlPreviaCopias: Panel,
    pub lyPreviaCopiasTopo: Layout,
    pub btnOutraImagem: Button,
    pub lblPreviaCopias: Label,
    pub lblPreviaCopiasInfo: Label,
    pub sbPreviaCopias: ScrollBox,
    pub flowPreviaCopias: FlowLayout,
    pub tabTreino: TabItem,
    pub sbConfig: ScrollBox,
    pub gbTreino: GroupBox,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lyEpocasLote: Layout,
    pub lyEpocas: Layout,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lyLote: Layout,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lyTaxaDisp: Layout,
    pub lyTaxa: Layout,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lyDispositivo: Layout,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
    pub lyDesempenho: Layout,
    pub lyModoDesempenho: Layout,
    pub lblDesempenho: Label,
    pub cbDesempenho: ComboBox,
    pub lyProcessos: Layout,
    pub lblProcessos: Label,
    pub nbProcessos: NumberBox,
    pub lyMemoria: Layout,
    pub lblMemoria: Label,
    pub cbMemoria: ComboBox,
    pub chkVariacaoPadrao: CheckBox,
    pub lyAcoes: Layout,
    pub btnParar: Button,
    pub btnTreinar: Button,
    pub gbResultado: GroupBox,
    pub btnAbrirPasta: Button,
    pub lblOnnx: Label,
    pub lyDireita: Layout,
    pub lyProgresso: Layout,
    pub lblEtapa: Label,
    pub pbTreino: ProgressBar,
    pub chtMetricas: Chart,
    pub lblComoLer: Label,
    pub memLog: Memo,
    pub tabTestar: TabItem,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
    pub chkTesteGiro: CheckBox,
    pub lyLimiar: Layout,
    pub lblLimiar: Label,
    pub nbLimiar: NumberBox,
    pub lblTeste: Label,
    pub pnlPreviaTeste: Panel,
    pub lblPreviaTeste: Label,
    pub lblPreviaTesteDetalhe: Label,
    pub lyPreviaTeste: Layout,
    pub imgPreviaTeste: Image,
    pub sbTeste: ScrollBox,
    pub flowTeste: FlowLayout,
    pub tabComparar: TabItem,
    pub lyCompararTopo: Layout,
    pub lblMetricaComp: Label,
    pub cbMetricaComp: ComboBox,
    pub lblComparar: Label,
    pub chtComparar: Chart,
    pub dgTreinos: DataGrid,
    pub cdsTreinos: ClientDataSet,
    pub dsTreinos: DataSource,
    pub dlgTeste: OpenDialog,
    pub dlgPastaProj: OpenDialog,
    pub dlgArquivoProj: OpenDialog,
}

impl std::ops::Deref for FrmProjeto {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmProjeto {
    /// Monta a instância de um frmProjeto recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyCabecalho: Layout { id: handles::resolve(ui, root, "lyCabecalho", "Layout", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblTipo: Label { id: handles::resolve(ui, root, "lblTipo", "Label", &mut problems) },
            tcProjeto: TabControl { id: handles::resolve(ui, root, "tcProjeto", "TabControl", &mut problems) },
            tabProjeto: TabItem { id: handles::resolve(ui, root, "tabProjeto", "TabItem", &mut problems) },
            sbProjeto: ScrollBox { id: handles::resolve(ui, root, "sbProjeto", "ScrollBox", &mut problems) },
            pnlProjeto: Panel { id: handles::resolve(ui, root, "pnlProjeto", "Panel", &mut problems) },
            lyProjetoBotoes: Layout { id: handles::resolve(ui, root, "lyProjetoBotoes", "Layout", &mut problems) },
            btnSalvarProjeto: Button { id: handles::resolve(ui, root, "btnSalvarProjeto", "Button", &mut problems) },
            btnDesfazerProjeto: Button { id: handles::resolve(ui, root, "btnDesfazerProjeto", "Button", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            btnVerificar: Button { id: handles::resolve(ui, root, "btnVerificar", "Button", &mut problems) },
            lblNomeProj: Label { id: handles::resolve(ui, root, "lblNomeProj", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblTipoProj: Label { id: handles::resolve(ui, root, "lblTipoProj", "Label", &mut problems) },
            lyBaseProj: Layout { id: handles::resolve(ui, root, "lyBaseProj", "Layout", &mut problems) },
            lblPastaBase: Label { id: handles::resolve(ui, root, "lblPastaBase", "Label", &mut problems) },
            lyPastaBaseLinha: Layout { id: handles::resolve(ui, root, "lyPastaBaseLinha", "Layout", &mut problems) },
            btnAbrirBase: Button { id: handles::resolve(ui, root, "btnAbrirBase", "Button", &mut problems) },
            btnPastaBase: Button { id: handles::resolve(ui, root, "btnPastaBase", "Button", &mut problems) },
            edtPastaBase: Edit { id: handles::resolve(ui, root, "edtPastaBase", "Edit", &mut problems) },
            rgFormato: RadioGroup { id: handles::resolve(ui, root, "rgFormato", "RadioGroup", &mut problems) },
            lyImagensProj: Layout { id: handles::resolve(ui, root, "lyImagensProj", "Layout", &mut problems) },
            lblImagens: Label { id: handles::resolve(ui, root, "lblImagens", "Label", &mut problems) },
            lyImagensLinha: Layout { id: handles::resolve(ui, root, "lyImagensLinha", "Layout", &mut problems) },
            btnAbrirImagens: Button { id: handles::resolve(ui, root, "btnAbrirImagens", "Button", &mut problems) },
            btnImagens: Button { id: handles::resolve(ui, root, "btnImagens", "Button", &mut problems) },
            edtImagens: Edit { id: handles::resolve(ui, root, "edtImagens", "Edit", &mut problems) },
            lyAnotacoesProj: Layout { id: handles::resolve(ui, root, "lyAnotacoesProj", "Layout", &mut problems) },
            lblAnotacoes: Label { id: handles::resolve(ui, root, "lblAnotacoes", "Label", &mut problems) },
            lyAnotacoesLinha: Layout { id: handles::resolve(ui, root, "lyAnotacoesLinha", "Layout", &mut problems) },
            btnAbrirAnotacoes: Button { id: handles::resolve(ui, root, "btnAbrirAnotacoes", "Button", &mut problems) },
            btnAnotacoes: Button { id: handles::resolve(ui, root, "btnAnotacoes", "Button", &mut problems) },
            edtAnotacoes: Edit { id: handles::resolve(ui, root, "edtAnotacoes", "Edit", &mut problems) },
            lyClassesProj: Layout { id: handles::resolve(ui, root, "lyClassesProj", "Layout", &mut problems) },
            lblClasses: Label { id: handles::resolve(ui, root, "lblClasses", "Label", &mut problems) },
            lyClassesLinha: Layout { id: handles::resolve(ui, root, "lyClassesLinha", "Layout", &mut problems) },
            btnAbrirClasses: Button { id: handles::resolve(ui, root, "btnAbrirClasses", "Button", &mut problems) },
            btnClasses: Button { id: handles::resolve(ui, root, "btnClasses", "Button", &mut problems) },
            edtClasses: Edit { id: handles::resolve(ui, root, "edtClasses", "Edit", &mut problems) },
            lyOnnxProj: Layout { id: handles::resolve(ui, root, "lyOnnxProj", "Layout", &mut problems) },
            lblOnnxDestino: Label { id: handles::resolve(ui, root, "lblOnnxDestino", "Label", &mut problems) },
            lyOnnxLinha: Layout { id: handles::resolve(ui, root, "lyOnnxLinha", "Layout", &mut problems) },
            btnAbrirOnnxDir: Button { id: handles::resolve(ui, root, "btnAbrirOnnxDir", "Button", &mut problems) },
            btnOnnxDir: Button { id: handles::resolve(ui, root, "btnOnnxDir", "Button", &mut problems) },
            edtOnnxDir: Edit { id: handles::resolve(ui, root, "edtOnnxDir", "Edit", &mut problems) },
            lblOnnxArquivo: Label { id: handles::resolve(ui, root, "lblOnnxArquivo", "Label", &mut problems) },
            lblDadosProj: Label { id: handles::resolve(ui, root, "lblDadosProj", "Label", &mut problems) },
            tabGaleria: TabItem { id: handles::resolve(ui, root, "tabGaleria", "TabItem", &mut problems) },
            lyGaleriaTopo: Layout { id: handles::resolve(ui, root, "lyGaleriaTopo", "Layout", &mut problems) },
            lblFiltro: Label { id: handles::resolve(ui, root, "lblFiltro", "Label", &mut problems) },
            cbFiltro: ComboBox { id: handles::resolve(ui, root, "cbFiltro", "ComboBox", &mut problems) },
            pgGaleria: Pagination { id: handles::resolve(ui, root, "pgGaleria", "Pagination", &mut problems) },
            lblGaleria: Label { id: handles::resolve(ui, root, "lblGaleria", "Label", &mut problems) },
            pnlPrevia: Panel { id: handles::resolve(ui, root, "pnlPrevia", "Panel", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            lblPreviaDetalhe: Label { id: handles::resolve(ui, root, "lblPreviaDetalhe", "Label", &mut problems) },
            lyPrevia: Layout { id: handles::resolve(ui, root, "lyPrevia", "Layout", &mut problems) },
            imgPrevia: Image { id: handles::resolve(ui, root, "imgPrevia", "Image", &mut problems) },
            sbGaleria: ScrollBox { id: handles::resolve(ui, root, "sbGaleria", "ScrollBox", &mut problems) },
            flowGaleria: FlowLayout { id: handles::resolve(ui, root, "flowGaleria", "FlowLayout", &mut problems) },
            tabCopias: TabItem { id: handles::resolve(ui, root, "tabCopias", "TabItem", &mut problems) },
            lyCopiasTopo: Layout { id: handles::resolve(ui, root, "lyCopiasTopo", "Layout", &mut problems) },
            chkCopias: CheckBox { id: handles::resolve(ui, root, "chkCopias", "CheckBox", &mut problems) },
            btnNovaCopia: Button { id: handles::resolve(ui, root, "btnNovaCopia", "Button", &mut problems) },
            btnDuplicarCopia: Button { id: handles::resolve(ui, root, "btnDuplicarCopia", "Button", &mut problems) },
            btnRemoverCopia: Button { id: handles::resolve(ui, root, "btnRemoverCopia", "Button", &mut problems) },
            lblCopias: Label { id: handles::resolve(ui, root, "lblCopias", "Label", &mut problems) },
            lvCopias: ListView { id: handles::resolve(ui, root, "lvCopias", "ListView", &mut problems) },
            pnlFiltros: Panel { id: handles::resolve(ui, root, "pnlFiltros", "Panel", &mut problems) },
            lblCopiaSel: Label { id: handles::resolve(ui, root, "lblCopiaSel", "Label", &mut problems) },
            sbFiltros: ScrollBox { id: handles::resolve(ui, root, "sbFiltros", "ScrollBox", &mut problems) },
            lyRecorte: Layout { id: handles::resolve(ui, root, "lyRecorte", "Layout", &mut problems) },
            lblRecorte: Label { id: handles::resolve(ui, root, "lblRecorte", "Label", &mut problems) },
            nbRecorteMin: NumberBox { id: handles::resolve(ui, root, "nbRecorteMin", "NumberBox", &mut problems) },
            nbRecorteMax: NumberBox { id: handles::resolve(ui, root, "nbRecorteMax", "NumberBox", &mut problems) },
            lyRecorteDe: Layout { id: handles::resolve(ui, root, "lyRecorteDe", "Layout", &mut problems) },
            lblRecorteDe: Label { id: handles::resolve(ui, root, "lblRecorteDe", "Label", &mut problems) },
            cbRecorteDe: ComboBox { id: handles::resolve(ui, root, "cbRecorteDe", "ComboBox", &mut problems) },
            lyRecorteProp: Layout { id: handles::resolve(ui, root, "lyRecorteProp", "Layout", &mut problems) },
            lblRecorteProp: Label { id: handles::resolve(ui, root, "lblRecorteProp", "Label", &mut problems) },
            cbRecorteProp: ComboBox { id: handles::resolve(ui, root, "cbRecorteProp", "ComboBox", &mut problems) },
            lyGirar: Layout { id: handles::resolve(ui, root, "lyGirar", "Layout", &mut problems) },
            lblGirar: Label { id: handles::resolve(ui, root, "lblGirar", "Label", &mut problems) },
            nbGirar: NumberBox { id: handles::resolve(ui, root, "nbGirar", "NumberBox", &mut problems) },
            lyCantos: Layout { id: handles::resolve(ui, root, "lyCantos", "Layout", &mut problems) },
            lblCantos: Label { id: handles::resolve(ui, root, "lblCantos", "Label", &mut problems) },
            edtCantos: Edit { id: handles::resolve(ui, root, "edtCantos", "Edit", &mut problems) },
            lyEspelhar: Layout { id: handles::resolve(ui, root, "lyEspelhar", "Layout", &mut problems) },
            lblEspelhar: Label { id: handles::resolve(ui, root, "lblEspelhar", "Label", &mut problems) },
            cbEspelhar: ComboBox { id: handles::resolve(ui, root, "cbEspelhar", "ComboBox", &mut problems) },
            lyBrilho: Layout { id: handles::resolve(ui, root, "lyBrilho", "Layout", &mut problems) },
            lblBrilho: Label { id: handles::resolve(ui, root, "lblBrilho", "Label", &mut problems) },
            nbBrilho: NumberBox { id: handles::resolve(ui, root, "nbBrilho", "NumberBox", &mut problems) },
            lyContraste: Layout { id: handles::resolve(ui, root, "lyContraste", "Layout", &mut problems) },
            lblContraste: Label { id: handles::resolve(ui, root, "lblContraste", "Label", &mut problems) },
            nbContraste: NumberBox { id: handles::resolve(ui, root, "nbContraste", "NumberBox", &mut problems) },
            lySaturacao: Layout { id: handles::resolve(ui, root, "lySaturacao", "Layout", &mut problems) },
            lblSaturacao: Label { id: handles::resolve(ui, root, "lblSaturacao", "Label", &mut problems) },
            nbSaturacao: NumberBox { id: handles::resolve(ui, root, "nbSaturacao", "NumberBox", &mut problems) },
            lyMatiz: Layout { id: handles::resolve(ui, root, "lyMatiz", "Layout", &mut problems) },
            lblMatiz: Label { id: handles::resolve(ui, root, "lblMatiz", "Label", &mut problems) },
            nbMatiz: NumberBox { id: handles::resolve(ui, root, "nbMatiz", "NumberBox", &mut problems) },
            lyGama: Layout { id: handles::resolve(ui, root, "lyGama", "Layout", &mut problems) },
            lblGama: Label { id: handles::resolve(ui, root, "lblGama", "Label", &mut problems) },
            nbGama: NumberBox { id: handles::resolve(ui, root, "nbGama", "NumberBox", &mut problems) },
            chkPretoBranco: CheckBox { id: handles::resolve(ui, root, "chkPretoBranco", "CheckBox", &mut problems) },
            lyDesfoque: Layout { id: handles::resolve(ui, root, "lyDesfoque", "Layout", &mut problems) },
            lblDesfoque: Label { id: handles::resolve(ui, root, "lblDesfoque", "Label", &mut problems) },
            nbDesfoque: NumberBox { id: handles::resolve(ui, root, "nbDesfoque", "NumberBox", &mut problems) },
            lyNitidez: Layout { id: handles::resolve(ui, root, "lyNitidez", "Layout", &mut problems) },
            lblNitidez: Label { id: handles::resolve(ui, root, "lblNitidez", "Label", &mut problems) },
            nbNitidez: NumberBox { id: handles::resolve(ui, root, "nbNitidez", "NumberBox", &mut problems) },
            lyRuido: Layout { id: handles::resolve(ui, root, "lyRuido", "Layout", &mut problems) },
            lblRuido: Label { id: handles::resolve(ui, root, "lblRuido", "Label", &mut problems) },
            nbRuido: NumberBox { id: handles::resolve(ui, root, "nbRuido", "NumberBox", &mut problems) },
            lyJpeg: Layout { id: handles::resolve(ui, root, "lyJpeg", "Layout", &mut problems) },
            lblJpeg: Label { id: handles::resolve(ui, root, "lblJpeg", "Label", &mut problems) },
            nbJpeg: NumberBox { id: handles::resolve(ui, root, "nbJpeg", "NumberBox", &mut problems) },
            lblFiltrosAjuda: Label { id: handles::resolve(ui, root, "lblFiltrosAjuda", "Label", &mut problems) },
            pnlPreviaCopias: Panel { id: handles::resolve(ui, root, "pnlPreviaCopias", "Panel", &mut problems) },
            lyPreviaCopiasTopo: Layout { id: handles::resolve(ui, root, "lyPreviaCopiasTopo", "Layout", &mut problems) },
            btnOutraImagem: Button { id: handles::resolve(ui, root, "btnOutraImagem", "Button", &mut problems) },
            lblPreviaCopias: Label { id: handles::resolve(ui, root, "lblPreviaCopias", "Label", &mut problems) },
            lblPreviaCopiasInfo: Label { id: handles::resolve(ui, root, "lblPreviaCopiasInfo", "Label", &mut problems) },
            sbPreviaCopias: ScrollBox { id: handles::resolve(ui, root, "sbPreviaCopias", "ScrollBox", &mut problems) },
            flowPreviaCopias: FlowLayout { id: handles::resolve(ui, root, "flowPreviaCopias", "FlowLayout", &mut problems) },
            tabTreino: TabItem { id: handles::resolve(ui, root, "tabTreino", "TabItem", &mut problems) },
            sbConfig: ScrollBox { id: handles::resolve(ui, root, "sbConfig", "ScrollBox", &mut problems) },
            gbTreino: GroupBox { id: handles::resolve(ui, root, "gbTreino", "GroupBox", &mut problems) },
            lblModelo: Label { id: handles::resolve(ui, root, "lblModelo", "Label", &mut problems) },
            cbModelo: ComboBox { id: handles::resolve(ui, root, "cbModelo", "ComboBox", &mut problems) },
            lyEpocasLote: Layout { id: handles::resolve(ui, root, "lyEpocasLote", "Layout", &mut problems) },
            lyEpocas: Layout { id: handles::resolve(ui, root, "lyEpocas", "Layout", &mut problems) },
            lblEpocas: Label { id: handles::resolve(ui, root, "lblEpocas", "Label", &mut problems) },
            nbEpocas: NumberBox { id: handles::resolve(ui, root, "nbEpocas", "NumberBox", &mut problems) },
            lyLote: Layout { id: handles::resolve(ui, root, "lyLote", "Layout", &mut problems) },
            lblLote: Label { id: handles::resolve(ui, root, "lblLote", "Label", &mut problems) },
            nbLote: NumberBox { id: handles::resolve(ui, root, "nbLote", "NumberBox", &mut problems) },
            lyTaxaDisp: Layout { id: handles::resolve(ui, root, "lyTaxaDisp", "Layout", &mut problems) },
            lyTaxa: Layout { id: handles::resolve(ui, root, "lyTaxa", "Layout", &mut problems) },
            lblTaxa: Label { id: handles::resolve(ui, root, "lblTaxa", "Label", &mut problems) },
            nbTaxa: NumberBox { id: handles::resolve(ui, root, "nbTaxa", "NumberBox", &mut problems) },
            lyDispositivo: Layout { id: handles::resolve(ui, root, "lyDispositivo", "Layout", &mut problems) },
            lblDispositivo: Label { id: handles::resolve(ui, root, "lblDispositivo", "Label", &mut problems) },
            cbDispositivo: ComboBox { id: handles::resolve(ui, root, "cbDispositivo", "ComboBox", &mut problems) },
            lyDesempenho: Layout { id: handles::resolve(ui, root, "lyDesempenho", "Layout", &mut problems) },
            lyModoDesempenho: Layout { id: handles::resolve(ui, root, "lyModoDesempenho", "Layout", &mut problems) },
            lblDesempenho: Label { id: handles::resolve(ui, root, "lblDesempenho", "Label", &mut problems) },
            cbDesempenho: ComboBox { id: handles::resolve(ui, root, "cbDesempenho", "ComboBox", &mut problems) },
            lyProcessos: Layout { id: handles::resolve(ui, root, "lyProcessos", "Layout", &mut problems) },
            lblProcessos: Label { id: handles::resolve(ui, root, "lblProcessos", "Label", &mut problems) },
            nbProcessos: NumberBox { id: handles::resolve(ui, root, "nbProcessos", "NumberBox", &mut problems) },
            lyMemoria: Layout { id: handles::resolve(ui, root, "lyMemoria", "Layout", &mut problems) },
            lblMemoria: Label { id: handles::resolve(ui, root, "lblMemoria", "Label", &mut problems) },
            cbMemoria: ComboBox { id: handles::resolve(ui, root, "cbMemoria", "ComboBox", &mut problems) },
            chkVariacaoPadrao: CheckBox { id: handles::resolve(ui, root, "chkVariacaoPadrao", "CheckBox", &mut problems) },
            lyAcoes: Layout { id: handles::resolve(ui, root, "lyAcoes", "Layout", &mut problems) },
            btnParar: Button { id: handles::resolve(ui, root, "btnParar", "Button", &mut problems) },
            btnTreinar: Button { id: handles::resolve(ui, root, "btnTreinar", "Button", &mut problems) },
            gbResultado: GroupBox { id: handles::resolve(ui, root, "gbResultado", "GroupBox", &mut problems) },
            btnAbrirPasta: Button { id: handles::resolve(ui, root, "btnAbrirPasta", "Button", &mut problems) },
            lblOnnx: Label { id: handles::resolve(ui, root, "lblOnnx", "Label", &mut problems) },
            lyDireita: Layout { id: handles::resolve(ui, root, "lyDireita", "Layout", &mut problems) },
            lyProgresso: Layout { id: handles::resolve(ui, root, "lyProgresso", "Layout", &mut problems) },
            lblEtapa: Label { id: handles::resolve(ui, root, "lblEtapa", "Label", &mut problems) },
            pbTreino: ProgressBar { id: handles::resolve(ui, root, "pbTreino", "ProgressBar", &mut problems) },
            chtMetricas: Chart { id: handles::resolve(ui, root, "chtMetricas", "Chart", &mut problems) },
            lblComoLer: Label { id: handles::resolve(ui, root, "lblComoLer", "Label", &mut problems) },
            memLog: Memo { id: handles::resolve(ui, root, "memLog", "Memo", &mut problems) },
            tabTestar: TabItem { id: handles::resolve(ui, root, "tabTestar", "TabItem", &mut problems) },
            lyTesteTopo: Layout { id: handles::resolve(ui, root, "lyTesteTopo", "Layout", &mut problems) },
            btnEscolherTeste: Button { id: handles::resolve(ui, root, "btnEscolherTeste", "Button", &mut problems) },
            btnTestarAmostra: Button { id: handles::resolve(ui, root, "btnTestarAmostra", "Button", &mut problems) },
            chkTesteGiro: CheckBox { id: handles::resolve(ui, root, "chkTesteGiro", "CheckBox", &mut problems) },
            lyLimiar: Layout { id: handles::resolve(ui, root, "lyLimiar", "Layout", &mut problems) },
            lblLimiar: Label { id: handles::resolve(ui, root, "lblLimiar", "Label", &mut problems) },
            nbLimiar: NumberBox { id: handles::resolve(ui, root, "nbLimiar", "NumberBox", &mut problems) },
            lblTeste: Label { id: handles::resolve(ui, root, "lblTeste", "Label", &mut problems) },
            pnlPreviaTeste: Panel { id: handles::resolve(ui, root, "pnlPreviaTeste", "Panel", &mut problems) },
            lblPreviaTeste: Label { id: handles::resolve(ui, root, "lblPreviaTeste", "Label", &mut problems) },
            lblPreviaTesteDetalhe: Label { id: handles::resolve(ui, root, "lblPreviaTesteDetalhe", "Label", &mut problems) },
            lyPreviaTeste: Layout { id: handles::resolve(ui, root, "lyPreviaTeste", "Layout", &mut problems) },
            imgPreviaTeste: Image { id: handles::resolve(ui, root, "imgPreviaTeste", "Image", &mut problems) },
            sbTeste: ScrollBox { id: handles::resolve(ui, root, "sbTeste", "ScrollBox", &mut problems) },
            flowTeste: FlowLayout { id: handles::resolve(ui, root, "flowTeste", "FlowLayout", &mut problems) },
            tabComparar: TabItem { id: handles::resolve(ui, root, "tabComparar", "TabItem", &mut problems) },
            lyCompararTopo: Layout { id: handles::resolve(ui, root, "lyCompararTopo", "Layout", &mut problems) },
            lblMetricaComp: Label { id: handles::resolve(ui, root, "lblMetricaComp", "Label", &mut problems) },
            cbMetricaComp: ComboBox { id: handles::resolve(ui, root, "cbMetricaComp", "ComboBox", &mut problems) },
            lblComparar: Label { id: handles::resolve(ui, root, "lblComparar", "Label", &mut problems) },
            chtComparar: Chart { id: handles::resolve(ui, root, "chtComparar", "Chart", &mut problems) },
            dgTreinos: DataGrid { id: handles::resolve(ui, root, "dgTreinos", "DataGrid", &mut problems) },
            cdsTreinos: ClientDataSet { id: handles::resolve(ui, root, "cdsTreinos", "ClientDataSet", &mut problems) },
            dsTreinos: DataSource { id: handles::resolve(ui, root, "dsTreinos", "DataSource", &mut problems) },
            dlgTeste: OpenDialog { id: handles::resolve(ui, root, "dlgTeste", "OpenDialog", &mut problems) },
            dlgPastaProj: OpenDialog { id: handles::resolve(ui, root, "dlgPastaProj", "OpenDialog", &mut problems) },
            dlgArquivoProj: OpenDialog { id: handles::resolve(ui, root, "dlgArquivoProj", "OpenDialog", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmProjeto não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmProjetoComponents {
            form: instance.form,
            lyCabecalho: instance.lyCabecalho,
            lblTitulo: instance.lblTitulo,
            lblTipo: instance.lblTipo,
            tcProjeto: instance.tcProjeto,
            tabProjeto: instance.tabProjeto,
            sbProjeto: instance.sbProjeto,
            pnlProjeto: instance.pnlProjeto,
            lyProjetoBotoes: instance.lyProjetoBotoes,
            btnSalvarProjeto: instance.btnSalvarProjeto,
            btnDesfazerProjeto: instance.btnDesfazerProjeto,
            btnExcluir: instance.btnExcluir,
            btnVerificar: instance.btnVerificar,
            lblNomeProj: instance.lblNomeProj,
            edtNome: instance.edtNome,
            lblTipoProj: instance.lblTipoProj,
            lyBaseProj: instance.lyBaseProj,
            lblPastaBase: instance.lblPastaBase,
            lyPastaBaseLinha: instance.lyPastaBaseLinha,
            btnAbrirBase: instance.btnAbrirBase,
            btnPastaBase: instance.btnPastaBase,
            edtPastaBase: instance.edtPastaBase,
            rgFormato: instance.rgFormato,
            lyImagensProj: instance.lyImagensProj,
            lblImagens: instance.lblImagens,
            lyImagensLinha: instance.lyImagensLinha,
            btnAbrirImagens: instance.btnAbrirImagens,
            btnImagens: instance.btnImagens,
            edtImagens: instance.edtImagens,
            lyAnotacoesProj: instance.lyAnotacoesProj,
            lblAnotacoes: instance.lblAnotacoes,
            lyAnotacoesLinha: instance.lyAnotacoesLinha,
            btnAbrirAnotacoes: instance.btnAbrirAnotacoes,
            btnAnotacoes: instance.btnAnotacoes,
            edtAnotacoes: instance.edtAnotacoes,
            lyClassesProj: instance.lyClassesProj,
            lblClasses: instance.lblClasses,
            lyClassesLinha: instance.lyClassesLinha,
            btnAbrirClasses: instance.btnAbrirClasses,
            btnClasses: instance.btnClasses,
            edtClasses: instance.edtClasses,
            lyOnnxProj: instance.lyOnnxProj,
            lblOnnxDestino: instance.lblOnnxDestino,
            lyOnnxLinha: instance.lyOnnxLinha,
            btnAbrirOnnxDir: instance.btnAbrirOnnxDir,
            btnOnnxDir: instance.btnOnnxDir,
            edtOnnxDir: instance.edtOnnxDir,
            lblOnnxArquivo: instance.lblOnnxArquivo,
            lblDadosProj: instance.lblDadosProj,
            tabGaleria: instance.tabGaleria,
            lyGaleriaTopo: instance.lyGaleriaTopo,
            lblFiltro: instance.lblFiltro,
            cbFiltro: instance.cbFiltro,
            pgGaleria: instance.pgGaleria,
            lblGaleria: instance.lblGaleria,
            pnlPrevia: instance.pnlPrevia,
            lblPrevia: instance.lblPrevia,
            lblPreviaDetalhe: instance.lblPreviaDetalhe,
            lyPrevia: instance.lyPrevia,
            imgPrevia: instance.imgPrevia,
            sbGaleria: instance.sbGaleria,
            flowGaleria: instance.flowGaleria,
            tabCopias: instance.tabCopias,
            lyCopiasTopo: instance.lyCopiasTopo,
            chkCopias: instance.chkCopias,
            btnNovaCopia: instance.btnNovaCopia,
            btnDuplicarCopia: instance.btnDuplicarCopia,
            btnRemoverCopia: instance.btnRemoverCopia,
            lblCopias: instance.lblCopias,
            lvCopias: instance.lvCopias,
            pnlFiltros: instance.pnlFiltros,
            lblCopiaSel: instance.lblCopiaSel,
            sbFiltros: instance.sbFiltros,
            lyRecorte: instance.lyRecorte,
            lblRecorte: instance.lblRecorte,
            nbRecorteMin: instance.nbRecorteMin,
            nbRecorteMax: instance.nbRecorteMax,
            lyRecorteDe: instance.lyRecorteDe,
            lblRecorteDe: instance.lblRecorteDe,
            cbRecorteDe: instance.cbRecorteDe,
            lyRecorteProp: instance.lyRecorteProp,
            lblRecorteProp: instance.lblRecorteProp,
            cbRecorteProp: instance.cbRecorteProp,
            lyGirar: instance.lyGirar,
            lblGirar: instance.lblGirar,
            nbGirar: instance.nbGirar,
            lyCantos: instance.lyCantos,
            lblCantos: instance.lblCantos,
            edtCantos: instance.edtCantos,
            lyEspelhar: instance.lyEspelhar,
            lblEspelhar: instance.lblEspelhar,
            cbEspelhar: instance.cbEspelhar,
            lyBrilho: instance.lyBrilho,
            lblBrilho: instance.lblBrilho,
            nbBrilho: instance.nbBrilho,
            lyContraste: instance.lyContraste,
            lblContraste: instance.lblContraste,
            nbContraste: instance.nbContraste,
            lySaturacao: instance.lySaturacao,
            lblSaturacao: instance.lblSaturacao,
            nbSaturacao: instance.nbSaturacao,
            lyMatiz: instance.lyMatiz,
            lblMatiz: instance.lblMatiz,
            nbMatiz: instance.nbMatiz,
            lyGama: instance.lyGama,
            lblGama: instance.lblGama,
            nbGama: instance.nbGama,
            chkPretoBranco: instance.chkPretoBranco,
            lyDesfoque: instance.lyDesfoque,
            lblDesfoque: instance.lblDesfoque,
            nbDesfoque: instance.nbDesfoque,
            lyNitidez: instance.lyNitidez,
            lblNitidez: instance.lblNitidez,
            nbNitidez: instance.nbNitidez,
            lyRuido: instance.lyRuido,
            lblRuido: instance.lblRuido,
            nbRuido: instance.nbRuido,
            lyJpeg: instance.lyJpeg,
            lblJpeg: instance.lblJpeg,
            nbJpeg: instance.nbJpeg,
            lblFiltrosAjuda: instance.lblFiltrosAjuda,
            pnlPreviaCopias: instance.pnlPreviaCopias,
            lyPreviaCopiasTopo: instance.lyPreviaCopiasTopo,
            btnOutraImagem: instance.btnOutraImagem,
            lblPreviaCopias: instance.lblPreviaCopias,
            lblPreviaCopiasInfo: instance.lblPreviaCopiasInfo,
            sbPreviaCopias: instance.sbPreviaCopias,
            flowPreviaCopias: instance.flowPreviaCopias,
            tabTreino: instance.tabTreino,
            sbConfig: instance.sbConfig,
            gbTreino: instance.gbTreino,
            lblModelo: instance.lblModelo,
            cbModelo: instance.cbModelo,
            lyEpocasLote: instance.lyEpocasLote,
            lyEpocas: instance.lyEpocas,
            lblEpocas: instance.lblEpocas,
            nbEpocas: instance.nbEpocas,
            lyLote: instance.lyLote,
            lblLote: instance.lblLote,
            nbLote: instance.nbLote,
            lyTaxaDisp: instance.lyTaxaDisp,
            lyTaxa: instance.lyTaxa,
            lblTaxa: instance.lblTaxa,
            nbTaxa: instance.nbTaxa,
            lyDispositivo: instance.lyDispositivo,
            lblDispositivo: instance.lblDispositivo,
            cbDispositivo: instance.cbDispositivo,
            lyDesempenho: instance.lyDesempenho,
            lyModoDesempenho: instance.lyModoDesempenho,
            lblDesempenho: instance.lblDesempenho,
            cbDesempenho: instance.cbDesempenho,
            lyProcessos: instance.lyProcessos,
            lblProcessos: instance.lblProcessos,
            nbProcessos: instance.nbProcessos,
            lyMemoria: instance.lyMemoria,
            lblMemoria: instance.lblMemoria,
            cbMemoria: instance.cbMemoria,
            chkVariacaoPadrao: instance.chkVariacaoPadrao,
            lyAcoes: instance.lyAcoes,
            btnParar: instance.btnParar,
            btnTreinar: instance.btnTreinar,
            gbResultado: instance.gbResultado,
            btnAbrirPasta: instance.btnAbrirPasta,
            lblOnnx: instance.lblOnnx,
            lyDireita: instance.lyDireita,
            lyProgresso: instance.lyProgresso,
            lblEtapa: instance.lblEtapa,
            pbTreino: instance.pbTreino,
            chtMetricas: instance.chtMetricas,
            lblComoLer: instance.lblComoLer,
            memLog: instance.memLog,
            tabTestar: instance.tabTestar,
            lyTesteTopo: instance.lyTesteTopo,
            btnEscolherTeste: instance.btnEscolherTeste,
            btnTestarAmostra: instance.btnTestarAmostra,
            chkTesteGiro: instance.chkTesteGiro,
            lyLimiar: instance.lyLimiar,
            lblLimiar: instance.lblLimiar,
            nbLimiar: instance.nbLimiar,
            lblTeste: instance.lblTeste,
            pnlPreviaTeste: instance.pnlPreviaTeste,
            lblPreviaTeste: instance.lblPreviaTeste,
            lblPreviaTesteDetalhe: instance.lblPreviaTesteDetalhe,
            lyPreviaTeste: instance.lyPreviaTeste,
            imgPreviaTeste: instance.imgPreviaTeste,
            sbTeste: instance.sbTeste,
            flowTeste: instance.flowTeste,
            tabComparar: instance.tabComparar,
            lyCompararTopo: instance.lyCompararTopo,
            lblMetricaComp: instance.lblMetricaComp,
            cbMetricaComp: instance.cbMetricaComp,
            lblComparar: instance.lblComparar,
            chtComparar: instance.chtComparar,
            dgTreinos: instance.dgTreinos,
            cdsTreinos: instance.cdsTreinos,
            dsTreinos: instance.dsTreinos,
            dlgTeste: instance.dlgTeste,
            dlgPastaProj: instance.dlgPastaProj,
            dlgArquivoProj: instance.dlgArquivoProj,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmProjeto aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmProjeto chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmProjetoComponents> {
        ui.form_components(ui.find_path("frmProjeto")?)
    }

    /// Cria o frmProjeto (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmProjeto")
    }

    /// Cria mais um frmProjeto dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmProjeto`, `frmProjeto2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmProjetoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmProjeto")?;
        let name = ui.free_name_in(parent, "frmProjeto");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmProjeto (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmProjetoComponents> {
        ui.form_components(root)
    }

    /// O frmProjeto aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmProjeto, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmProjeto> {
        ui.form_instance(ui.find_path("frmProjeto")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmProjeto> {
        let form = ui.find_path("frmProjeto")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvarProjeto" => Some(self.btnSalvarProjeto),
            "btnDesfazerProjeto" => Some(self.btnDesfazerProjeto),
            "btnExcluir" => Some(self.btnExcluir),
            "btnVerificar" => Some(self.btnVerificar),
            "btnAbrirBase" => Some(self.btnAbrirBase),
            "btnPastaBase" => Some(self.btnPastaBase),
            "btnAbrirImagens" => Some(self.btnAbrirImagens),
            "btnImagens" => Some(self.btnImagens),
            "btnAbrirAnotacoes" => Some(self.btnAbrirAnotacoes),
            "btnAnotacoes" => Some(self.btnAnotacoes),
            "btnAbrirClasses" => Some(self.btnAbrirClasses),
            "btnClasses" => Some(self.btnClasses),
            "btnAbrirOnnxDir" => Some(self.btnAbrirOnnxDir),
            "btnOnnxDir" => Some(self.btnOnnxDir),
            "btnNovaCopia" => Some(self.btnNovaCopia),
            "btnDuplicarCopia" => Some(self.btnDuplicarCopia),
            "btnRemoverCopia" => Some(self.btnRemoverCopia),
            "btnOutraImagem" => Some(self.btnOutraImagem),
            "btnParar" => Some(self.btnParar),
            "btnTreinar" => Some(self.btnTreinar),
            "btnAbrirPasta" => Some(self.btnAbrirPasta),
            "btnEscolherTeste" => Some(self.btnEscolherTeste),
            "btnTestarAmostra" => Some(self.btnTestarAmostra),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Chart deste form com o nome (`None` se não há um Chart com ele).
    pub fn find_chart(&self, name: &str) -> Option<Chart> {
        match name {
            "chtMetricas" => Some(self.chtMetricas),
            "chtComparar" => Some(self.chtComparar),
            _ => None,
        }
    }

    /// O Chart que disparou o evento (`None` se o `sender` não é um Chart deste form).
    pub fn sender_as_chart(&self, ui: &Ui, sender: ComponentId) -> Option<Chart> {
        self.find_chart(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkCopias" => Some(self.chkCopias),
            "chkPretoBranco" => Some(self.chkPretoBranco),
            "chkVariacaoPadrao" => Some(self.chkVariacaoPadrao),
            "chkTesteGiro" => Some(self.chkTesteGiro),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ClientDataSet deste form com o nome (`None` se não há um ClientDataSet com ele).
    pub fn find_client_data_set(&self, name: &str) -> Option<ClientDataSet> {
        match name {
            "cdsTreinos" => Some(self.cdsTreinos),
            _ => None,
        }
    }

    /// O ClientDataSet que disparou o evento (`None` se o `sender` não é um ClientDataSet deste form).
    pub fn sender_as_client_data_set(&self, ui: &Ui, sender: ComponentId) -> Option<ClientDataSet> {
        self.find_client_data_set(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbFiltro" => Some(self.cbFiltro),
            "cbRecorteDe" => Some(self.cbRecorteDe),
            "cbRecorteProp" => Some(self.cbRecorteProp),
            "cbEspelhar" => Some(self.cbEspelhar),
            "cbModelo" => Some(self.cbModelo),
            "cbDispositivo" => Some(self.cbDispositivo),
            "cbDesempenho" => Some(self.cbDesempenho),
            "cbMemoria" => Some(self.cbMemoria),
            "cbMetricaComp" => Some(self.cbMetricaComp),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O DataGrid deste form com o nome (`None` se não há um DataGrid com ele).
    pub fn find_data_grid(&self, name: &str) -> Option<DataGrid> {
        match name {
            "dgTreinos" => Some(self.dgTreinos),
            _ => None,
        }
    }

    /// O DataGrid que disparou o evento (`None` se o `sender` não é um DataGrid deste form).
    pub fn sender_as_data_grid(&self, ui: &Ui, sender: ComponentId) -> Option<DataGrid> {
        self.find_data_grid(ui.name(sender)?)
    }

    /// O DataSource deste form com o nome (`None` se não há um DataSource com ele).
    pub fn find_data_source(&self, name: &str) -> Option<DataSource> {
        match name {
            "dsTreinos" => Some(self.dsTreinos),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtPastaBase" => Some(self.edtPastaBase),
            "edtImagens" => Some(self.edtImagens),
            "edtAnotacoes" => Some(self.edtAnotacoes),
            "edtClasses" => Some(self.edtClasses),
            "edtOnnxDir" => Some(self.edtOnnxDir),
            "edtCantos" => Some(self.edtCantos),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "flowGaleria" => Some(self.flowGaleria),
            "flowPreviaCopias" => Some(self.flowPreviaCopias),
            "flowTeste" => Some(self.flowTeste),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O GroupBox deste form com o nome (`None` se não há um GroupBox com ele).
    pub fn find_group_box(&self, name: &str) -> Option<GroupBox> {
        match name {
            "gbTreino" => Some(self.gbTreino),
            "gbResultado" => Some(self.gbResultado),
            _ => None,
        }
    }

    /// O GroupBox que disparou o evento (`None` se o `sender` não é um GroupBox deste form).
    pub fn sender_as_group_box(&self, ui: &Ui, sender: ComponentId) -> Option<GroupBox> {
        self.find_group_box(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgPrevia" => Some(self.imgPrevia),
            "imgPreviaTeste" => Some(self.imgPreviaTeste),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblTipo" => Some(self.lblTipo),
            "lblNomeProj" => Some(self.lblNomeProj),
            "lblTipoProj" => Some(self.lblTipoProj),
            "lblPastaBase" => Some(self.lblPastaBase),
            "lblImagens" => Some(self.lblImagens),
            "lblAnotacoes" => Some(self.lblAnotacoes),
            "lblClasses" => Some(self.lblClasses),
            "lblOnnxDestino" => Some(self.lblOnnxDestino),
            "lblOnnxArquivo" => Some(self.lblOnnxArquivo),
            "lblDadosProj" => Some(self.lblDadosProj),
            "lblFiltro" => Some(self.lblFiltro),
            "lblGaleria" => Some(self.lblGaleria),
            "lblPrevia" => Some(self.lblPrevia),
            "lblPreviaDetalhe" => Some(self.lblPreviaDetalhe),
            "lblCopias" => Some(self.lblCopias),
            "lblCopiaSel" => Some(self.lblCopiaSel),
            "lblRecorte" => Some(self.lblRecorte),
            "lblRecorteDe" => Some(self.lblRecorteDe),
            "lblRecorteProp" => Some(self.lblRecorteProp),
            "lblGirar" => Some(self.lblGirar),
            "lblCantos" => Some(self.lblCantos),
            "lblEspelhar" => Some(self.lblEspelhar),
            "lblBrilho" => Some(self.lblBrilho),
            "lblContraste" => Some(self.lblContraste),
            "lblSaturacao" => Some(self.lblSaturacao),
            "lblMatiz" => Some(self.lblMatiz),
            "lblGama" => Some(self.lblGama),
            "lblDesfoque" => Some(self.lblDesfoque),
            "lblNitidez" => Some(self.lblNitidez),
            "lblRuido" => Some(self.lblRuido),
            "lblJpeg" => Some(self.lblJpeg),
            "lblFiltrosAjuda" => Some(self.lblFiltrosAjuda),
            "lblPreviaCopias" => Some(self.lblPreviaCopias),
            "lblPreviaCopiasInfo" => Some(self.lblPreviaCopiasInfo),
            "lblModelo" => Some(self.lblModelo),
            "lblEpocas" => Some(self.lblEpocas),
            "lblLote" => Some(self.lblLote),
            "lblTaxa" => Some(self.lblTaxa),
            "lblDispositivo" => Some(self.lblDispositivo),
            "lblDesempenho" => Some(self.lblDesempenho),
            "lblProcessos" => Some(self.lblProcessos),
            "lblMemoria" => Some(self.lblMemoria),
            "lblOnnx" => Some(self.lblOnnx),
            "lblEtapa" => Some(self.lblEtapa),
            "lblComoLer" => Some(self.lblComoLer),
            "lblLimiar" => Some(self.lblLimiar),
            "lblTeste" => Some(self.lblTeste),
            "lblPreviaTeste" => Some(self.lblPreviaTeste),
            "lblPreviaTesteDetalhe" => Some(self.lblPreviaTesteDetalhe),
            "lblMetricaComp" => Some(self.lblMetricaComp),
            "lblComparar" => Some(self.lblComparar),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "lyCabecalho" => Some(self.lyCabecalho),
            "lyProjetoBotoes" => Some(self.lyProjetoBotoes),
            "lyBaseProj" => Some(self.lyBaseProj),
            "lyPastaBaseLinha" => Some(self.lyPastaBaseLinha),
            "lyImagensProj" => Some(self.lyImagensProj),
            "lyImagensLinha" => Some(self.lyImagensLinha),
            "lyAnotacoesProj" => Some(self.lyAnotacoesProj),
            "lyAnotacoesLinha" => Some(self.lyAnotacoesLinha),
            "lyClassesProj" => Some(self.lyClassesProj),
            "lyClassesLinha" => Some(self.lyClassesLinha),
            "lyOnnxProj" => Some(self.lyOnnxProj),
            "lyOnnxLinha" => Some(self.lyOnnxLinha),
            "lyGaleriaTopo" => Some(self.lyGaleriaTopo),
            "lyPrevia" => Some(self.lyPrevia),
            "lyCopiasTopo" => Some(self.lyCopiasTopo),
            "lyRecorte" => Some(self.lyRecorte),
            "lyRecorteDe" => Some(self.lyRecorteDe),
            "lyRecorteProp" => Some(self.lyRecorteProp),
            "lyGirar" => Some(self.lyGirar),
            "lyCantos" => Some(self.lyCantos),
            "lyEspelhar" => Some(self.lyEspelhar),
            "lyBrilho" => Some(self.lyBrilho),
            "lyContraste" => Some(self.lyContraste),
            "lySaturacao" => Some(self.lySaturacao),
            "lyMatiz" => Some(self.lyMatiz),
            "lyGama" => Some(self.lyGama),
            "lyDesfoque" => Some(self.lyDesfoque),
            "lyNitidez" => Some(self.lyNitidez),
            "lyRuido" => Some(self.lyRuido),
            "lyJpeg" => Some(self.lyJpeg),
            "lyPreviaCopiasTopo" => Some(self.lyPreviaCopiasTopo),
            "lyEpocasLote" => Some(self.lyEpocasLote),
            "lyEpocas" => Some(self.lyEpocas),
            "lyLote" => Some(self.lyLote),
            "lyTaxaDisp" => Some(self.lyTaxaDisp),
            "lyTaxa" => Some(self.lyTaxa),
            "lyDispositivo" => Some(self.lyDispositivo),
            "lyDesempenho" => Some(self.lyDesempenho),
            "lyModoDesempenho" => Some(self.lyModoDesempenho),
            "lyProcessos" => Some(self.lyProcessos),
            "lyMemoria" => Some(self.lyMemoria),
            "lyAcoes" => Some(self.lyAcoes),
            "lyDireita" => Some(self.lyDireita),
            "lyProgresso" => Some(self.lyProgresso),
            "lyTesteTopo" => Some(self.lyTesteTopo),
            "lyLimiar" => Some(self.lyLimiar),
            "lyPreviaTeste" => Some(self.lyPreviaTeste),
            "lyCompararTopo" => Some(self.lyCompararTopo),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ListView deste form com o nome (`None` se não há um ListView com ele).
    pub fn find_list_view(&self, name: &str) -> Option<ListView> {
        match name {
            "lvCopias" => Some(self.lvCopias),
            _ => None,
        }
    }

    /// O ListView que disparou o evento (`None` se o `sender` não é um ListView deste form).
    pub fn sender_as_list_view(&self, ui: &Ui, sender: ComponentId) -> Option<ListView> {
        self.find_list_view(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memLog" => Some(self.memLog),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbRecorteMin" => Some(self.nbRecorteMin),
            "nbRecorteMax" => Some(self.nbRecorteMax),
            "nbGirar" => Some(self.nbGirar),
            "nbBrilho" => Some(self.nbBrilho),
            "nbContraste" => Some(self.nbContraste),
            "nbSaturacao" => Some(self.nbSaturacao),
            "nbMatiz" => Some(self.nbMatiz),
            "nbGama" => Some(self.nbGama),
            "nbDesfoque" => Some(self.nbDesfoque),
            "nbNitidez" => Some(self.nbNitidez),
            "nbRuido" => Some(self.nbRuido),
            "nbJpeg" => Some(self.nbJpeg),
            "nbEpocas" => Some(self.nbEpocas),
            "nbLote" => Some(self.nbLote),
            "nbTaxa" => Some(self.nbTaxa),
            "nbProcessos" => Some(self.nbProcessos),
            "nbLimiar" => Some(self.nbLimiar),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgTeste" => Some(self.dlgTeste),
            "dlgPastaProj" => Some(self.dlgPastaProj),
            "dlgArquivoProj" => Some(self.dlgArquivoProj),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Pagination deste form com o nome (`None` se não há um Pagination com ele).
    pub fn find_pagination(&self, name: &str) -> Option<Pagination> {
        match name {
            "pgGaleria" => Some(self.pgGaleria),
            _ => None,
        }
    }

    /// O Pagination que disparou o evento (`None` se o `sender` não é um Pagination deste form).
    pub fn sender_as_pagination(&self, ui: &Ui, sender: ComponentId) -> Option<Pagination> {
        self.find_pagination(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlProjeto" => Some(self.pnlProjeto),
            "pnlPrevia" => Some(self.pnlPrevia),
            "pnlFiltros" => Some(self.pnlFiltros),
            "pnlPreviaCopias" => Some(self.pnlPreviaCopias),
            "pnlPreviaTeste" => Some(self.pnlPreviaTeste),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbTreino" => Some(self.pbTreino),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }

    /// O RadioGroup deste form com o nome (`None` se não há um RadioGroup com ele).
    pub fn find_radio_group(&self, name: &str) -> Option<RadioGroup> {
        match name {
            "rgFormato" => Some(self.rgFormato),
            _ => None,
        }
    }

    /// O RadioGroup que disparou o evento (`None` se o `sender` não é um RadioGroup deste form).
    pub fn sender_as_radio_group(&self, ui: &Ui, sender: ComponentId) -> Option<RadioGroup> {
        self.find_radio_group(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbProjeto" => Some(self.sbProjeto),
            "sbGaleria" => Some(self.sbGaleria),
            "sbFiltros" => Some(self.sbFiltros),
            "sbPreviaCopias" => Some(self.sbPreviaCopias),
            "sbConfig" => Some(self.sbConfig),
            "sbTeste" => Some(self.sbTeste),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tcProjeto" => Some(self.tcProjeto),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabProjeto" => Some(self.tabProjeto),
            "tabGaleria" => Some(self.tabGaleria),
            "tabCopias" => Some(self.tabCopias),
            "tabTreino" => Some(self.tabTreino),
            "tabTestar" => Some(self.tabTestar),
            "tabComparar" => Some(self.tabComparar),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
