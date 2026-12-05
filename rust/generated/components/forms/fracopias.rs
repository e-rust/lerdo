
/// O form fraCopias: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraCopias {
    pub form: Form,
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
    pub lyTamanho: Layout,
    pub lblTamanho: Label,
    pub nbTamanhoMin: NumberBox,
    pub nbTamanhoMax: NumberBox,
    pub lblFiltrosAjuda: Label,
    pub pnlPreviaCopias: Panel,
    pub lyPreviaCopiasTopo: Layout,
    pub btnOutraImagem: Button,
    pub lblPreviaCopias: Label,
    pub tcPreviaCopias: TabControl,
    pub tabTodas: TabItem,
    pub lblPreviaCopiasInfo: Label,
    pub sbPreviaCopias: ScrollBox,
    pub flowPreviaCopias: FlowLayout,
    pub tabAmpliada: TabItem,
    pub lblAmpliada: Label,
    pub lblAmpliadaInfo: Label,
    pub frAmpliada: Frame,
    pub data: super::fracopias::Data,
}

/// Os componentes do fraCopias sem o estado, para o código fora dos handlers
/// (`FraCopias::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCopiasComponents {
    pub form: Form,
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
    pub lyTamanho: Layout,
    pub lblTamanho: Label,
    pub nbTamanhoMin: NumberBox,
    pub nbTamanhoMax: NumberBox,
    pub lblFiltrosAjuda: Label,
    pub pnlPreviaCopias: Panel,
    pub lyPreviaCopiasTopo: Layout,
    pub btnOutraImagem: Button,
    pub lblPreviaCopias: Label,
    pub tcPreviaCopias: TabControl,
    pub tabTodas: TabItem,
    pub lblPreviaCopiasInfo: Label,
    pub sbPreviaCopias: ScrollBox,
    pub flowPreviaCopias: FlowLayout,
    pub tabAmpliada: TabItem,
    pub lblAmpliada: Label,
    pub lblAmpliadaInfo: Label,
    pub frAmpliada: Frame,
}

impl std::ops::Deref for FraCopias {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraCopias {
    /// Monta a instância de um fraCopias recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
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
            lyTamanho: Layout { id: handles::resolve(ui, root, "lyTamanho", "Layout", &mut problems) },
            lblTamanho: Label { id: handles::resolve(ui, root, "lblTamanho", "Label", &mut problems) },
            nbTamanhoMin: NumberBox { id: handles::resolve(ui, root, "nbTamanhoMin", "NumberBox", &mut problems) },
            nbTamanhoMax: NumberBox { id: handles::resolve(ui, root, "nbTamanhoMax", "NumberBox", &mut problems) },
            lblFiltrosAjuda: Label { id: handles::resolve(ui, root, "lblFiltrosAjuda", "Label", &mut problems) },
            pnlPreviaCopias: Panel { id: handles::resolve(ui, root, "pnlPreviaCopias", "Panel", &mut problems) },
            lyPreviaCopiasTopo: Layout { id: handles::resolve(ui, root, "lyPreviaCopiasTopo", "Layout", &mut problems) },
            btnOutraImagem: Button { id: handles::resolve(ui, root, "btnOutraImagem", "Button", &mut problems) },
            lblPreviaCopias: Label { id: handles::resolve(ui, root, "lblPreviaCopias", "Label", &mut problems) },
            tcPreviaCopias: TabControl { id: handles::resolve(ui, root, "tcPreviaCopias", "TabControl", &mut problems) },
            tabTodas: TabItem { id: handles::resolve(ui, root, "tabTodas", "TabItem", &mut problems) },
            lblPreviaCopiasInfo: Label { id: handles::resolve(ui, root, "lblPreviaCopiasInfo", "Label", &mut problems) },
            sbPreviaCopias: ScrollBox { id: handles::resolve(ui, root, "sbPreviaCopias", "ScrollBox", &mut problems) },
            flowPreviaCopias: FlowLayout { id: handles::resolve(ui, root, "flowPreviaCopias", "FlowLayout", &mut problems) },
            tabAmpliada: TabItem { id: handles::resolve(ui, root, "tabAmpliada", "TabItem", &mut problems) },
            lblAmpliada: Label { id: handles::resolve(ui, root, "lblAmpliada", "Label", &mut problems) },
            lblAmpliadaInfo: Label { id: handles::resolve(ui, root, "lblAmpliadaInfo", "Label", &mut problems) },
            frAmpliada: Frame { id: handles::resolve(ui, root, "frAmpliada", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraCopias não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCopiasComponents {
            form: instance.form,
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
            lyTamanho: instance.lyTamanho,
            lblTamanho: instance.lblTamanho,
            nbTamanhoMin: instance.nbTamanhoMin,
            nbTamanhoMax: instance.nbTamanhoMax,
            lblFiltrosAjuda: instance.lblFiltrosAjuda,
            pnlPreviaCopias: instance.pnlPreviaCopias,
            lyPreviaCopiasTopo: instance.lyPreviaCopiasTopo,
            btnOutraImagem: instance.btnOutraImagem,
            lblPreviaCopias: instance.lblPreviaCopias,
            tcPreviaCopias: instance.tcPreviaCopias,
            tabTodas: instance.tabTodas,
            lblPreviaCopiasInfo: instance.lblPreviaCopiasInfo,
            sbPreviaCopias: instance.sbPreviaCopias,
            flowPreviaCopias: instance.flowPreviaCopias,
            tabAmpliada: instance.tabAmpliada,
            lblAmpliada: instance.lblAmpliada,
            lblAmpliadaInfo: instance.lblAmpliadaInfo,
            frAmpliada: instance.frAmpliada,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraCopias aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraCopias chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCopiasComponents> {
        ui.form_components(ui.find_path("fraCopias")?)
    }

    /// Cria o fraCopias (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraCopias")
    }

    /// Cria mais um fraCopias dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraCopias`, `fraCopias2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCopiasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraCopias")?;
        let name = ui.free_name_in(parent, "fraCopias");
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

    /// Os componentes de uma instância do fraCopias (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCopiasComponents> {
        ui.form_components(root)
    }

    /// O fraCopias aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraCopias, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraCopias> {
        ui.form_instance(ui.find_path("fraCopias")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraCopias> {
        let form = ui.find_path("fraCopias")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnNovaCopia" => Some(self.btnNovaCopia),
            "btnDuplicarCopia" => Some(self.btnDuplicarCopia),
            "btnRemoverCopia" => Some(self.btnRemoverCopia),
            "btnOutraImagem" => Some(self.btnOutraImagem),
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
            "chkCopias" => Some(self.chkCopias),
            "chkPretoBranco" => Some(self.chkPretoBranco),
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
            "cbRecorteDe" => Some(self.cbRecorteDe),
            "cbRecorteProp" => Some(self.cbRecorteProp),
            "cbEspelhar" => Some(self.cbEspelhar),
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
            "flowPreviaCopias" => Some(self.flowPreviaCopias),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frAmpliada" => Some(self.frAmpliada),
            _ => None,
        }
    }

    /// O Frame que disparou o evento (`None` se o `sender` não é um Frame deste form).
    pub fn sender_as_frame(&self, ui: &Ui, sender: ComponentId) -> Option<Frame> {
        self.find_frame(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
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
            "lblTamanho" => Some(self.lblTamanho),
            "lblFiltrosAjuda" => Some(self.lblFiltrosAjuda),
            "lblPreviaCopias" => Some(self.lblPreviaCopias),
            "lblPreviaCopiasInfo" => Some(self.lblPreviaCopiasInfo),
            "lblAmpliada" => Some(self.lblAmpliada),
            "lblAmpliadaInfo" => Some(self.lblAmpliadaInfo),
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
            "lyTamanho" => Some(self.lyTamanho),
            "lyPreviaCopiasTopo" => Some(self.lyPreviaCopiasTopo),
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
            "nbTamanhoMin" => Some(self.nbTamanhoMin),
            "nbTamanhoMax" => Some(self.nbTamanhoMax),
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
            "pnlFiltros" => Some(self.pnlFiltros),
            "pnlPreviaCopias" => Some(self.pnlPreviaCopias),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbFiltros" => Some(self.sbFiltros),
            "sbPreviaCopias" => Some(self.sbPreviaCopias),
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
            "tcPreviaCopias" => Some(self.tcPreviaCopias),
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
            "tabTodas" => Some(self.tabTodas),
            "tabAmpliada" => Some(self.tabAmpliada),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
