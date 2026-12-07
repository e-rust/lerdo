
/// O form fraGaleria: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraGaleria {
    pub form: Form,
    pub lyGaleriaTopo: Layout,
    pub lblFiltro: Label,
    pub cbFiltro: ComboBox,
    pub btnImportarVideos: Button,
    pub btnPararImportacao: Button,
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub frPrevia: Frame,
    pub lyRotular: Layout,
    pub lblRotular: Label,
    pub lyRotularLinha: Layout,
    pub btnRotular: Button,
    pub cbCategoriaDestino: ComboBox,
    pub edtCategoriaNova: Edit,
    pub edtRotulos: Edit,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
    pub dlgVideos: OpenDialog,
    pub popImportar: Popover,
    pub lblImportarTitulo: Label,
    pub lblImportarVideos: Label,
    pub lyIntervalo: Layout,
    pub lblIntervalo: Label,
    pub nbIntervalo: NumberBox,
    pub lblSegundos: Label,
    pub lyLadoMax: Layout,
    pub lblLadoMax: Label,
    pub nbLadoMax: NumberBox,
    pub lblLadoMaxNota: Label,
    pub lyCategoriaVideo: Layout,
    pub lblCategoriaVideo: Label,
    pub cbCategoriaVideo: ComboBox,
    pub edtCategoriaVideo: Edit,
    pub lblImportarNota: Label,
    pub lyImportarBotoes: Layout,
    pub btnImportarOk: Button,
    pub btnImportarCancelar: Button,
    pub data: super::fragaleria::Data,
}

/// Os componentes do fraGaleria sem o estado, para o código fora dos handlers
/// (`FraGaleria::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraGaleriaComponents {
    pub form: Form,
    pub lyGaleriaTopo: Layout,
    pub lblFiltro: Label,
    pub cbFiltro: ComboBox,
    pub btnImportarVideos: Button,
    pub btnPararImportacao: Button,
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub frPrevia: Frame,
    pub lyRotular: Layout,
    pub lblRotular: Label,
    pub lyRotularLinha: Layout,
    pub btnRotular: Button,
    pub cbCategoriaDestino: ComboBox,
    pub edtCategoriaNova: Edit,
    pub edtRotulos: Edit,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
    pub dlgVideos: OpenDialog,
    pub popImportar: Popover,
    pub lblImportarTitulo: Label,
    pub lblImportarVideos: Label,
    pub lyIntervalo: Layout,
    pub lblIntervalo: Label,
    pub nbIntervalo: NumberBox,
    pub lblSegundos: Label,
    pub lyLadoMax: Layout,
    pub lblLadoMax: Label,
    pub nbLadoMax: NumberBox,
    pub lblLadoMaxNota: Label,
    pub lyCategoriaVideo: Layout,
    pub lblCategoriaVideo: Label,
    pub cbCategoriaVideo: ComboBox,
    pub edtCategoriaVideo: Edit,
    pub lblImportarNota: Label,
    pub lyImportarBotoes: Layout,
    pub btnImportarOk: Button,
    pub btnImportarCancelar: Button,
}

impl std::ops::Deref for FraGaleria {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraGaleria {
    /// Monta a instância de um fraGaleria recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyGaleriaTopo: Layout { id: handles::resolve(ui, root, "lyGaleriaTopo", "Layout", &mut problems) },
            lblFiltro: Label { id: handles::resolve(ui, root, "lblFiltro", "Label", &mut problems) },
            cbFiltro: ComboBox { id: handles::resolve(ui, root, "cbFiltro", "ComboBox", &mut problems) },
            btnImportarVideos: Button { id: handles::resolve(ui, root, "btnImportarVideos", "Button", &mut problems) },
            btnPararImportacao: Button { id: handles::resolve(ui, root, "btnPararImportacao", "Button", &mut problems) },
            pgGaleria: Pagination { id: handles::resolve(ui, root, "pgGaleria", "Pagination", &mut problems) },
            lblGaleria: Label { id: handles::resolve(ui, root, "lblGaleria", "Label", &mut problems) },
            pnlPrevia: Panel { id: handles::resolve(ui, root, "pnlPrevia", "Panel", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            lblPreviaDetalhe: Label { id: handles::resolve(ui, root, "lblPreviaDetalhe", "Label", &mut problems) },
            frPrevia: Frame { id: handles::resolve(ui, root, "frPrevia", "Frame", &mut problems) },
            lyRotular: Layout { id: handles::resolve(ui, root, "lyRotular", "Layout", &mut problems) },
            lblRotular: Label { id: handles::resolve(ui, root, "lblRotular", "Label", &mut problems) },
            lyRotularLinha: Layout { id: handles::resolve(ui, root, "lyRotularLinha", "Layout", &mut problems) },
            btnRotular: Button { id: handles::resolve(ui, root, "btnRotular", "Button", &mut problems) },
            cbCategoriaDestino: ComboBox { id: handles::resolve(ui, root, "cbCategoriaDestino", "ComboBox", &mut problems) },
            edtCategoriaNova: Edit { id: handles::resolve(ui, root, "edtCategoriaNova", "Edit", &mut problems) },
            edtRotulos: Edit { id: handles::resolve(ui, root, "edtRotulos", "Edit", &mut problems) },
            sbGaleria: ScrollBox { id: handles::resolve(ui, root, "sbGaleria", "ScrollBox", &mut problems) },
            flowGaleria: FlowLayout { id: handles::resolve(ui, root, "flowGaleria", "FlowLayout", &mut problems) },
            dlgVideos: OpenDialog { id: handles::resolve(ui, root, "dlgVideos", "OpenDialog", &mut problems) },
            popImportar: Popover { id: handles::resolve(ui, root, "popImportar", "Popover", &mut problems) },
            lblImportarTitulo: Label { id: handles::resolve(ui, root, "lblImportarTitulo", "Label", &mut problems) },
            lblImportarVideos: Label { id: handles::resolve(ui, root, "lblImportarVideos", "Label", &mut problems) },
            lyIntervalo: Layout { id: handles::resolve(ui, root, "lyIntervalo", "Layout", &mut problems) },
            lblIntervalo: Label { id: handles::resolve(ui, root, "lblIntervalo", "Label", &mut problems) },
            nbIntervalo: NumberBox { id: handles::resolve(ui, root, "nbIntervalo", "NumberBox", &mut problems) },
            lblSegundos: Label { id: handles::resolve(ui, root, "lblSegundos", "Label", &mut problems) },
            lyLadoMax: Layout { id: handles::resolve(ui, root, "lyLadoMax", "Layout", &mut problems) },
            lblLadoMax: Label { id: handles::resolve(ui, root, "lblLadoMax", "Label", &mut problems) },
            nbLadoMax: NumberBox { id: handles::resolve(ui, root, "nbLadoMax", "NumberBox", &mut problems) },
            lblLadoMaxNota: Label { id: handles::resolve(ui, root, "lblLadoMaxNota", "Label", &mut problems) },
            lyCategoriaVideo: Layout { id: handles::resolve(ui, root, "lyCategoriaVideo", "Layout", &mut problems) },
            lblCategoriaVideo: Label { id: handles::resolve(ui, root, "lblCategoriaVideo", "Label", &mut problems) },
            cbCategoriaVideo: ComboBox { id: handles::resolve(ui, root, "cbCategoriaVideo", "ComboBox", &mut problems) },
            edtCategoriaVideo: Edit { id: handles::resolve(ui, root, "edtCategoriaVideo", "Edit", &mut problems) },
            lblImportarNota: Label { id: handles::resolve(ui, root, "lblImportarNota", "Label", &mut problems) },
            lyImportarBotoes: Layout { id: handles::resolve(ui, root, "lyImportarBotoes", "Layout", &mut problems) },
            btnImportarOk: Button { id: handles::resolve(ui, root, "btnImportarOk", "Button", &mut problems) },
            btnImportarCancelar: Button { id: handles::resolve(ui, root, "btnImportarCancelar", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraGaleria não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraGaleriaComponents {
            form: instance.form,
            lyGaleriaTopo: instance.lyGaleriaTopo,
            lblFiltro: instance.lblFiltro,
            cbFiltro: instance.cbFiltro,
            btnImportarVideos: instance.btnImportarVideos,
            btnPararImportacao: instance.btnPararImportacao,
            pgGaleria: instance.pgGaleria,
            lblGaleria: instance.lblGaleria,
            pnlPrevia: instance.pnlPrevia,
            lblPrevia: instance.lblPrevia,
            lblPreviaDetalhe: instance.lblPreviaDetalhe,
            frPrevia: instance.frPrevia,
            lyRotular: instance.lyRotular,
            lblRotular: instance.lblRotular,
            lyRotularLinha: instance.lyRotularLinha,
            btnRotular: instance.btnRotular,
            cbCategoriaDestino: instance.cbCategoriaDestino,
            edtCategoriaNova: instance.edtCategoriaNova,
            edtRotulos: instance.edtRotulos,
            sbGaleria: instance.sbGaleria,
            flowGaleria: instance.flowGaleria,
            dlgVideos: instance.dlgVideos,
            popImportar: instance.popImportar,
            lblImportarTitulo: instance.lblImportarTitulo,
            lblImportarVideos: instance.lblImportarVideos,
            lyIntervalo: instance.lyIntervalo,
            lblIntervalo: instance.lblIntervalo,
            nbIntervalo: instance.nbIntervalo,
            lblSegundos: instance.lblSegundos,
            lyLadoMax: instance.lyLadoMax,
            lblLadoMax: instance.lblLadoMax,
            nbLadoMax: instance.nbLadoMax,
            lblLadoMaxNota: instance.lblLadoMaxNota,
            lyCategoriaVideo: instance.lyCategoriaVideo,
            lblCategoriaVideo: instance.lblCategoriaVideo,
            cbCategoriaVideo: instance.cbCategoriaVideo,
            edtCategoriaVideo: instance.edtCategoriaVideo,
            lblImportarNota: instance.lblImportarNota,
            lyImportarBotoes: instance.lyImportarBotoes,
            btnImportarOk: instance.btnImportarOk,
            btnImportarCancelar: instance.btnImportarCancelar,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraGaleria aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraGaleria chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraGaleriaComponents> {
        ui.form_components(ui.find_path("fraGaleria")?)
    }

    /// Cria o fraGaleria (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraGaleria")
    }

    /// Cria mais um fraGaleria dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraGaleria`, `fraGaleria2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraGaleriaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraGaleria")?;
        let name = ui.free_name_in(parent, "fraGaleria");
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

    /// Os componentes de uma instância do fraGaleria (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraGaleriaComponents> {
        ui.form_components(root)
    }

    /// O fraGaleria aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraGaleria, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraGaleria> {
        ui.form_instance(ui.find_path("fraGaleria")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraGaleria> {
        let form = ui.find_path("fraGaleria")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnImportarVideos" => Some(self.btnImportarVideos),
            "btnPararImportacao" => Some(self.btnPararImportacao),
            "btnRotular" => Some(self.btnRotular),
            "btnImportarOk" => Some(self.btnImportarOk),
            "btnImportarCancelar" => Some(self.btnImportarCancelar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbFiltro" => Some(self.cbFiltro),
            "cbCategoriaDestino" => Some(self.cbCategoriaDestino),
            "cbCategoriaVideo" => Some(self.cbCategoriaVideo),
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
            "edtCategoriaNova" => Some(self.edtCategoriaNova),
            "edtRotulos" => Some(self.edtRotulos),
            "edtCategoriaVideo" => Some(self.edtCategoriaVideo),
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
            "frPrevia" => Some(self.frPrevia),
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
            "lblFiltro" => Some(self.lblFiltro),
            "lblGaleria" => Some(self.lblGaleria),
            "lblPrevia" => Some(self.lblPrevia),
            "lblPreviaDetalhe" => Some(self.lblPreviaDetalhe),
            "lblRotular" => Some(self.lblRotular),
            "lblImportarTitulo" => Some(self.lblImportarTitulo),
            "lblImportarVideos" => Some(self.lblImportarVideos),
            "lblIntervalo" => Some(self.lblIntervalo),
            "lblSegundos" => Some(self.lblSegundos),
            "lblLadoMax" => Some(self.lblLadoMax),
            "lblLadoMaxNota" => Some(self.lblLadoMaxNota),
            "lblCategoriaVideo" => Some(self.lblCategoriaVideo),
            "lblImportarNota" => Some(self.lblImportarNota),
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
            "lyGaleriaTopo" => Some(self.lyGaleriaTopo),
            "lyRotular" => Some(self.lyRotular),
            "lyRotularLinha" => Some(self.lyRotularLinha),
            "lyIntervalo" => Some(self.lyIntervalo),
            "lyLadoMax" => Some(self.lyLadoMax),
            "lyCategoriaVideo" => Some(self.lyCategoriaVideo),
            "lyImportarBotoes" => Some(self.lyImportarBotoes),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbIntervalo" => Some(self.nbIntervalo),
            "nbLadoMax" => Some(self.nbLadoMax),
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
            "dlgVideos" => Some(self.dlgVideos),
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
            "popImportar" => Some(self.popImportar),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbGaleria" => Some(self.sbGaleria),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}
