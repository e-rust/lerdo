
/// O form fraTabela: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraTabela {
    pub form: Form,
    pub lyTabelaTopo: Layout,
    pub lblAlvo: Label,
    pub cbAlvo: ComboBox,
    pub btnTabelaLer: Button,
    pub lblTabelaResumo: Label,
    pub lySerie: Layout,
    pub lblDataSerie: Label,
    pub cbDataSerie: ComboBox,
    pub lblColunaSerie: Label,
    pub cbColunaSerie: ComboBox,
    pub lblSerieDica: Label,
    pub lySenha: Layout,
    pub lblSenha: Label,
    pub cbSenhaBanco: ComboBox,
    pub edtSenha: Edit,
    pub btnSenhaGravar: Button,
    pub lblSenhaDica: Label,
    pub lyAjustes: Layout,
    pub btnCalculadas: Button,
    pub btnFiltros: Button,
    pub btnJuntar: Button,
    pub chkRepetidas: CheckBox,
    pub lblAjustes: Label,
    pub pnlCalculadas: Panel,
    pub lyCalcNovo: Layout,
    pub cbCalcTipo: ComboBox,
    pub cbCalcColuna: ComboBox,
    pub cbCalcParte: ComboBox,
    pub edtCalcNome: Edit,
    pub btnCalcAcrescentar: Button,
    pub edtCalcConta: Edit,
    pub lblCalcDica: Label,
    pub lyCalcLista: Layout,
    pub lyCalcBotoes: Layout,
    pub btnCalcTirar: Button,
    pub lbCalculadas: ListBox,
    pub pnlFiltros: Panel,
    pub lyFiltroNovo: Layout,
    pub lblFiltroTira: Label,
    pub cbFiltroColuna: ComboBox,
    pub cbFiltroCondicao: ComboBox,
    pub chkFiltroE: CheckBox,
    pub btnFiltroAcrescentar: Button,
    pub edtFiltroValor: Edit,
    pub lblFiltroDica: Label,
    pub lyFiltroLista: Layout,
    pub lyFiltroBotoes: Layout,
    pub btnFiltroTirar: Button,
    pub lbFiltros: ListBox,
    pub pnlJuntar: Panel,
    pub lyJuntarArquivo: Layout,
    pub lblJuntarArquivo: Label,
    pub btnJuntarProcurar: Button,
    pub edtJuntarTabela: Edit,
    pub edtJuntarArquivo: Edit,
    pub lyJuntarChave: Layout,
    pub lblJuntarChave: Label,
    pub cbJuntarAqui: ComboBox,
    pub edtJuntarLa: Edit,
    pub btnJuntarAcrescentar: Button,
    pub edtJuntarColunas: Edit,
    pub lblJuntarDica: Label,
    pub lyJuntarLista: Layout,
    pub lyJuntarBotoes: Layout,
    pub btnJuntarTirar: Button,
    pub lbJuntas: ListBox,
    pub lblTabelaAvisos: Label,
    pub lyColunas: Layout,
    pub pnlColuna: Panel,
    pub lblColunaNome: Label,
    pub lyTipoColuna: Layout,
    pub lblTipoColuna: Label,
    pub cbTipoColuna: ComboBox,
    pub lyFormatoData: Layout,
    pub lblFormatoData: Label,
    pub btnFormatoData: Button,
    pub edtFormatoData: Edit,
    pub lblFormatoDica: Label,
    pub chkUsarColuna: CheckBox,
    pub chtColuna: Chart,
    pub splColunas: Splitter,
    pub dgColunas: DataGrid,
    pub splPrevia: Splitter,
    pub lblPrevia: Label,
    pub dgPrevia: DataGrid,
    pub cdsColunas: ClientDataSet,
    pub dsColunas: DataSource,
    pub cdsPrevia: ClientDataSet,
    pub dsPrevia: DataSource,
    pub dlgJuntarArquivo: OpenDialog,
    pub data: super::fratabela::Data,
}

/// Os componentes do fraTabela sem o estado, para o código fora dos handlers
/// (`FraTabela::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraTabelaComponents {
    pub form: Form,
    pub lyTabelaTopo: Layout,
    pub lblAlvo: Label,
    pub cbAlvo: ComboBox,
    pub btnTabelaLer: Button,
    pub lblTabelaResumo: Label,
    pub lySerie: Layout,
    pub lblDataSerie: Label,
    pub cbDataSerie: ComboBox,
    pub lblColunaSerie: Label,
    pub cbColunaSerie: ComboBox,
    pub lblSerieDica: Label,
    pub lySenha: Layout,
    pub lblSenha: Label,
    pub cbSenhaBanco: ComboBox,
    pub edtSenha: Edit,
    pub btnSenhaGravar: Button,
    pub lblSenhaDica: Label,
    pub lyAjustes: Layout,
    pub btnCalculadas: Button,
    pub btnFiltros: Button,
    pub btnJuntar: Button,
    pub chkRepetidas: CheckBox,
    pub lblAjustes: Label,
    pub pnlCalculadas: Panel,
    pub lyCalcNovo: Layout,
    pub cbCalcTipo: ComboBox,
    pub cbCalcColuna: ComboBox,
    pub cbCalcParte: ComboBox,
    pub edtCalcNome: Edit,
    pub btnCalcAcrescentar: Button,
    pub edtCalcConta: Edit,
    pub lblCalcDica: Label,
    pub lyCalcLista: Layout,
    pub lyCalcBotoes: Layout,
    pub btnCalcTirar: Button,
    pub lbCalculadas: ListBox,
    pub pnlFiltros: Panel,
    pub lyFiltroNovo: Layout,
    pub lblFiltroTira: Label,
    pub cbFiltroColuna: ComboBox,
    pub cbFiltroCondicao: ComboBox,
    pub chkFiltroE: CheckBox,
    pub btnFiltroAcrescentar: Button,
    pub edtFiltroValor: Edit,
    pub lblFiltroDica: Label,
    pub lyFiltroLista: Layout,
    pub lyFiltroBotoes: Layout,
    pub btnFiltroTirar: Button,
    pub lbFiltros: ListBox,
    pub pnlJuntar: Panel,
    pub lyJuntarArquivo: Layout,
    pub lblJuntarArquivo: Label,
    pub btnJuntarProcurar: Button,
    pub edtJuntarTabela: Edit,
    pub edtJuntarArquivo: Edit,
    pub lyJuntarChave: Layout,
    pub lblJuntarChave: Label,
    pub cbJuntarAqui: ComboBox,
    pub edtJuntarLa: Edit,
    pub btnJuntarAcrescentar: Button,
    pub edtJuntarColunas: Edit,
    pub lblJuntarDica: Label,
    pub lyJuntarLista: Layout,
    pub lyJuntarBotoes: Layout,
    pub btnJuntarTirar: Button,
    pub lbJuntas: ListBox,
    pub lblTabelaAvisos: Label,
    pub lyColunas: Layout,
    pub pnlColuna: Panel,
    pub lblColunaNome: Label,
    pub lyTipoColuna: Layout,
    pub lblTipoColuna: Label,
    pub cbTipoColuna: ComboBox,
    pub lyFormatoData: Layout,
    pub lblFormatoData: Label,
    pub btnFormatoData: Button,
    pub edtFormatoData: Edit,
    pub lblFormatoDica: Label,
    pub chkUsarColuna: CheckBox,
    pub chtColuna: Chart,
    pub splColunas: Splitter,
    pub dgColunas: DataGrid,
    pub splPrevia: Splitter,
    pub lblPrevia: Label,
    pub dgPrevia: DataGrid,
    pub cdsColunas: ClientDataSet,
    pub dsColunas: DataSource,
    pub cdsPrevia: ClientDataSet,
    pub dsPrevia: DataSource,
    pub dlgJuntarArquivo: OpenDialog,
}

impl std::ops::Deref for FraTabela {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraTabela {
    /// Monta a instância de um fraTabela recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyTabelaTopo: Layout { id: handles::resolve(ui, root, "lyTabelaTopo", "Layout", &mut problems) },
            lblAlvo: Label { id: handles::resolve(ui, root, "lblAlvo", "Label", &mut problems) },
            cbAlvo: ComboBox { id: handles::resolve(ui, root, "cbAlvo", "ComboBox", &mut problems) },
            btnTabelaLer: Button { id: handles::resolve(ui, root, "btnTabelaLer", "Button", &mut problems) },
            lblTabelaResumo: Label { id: handles::resolve(ui, root, "lblTabelaResumo", "Label", &mut problems) },
            lySerie: Layout { id: handles::resolve(ui, root, "lySerie", "Layout", &mut problems) },
            lblDataSerie: Label { id: handles::resolve(ui, root, "lblDataSerie", "Label", &mut problems) },
            cbDataSerie: ComboBox { id: handles::resolve(ui, root, "cbDataSerie", "ComboBox", &mut problems) },
            lblColunaSerie: Label { id: handles::resolve(ui, root, "lblColunaSerie", "Label", &mut problems) },
            cbColunaSerie: ComboBox { id: handles::resolve(ui, root, "cbColunaSerie", "ComboBox", &mut problems) },
            lblSerieDica: Label { id: handles::resolve(ui, root, "lblSerieDica", "Label", &mut problems) },
            lySenha: Layout { id: handles::resolve(ui, root, "lySenha", "Layout", &mut problems) },
            lblSenha: Label { id: handles::resolve(ui, root, "lblSenha", "Label", &mut problems) },
            cbSenhaBanco: ComboBox { id: handles::resolve(ui, root, "cbSenhaBanco", "ComboBox", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            btnSenhaGravar: Button { id: handles::resolve(ui, root, "btnSenhaGravar", "Button", &mut problems) },
            lblSenhaDica: Label { id: handles::resolve(ui, root, "lblSenhaDica", "Label", &mut problems) },
            lyAjustes: Layout { id: handles::resolve(ui, root, "lyAjustes", "Layout", &mut problems) },
            btnCalculadas: Button { id: handles::resolve(ui, root, "btnCalculadas", "Button", &mut problems) },
            btnFiltros: Button { id: handles::resolve(ui, root, "btnFiltros", "Button", &mut problems) },
            btnJuntar: Button { id: handles::resolve(ui, root, "btnJuntar", "Button", &mut problems) },
            chkRepetidas: CheckBox { id: handles::resolve(ui, root, "chkRepetidas", "CheckBox", &mut problems) },
            lblAjustes: Label { id: handles::resolve(ui, root, "lblAjustes", "Label", &mut problems) },
            pnlCalculadas: Panel { id: handles::resolve(ui, root, "pnlCalculadas", "Panel", &mut problems) },
            lyCalcNovo: Layout { id: handles::resolve(ui, root, "lyCalcNovo", "Layout", &mut problems) },
            cbCalcTipo: ComboBox { id: handles::resolve(ui, root, "cbCalcTipo", "ComboBox", &mut problems) },
            cbCalcColuna: ComboBox { id: handles::resolve(ui, root, "cbCalcColuna", "ComboBox", &mut problems) },
            cbCalcParte: ComboBox { id: handles::resolve(ui, root, "cbCalcParte", "ComboBox", &mut problems) },
            edtCalcNome: Edit { id: handles::resolve(ui, root, "edtCalcNome", "Edit", &mut problems) },
            btnCalcAcrescentar: Button { id: handles::resolve(ui, root, "btnCalcAcrescentar", "Button", &mut problems) },
            edtCalcConta: Edit { id: handles::resolve(ui, root, "edtCalcConta", "Edit", &mut problems) },
            lblCalcDica: Label { id: handles::resolve(ui, root, "lblCalcDica", "Label", &mut problems) },
            lyCalcLista: Layout { id: handles::resolve(ui, root, "lyCalcLista", "Layout", &mut problems) },
            lyCalcBotoes: Layout { id: handles::resolve(ui, root, "lyCalcBotoes", "Layout", &mut problems) },
            btnCalcTirar: Button { id: handles::resolve(ui, root, "btnCalcTirar", "Button", &mut problems) },
            lbCalculadas: ListBox { id: handles::resolve(ui, root, "lbCalculadas", "ListBox", &mut problems) },
            pnlFiltros: Panel { id: handles::resolve(ui, root, "pnlFiltros", "Panel", &mut problems) },
            lyFiltroNovo: Layout { id: handles::resolve(ui, root, "lyFiltroNovo", "Layout", &mut problems) },
            lblFiltroTira: Label { id: handles::resolve(ui, root, "lblFiltroTira", "Label", &mut problems) },
            cbFiltroColuna: ComboBox { id: handles::resolve(ui, root, "cbFiltroColuna", "ComboBox", &mut problems) },
            cbFiltroCondicao: ComboBox { id: handles::resolve(ui, root, "cbFiltroCondicao", "ComboBox", &mut problems) },
            chkFiltroE: CheckBox { id: handles::resolve(ui, root, "chkFiltroE", "CheckBox", &mut problems) },
            btnFiltroAcrescentar: Button { id: handles::resolve(ui, root, "btnFiltroAcrescentar", "Button", &mut problems) },
            edtFiltroValor: Edit { id: handles::resolve(ui, root, "edtFiltroValor", "Edit", &mut problems) },
            lblFiltroDica: Label { id: handles::resolve(ui, root, "lblFiltroDica", "Label", &mut problems) },
            lyFiltroLista: Layout { id: handles::resolve(ui, root, "lyFiltroLista", "Layout", &mut problems) },
            lyFiltroBotoes: Layout { id: handles::resolve(ui, root, "lyFiltroBotoes", "Layout", &mut problems) },
            btnFiltroTirar: Button { id: handles::resolve(ui, root, "btnFiltroTirar", "Button", &mut problems) },
            lbFiltros: ListBox { id: handles::resolve(ui, root, "lbFiltros", "ListBox", &mut problems) },
            pnlJuntar: Panel { id: handles::resolve(ui, root, "pnlJuntar", "Panel", &mut problems) },
            lyJuntarArquivo: Layout { id: handles::resolve(ui, root, "lyJuntarArquivo", "Layout", &mut problems) },
            lblJuntarArquivo: Label { id: handles::resolve(ui, root, "lblJuntarArquivo", "Label", &mut problems) },
            btnJuntarProcurar: Button { id: handles::resolve(ui, root, "btnJuntarProcurar", "Button", &mut problems) },
            edtJuntarTabela: Edit { id: handles::resolve(ui, root, "edtJuntarTabela", "Edit", &mut problems) },
            edtJuntarArquivo: Edit { id: handles::resolve(ui, root, "edtJuntarArquivo", "Edit", &mut problems) },
            lyJuntarChave: Layout { id: handles::resolve(ui, root, "lyJuntarChave", "Layout", &mut problems) },
            lblJuntarChave: Label { id: handles::resolve(ui, root, "lblJuntarChave", "Label", &mut problems) },
            cbJuntarAqui: ComboBox { id: handles::resolve(ui, root, "cbJuntarAqui", "ComboBox", &mut problems) },
            edtJuntarLa: Edit { id: handles::resolve(ui, root, "edtJuntarLa", "Edit", &mut problems) },
            btnJuntarAcrescentar: Button { id: handles::resolve(ui, root, "btnJuntarAcrescentar", "Button", &mut problems) },
            edtJuntarColunas: Edit { id: handles::resolve(ui, root, "edtJuntarColunas", "Edit", &mut problems) },
            lblJuntarDica: Label { id: handles::resolve(ui, root, "lblJuntarDica", "Label", &mut problems) },
            lyJuntarLista: Layout { id: handles::resolve(ui, root, "lyJuntarLista", "Layout", &mut problems) },
            lyJuntarBotoes: Layout { id: handles::resolve(ui, root, "lyJuntarBotoes", "Layout", &mut problems) },
            btnJuntarTirar: Button { id: handles::resolve(ui, root, "btnJuntarTirar", "Button", &mut problems) },
            lbJuntas: ListBox { id: handles::resolve(ui, root, "lbJuntas", "ListBox", &mut problems) },
            lblTabelaAvisos: Label { id: handles::resolve(ui, root, "lblTabelaAvisos", "Label", &mut problems) },
            lyColunas: Layout { id: handles::resolve(ui, root, "lyColunas", "Layout", &mut problems) },
            pnlColuna: Panel { id: handles::resolve(ui, root, "pnlColuna", "Panel", &mut problems) },
            lblColunaNome: Label { id: handles::resolve(ui, root, "lblColunaNome", "Label", &mut problems) },
            lyTipoColuna: Layout { id: handles::resolve(ui, root, "lyTipoColuna", "Layout", &mut problems) },
            lblTipoColuna: Label { id: handles::resolve(ui, root, "lblTipoColuna", "Label", &mut problems) },
            cbTipoColuna: ComboBox { id: handles::resolve(ui, root, "cbTipoColuna", "ComboBox", &mut problems) },
            lyFormatoData: Layout { id: handles::resolve(ui, root, "lyFormatoData", "Layout", &mut problems) },
            lblFormatoData: Label { id: handles::resolve(ui, root, "lblFormatoData", "Label", &mut problems) },
            btnFormatoData: Button { id: handles::resolve(ui, root, "btnFormatoData", "Button", &mut problems) },
            edtFormatoData: Edit { id: handles::resolve(ui, root, "edtFormatoData", "Edit", &mut problems) },
            lblFormatoDica: Label { id: handles::resolve(ui, root, "lblFormatoDica", "Label", &mut problems) },
            chkUsarColuna: CheckBox { id: handles::resolve(ui, root, "chkUsarColuna", "CheckBox", &mut problems) },
            chtColuna: Chart { id: handles::resolve(ui, root, "chtColuna", "Chart", &mut problems) },
            splColunas: Splitter { id: handles::resolve(ui, root, "splColunas", "Splitter", &mut problems) },
            dgColunas: DataGrid { id: handles::resolve(ui, root, "dgColunas", "DataGrid", &mut problems) },
            splPrevia: Splitter { id: handles::resolve(ui, root, "splPrevia", "Splitter", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            dgPrevia: DataGrid { id: handles::resolve(ui, root, "dgPrevia", "DataGrid", &mut problems) },
            cdsColunas: ClientDataSet { id: handles::resolve(ui, root, "cdsColunas", "ClientDataSet", &mut problems) },
            dsColunas: DataSource { id: handles::resolve(ui, root, "dsColunas", "DataSource", &mut problems) },
            cdsPrevia: ClientDataSet { id: handles::resolve(ui, root, "cdsPrevia", "ClientDataSet", &mut problems) },
            dsPrevia: DataSource { id: handles::resolve(ui, root, "dsPrevia", "DataSource", &mut problems) },
            dlgJuntarArquivo: OpenDialog { id: handles::resolve(ui, root, "dlgJuntarArquivo", "OpenDialog", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraTabela não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraTabelaComponents {
            form: instance.form,
            lyTabelaTopo: instance.lyTabelaTopo,
            lblAlvo: instance.lblAlvo,
            cbAlvo: instance.cbAlvo,
            btnTabelaLer: instance.btnTabelaLer,
            lblTabelaResumo: instance.lblTabelaResumo,
            lySerie: instance.lySerie,
            lblDataSerie: instance.lblDataSerie,
            cbDataSerie: instance.cbDataSerie,
            lblColunaSerie: instance.lblColunaSerie,
            cbColunaSerie: instance.cbColunaSerie,
            lblSerieDica: instance.lblSerieDica,
            lySenha: instance.lySenha,
            lblSenha: instance.lblSenha,
            cbSenhaBanco: instance.cbSenhaBanco,
            edtSenha: instance.edtSenha,
            btnSenhaGravar: instance.btnSenhaGravar,
            lblSenhaDica: instance.lblSenhaDica,
            lyAjustes: instance.lyAjustes,
            btnCalculadas: instance.btnCalculadas,
            btnFiltros: instance.btnFiltros,
            btnJuntar: instance.btnJuntar,
            chkRepetidas: instance.chkRepetidas,
            lblAjustes: instance.lblAjustes,
            pnlCalculadas: instance.pnlCalculadas,
            lyCalcNovo: instance.lyCalcNovo,
            cbCalcTipo: instance.cbCalcTipo,
            cbCalcColuna: instance.cbCalcColuna,
            cbCalcParte: instance.cbCalcParte,
            edtCalcNome: instance.edtCalcNome,
            btnCalcAcrescentar: instance.btnCalcAcrescentar,
            edtCalcConta: instance.edtCalcConta,
            lblCalcDica: instance.lblCalcDica,
            lyCalcLista: instance.lyCalcLista,
            lyCalcBotoes: instance.lyCalcBotoes,
            btnCalcTirar: instance.btnCalcTirar,
            lbCalculadas: instance.lbCalculadas,
            pnlFiltros: instance.pnlFiltros,
            lyFiltroNovo: instance.lyFiltroNovo,
            lblFiltroTira: instance.lblFiltroTira,
            cbFiltroColuna: instance.cbFiltroColuna,
            cbFiltroCondicao: instance.cbFiltroCondicao,
            chkFiltroE: instance.chkFiltroE,
            btnFiltroAcrescentar: instance.btnFiltroAcrescentar,
            edtFiltroValor: instance.edtFiltroValor,
            lblFiltroDica: instance.lblFiltroDica,
            lyFiltroLista: instance.lyFiltroLista,
            lyFiltroBotoes: instance.lyFiltroBotoes,
            btnFiltroTirar: instance.btnFiltroTirar,
            lbFiltros: instance.lbFiltros,
            pnlJuntar: instance.pnlJuntar,
            lyJuntarArquivo: instance.lyJuntarArquivo,
            lblJuntarArquivo: instance.lblJuntarArquivo,
            btnJuntarProcurar: instance.btnJuntarProcurar,
            edtJuntarTabela: instance.edtJuntarTabela,
            edtJuntarArquivo: instance.edtJuntarArquivo,
            lyJuntarChave: instance.lyJuntarChave,
            lblJuntarChave: instance.lblJuntarChave,
            cbJuntarAqui: instance.cbJuntarAqui,
            edtJuntarLa: instance.edtJuntarLa,
            btnJuntarAcrescentar: instance.btnJuntarAcrescentar,
            edtJuntarColunas: instance.edtJuntarColunas,
            lblJuntarDica: instance.lblJuntarDica,
            lyJuntarLista: instance.lyJuntarLista,
            lyJuntarBotoes: instance.lyJuntarBotoes,
            btnJuntarTirar: instance.btnJuntarTirar,
            lbJuntas: instance.lbJuntas,
            lblTabelaAvisos: instance.lblTabelaAvisos,
            lyColunas: instance.lyColunas,
            pnlColuna: instance.pnlColuna,
            lblColunaNome: instance.lblColunaNome,
            lyTipoColuna: instance.lyTipoColuna,
            lblTipoColuna: instance.lblTipoColuna,
            cbTipoColuna: instance.cbTipoColuna,
            lyFormatoData: instance.lyFormatoData,
            lblFormatoData: instance.lblFormatoData,
            btnFormatoData: instance.btnFormatoData,
            edtFormatoData: instance.edtFormatoData,
            lblFormatoDica: instance.lblFormatoDica,
            chkUsarColuna: instance.chkUsarColuna,
            chtColuna: instance.chtColuna,
            splColunas: instance.splColunas,
            dgColunas: instance.dgColunas,
            splPrevia: instance.splPrevia,
            lblPrevia: instance.lblPrevia,
            dgPrevia: instance.dgPrevia,
            cdsColunas: instance.cdsColunas,
            dsColunas: instance.dsColunas,
            cdsPrevia: instance.cdsPrevia,
            dsPrevia: instance.dsPrevia,
            dlgJuntarArquivo: instance.dlgJuntarArquivo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraTabela aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraTabela chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraTabelaComponents> {
        ui.form_components(ui.find_path("fraTabela")?)
    }

    /// Cria o fraTabela (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraTabela")
    }

    /// Cria mais um fraTabela dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraTabela`, `fraTabela2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraTabelaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraTabela")?;
        let name = ui.free_name_in(parent, "fraTabela");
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

    /// Os componentes de uma instância do fraTabela (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraTabelaComponents> {
        ui.form_components(root)
    }

    /// O fraTabela aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraTabela, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraTabela> {
        ui.form_instance(ui.find_path("fraTabela")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraTabela> {
        let form = ui.find_path("fraTabela")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTabelaLer" => Some(self.btnTabelaLer),
            "btnSenhaGravar" => Some(self.btnSenhaGravar),
            "btnCalculadas" => Some(self.btnCalculadas),
            "btnFiltros" => Some(self.btnFiltros),
            "btnJuntar" => Some(self.btnJuntar),
            "btnCalcAcrescentar" => Some(self.btnCalcAcrescentar),
            "btnCalcTirar" => Some(self.btnCalcTirar),
            "btnFiltroAcrescentar" => Some(self.btnFiltroAcrescentar),
            "btnFiltroTirar" => Some(self.btnFiltroTirar),
            "btnJuntarProcurar" => Some(self.btnJuntarProcurar),
            "btnJuntarAcrescentar" => Some(self.btnJuntarAcrescentar),
            "btnJuntarTirar" => Some(self.btnJuntarTirar),
            "btnFormatoData" => Some(self.btnFormatoData),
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
            "chtColuna" => Some(self.chtColuna),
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
            "chkRepetidas" => Some(self.chkRepetidas),
            "chkFiltroE" => Some(self.chkFiltroE),
            "chkUsarColuna" => Some(self.chkUsarColuna),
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
            "cdsColunas" => Some(self.cdsColunas),
            "cdsPrevia" => Some(self.cdsPrevia),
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
            "cbAlvo" => Some(self.cbAlvo),
            "cbDataSerie" => Some(self.cbDataSerie),
            "cbColunaSerie" => Some(self.cbColunaSerie),
            "cbSenhaBanco" => Some(self.cbSenhaBanco),
            "cbCalcTipo" => Some(self.cbCalcTipo),
            "cbCalcColuna" => Some(self.cbCalcColuna),
            "cbCalcParte" => Some(self.cbCalcParte),
            "cbFiltroColuna" => Some(self.cbFiltroColuna),
            "cbFiltroCondicao" => Some(self.cbFiltroCondicao),
            "cbJuntarAqui" => Some(self.cbJuntarAqui),
            "cbTipoColuna" => Some(self.cbTipoColuna),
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
            "dgColunas" => Some(self.dgColunas),
            "dgPrevia" => Some(self.dgPrevia),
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
            "dsColunas" => Some(self.dsColunas),
            "dsPrevia" => Some(self.dsPrevia),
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
            "edtSenha" => Some(self.edtSenha),
            "edtCalcNome" => Some(self.edtCalcNome),
            "edtCalcConta" => Some(self.edtCalcConta),
            "edtFiltroValor" => Some(self.edtFiltroValor),
            "edtJuntarTabela" => Some(self.edtJuntarTabela),
            "edtJuntarArquivo" => Some(self.edtJuntarArquivo),
            "edtJuntarLa" => Some(self.edtJuntarLa),
            "edtJuntarColunas" => Some(self.edtJuntarColunas),
            "edtFormatoData" => Some(self.edtFormatoData),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblAlvo" => Some(self.lblAlvo),
            "lblTabelaResumo" => Some(self.lblTabelaResumo),
            "lblDataSerie" => Some(self.lblDataSerie),
            "lblColunaSerie" => Some(self.lblColunaSerie),
            "lblSerieDica" => Some(self.lblSerieDica),
            "lblSenha" => Some(self.lblSenha),
            "lblSenhaDica" => Some(self.lblSenhaDica),
            "lblAjustes" => Some(self.lblAjustes),
            "lblCalcDica" => Some(self.lblCalcDica),
            "lblFiltroTira" => Some(self.lblFiltroTira),
            "lblFiltroDica" => Some(self.lblFiltroDica),
            "lblJuntarArquivo" => Some(self.lblJuntarArquivo),
            "lblJuntarChave" => Some(self.lblJuntarChave),
            "lblJuntarDica" => Some(self.lblJuntarDica),
            "lblTabelaAvisos" => Some(self.lblTabelaAvisos),
            "lblColunaNome" => Some(self.lblColunaNome),
            "lblTipoColuna" => Some(self.lblTipoColuna),
            "lblFormatoData" => Some(self.lblFormatoData),
            "lblFormatoDica" => Some(self.lblFormatoDica),
            "lblPrevia" => Some(self.lblPrevia),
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
            "lyTabelaTopo" => Some(self.lyTabelaTopo),
            "lySerie" => Some(self.lySerie),
            "lySenha" => Some(self.lySenha),
            "lyAjustes" => Some(self.lyAjustes),
            "lyCalcNovo" => Some(self.lyCalcNovo),
            "lyCalcLista" => Some(self.lyCalcLista),
            "lyCalcBotoes" => Some(self.lyCalcBotoes),
            "lyFiltroNovo" => Some(self.lyFiltroNovo),
            "lyFiltroLista" => Some(self.lyFiltroLista),
            "lyFiltroBotoes" => Some(self.lyFiltroBotoes),
            "lyJuntarArquivo" => Some(self.lyJuntarArquivo),
            "lyJuntarChave" => Some(self.lyJuntarChave),
            "lyJuntarLista" => Some(self.lyJuntarLista),
            "lyJuntarBotoes" => Some(self.lyJuntarBotoes),
            "lyColunas" => Some(self.lyColunas),
            "lyTipoColuna" => Some(self.lyTipoColuna),
            "lyFormatoData" => Some(self.lyFormatoData),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lbCalculadas" => Some(self.lbCalculadas),
            "lbFiltros" => Some(self.lbFiltros),
            "lbJuntas" => Some(self.lbJuntas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgJuntarArquivo" => Some(self.dlgJuntarArquivo),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCalculadas" => Some(self.pnlCalculadas),
            "pnlFiltros" => Some(self.pnlFiltros),
            "pnlJuntar" => Some(self.pnlJuntar),
            "pnlColuna" => Some(self.pnlColuna),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splColunas" => Some(self.splColunas),
            "splPrevia" => Some(self.splPrevia),
            _ => None,
        }
    }

    /// O Splitter que disparou o evento (`None` se o `sender` não é um Splitter deste form).
    pub fn sender_as_splitter(&self, ui: &Ui, sender: ComponentId) -> Option<Splitter> {
        self.find_splitter(ui.name(sender)?)
    }
}
