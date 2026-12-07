
/// O form frmDatasets: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDatasets {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplica: Label,
    pub lyBusca: Layout,
    pub btnBuscar: Button,
    pub cbTarefa: ComboBox,
    pub edtBusca: Edit,
    pub lyFiltros: Layout,
    pub chkComercial: CheckBox,
    pub lblResultado: Label,
    pub btnChaves: Button,
    pub pnlDetalhe: Panel,
    pub lblDetNome: Label,
    pub lblDetFonte: Label,
    pub lyDetSelo: Layout,
    pub bdgComercial: Badge,
    pub lblDetLicenca: Label,
    pub lblDetLicencaNota: Label,
    pub lblDetAviso: Label,
    pub lblDetInfo: Label,
    pub lyDetPrevia: Layout,
    pub lblDetPrevia: Label,
    pub grdDetPrevia: GridLayout,
    pub imgPrevia1: Image,
    pub imgPrevia2: Image,
    pub imgPrevia3: Image,
    pub imgPrevia4: Image,
    pub imgPrevia5: Image,
    pub imgPrevia6: Image,
    pub btnAbrir: Button,
    pub btnBaixar: Button,
    pub lyBaixar: Layout,
    pub lblBaixar: Label,
    pub lyBaixarLinha: Layout,
    pub btnPararBaixar: Button,
    pub pbBaixar: ProgressBar,
    pub lblDetDescricao: Label,
    pub lvDatasets: ListView,
    pub popBaixar: Popover,
    pub lyBaixarTituloTopo: Layout,
    pub btnBaixarAjuda: Button,
    pub lblBaixarTitulo: Label,
    pub lblPlano: Label,
    pub lyLimite: Layout,
    pub lblLimite: Label,
    pub nbLimite: NumberBox,
    pub lblLimiteNota: Label,
    pub lblLimiteAjuda: Label,
    pub lblBaixarTamanho: Label,
    pub lblPlanoNotas: Label,
    pub lblBaixarLicenca: Label,
    pub lyBaixarBotoes: Layout,
    pub btnBaixarOk: Button,
    pub btnBaixarCancelar: Button,
    pub popChaves: Popover,
    pub lyChavesTituloTopo: Layout,
    pub btnChavesAjuda: Button,
    pub lblChavesTitulo: Label,
    pub lblChavesExplica: Label,
    pub lblChaveHf: Label,
    pub edtChaveHf: Edit,
    pub lblChaveHfAjuda: Label,
    pub lblChaveRoboflow: Label,
    pub edtChaveRoboflow: Edit,
    pub lblChaveRoboflowAjuda: Label,
    pub lblChaveKaggle: Label,
    pub edtChaveKaggle: Edit,
    pub lblChaveKaggleAjuda: Label,
    pub lblChavesStatus: Label,
    pub lyChavesBotoes: Layout,
    pub btnChavesGravar: Button,
    pub btnChavesFechar: Button,
    pub data: super::datasets::Data,
}

/// Os componentes do frmDatasets sem o estado, para o código fora dos handlers
/// (`FrmDatasets::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDatasetsComponents {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplica: Label,
    pub lyBusca: Layout,
    pub btnBuscar: Button,
    pub cbTarefa: ComboBox,
    pub edtBusca: Edit,
    pub lyFiltros: Layout,
    pub chkComercial: CheckBox,
    pub lblResultado: Label,
    pub btnChaves: Button,
    pub pnlDetalhe: Panel,
    pub lblDetNome: Label,
    pub lblDetFonte: Label,
    pub lyDetSelo: Layout,
    pub bdgComercial: Badge,
    pub lblDetLicenca: Label,
    pub lblDetLicencaNota: Label,
    pub lblDetAviso: Label,
    pub lblDetInfo: Label,
    pub lyDetPrevia: Layout,
    pub lblDetPrevia: Label,
    pub grdDetPrevia: GridLayout,
    pub imgPrevia1: Image,
    pub imgPrevia2: Image,
    pub imgPrevia3: Image,
    pub imgPrevia4: Image,
    pub imgPrevia5: Image,
    pub imgPrevia6: Image,
    pub btnAbrir: Button,
    pub btnBaixar: Button,
    pub lyBaixar: Layout,
    pub lblBaixar: Label,
    pub lyBaixarLinha: Layout,
    pub btnPararBaixar: Button,
    pub pbBaixar: ProgressBar,
    pub lblDetDescricao: Label,
    pub lvDatasets: ListView,
    pub popBaixar: Popover,
    pub lyBaixarTituloTopo: Layout,
    pub btnBaixarAjuda: Button,
    pub lblBaixarTitulo: Label,
    pub lblPlano: Label,
    pub lyLimite: Layout,
    pub lblLimite: Label,
    pub nbLimite: NumberBox,
    pub lblLimiteNota: Label,
    pub lblLimiteAjuda: Label,
    pub lblBaixarTamanho: Label,
    pub lblPlanoNotas: Label,
    pub lblBaixarLicenca: Label,
    pub lyBaixarBotoes: Layout,
    pub btnBaixarOk: Button,
    pub btnBaixarCancelar: Button,
    pub popChaves: Popover,
    pub lyChavesTituloTopo: Layout,
    pub btnChavesAjuda: Button,
    pub lblChavesTitulo: Label,
    pub lblChavesExplica: Label,
    pub lblChaveHf: Label,
    pub edtChaveHf: Edit,
    pub lblChaveHfAjuda: Label,
    pub lblChaveRoboflow: Label,
    pub edtChaveRoboflow: Edit,
    pub lblChaveRoboflowAjuda: Label,
    pub lblChaveKaggle: Label,
    pub edtChaveKaggle: Edit,
    pub lblChaveKaggleAjuda: Label,
    pub lblChavesStatus: Label,
    pub lyChavesBotoes: Layout,
    pub btnChavesGravar: Button,
    pub btnChavesFechar: Button,
}

impl std::ops::Deref for FrmDatasets {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDatasets {
    /// Monta a instância de um frmDatasets recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblExplica: Label { id: handles::resolve(ui, root, "lblExplica", "Label", &mut problems) },
            lyBusca: Layout { id: handles::resolve(ui, root, "lyBusca", "Layout", &mut problems) },
            btnBuscar: Button { id: handles::resolve(ui, root, "btnBuscar", "Button", &mut problems) },
            cbTarefa: ComboBox { id: handles::resolve(ui, root, "cbTarefa", "ComboBox", &mut problems) },
            edtBusca: Edit { id: handles::resolve(ui, root, "edtBusca", "Edit", &mut problems) },
            lyFiltros: Layout { id: handles::resolve(ui, root, "lyFiltros", "Layout", &mut problems) },
            chkComercial: CheckBox { id: handles::resolve(ui, root, "chkComercial", "CheckBox", &mut problems) },
            lblResultado: Label { id: handles::resolve(ui, root, "lblResultado", "Label", &mut problems) },
            btnChaves: Button { id: handles::resolve(ui, root, "btnChaves", "Button", &mut problems) },
            pnlDetalhe: Panel { id: handles::resolve(ui, root, "pnlDetalhe", "Panel", &mut problems) },
            lblDetNome: Label { id: handles::resolve(ui, root, "lblDetNome", "Label", &mut problems) },
            lblDetFonte: Label { id: handles::resolve(ui, root, "lblDetFonte", "Label", &mut problems) },
            lyDetSelo: Layout { id: handles::resolve(ui, root, "lyDetSelo", "Layout", &mut problems) },
            bdgComercial: Badge { id: handles::resolve(ui, root, "bdgComercial", "Badge", &mut problems) },
            lblDetLicenca: Label { id: handles::resolve(ui, root, "lblDetLicenca", "Label", &mut problems) },
            lblDetLicencaNota: Label { id: handles::resolve(ui, root, "lblDetLicencaNota", "Label", &mut problems) },
            lblDetAviso: Label { id: handles::resolve(ui, root, "lblDetAviso", "Label", &mut problems) },
            lblDetInfo: Label { id: handles::resolve(ui, root, "lblDetInfo", "Label", &mut problems) },
            lyDetPrevia: Layout { id: handles::resolve(ui, root, "lyDetPrevia", "Layout", &mut problems) },
            lblDetPrevia: Label { id: handles::resolve(ui, root, "lblDetPrevia", "Label", &mut problems) },
            grdDetPrevia: GridLayout { id: handles::resolve(ui, root, "grdDetPrevia", "GridLayout", &mut problems) },
            imgPrevia1: Image { id: handles::resolve(ui, root, "imgPrevia1", "Image", &mut problems) },
            imgPrevia2: Image { id: handles::resolve(ui, root, "imgPrevia2", "Image", &mut problems) },
            imgPrevia3: Image { id: handles::resolve(ui, root, "imgPrevia3", "Image", &mut problems) },
            imgPrevia4: Image { id: handles::resolve(ui, root, "imgPrevia4", "Image", &mut problems) },
            imgPrevia5: Image { id: handles::resolve(ui, root, "imgPrevia5", "Image", &mut problems) },
            imgPrevia6: Image { id: handles::resolve(ui, root, "imgPrevia6", "Image", &mut problems) },
            btnAbrir: Button { id: handles::resolve(ui, root, "btnAbrir", "Button", &mut problems) },
            btnBaixar: Button { id: handles::resolve(ui, root, "btnBaixar", "Button", &mut problems) },
            lyBaixar: Layout { id: handles::resolve(ui, root, "lyBaixar", "Layout", &mut problems) },
            lblBaixar: Label { id: handles::resolve(ui, root, "lblBaixar", "Label", &mut problems) },
            lyBaixarLinha: Layout { id: handles::resolve(ui, root, "lyBaixarLinha", "Layout", &mut problems) },
            btnPararBaixar: Button { id: handles::resolve(ui, root, "btnPararBaixar", "Button", &mut problems) },
            pbBaixar: ProgressBar { id: handles::resolve(ui, root, "pbBaixar", "ProgressBar", &mut problems) },
            lblDetDescricao: Label { id: handles::resolve(ui, root, "lblDetDescricao", "Label", &mut problems) },
            lvDatasets: ListView { id: handles::resolve(ui, root, "lvDatasets", "ListView", &mut problems) },
            popBaixar: Popover { id: handles::resolve(ui, root, "popBaixar", "Popover", &mut problems) },
            lyBaixarTituloTopo: Layout { id: handles::resolve(ui, root, "lyBaixarTituloTopo", "Layout", &mut problems) },
            btnBaixarAjuda: Button { id: handles::resolve(ui, root, "btnBaixarAjuda", "Button", &mut problems) },
            lblBaixarTitulo: Label { id: handles::resolve(ui, root, "lblBaixarTitulo", "Label", &mut problems) },
            lblPlano: Label { id: handles::resolve(ui, root, "lblPlano", "Label", &mut problems) },
            lyLimite: Layout { id: handles::resolve(ui, root, "lyLimite", "Layout", &mut problems) },
            lblLimite: Label { id: handles::resolve(ui, root, "lblLimite", "Label", &mut problems) },
            nbLimite: NumberBox { id: handles::resolve(ui, root, "nbLimite", "NumberBox", &mut problems) },
            lblLimiteNota: Label { id: handles::resolve(ui, root, "lblLimiteNota", "Label", &mut problems) },
            lblLimiteAjuda: Label { id: handles::resolve(ui, root, "lblLimiteAjuda", "Label", &mut problems) },
            lblBaixarTamanho: Label { id: handles::resolve(ui, root, "lblBaixarTamanho", "Label", &mut problems) },
            lblPlanoNotas: Label { id: handles::resolve(ui, root, "lblPlanoNotas", "Label", &mut problems) },
            lblBaixarLicenca: Label { id: handles::resolve(ui, root, "lblBaixarLicenca", "Label", &mut problems) },
            lyBaixarBotoes: Layout { id: handles::resolve(ui, root, "lyBaixarBotoes", "Layout", &mut problems) },
            btnBaixarOk: Button { id: handles::resolve(ui, root, "btnBaixarOk", "Button", &mut problems) },
            btnBaixarCancelar: Button { id: handles::resolve(ui, root, "btnBaixarCancelar", "Button", &mut problems) },
            popChaves: Popover { id: handles::resolve(ui, root, "popChaves", "Popover", &mut problems) },
            lyChavesTituloTopo: Layout { id: handles::resolve(ui, root, "lyChavesTituloTopo", "Layout", &mut problems) },
            btnChavesAjuda: Button { id: handles::resolve(ui, root, "btnChavesAjuda", "Button", &mut problems) },
            lblChavesTitulo: Label { id: handles::resolve(ui, root, "lblChavesTitulo", "Label", &mut problems) },
            lblChavesExplica: Label { id: handles::resolve(ui, root, "lblChavesExplica", "Label", &mut problems) },
            lblChaveHf: Label { id: handles::resolve(ui, root, "lblChaveHf", "Label", &mut problems) },
            edtChaveHf: Edit { id: handles::resolve(ui, root, "edtChaveHf", "Edit", &mut problems) },
            lblChaveHfAjuda: Label { id: handles::resolve(ui, root, "lblChaveHfAjuda", "Label", &mut problems) },
            lblChaveRoboflow: Label { id: handles::resolve(ui, root, "lblChaveRoboflow", "Label", &mut problems) },
            edtChaveRoboflow: Edit { id: handles::resolve(ui, root, "edtChaveRoboflow", "Edit", &mut problems) },
            lblChaveRoboflowAjuda: Label { id: handles::resolve(ui, root, "lblChaveRoboflowAjuda", "Label", &mut problems) },
            lblChaveKaggle: Label { id: handles::resolve(ui, root, "lblChaveKaggle", "Label", &mut problems) },
            edtChaveKaggle: Edit { id: handles::resolve(ui, root, "edtChaveKaggle", "Edit", &mut problems) },
            lblChaveKaggleAjuda: Label { id: handles::resolve(ui, root, "lblChaveKaggleAjuda", "Label", &mut problems) },
            lblChavesStatus: Label { id: handles::resolve(ui, root, "lblChavesStatus", "Label", &mut problems) },
            lyChavesBotoes: Layout { id: handles::resolve(ui, root, "lyChavesBotoes", "Layout", &mut problems) },
            btnChavesGravar: Button { id: handles::resolve(ui, root, "btnChavesGravar", "Button", &mut problems) },
            btnChavesFechar: Button { id: handles::resolve(ui, root, "btnChavesFechar", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDatasets não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDatasetsComponents {
            form: instance.form,
            lblTitulo: instance.lblTitulo,
            lblExplica: instance.lblExplica,
            lyBusca: instance.lyBusca,
            btnBuscar: instance.btnBuscar,
            cbTarefa: instance.cbTarefa,
            edtBusca: instance.edtBusca,
            lyFiltros: instance.lyFiltros,
            chkComercial: instance.chkComercial,
            lblResultado: instance.lblResultado,
            btnChaves: instance.btnChaves,
            pnlDetalhe: instance.pnlDetalhe,
            lblDetNome: instance.lblDetNome,
            lblDetFonte: instance.lblDetFonte,
            lyDetSelo: instance.lyDetSelo,
            bdgComercial: instance.bdgComercial,
            lblDetLicenca: instance.lblDetLicenca,
            lblDetLicencaNota: instance.lblDetLicencaNota,
            lblDetAviso: instance.lblDetAviso,
            lblDetInfo: instance.lblDetInfo,
            lyDetPrevia: instance.lyDetPrevia,
            lblDetPrevia: instance.lblDetPrevia,
            grdDetPrevia: instance.grdDetPrevia,
            imgPrevia1: instance.imgPrevia1,
            imgPrevia2: instance.imgPrevia2,
            imgPrevia3: instance.imgPrevia3,
            imgPrevia4: instance.imgPrevia4,
            imgPrevia5: instance.imgPrevia5,
            imgPrevia6: instance.imgPrevia6,
            btnAbrir: instance.btnAbrir,
            btnBaixar: instance.btnBaixar,
            lyBaixar: instance.lyBaixar,
            lblBaixar: instance.lblBaixar,
            lyBaixarLinha: instance.lyBaixarLinha,
            btnPararBaixar: instance.btnPararBaixar,
            pbBaixar: instance.pbBaixar,
            lblDetDescricao: instance.lblDetDescricao,
            lvDatasets: instance.lvDatasets,
            popBaixar: instance.popBaixar,
            lyBaixarTituloTopo: instance.lyBaixarTituloTopo,
            btnBaixarAjuda: instance.btnBaixarAjuda,
            lblBaixarTitulo: instance.lblBaixarTitulo,
            lblPlano: instance.lblPlano,
            lyLimite: instance.lyLimite,
            lblLimite: instance.lblLimite,
            nbLimite: instance.nbLimite,
            lblLimiteNota: instance.lblLimiteNota,
            lblLimiteAjuda: instance.lblLimiteAjuda,
            lblBaixarTamanho: instance.lblBaixarTamanho,
            lblPlanoNotas: instance.lblPlanoNotas,
            lblBaixarLicenca: instance.lblBaixarLicenca,
            lyBaixarBotoes: instance.lyBaixarBotoes,
            btnBaixarOk: instance.btnBaixarOk,
            btnBaixarCancelar: instance.btnBaixarCancelar,
            popChaves: instance.popChaves,
            lyChavesTituloTopo: instance.lyChavesTituloTopo,
            btnChavesAjuda: instance.btnChavesAjuda,
            lblChavesTitulo: instance.lblChavesTitulo,
            lblChavesExplica: instance.lblChavesExplica,
            lblChaveHf: instance.lblChaveHf,
            edtChaveHf: instance.edtChaveHf,
            lblChaveHfAjuda: instance.lblChaveHfAjuda,
            lblChaveRoboflow: instance.lblChaveRoboflow,
            edtChaveRoboflow: instance.edtChaveRoboflow,
            lblChaveRoboflowAjuda: instance.lblChaveRoboflowAjuda,
            lblChaveKaggle: instance.lblChaveKaggle,
            edtChaveKaggle: instance.edtChaveKaggle,
            lblChaveKaggleAjuda: instance.lblChaveKaggleAjuda,
            lblChavesStatus: instance.lblChavesStatus,
            lyChavesBotoes: instance.lyChavesBotoes,
            btnChavesGravar: instance.btnChavesGravar,
            btnChavesFechar: instance.btnChavesFechar,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDatasets aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDatasets chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDatasetsComponents> {
        ui.form_components(ui.find_path("frmDatasets")?)
    }

    /// Cria o frmDatasets (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDatasets")
    }

    /// Cria mais um frmDatasets dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDatasets`, `frmDatasets2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDatasetsComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDatasets")?;
        let name = ui.free_name_in(parent, "frmDatasets");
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

    /// Os componentes de uma instância do frmDatasets (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDatasetsComponents> {
        ui.form_components(root)
    }

    /// O frmDatasets aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDatasets, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDatasets> {
        ui.form_instance(ui.find_path("frmDatasets")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDatasets> {
        let form = ui.find_path("frmDatasets")?;
        ui.form_instance_mut(form)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgComercial" => Some(self.bdgComercial),
            _ => None,
        }
    }

    /// O Badge que disparou o evento (`None` se o `sender` não é um Badge deste form).
    pub fn sender_as_badge(&self, ui: &Ui, sender: ComponentId) -> Option<Badge> {
        self.find_badge(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnBuscar" => Some(self.btnBuscar),
            "btnChaves" => Some(self.btnChaves),
            "btnAbrir" => Some(self.btnAbrir),
            "btnBaixar" => Some(self.btnBaixar),
            "btnPararBaixar" => Some(self.btnPararBaixar),
            "btnBaixarAjuda" => Some(self.btnBaixarAjuda),
            "btnBaixarOk" => Some(self.btnBaixarOk),
            "btnBaixarCancelar" => Some(self.btnBaixarCancelar),
            "btnChavesAjuda" => Some(self.btnChavesAjuda),
            "btnChavesGravar" => Some(self.btnChavesGravar),
            "btnChavesFechar" => Some(self.btnChavesFechar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkComercial" => Some(self.chkComercial),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbTarefa" => Some(self.cbTarefa),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtBusca" => Some(self.edtBusca),
            "edtChaveHf" => Some(self.edtChaveHf),
            "edtChaveRoboflow" => Some(self.edtChaveRoboflow),
            "edtChaveKaggle" => Some(self.edtChaveKaggle),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdDetPrevia" => Some(self.grdDetPrevia),
            _ => None,
        }
    }

    /// O GridLayout que disparou o evento (`None` se o `sender` não é um GridLayout deste form).
    pub fn sender_as_grid_layout(&self, ui: &Ui, sender: ComponentId) -> Option<GridLayout> {
        self.find_grid_layout(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgPrevia1" => Some(self.imgPrevia1),
            "imgPrevia2" => Some(self.imgPrevia2),
            "imgPrevia3" => Some(self.imgPrevia3),
            "imgPrevia4" => Some(self.imgPrevia4),
            "imgPrevia5" => Some(self.imgPrevia5),
            "imgPrevia6" => Some(self.imgPrevia6),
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
            "lblExplica" => Some(self.lblExplica),
            "lblResultado" => Some(self.lblResultado),
            "lblDetNome" => Some(self.lblDetNome),
            "lblDetFonte" => Some(self.lblDetFonte),
            "lblDetLicenca" => Some(self.lblDetLicenca),
            "lblDetLicencaNota" => Some(self.lblDetLicencaNota),
            "lblDetAviso" => Some(self.lblDetAviso),
            "lblDetInfo" => Some(self.lblDetInfo),
            "lblDetPrevia" => Some(self.lblDetPrevia),
            "lblBaixar" => Some(self.lblBaixar),
            "lblDetDescricao" => Some(self.lblDetDescricao),
            "lblBaixarTitulo" => Some(self.lblBaixarTitulo),
            "lblPlano" => Some(self.lblPlano),
            "lblLimite" => Some(self.lblLimite),
            "lblLimiteNota" => Some(self.lblLimiteNota),
            "lblLimiteAjuda" => Some(self.lblLimiteAjuda),
            "lblBaixarTamanho" => Some(self.lblBaixarTamanho),
            "lblPlanoNotas" => Some(self.lblPlanoNotas),
            "lblBaixarLicenca" => Some(self.lblBaixarLicenca),
            "lblChavesTitulo" => Some(self.lblChavesTitulo),
            "lblChavesExplica" => Some(self.lblChavesExplica),
            "lblChaveHf" => Some(self.lblChaveHf),
            "lblChaveHfAjuda" => Some(self.lblChaveHfAjuda),
            "lblChaveRoboflow" => Some(self.lblChaveRoboflow),
            "lblChaveRoboflowAjuda" => Some(self.lblChaveRoboflowAjuda),
            "lblChaveKaggle" => Some(self.lblChaveKaggle),
            "lblChaveKaggleAjuda" => Some(self.lblChaveKaggleAjuda),
            "lblChavesStatus" => Some(self.lblChavesStatus),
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
            "lyBusca" => Some(self.lyBusca),
            "lyFiltros" => Some(self.lyFiltros),
            "lyDetSelo" => Some(self.lyDetSelo),
            "lyDetPrevia" => Some(self.lyDetPrevia),
            "lyBaixar" => Some(self.lyBaixar),
            "lyBaixarLinha" => Some(self.lyBaixarLinha),
            "lyBaixarTituloTopo" => Some(self.lyBaixarTituloTopo),
            "lyLimite" => Some(self.lyLimite),
            "lyBaixarBotoes" => Some(self.lyBaixarBotoes),
            "lyChavesTituloTopo" => Some(self.lyChavesTituloTopo),
            "lyChavesBotoes" => Some(self.lyChavesBotoes),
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
            "lvDatasets" => Some(self.lvDatasets),
            _ => None,
        }
    }

    /// O ListView que disparou o evento (`None` se o `sender` não é um ListView deste form).
    pub fn sender_as_list_view(&self, ui: &Ui, sender: ComponentId) -> Option<ListView> {
        self.find_list_view(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbLimite" => Some(self.nbLimite),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlDetalhe" => Some(self.pnlDetalhe),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Popover deste form com o nome (`None` se não há um Popover com ele).
    pub fn find_popover(&self, name: &str) -> Option<Popover> {
        match name {
            "popBaixar" => Some(self.popBaixar),
            "popChaves" => Some(self.popChaves),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbBaixar" => Some(self.pbBaixar),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }
}
