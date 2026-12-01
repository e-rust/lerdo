
/// O form fraMiniatura: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraMiniatura {
    pub form: Form,
    pub pnlCard: Panel,
    pub lyRotulos: Layout,
    pub lblLegenda: Label,
    pub lblDetalhe: Label,
    pub lyFoto: Layout,
    pub imgFoto: Image,
    pub data: super::framiniatura::Data,
}

/// Os componentes do fraMiniatura sem o estado, para o código fora dos handlers
/// (`FraMiniatura::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraMiniaturaComponents {
    pub form: Form,
    pub pnlCard: Panel,
    pub lyRotulos: Layout,
    pub lblLegenda: Label,
    pub lblDetalhe: Label,
    pub lyFoto: Layout,
    pub imgFoto: Image,
}

impl std::ops::Deref for FraMiniatura {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraMiniatura {
    /// Monta a instância de um fraMiniatura recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCard: Panel { id: handles::resolve(ui, root, "pnlCard", "Panel", &mut problems) },
            lyRotulos: Layout { id: handles::resolve(ui, root, "lyRotulos", "Layout", &mut problems) },
            lblLegenda: Label { id: handles::resolve(ui, root, "lblLegenda", "Label", &mut problems) },
            lblDetalhe: Label { id: handles::resolve(ui, root, "lblDetalhe", "Label", &mut problems) },
            lyFoto: Layout { id: handles::resolve(ui, root, "lyFoto", "Layout", &mut problems) },
            imgFoto: Image { id: handles::resolve(ui, root, "imgFoto", "Image", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraMiniatura não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraMiniaturaComponents {
            form: instance.form,
            pnlCard: instance.pnlCard,
            lyRotulos: instance.lyRotulos,
            lblLegenda: instance.lblLegenda,
            lblDetalhe: instance.lblDetalhe,
            lyFoto: instance.lyFoto,
            imgFoto: instance.imgFoto,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraMiniatura aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraMiniatura chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraMiniaturaComponents> {
        ui.form_components(ui.find_path("fraMiniatura")?)
    }

    /// Cria o fraMiniatura (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraMiniatura")
    }

    /// Cria mais um fraMiniatura dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraMiniatura`, `fraMiniatura2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraMiniaturaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraMiniatura")?;
        let name = ui.free_name_in(parent, "fraMiniatura");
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

    /// Os componentes de uma instância do fraMiniatura (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraMiniaturaComponents> {
        ui.form_components(root)
    }

    /// O fraMiniatura aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraMiniatura, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraMiniatura> {
        ui.form_instance(ui.find_path("fraMiniatura")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraMiniatura> {
        let form = ui.find_path("fraMiniatura")?;
        ui.form_instance_mut(form)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgFoto" => Some(self.imgFoto),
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
            "lblLegenda" => Some(self.lblLegenda),
            "lblDetalhe" => Some(self.lblDetalhe),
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
            "lyRotulos" => Some(self.lyRotulos),
            "lyFoto" => Some(self.lyFoto),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCard" => Some(self.pnlCard),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
