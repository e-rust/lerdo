
/// O form fraComparar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraComparar {
    pub form: Form,
    pub lyCompararTopo: Layout,
    pub lblMetricaComp: Label,
    pub cbMetricaComp: ComboBox,
    pub lblComparar: Label,
    pub chtComparar: Chart,
    pub dgTreinos: DataGrid,
    pub cdsTreinos: ClientDataSet,
    pub dsTreinos: DataSource,
    pub data: super::fracomparar::Data,
}

/// Os componentes do fraComparar sem o estado, para o código fora dos handlers
/// (`FraComparar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCompararComponents {
    pub form: Form,
    pub lyCompararTopo: Layout,
    pub lblMetricaComp: Label,
    pub cbMetricaComp: ComboBox,
    pub lblComparar: Label,
    pub chtComparar: Chart,
    pub dgTreinos: DataGrid,
    pub cdsTreinos: ClientDataSet,
    pub dsTreinos: DataSource,
}

impl std::ops::Deref for FraComparar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraComparar {
    /// Monta a instância de um fraComparar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyCompararTopo: Layout { id: handles::resolve(ui, root, "lyCompararTopo", "Layout", &mut problems) },
            lblMetricaComp: Label { id: handles::resolve(ui, root, "lblMetricaComp", "Label", &mut problems) },
            cbMetricaComp: ComboBox { id: handles::resolve(ui, root, "cbMetricaComp", "ComboBox", &mut problems) },
            lblComparar: Label { id: handles::resolve(ui, root, "lblComparar", "Label", &mut problems) },
            chtComparar: Chart { id: handles::resolve(ui, root, "chtComparar", "Chart", &mut problems) },
            dgTreinos: DataGrid { id: handles::resolve(ui, root, "dgTreinos", "DataGrid", &mut problems) },
            cdsTreinos: ClientDataSet { id: handles::resolve(ui, root, "cdsTreinos", "ClientDataSet", &mut problems) },
            dsTreinos: DataSource { id: handles::resolve(ui, root, "dsTreinos", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraComparar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCompararComponents {
            form: instance.form,
            lyCompararTopo: instance.lyCompararTopo,
            lblMetricaComp: instance.lblMetricaComp,
            cbMetricaComp: instance.cbMetricaComp,
            lblComparar: instance.lblComparar,
            chtComparar: instance.chtComparar,
            dgTreinos: instance.dgTreinos,
            cdsTreinos: instance.cdsTreinos,
            dsTreinos: instance.dsTreinos,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraComparar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraComparar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCompararComponents> {
        ui.form_components(ui.find_path("fraComparar")?)
    }

    /// Cria o fraComparar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraComparar")
    }

    /// Cria mais um fraComparar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraComparar`, `fraComparar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCompararComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraComparar")?;
        let name = ui.free_name_in(parent, "fraComparar");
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

    /// Os componentes de uma instância do fraComparar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCompararComponents> {
        ui.form_components(root)
    }

    /// O fraComparar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraComparar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraComparar> {
        ui.form_instance(ui.find_path("fraComparar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraComparar> {
        let form = ui.find_path("fraComparar")?;
        ui.form_instance_mut(form)
    }

    /// O Chart deste form com o nome (`None` se não há um Chart com ele).
    pub fn find_chart(&self, name: &str) -> Option<Chart> {
        match name {
            "chtComparar" => Some(self.chtComparar),
            _ => None,
        }
    }

    /// O Chart que disparou o evento (`None` se o `sender` não é um Chart deste form).
    pub fn sender_as_chart(&self, ui: &Ui, sender: ComponentId) -> Option<Chart> {
        self.find_chart(ui.name(sender)?)
    }

    /// O ClientDataSet deste form com o nome (`None` se não há um ClientDataSet com ele).
    pub fn find_client_data_set(&self, name: &str) -> Option<ClientDataSet> {
        match name {
            "cdsTreinos" => Some(self.cdsTreinos),
            _ => None,
        }
    }

    /// O ClientDataSet que disparou o evento (`None` se o `sender` não é um ClientDataSet deste form).
    pub fn sender_as_client_data_set(&self, ui: &Ui, sender: ComponentId) -> Option<ClientDataSet> {
        self.find_client_data_set(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbMetricaComp" => Some(self.cbMetricaComp),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O DataGrid deste form com o nome (`None` se não há um DataGrid com ele).
    pub fn find_data_grid(&self, name: &str) -> Option<DataGrid> {
        match name {
            "dgTreinos" => Some(self.dgTreinos),
            _ => None,
        }
    }

    /// O DataGrid que disparou o evento (`None` se o `sender` não é um DataGrid deste form).
    pub fn sender_as_data_grid(&self, ui: &Ui, sender: ComponentId) -> Option<DataGrid> {
        self.find_data_grid(ui.name(sender)?)
    }

    /// O DataSource deste form com o nome (`None` se não há um DataSource com ele).
    pub fn find_data_source(&self, name: &str) -> Option<DataSource> {
        match name {
            "dsTreinos" => Some(self.dsTreinos),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblMetricaComp" => Some(self.lblMetricaComp),
            "lblComparar" => Some(self.lblComparar),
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
            "lyCompararTopo" => Some(self.lyCompararTopo),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
