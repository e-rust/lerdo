
/// O form frmAmbiente: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAmbiente {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplica: Label,
    pub lblPlaca: Label,
    pub lblAcelerador: Label,
    pub lyAcelerador: Layout,
    pub btnPreparar: Button,
    pub cbAcelerador: ComboBox,
    pub lblEstado: Label,
    pub pbAmbiente: ProgressBar,
    pub gbMcp: GroupBox,
    pub lyMcpLinha: Layout,
    pub chkMcp: CheckBox,
    pub lblPortaMcp: Label,
    pub nbPortaMcp: NumberBox,
    pub btnClaudeDesktop: Button,
    pub lyMcpFora: Layout,
    pub chkMcpFora: CheckBox,
    pub btnCopiarMcp: Button,
    pub lblMcp: Label,
    pub memLog: Memo,
    pub evSistema: ApplicationEvents,
    pub data: super::ambiente::Data,
}

/// Os componentes do frmAmbiente sem o estado, para o código fora dos handlers
/// (`FrmAmbiente::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAmbienteComponents {
    pub form: Form,
    pub lblTitulo: Label,
    pub lblExplica: Label,
    pub lblPlaca: Label,
    pub lblAcelerador: Label,
    pub lyAcelerador: Layout,
    pub btnPreparar: Button,
    pub cbAcelerador: ComboBox,
    pub lblEstado: Label,
    pub pbAmbiente: ProgressBar,
    pub gbMcp: GroupBox,
    pub lyMcpLinha: Layout,
    pub chkMcp: CheckBox,
    pub lblPortaMcp: Label,
    pub nbPortaMcp: NumberBox,
    pub btnClaudeDesktop: Button,
    pub lyMcpFora: Layout,
    pub chkMcpFora: CheckBox,
    pub btnCopiarMcp: Button,
    pub lblMcp: Label,
    pub memLog: Memo,
    pub evSistema: ApplicationEvents,
}

impl std::ops::Deref for FrmAmbiente {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAmbiente {
    /// Monta a instância de um frmAmbiente recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblExplica: Label { id: handles::resolve(ui, root, "lblExplica", "Label", &mut problems) },
            lblPlaca: Label { id: handles::resolve(ui, root, "lblPlaca", "Label", &mut problems) },
            lblAcelerador: Label { id: handles::resolve(ui, root, "lblAcelerador", "Label", &mut problems) },
            lyAcelerador: Layout { id: handles::resolve(ui, root, "lyAcelerador", "Layout", &mut problems) },
            btnPreparar: Button { id: handles::resolve(ui, root, "btnPreparar", "Button", &mut problems) },
            cbAcelerador: ComboBox { id: handles::resolve(ui, root, "cbAcelerador", "ComboBox", &mut problems) },
            lblEstado: Label { id: handles::resolve(ui, root, "lblEstado", "Label", &mut problems) },
            pbAmbiente: ProgressBar { id: handles::resolve(ui, root, "pbAmbiente", "ProgressBar", &mut problems) },
            gbMcp: GroupBox { id: handles::resolve(ui, root, "gbMcp", "GroupBox", &mut problems) },
            lyMcpLinha: Layout { id: handles::resolve(ui, root, "lyMcpLinha", "Layout", &mut problems) },
            chkMcp: CheckBox { id: handles::resolve(ui, root, "chkMcp", "CheckBox", &mut problems) },
            lblPortaMcp: Label { id: handles::resolve(ui, root, "lblPortaMcp", "Label", &mut problems) },
            nbPortaMcp: NumberBox { id: handles::resolve(ui, root, "nbPortaMcp", "NumberBox", &mut problems) },
            btnClaudeDesktop: Button { id: handles::resolve(ui, root, "btnClaudeDesktop", "Button", &mut problems) },
            lyMcpFora: Layout { id: handles::resolve(ui, root, "lyMcpFora", "Layout", &mut problems) },
            chkMcpFora: CheckBox { id: handles::resolve(ui, root, "chkMcpFora", "CheckBox", &mut problems) },
            btnCopiarMcp: Button { id: handles::resolve(ui, root, "btnCopiarMcp", "Button", &mut problems) },
            lblMcp: Label { id: handles::resolve(ui, root, "lblMcp", "Label", &mut problems) },
            memLog: Memo { id: handles::resolve(ui, root, "memLog", "Memo", &mut problems) },
            evSistema: ApplicationEvents { id: handles::resolve(ui, root, "evSistema", "ApplicationEvents", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAmbiente não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAmbienteComponents {
            form: instance.form,
            lblTitulo: instance.lblTitulo,
            lblExplica: instance.lblExplica,
            lblPlaca: instance.lblPlaca,
            lblAcelerador: instance.lblAcelerador,
            lyAcelerador: instance.lyAcelerador,
            btnPreparar: instance.btnPreparar,
            cbAcelerador: instance.cbAcelerador,
            lblEstado: instance.lblEstado,
            pbAmbiente: instance.pbAmbiente,
            gbMcp: instance.gbMcp,
            lyMcpLinha: instance.lyMcpLinha,
            chkMcp: instance.chkMcp,
            lblPortaMcp: instance.lblPortaMcp,
            nbPortaMcp: instance.nbPortaMcp,
            btnClaudeDesktop: instance.btnClaudeDesktop,
            lyMcpFora: instance.lyMcpFora,
            chkMcpFora: instance.chkMcpFora,
            btnCopiarMcp: instance.btnCopiarMcp,
            lblMcp: instance.lblMcp,
            memLog: instance.memLog,
            evSistema: instance.evSistema,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAmbiente aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAmbiente chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAmbienteComponents> {
        ui.form_components(ui.find_path("frmAmbiente")?)
    }

    /// Cria o frmAmbiente (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAmbiente")
    }

    /// Cria mais um frmAmbiente dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAmbiente`, `frmAmbiente2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAmbienteComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAmbiente")?;
        let name = ui.free_name_in(parent, "frmAmbiente");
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

    /// Os componentes de uma instância do frmAmbiente (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAmbienteComponents> {
        ui.form_components(root)
    }

    /// O frmAmbiente aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAmbiente, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAmbiente> {
        ui.form_instance(ui.find_path("frmAmbiente")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAmbiente> {
        let form = ui.find_path("frmAmbiente")?;
        ui.form_instance_mut(form)
    }

    /// O ApplicationEvents deste form com o nome (`None` se não há um ApplicationEvents com ele).
    pub fn find_application_events(&self, name: &str) -> Option<ApplicationEvents> {
        match name {
            "evSistema" => Some(self.evSistema),
            _ => None,
        }
    }

    /// O ApplicationEvents que disparou o evento (`None` se o `sender` não é um ApplicationEvents deste form).
    pub fn sender_as_application_events(&self, ui: &Ui, sender: ComponentId) -> Option<ApplicationEvents> {
        self.find_application_events(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPreparar" => Some(self.btnPreparar),
            "btnClaudeDesktop" => Some(self.btnClaudeDesktop),
            "btnCopiarMcp" => Some(self.btnCopiarMcp),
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
            "chkMcp" => Some(self.chkMcp),
            "chkMcpFora" => Some(self.chkMcpFora),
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
            "cbAcelerador" => Some(self.cbAcelerador),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O GroupBox deste form com o nome (`None` se não há um GroupBox com ele).
    pub fn find_group_box(&self, name: &str) -> Option<GroupBox> {
        match name {
            "gbMcp" => Some(self.gbMcp),
            _ => None,
        }
    }

    /// O GroupBox que disparou o evento (`None` se o `sender` não é um GroupBox deste form).
    pub fn sender_as_group_box(&self, ui: &Ui, sender: ComponentId) -> Option<GroupBox> {
        self.find_group_box(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblExplica" => Some(self.lblExplica),
            "lblPlaca" => Some(self.lblPlaca),
            "lblAcelerador" => Some(self.lblAcelerador),
            "lblEstado" => Some(self.lblEstado),
            "lblPortaMcp" => Some(self.lblPortaMcp),
            "lblMcp" => Some(self.lblMcp),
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
            "lyAcelerador" => Some(self.lyAcelerador),
            "lyMcpLinha" => Some(self.lyMcpLinha),
            "lyMcpFora" => Some(self.lyMcpFora),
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
            "nbPortaMcp" => Some(self.nbPortaMcp),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbAmbiente" => Some(self.pbAmbiente),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }
}
