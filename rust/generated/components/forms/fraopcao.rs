
/// O form fraOpcao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraOpcao {
    pub form: Form,
    pub dlgPastaOpcao: OpenDialog,
    pub lyOpcaoRotulo: Layout,
    pub btnOpcaoPadrao: Button,
    pub lblOpcao: Label,
    pub lyValor: Layout,
    pub btnPastaOpcao: Button,
    pub chkValor: CheckBox,
    pub cbValor: ComboBox,
    pub edtValor: Edit,
    pub nbValor: NumberBox,
    pub data: super::fraopcao::Data,
}

/// Os componentes do fraOpcao sem o estado, para o código fora dos handlers
/// (`FraOpcao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraOpcaoComponents {
    pub form: Form,
    pub dlgPastaOpcao: OpenDialog,
    pub lyOpcaoRotulo: Layout,
    pub btnOpcaoPadrao: Button,
    pub lblOpcao: Label,
    pub lyValor: Layout,
    pub btnPastaOpcao: Button,
    pub chkValor: CheckBox,
    pub cbValor: ComboBox,
    pub edtValor: Edit,
    pub nbValor: NumberBox,
}

impl std::ops::Deref for FraOpcao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraOpcao {
    /// Monta a instância de um fraOpcao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgPastaOpcao: OpenDialog { id: handles::resolve(ui, root, "dlgPastaOpcao", "OpenDialog", &mut problems) },
            lyOpcaoRotulo: Layout { id: handles::resolve(ui, root, "lyOpcaoRotulo", "Layout", &mut problems) },
            btnOpcaoPadrao: Button { id: handles::resolve(ui, root, "btnOpcaoPadrao", "Button", &mut problems) },
            lblOpcao: Label { id: handles::resolve(ui, root, "lblOpcao", "Label", &mut problems) },
            lyValor: Layout { id: handles::resolve(ui, root, "lyValor", "Layout", &mut problems) },
            btnPastaOpcao: Button { id: handles::resolve(ui, root, "btnPastaOpcao", "Button", &mut problems) },
            chkValor: CheckBox { id: handles::resolve(ui, root, "chkValor", "CheckBox", &mut problems) },
            cbValor: ComboBox { id: handles::resolve(ui, root, "cbValor", "ComboBox", &mut problems) },
            edtValor: Edit { id: handles::resolve(ui, root, "edtValor", "Edit", &mut problems) },
            nbValor: NumberBox { id: handles::resolve(ui, root, "nbValor", "NumberBox", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraOpcao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraOpcaoComponents {
            form: instance.form,
            dlgPastaOpcao: instance.dlgPastaOpcao,
            lyOpcaoRotulo: instance.lyOpcaoRotulo,
            btnOpcaoPadrao: instance.btnOpcaoPadrao,
            lblOpcao: instance.lblOpcao,
            lyValor: instance.lyValor,
            btnPastaOpcao: instance.btnPastaOpcao,
            chkValor: instance.chkValor,
            cbValor: instance.cbValor,
            edtValor: instance.edtValor,
            nbValor: instance.nbValor,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraOpcao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraOpcao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraOpcaoComponents> {
        ui.form_components(ui.find_path("fraOpcao")?)
    }

    /// Cria o fraOpcao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraOpcao")
    }

    /// Cria mais um fraOpcao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraOpcao`, `fraOpcao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraOpcaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraOpcao")?;
        let name = ui.free_name_in(parent, "fraOpcao");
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

    /// Os componentes de uma instância do fraOpcao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraOpcaoComponents> {
        ui.form_components(root)
    }

    /// O fraOpcao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraOpcao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraOpcao> {
        ui.form_instance(ui.find_path("fraOpcao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraOpcao> {
        let form = ui.find_path("fraOpcao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnOpcaoPadrao" => Some(self.btnOpcaoPadrao),
            "btnPastaOpcao" => Some(self.btnPastaOpcao),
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
            "chkValor" => Some(self.chkValor),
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
            "cbValor" => Some(self.cbValor),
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
            "edtValor" => Some(self.edtValor),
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
            "lblOpcao" => Some(self.lblOpcao),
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
            "lyOpcaoRotulo" => Some(self.lyOpcaoRotulo),
            "lyValor" => Some(self.lyValor),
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
            "nbValor" => Some(self.nbValor),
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
            "dlgPastaOpcao" => Some(self.dlgPastaOpcao),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }
}
