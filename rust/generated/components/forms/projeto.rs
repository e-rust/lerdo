
/// O form frmProjeto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmProjeto {
    pub form: Form,
    pub lyCabecalho: Layout,
    pub lblTitulo: Label,
    pub lblTipo: Label,
    pub tcProjeto: TabControl,
    pub tabTreino: TabItem,
    pub sbConfig: ScrollBox,
    pub gbDados: GroupBox,
    pub btnVerificar: Button,
    pub lblDados: Label,
    pub gbTreino: GroupBox,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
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
    pub tabTestar: TabItem,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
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
    pub tabTreino: TabItem,
    pub sbConfig: ScrollBox,
    pub gbDados: GroupBox,
    pub btnVerificar: Button,
    pub lblDados: Label,
    pub gbTreino: GroupBox,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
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
    pub tabTestar: TabItem,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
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
            tabTreino: TabItem { id: handles::resolve(ui, root, "tabTreino", "TabItem", &mut problems) },
            sbConfig: ScrollBox { id: handles::resolve(ui, root, "sbConfig", "ScrollBox", &mut problems) },
            gbDados: GroupBox { id: handles::resolve(ui, root, "gbDados", "GroupBox", &mut problems) },
            btnVerificar: Button { id: handles::resolve(ui, root, "btnVerificar", "Button", &mut problems) },
            lblDados: Label { id: handles::resolve(ui, root, "lblDados", "Label", &mut problems) },
            gbTreino: GroupBox { id: handles::resolve(ui, root, "gbTreino", "GroupBox", &mut problems) },
            lblModelo: Label { id: handles::resolve(ui, root, "lblModelo", "Label", &mut problems) },
            cbModelo: ComboBox { id: handles::resolve(ui, root, "cbModelo", "ComboBox", &mut problems) },
            lblEpocas: Label { id: handles::resolve(ui, root, "lblEpocas", "Label", &mut problems) },
            nbEpocas: NumberBox { id: handles::resolve(ui, root, "nbEpocas", "NumberBox", &mut problems) },
            lblLote: Label { id: handles::resolve(ui, root, "lblLote", "Label", &mut problems) },
            nbLote: NumberBox { id: handles::resolve(ui, root, "nbLote", "NumberBox", &mut problems) },
            lblTaxa: Label { id: handles::resolve(ui, root, "lblTaxa", "Label", &mut problems) },
            nbTaxa: NumberBox { id: handles::resolve(ui, root, "nbTaxa", "NumberBox", &mut problems) },
            lblDispositivo: Label { id: handles::resolve(ui, root, "lblDispositivo", "Label", &mut problems) },
            cbDispositivo: ComboBox { id: handles::resolve(ui, root, "cbDispositivo", "ComboBox", &mut problems) },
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
            tabTestar: TabItem { id: handles::resolve(ui, root, "tabTestar", "TabItem", &mut problems) },
            lyTesteTopo: Layout { id: handles::resolve(ui, root, "lyTesteTopo", "Layout", &mut problems) },
            btnEscolherTeste: Button { id: handles::resolve(ui, root, "btnEscolherTeste", "Button", &mut problems) },
            btnTestarAmostra: Button { id: handles::resolve(ui, root, "btnTestarAmostra", "Button", &mut problems) },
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
            tabTreino: instance.tabTreino,
            sbConfig: instance.sbConfig,
            gbDados: instance.gbDados,
            btnVerificar: instance.btnVerificar,
            lblDados: instance.lblDados,
            gbTreino: instance.gbTreino,
            lblModelo: instance.lblModelo,
            cbModelo: instance.cbModelo,
            lblEpocas: instance.lblEpocas,
            nbEpocas: instance.nbEpocas,
            lblLote: instance.lblLote,
            nbLote: instance.nbLote,
            lblTaxa: instance.lblTaxa,
            nbTaxa: instance.nbTaxa,
            lblDispositivo: instance.lblDispositivo,
            cbDispositivo: instance.cbDispositivo,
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
            tabTestar: instance.tabTestar,
            lyTesteTopo: instance.lyTesteTopo,
            btnEscolherTeste: instance.btnEscolherTeste,
            btnTestarAmostra: instance.btnTestarAmostra,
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
            "btnVerificar" => Some(self.btnVerificar),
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
            "cbModelo" => Some(self.cbModelo),
            "cbDispositivo" => Some(self.cbDispositivo),
            "cbFiltro" => Some(self.cbFiltro),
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

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "flowGaleria" => Some(self.flowGaleria),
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
            "gbDados" => Some(self.gbDados),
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
            "lblDados" => Some(self.lblDados),
            "lblModelo" => Some(self.lblModelo),
            "lblEpocas" => Some(self.lblEpocas),
            "lblLote" => Some(self.lblLote),
            "lblTaxa" => Some(self.lblTaxa),
            "lblDispositivo" => Some(self.lblDispositivo),
            "lblOnnx" => Some(self.lblOnnx),
            "lblEtapa" => Some(self.lblEtapa),
            "lblComoLer" => Some(self.lblComoLer),
            "lblFiltro" => Some(self.lblFiltro),
            "lblGaleria" => Some(self.lblGaleria),
            "lblPrevia" => Some(self.lblPrevia),
            "lblPreviaDetalhe" => Some(self.lblPreviaDetalhe),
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
            "lyAcoes" => Some(self.lyAcoes),
            "lyDireita" => Some(self.lyDireita),
            "lyProgresso" => Some(self.lyProgresso),
            "lyGaleriaTopo" => Some(self.lyGaleriaTopo),
            "lyPrevia" => Some(self.lyPrevia),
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
            "nbEpocas" => Some(self.nbEpocas),
            "nbLote" => Some(self.nbLote),
            "nbTaxa" => Some(self.nbTaxa),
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
            "pnlPrevia" => Some(self.pnlPrevia),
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

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbConfig" => Some(self.sbConfig),
            "sbGaleria" => Some(self.sbGaleria),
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
            "tabTreino" => Some(self.tabTreino),
            "tabGaleria" => Some(self.tabGaleria),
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
