
/// O form fraForma: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraForma {
    pub form: Form,
    pub pthForma: Path,
    pub data: super::fraforma::Data,
}

/// Os componentes do fraForma sem o estado, para o código fora dos handlers
/// (`FraForma::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraFormaComponents {
    pub form: Form,
    pub pthForma: Path,
}

impl std::ops::Deref for FraForma {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraForma {
    /// Monta a instância de um fraForma recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pthForma: Path { id: handles::resolve(ui, root, "pthForma", "Path", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraForma não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraFormaComponents {
            form: instance.form,
            pthForma: instance.pthForma,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraForma aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraForma chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraFormaComponents> {
        ui.form_components(ui.find_path("fraForma")?)
    }

    /// Cria o fraForma (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraForma")
    }

    /// Cria mais um fraForma dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraForma`, `fraForma2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraFormaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraForma")?;
        let name = ui.free_name_in(parent, "fraForma");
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

    /// Os componentes de uma instância do fraForma (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraFormaComponents> {
        ui.form_components(root)
    }

    /// O fraForma aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraForma, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraForma> {
        ui.form_instance(ui.find_path("fraForma")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraForma> {
        let form = ui.find_path("fraForma")?;
        ui.form_instance_mut(form)
    }

    /// O Path deste form com o nome (`None` se não há um Path com ele).
    pub fn find_path(&self, name: &str) -> Option<Path> {
        match name {
            "pthForma" => Some(self.pthForma),
            _ => None,
        }
    }

    /// O Path que disparou o evento (`None` se o `sender` não é um Path deste form).
    pub fn sender_as_path(&self, ui: &Ui, sender: ComponentId) -> Option<Path> {
        self.find_path(ui.name(sender)?)
    }
}
