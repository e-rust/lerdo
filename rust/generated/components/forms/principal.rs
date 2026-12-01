
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub pnlLateral: Panel,
    pub lblApp: Label,
    pub lblSubtitulo: Label,
    pub btnNovo: Button,
    pub pnlAmbiente: Panel,
    pub btnAmbiente: Button,
    pub lblAmbiente: Label,
    pub btnExcluir: Button,
    pub lvProjetos: ListView,
    pub lyConteudo: Layout,
    pub esVazio: EmptyState,
    pub frNovo: Frame,
    pub frProjeto: Frame,
    pub frAmbiente: Frame,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub pnlLateral: Panel,
    pub lblApp: Label,
    pub lblSubtitulo: Label,
    pub btnNovo: Button,
    pub pnlAmbiente: Panel,
    pub btnAmbiente: Button,
    pub lblAmbiente: Label,
    pub btnExcluir: Button,
    pub lvProjetos: ListView,
    pub lyConteudo: Layout,
    pub esVazio: EmptyState,
    pub frNovo: Frame,
    pub frProjeto: Frame,
    pub frAmbiente: Frame,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlLateral: Panel { id: handles::resolve(ui, root, "pnlLateral", "Panel", &mut problems) },
            lblApp: Label { id: handles::resolve(ui, root, "lblApp", "Label", &mut problems) },
            lblSubtitulo: Label { id: handles::resolve(ui, root, "lblSubtitulo", "Label", &mut problems) },
            btnNovo: Button { id: handles::resolve(ui, root, "btnNovo", "Button", &mut problems) },
            pnlAmbiente: Panel { id: handles::resolve(ui, root, "pnlAmbiente", "Panel", &mut problems) },
            btnAmbiente: Button { id: handles::resolve(ui, root, "btnAmbiente", "Button", &mut problems) },
            lblAmbiente: Label { id: handles::resolve(ui, root, "lblAmbiente", "Label", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            lvProjetos: ListView { id: handles::resolve(ui, root, "lvProjetos", "ListView", &mut problems) },
            lyConteudo: Layout { id: handles::resolve(ui, root, "lyConteudo", "Layout", &mut problems) },
            esVazio: EmptyState { id: handles::resolve(ui, root, "esVazio", "EmptyState", &mut problems) },
            frNovo: Frame { id: handles::resolve(ui, root, "frNovo", "Frame", &mut problems) },
            frProjeto: Frame { id: handles::resolve(ui, root, "frProjeto", "Frame", &mut problems) },
            frAmbiente: Frame { id: handles::resolve(ui, root, "frAmbiente", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            pnlLateral: instance.pnlLateral,
            lblApp: instance.lblApp,
            lblSubtitulo: instance.lblSubtitulo,
            btnNovo: instance.btnNovo,
            pnlAmbiente: instance.pnlAmbiente,
            btnAmbiente: instance.btnAmbiente,
            lblAmbiente: instance.lblAmbiente,
            btnExcluir: instance.btnExcluir,
            lvProjetos: instance.lvProjetos,
            lyConteudo: instance.lyConteudo,
            esVazio: instance.esVazio,
            frNovo: instance.frNovo,
            frProjeto: instance.frProjeto,
            frAmbiente: instance.frAmbiente,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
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

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnNovo" => Some(self.btnNovo),
            "btnAmbiente" => Some(self.btnAmbiente),
            "btnExcluir" => Some(self.btnExcluir),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O EmptyState deste form com o nome (`None` se não há um EmptyState com ele).
    pub fn find_empty_state(&self, name: &str) -> Option<EmptyState> {
        match name {
            "esVazio" => Some(self.esVazio),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frNovo" => Some(self.frNovo),
            "frProjeto" => Some(self.frProjeto),
            "frAmbiente" => Some(self.frAmbiente),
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
            "lblApp" => Some(self.lblApp),
            "lblSubtitulo" => Some(self.lblSubtitulo),
            "lblAmbiente" => Some(self.lblAmbiente),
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
            "lyConteudo" => Some(self.lyConteudo),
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
            "lvProjetos" => Some(self.lvProjetos),
            _ => None,
        }
    }

    /// O ListView que disparou o evento (`None` se o `sender` não é um ListView deste form).
    pub fn sender_as_list_view(&self, ui: &Ui, sender: ComponentId) -> Option<ListView> {
        self.find_list_view(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlLateral" => Some(self.pnlLateral),
            "pnlAmbiente" => Some(self.pnlAmbiente),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
