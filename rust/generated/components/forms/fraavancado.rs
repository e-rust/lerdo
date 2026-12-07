
/// O form fraAvancado: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraAvancado {
    pub form: Form,
    pub lyAvancadoTopo: Layout,
    pub btnRestaurarPadroes: Button,
    pub lblAvancadoExplica: Label,
    pub sbAvancado: ScrollBox,
    pub lyGrupos: FlowLayout,
    pub data: super::fraavancado::Data,
}

/// Os componentes do fraAvancado sem o estado, para o código fora dos handlers
/// (`FraAvancado::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraAvancadoComponents {
    pub form: Form,
    pub lyAvancadoTopo: Layout,
    pub btnRestaurarPadroes: Button,
    pub lblAvancadoExplica: Label,
    pub sbAvancado: ScrollBox,
    pub lyGrupos: FlowLayout,
}

impl std::ops::Deref for FraAvancado {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraAvancado {
    /// Monta a instância de um fraAvancado recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyAvancadoTopo: Layout { id: handles::resolve(ui, root, "lyAvancadoTopo", "Layout", &mut problems) },
            btnRestaurarPadroes: Button { id: handles::resolve(ui, root, "btnRestaurarPadroes", "Button", &mut problems) },
            lblAvancadoExplica: Label { id: handles::resolve(ui, root, "lblAvancadoExplica", "Label", &mut problems) },
            sbAvancado: ScrollBox { id: handles::resolve(ui, root, "sbAvancado", "ScrollBox", &mut problems) },
            lyGrupos: FlowLayout { id: handles::resolve(ui, root, "lyGrupos", "FlowLayout", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraAvancado não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraAvancadoComponents {
            form: instance.form,
            lyAvancadoTopo: instance.lyAvancadoTopo,
            btnRestaurarPadroes: instance.btnRestaurarPadroes,
            lblAvancadoExplica: instance.lblAvancadoExplica,
            sbAvancado: instance.sbAvancado,
            lyGrupos: instance.lyGrupos,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraAvancado aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraAvancado chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraAvancadoComponents> {
        ui.form_components(ui.find_path("fraAvancado")?)
    }

    /// Cria o fraAvancado (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraAvancado")
    }

    /// Cria mais um fraAvancado dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraAvancado`, `fraAvancado2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraAvancadoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraAvancado")?;
        let name = ui.free_name_in(parent, "fraAvancado");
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

    /// Os componentes de uma instância do fraAvancado (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraAvancadoComponents> {
        ui.form_components(root)
    }

    /// O fraAvancado aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraAvancado, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraAvancado> {
        ui.form_instance(ui.find_path("fraAvancado")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraAvancado> {
        let form = ui.find_path("fraAvancado")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRestaurarPadroes" => Some(self.btnRestaurarPadroes),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "lyGrupos" => Some(self.lyGrupos),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblAvancadoExplica" => Some(self.lblAvancadoExplica),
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
            "lyAvancadoTopo" => Some(self.lyAvancadoTopo),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbAvancado" => Some(self.sbAvancado),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}
