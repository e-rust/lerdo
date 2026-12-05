
/// O form fraGaleria: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraGaleria {
    pub form: Form,
    pub lyGaleriaTopo: Layout,
    pub lblFiltro: Label,
    pub cbFiltro: ComboBox,
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub frPrevia: Frame,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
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
    pub pgGaleria: Pagination,
    pub lblGaleria: Label,
    pub pnlPrevia: Panel,
    pub lblPrevia: Label,
    pub lblPreviaDetalhe: Label,
    pub frPrevia: Frame,
    pub sbGaleria: ScrollBox,
    pub flowGaleria: FlowLayout,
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
            pgGaleria: Pagination { id: handles::resolve(ui, root, "pgGaleria", "Pagination", &mut problems) },
            lblGaleria: Label { id: handles::resolve(ui, root, "lblGaleria", "Label", &mut problems) },
            pnlPrevia: Panel { id: handles::resolve(ui, root, "pnlPrevia", "Panel", &mut problems) },
            lblPrevia: Label { id: handles::resolve(ui, root, "lblPrevia", "Label", &mut problems) },
            lblPreviaDetalhe: Label { id: handles::resolve(ui, root, "lblPreviaDetalhe", "Label", &mut problems) },
            frPrevia: Frame { id: handles::resolve(ui, root, "frPrevia", "Frame", &mut problems) },
            sbGaleria: ScrollBox { id: handles::resolve(ui, root, "sbGaleria", "ScrollBox", &mut problems) },
            flowGaleria: FlowLayout { id: handles::resolve(ui, root, "flowGaleria", "FlowLayout", &mut problems) },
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
            pgGaleria: instance.pgGaleria,
            lblGaleria: instance.lblGaleria,
            pnlPrevia: instance.pnlPrevia,
            lblPrevia: instance.lblPrevia,
            lblPreviaDetalhe: instance.lblPreviaDetalhe,
            frPrevia: instance.frPrevia,
            sbGaleria: instance.sbGaleria,
            flowGaleria: instance.flowGaleria,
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

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbFiltro" => Some(self.cbFiltro),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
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
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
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
