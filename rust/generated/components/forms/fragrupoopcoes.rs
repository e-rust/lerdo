
/// O form fraGrupoOpcoes: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraGrupoOpcoes {
    pub form: Form,
    pub gbGrupo: GroupBox,
    pub flowOpcoes: FlowLayout,
    pub data: super::fragrupoopcoes::Data,
}

/// Os componentes do fraGrupoOpcoes sem o estado, para o código fora dos handlers
/// (`FraGrupoOpcoes::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraGrupoOpcoesComponents {
    pub form: Form,
    pub gbGrupo: GroupBox,
    pub flowOpcoes: FlowLayout,
}

impl std::ops::Deref for FraGrupoOpcoes {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraGrupoOpcoes {
    /// Monta a instância de um fraGrupoOpcoes recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            gbGrupo: GroupBox { id: handles::resolve(ui, root, "gbGrupo", "GroupBox", &mut problems) },
            flowOpcoes: FlowLayout { id: handles::resolve(ui, root, "flowOpcoes", "FlowLayout", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraGrupoOpcoes não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraGrupoOpcoesComponents {
            form: instance.form,
            gbGrupo: instance.gbGrupo,
            flowOpcoes: instance.flowOpcoes,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraGrupoOpcoes aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraGrupoOpcoes chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraGrupoOpcoesComponents> {
        ui.form_components(ui.find_path("fraGrupoOpcoes")?)
    }

    /// Cria o fraGrupoOpcoes (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraGrupoOpcoes")
    }

    /// Cria mais um fraGrupoOpcoes dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraGrupoOpcoes`, `fraGrupoOpcoes2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraGrupoOpcoesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraGrupoOpcoes")?;
        let name = ui.free_name_in(parent, "fraGrupoOpcoes");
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

    /// Os componentes de uma instância do fraGrupoOpcoes (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraGrupoOpcoesComponents> {
        ui.form_components(root)
    }

    /// O fraGrupoOpcoes aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraGrupoOpcoes, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraGrupoOpcoes> {
        ui.form_instance(ui.find_path("fraGrupoOpcoes")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraGrupoOpcoes> {
        let form = ui.find_path("fraGrupoOpcoes")?;
        ui.form_instance_mut(form)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "flowOpcoes" => Some(self.flowOpcoes),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O GroupBox deste form com o nome (`None` se não há um GroupBox com ele).
    pub fn find_group_box(&self, name: &str) -> Option<GroupBox> {
        match name {
            "gbGrupo" => Some(self.gbGrupo),
            _ => None,
        }
    }

    /// O GroupBox que disparou o evento (`None` se o `sender` não é um GroupBox deste form).
    pub fn sender_as_group_box(&self, ui: &Ui, sender: ComponentId) -> Option<GroupBox> {
        self.find_group_box(ui.name(sender)?)
    }
}
