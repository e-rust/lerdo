
/// O form fraTestar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraTestar {
    pub form: Form,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
    pub chkTesteGiro: CheckBox,
    pub lyLimiar: Layout,
    pub lblLimiar: Label,
    pub nbLimiar: NumberBox,
    pub lyTesteOpcoes: Layout,
    pub btnTestarPasta: Button,
    pub chkOrdenarDuvida: CheckBox,
    pub lblTesteOpcoes: Label,
    pub lblTeste: Label,
    pub lyCadeia: Layout,
    pub lblCadeia: Label,
    pub cbCadeia: ComboBox,
    pub lblAlinhar: Label,
    pub edtAlinhar: Edit,
    pub pnlPreviaTeste: Panel,
    pub lblPreviaTeste: Label,
    pub lblPreviaTesteDetalhe: Label,
    pub frPreviaTeste: Frame,
    pub sbTeste: ScrollBox,
    pub flowTeste: FlowLayout,
    pub dlgTeste: OpenDialog,
    pub dlgPastaTeste: OpenDialog,
    pub data: super::fratestar::Data,
}

/// Os componentes do fraTestar sem o estado, para o código fora dos handlers
/// (`FraTestar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraTestarComponents {
    pub form: Form,
    pub lyTesteTopo: Layout,
    pub btnEscolherTeste: Button,
    pub btnTestarAmostra: Button,
    pub chkTesteGiro: CheckBox,
    pub lyLimiar: Layout,
    pub lblLimiar: Label,
    pub nbLimiar: NumberBox,
    pub lyTesteOpcoes: Layout,
    pub btnTestarPasta: Button,
    pub chkOrdenarDuvida: CheckBox,
    pub lblTesteOpcoes: Label,
    pub lblTeste: Label,
    pub lyCadeia: Layout,
    pub lblCadeia: Label,
    pub cbCadeia: ComboBox,
    pub lblAlinhar: Label,
    pub edtAlinhar: Edit,
    pub pnlPreviaTeste: Panel,
    pub lblPreviaTeste: Label,
    pub lblPreviaTesteDetalhe: Label,
    pub frPreviaTeste: Frame,
    pub sbTeste: ScrollBox,
    pub flowTeste: FlowLayout,
    pub dlgTeste: OpenDialog,
    pub dlgPastaTeste: OpenDialog,
}

impl std::ops::Deref for FraTestar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraTestar {
    /// Monta a instância de um fraTestar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyTesteTopo: Layout { id: handles::resolve(ui, root, "lyTesteTopo", "Layout", &mut problems) },
            btnEscolherTeste: Button { id: handles::resolve(ui, root, "btnEscolherTeste", "Button", &mut problems) },
            btnTestarAmostra: Button { id: handles::resolve(ui, root, "btnTestarAmostra", "Button", &mut problems) },
            chkTesteGiro: CheckBox { id: handles::resolve(ui, root, "chkTesteGiro", "CheckBox", &mut problems) },
            lyLimiar: Layout { id: handles::resolve(ui, root, "lyLimiar", "Layout", &mut problems) },
            lblLimiar: Label { id: handles::resolve(ui, root, "lblLimiar", "Label", &mut problems) },
            nbLimiar: NumberBox { id: handles::resolve(ui, root, "nbLimiar", "NumberBox", &mut problems) },
            lyTesteOpcoes: Layout { id: handles::resolve(ui, root, "lyTesteOpcoes", "Layout", &mut problems) },
            btnTestarPasta: Button { id: handles::resolve(ui, root, "btnTestarPasta", "Button", &mut problems) },
            chkOrdenarDuvida: CheckBox { id: handles::resolve(ui, root, "chkOrdenarDuvida", "CheckBox", &mut problems) },
            lblTesteOpcoes: Label { id: handles::resolve(ui, root, "lblTesteOpcoes", "Label", &mut problems) },
            lblTeste: Label { id: handles::resolve(ui, root, "lblTeste", "Label", &mut problems) },
            lyCadeia: Layout { id: handles::resolve(ui, root, "lyCadeia", "Layout", &mut problems) },
            lblCadeia: Label { id: handles::resolve(ui, root, "lblCadeia", "Label", &mut problems) },
            cbCadeia: ComboBox { id: handles::resolve(ui, root, "cbCadeia", "ComboBox", &mut problems) },
            lblAlinhar: Label { id: handles::resolve(ui, root, "lblAlinhar", "Label", &mut problems) },
            edtAlinhar: Edit { id: handles::resolve(ui, root, "edtAlinhar", "Edit", &mut problems) },
            pnlPreviaTeste: Panel { id: handles::resolve(ui, root, "pnlPreviaTeste", "Panel", &mut problems) },
            lblPreviaTeste: Label { id: handles::resolve(ui, root, "lblPreviaTeste", "Label", &mut problems) },
            lblPreviaTesteDetalhe: Label { id: handles::resolve(ui, root, "lblPreviaTesteDetalhe", "Label", &mut problems) },
            frPreviaTeste: Frame { id: handles::resolve(ui, root, "frPreviaTeste", "Frame", &mut problems) },
            sbTeste: ScrollBox { id: handles::resolve(ui, root, "sbTeste", "ScrollBox", &mut problems) },
            flowTeste: FlowLayout { id: handles::resolve(ui, root, "flowTeste", "FlowLayout", &mut problems) },
            dlgTeste: OpenDialog { id: handles::resolve(ui, root, "dlgTeste", "OpenDialog", &mut problems) },
            dlgPastaTeste: OpenDialog { id: handles::resolve(ui, root, "dlgPastaTeste", "OpenDialog", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraTestar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraTestarComponents {
            form: instance.form,
            lyTesteTopo: instance.lyTesteTopo,
            btnEscolherTeste: instance.btnEscolherTeste,
            btnTestarAmostra: instance.btnTestarAmostra,
            chkTesteGiro: instance.chkTesteGiro,
            lyLimiar: instance.lyLimiar,
            lblLimiar: instance.lblLimiar,
            nbLimiar: instance.nbLimiar,
            lyTesteOpcoes: instance.lyTesteOpcoes,
            btnTestarPasta: instance.btnTestarPasta,
            chkOrdenarDuvida: instance.chkOrdenarDuvida,
            lblTesteOpcoes: instance.lblTesteOpcoes,
            lblTeste: instance.lblTeste,
            lyCadeia: instance.lyCadeia,
            lblCadeia: instance.lblCadeia,
            cbCadeia: instance.cbCadeia,
            lblAlinhar: instance.lblAlinhar,
            edtAlinhar: instance.edtAlinhar,
            pnlPreviaTeste: instance.pnlPreviaTeste,
            lblPreviaTeste: instance.lblPreviaTeste,
            lblPreviaTesteDetalhe: instance.lblPreviaTesteDetalhe,
            frPreviaTeste: instance.frPreviaTeste,
            sbTeste: instance.sbTeste,
            flowTeste: instance.flowTeste,
            dlgTeste: instance.dlgTeste,
            dlgPastaTeste: instance.dlgPastaTeste,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraTestar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraTestar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraTestarComponents> {
        ui.form_components(ui.find_path("fraTestar")?)
    }

    /// Cria o fraTestar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraTestar")
    }

    /// Cria mais um fraTestar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraTestar`, `fraTestar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraTestarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraTestar")?;
        let name = ui.free_name_in(parent, "fraTestar");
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

    /// Os componentes de uma instância do fraTestar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraTestarComponents> {
        ui.form_components(root)
    }

    /// O fraTestar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraTestar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraTestar> {
        ui.form_instance(ui.find_path("fraTestar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraTestar> {
        let form = ui.find_path("fraTestar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEscolherTeste" => Some(self.btnEscolherTeste),
            "btnTestarAmostra" => Some(self.btnTestarAmostra),
            "btnTestarPasta" => Some(self.btnTestarPasta),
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
            "chkTesteGiro" => Some(self.chkTesteGiro),
            "chkOrdenarDuvida" => Some(self.chkOrdenarDuvida),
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
            "cbCadeia" => Some(self.cbCadeia),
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
            "edtAlinhar" => Some(self.edtAlinhar),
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
            "flowTeste" => Some(self.flowTeste),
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
            "frPreviaTeste" => Some(self.frPreviaTeste),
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
            "lblLimiar" => Some(self.lblLimiar),
            "lblTesteOpcoes" => Some(self.lblTesteOpcoes),
            "lblTeste" => Some(self.lblTeste),
            "lblCadeia" => Some(self.lblCadeia),
            "lblAlinhar" => Some(self.lblAlinhar),
            "lblPreviaTeste" => Some(self.lblPreviaTeste),
            "lblPreviaTesteDetalhe" => Some(self.lblPreviaTesteDetalhe),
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
            "lyTesteTopo" => Some(self.lyTesteTopo),
            "lyLimiar" => Some(self.lyLimiar),
            "lyTesteOpcoes" => Some(self.lyTesteOpcoes),
            "lyCadeia" => Some(self.lyCadeia),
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
            "dlgPastaTeste" => Some(self.dlgPastaTeste),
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
            "pnlPreviaTeste" => Some(self.pnlPreviaTeste),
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
            "sbTeste" => Some(self.sbTeste),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}
