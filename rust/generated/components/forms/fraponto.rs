
/// O form fraPonto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraPonto {
    pub form: Form,
    pub elpPonto: Ellipse,
    pub data: super::fraponto::Data,
}

/// Os componentes do fraPonto sem o estado, para o código fora dos handlers
/// (`FraPonto::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraPontoComponents {
    pub form: Form,
    pub elpPonto: Ellipse,
}

impl std::ops::Deref for FraPonto {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraPonto {
    /// Monta a instância de um fraPonto recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            elpPonto: Ellipse { id: handles::resolve(ui, root, "elpPonto", "Ellipse", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraPonto não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraPontoComponents {
            form: instance.form,
            elpPonto: instance.elpPonto,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraPonto aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraPonto chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraPontoComponents> {
        ui.form_components(ui.find_path("fraPonto")?)
    }

    /// Cria o fraPonto (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraPonto")
    }

    /// Cria mais um fraPonto dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraPonto`, `fraPonto2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraPontoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraPonto")?;
        let name = ui.free_name_in(parent, "fraPonto");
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

    /// Os componentes de uma instância do fraPonto (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraPontoComponents> {
        ui.form_components(root)
    }

    /// O fraPonto aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraPonto, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraPonto> {
        ui.form_instance(ui.find_path("fraPonto")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraPonto> {
        let form = ui.find_path("fraPonto")?;
        ui.form_instance_mut(form)
    }

    /// O Ellipse deste form com o nome (`None` se não há um Ellipse com ele).
    pub fn find_ellipse(&self, name: &str) -> Option<Ellipse> {
        match name {
            "elpPonto" => Some(self.elpPonto),
            _ => None,
        }
    }

    /// O Ellipse que disparou o evento (`None` se o `sender` não é um Ellipse deste form).
    pub fn sender_as_ellipse(&self, ui: &Ui, sender: ComponentId) -> Option<Ellipse> {
        self.find_ellipse(ui.name(sender)?)
    }
}
