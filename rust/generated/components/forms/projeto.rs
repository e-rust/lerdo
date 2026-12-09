
/// O form frmProjeto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmProjeto {
    pub form: Form,
    pub lyCabecalho: Layout,
    pub lblTitulo: Label,
    pub lblTipo: Label,
    pub tcProjeto: TabControl,
    pub tabProjeto: TabItem,
    pub frDados: Frame,
    pub tabTrechos: TabItem,
    pub frTrechos: Frame,
    pub tabGaleria: TabItem,
    pub frGaleria: Frame,
    pub tabTabela: TabItem,
    pub frTabela: Frame,
    pub tabAnotar: TabItem,
    pub frAnotar: Frame,
    pub tabCopias: TabItem,
    pub frCopias: Frame,
    pub tabAvancado: TabItem,
    pub frAvancado: Frame,
    pub tabTreino: TabItem,
    pub frTreino: Frame,
    pub tabTestar: TabItem,
    pub frTestar: Frame,
    pub tabTesteTabela: TabItem,
    pub frTesteTabela: Frame,
    pub tabComparar: TabItem,
    pub frComparar: Frame,
    pub tabCamera: TabItem,
    pub frCamera: Frame,
    pub data: super::projeto::Data,
}

/// Os componentes do frmProjeto sem o estado, para o código fora dos handlers
/// (`FrmProjeto::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmProjetoComponents {
    pub form: Form,
    pub lyCabecalho: Layout,
    pub lblTitulo: Label,
    pub lblTipo: Label,
    pub tcProjeto: TabControl,
    pub tabProjeto: TabItem,
    pub frDados: Frame,
    pub tabTrechos: TabItem,
    pub frTrechos: Frame,
    pub tabGaleria: TabItem,
    pub frGaleria: Frame,
    pub tabTabela: TabItem,
    pub frTabela: Frame,
    pub tabAnotar: TabItem,
    pub frAnotar: Frame,
    pub tabCopias: TabItem,
    pub frCopias: Frame,
    pub tabAvancado: TabItem,
    pub frAvancado: Frame,
    pub tabTreino: TabItem,
    pub frTreino: Frame,
    pub tabTestar: TabItem,
    pub frTestar: Frame,
    pub tabTesteTabela: TabItem,
    pub frTesteTabela: Frame,
    pub tabComparar: TabItem,
    pub frComparar: Frame,
    pub tabCamera: TabItem,
    pub frCamera: Frame,
}

impl std::ops::Deref for FrmProjeto {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmProjeto {
    /// Monta a instância de um frmProjeto recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyCabecalho: Layout { id: handles::resolve(ui, root, "lyCabecalho", "Layout", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblTipo: Label { id: handles::resolve(ui, root, "lblTipo", "Label", &mut problems) },
            tcProjeto: TabControl { id: handles::resolve(ui, root, "tcProjeto", "TabControl", &mut problems) },
            tabProjeto: TabItem { id: handles::resolve(ui, root, "tabProjeto", "TabItem", &mut problems) },
            frDados: Frame { id: handles::resolve(ui, root, "frDados", "Frame", &mut problems) },
            tabTrechos: TabItem { id: handles::resolve(ui, root, "tabTrechos", "TabItem", &mut problems) },
            frTrechos: Frame { id: handles::resolve(ui, root, "frTrechos", "Frame", &mut problems) },
            tabGaleria: TabItem { id: handles::resolve(ui, root, "tabGaleria", "TabItem", &mut problems) },
            frGaleria: Frame { id: handles::resolve(ui, root, "frGaleria", "Frame", &mut problems) },
            tabTabela: TabItem { id: handles::resolve(ui, root, "tabTabela", "TabItem", &mut problems) },
            frTabela: Frame { id: handles::resolve(ui, root, "frTabela", "Frame", &mut problems) },
            tabAnotar: TabItem { id: handles::resolve(ui, root, "tabAnotar", "TabItem", &mut problems) },
            frAnotar: Frame { id: handles::resolve(ui, root, "frAnotar", "Frame", &mut problems) },
            tabCopias: TabItem { id: handles::resolve(ui, root, "tabCopias", "TabItem", &mut problems) },
            frCopias: Frame { id: handles::resolve(ui, root, "frCopias", "Frame", &mut problems) },
            tabAvancado: TabItem { id: handles::resolve(ui, root, "tabAvancado", "TabItem", &mut problems) },
            frAvancado: Frame { id: handles::resolve(ui, root, "frAvancado", "Frame", &mut problems) },
            tabTreino: TabItem { id: handles::resolve(ui, root, "tabTreino", "TabItem", &mut problems) },
            frTreino: Frame { id: handles::resolve(ui, root, "frTreino", "Frame", &mut problems) },
            tabTestar: TabItem { id: handles::resolve(ui, root, "tabTestar", "TabItem", &mut problems) },
            frTestar: Frame { id: handles::resolve(ui, root, "frTestar", "Frame", &mut problems) },
            tabTesteTabela: TabItem { id: handles::resolve(ui, root, "tabTesteTabela", "TabItem", &mut problems) },
            frTesteTabela: Frame { id: handles::resolve(ui, root, "frTesteTabela", "Frame", &mut problems) },
            tabComparar: TabItem { id: handles::resolve(ui, root, "tabComparar", "TabItem", &mut problems) },
            frComparar: Frame { id: handles::resolve(ui, root, "frComparar", "Frame", &mut problems) },
            tabCamera: TabItem { id: handles::resolve(ui, root, "tabCamera", "TabItem", &mut problems) },
            frCamera: Frame { id: handles::resolve(ui, root, "frCamera", "Frame", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmProjeto não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmProjetoComponents {
            form: instance.form,
            lyCabecalho: instance.lyCabecalho,
            lblTitulo: instance.lblTitulo,
            lblTipo: instance.lblTipo,
            tcProjeto: instance.tcProjeto,
            tabProjeto: instance.tabProjeto,
            frDados: instance.frDados,
            tabTrechos: instance.tabTrechos,
            frTrechos: instance.frTrechos,
            tabGaleria: instance.tabGaleria,
            frGaleria: instance.frGaleria,
            tabTabela: instance.tabTabela,
            frTabela: instance.frTabela,
            tabAnotar: instance.tabAnotar,
            frAnotar: instance.frAnotar,
            tabCopias: instance.tabCopias,
            frCopias: instance.frCopias,
            tabAvancado: instance.tabAvancado,
            frAvancado: instance.frAvancado,
            tabTreino: instance.tabTreino,
            frTreino: instance.frTreino,
            tabTestar: instance.tabTestar,
            frTestar: instance.frTestar,
            tabTesteTabela: instance.tabTesteTabela,
            frTesteTabela: instance.frTesteTabela,
            tabComparar: instance.tabComparar,
            frComparar: instance.frComparar,
            tabCamera: instance.tabCamera,
            frCamera: instance.frCamera,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmProjeto aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmProjeto chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmProjetoComponents> {
        ui.form_components(ui.find_path("frmProjeto")?)
    }

    /// Cria o frmProjeto (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmProjeto")
    }

    /// Cria mais um frmProjeto dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmProjeto`, `frmProjeto2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmProjetoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmProjeto")?;
        let name = ui.free_name_in(parent, "frmProjeto");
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

    /// Os componentes de uma instância do frmProjeto (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmProjetoComponents> {
        ui.form_components(root)
    }

    /// O frmProjeto aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmProjeto, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmProjeto> {
        ui.form_instance(ui.find_path("frmProjeto")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmProjeto> {
        let form = ui.find_path("frmProjeto")?;
        ui.form_instance_mut(form)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frDados" => Some(self.frDados),
            "frTrechos" => Some(self.frTrechos),
            "frGaleria" => Some(self.frGaleria),
            "frTabela" => Some(self.frTabela),
            "frAnotar" => Some(self.frAnotar),
            "frCopias" => Some(self.frCopias),
            "frAvancado" => Some(self.frAvancado),
            "frTreino" => Some(self.frTreino),
            "frTestar" => Some(self.frTestar),
            "frTesteTabela" => Some(self.frTesteTabela),
            "frComparar" => Some(self.frComparar),
            "frCamera" => Some(self.frCamera),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblTipo" => Some(self.lblTipo),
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
            "lyCabecalho" => Some(self.lyCabecalho),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tcProjeto" => Some(self.tcProjeto),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabProjeto" => Some(self.tabProjeto),
            "tabTrechos" => Some(self.tabTrechos),
            "tabGaleria" => Some(self.tabGaleria),
            "tabTabela" => Some(self.tabTabela),
            "tabAnotar" => Some(self.tabAnotar),
            "tabCopias" => Some(self.tabCopias),
            "tabAvancado" => Some(self.tabAvancado),
            "tabTreino" => Some(self.tabTreino),
            "tabTestar" => Some(self.tabTestar),
            "tabTesteTabela" => Some(self.tabTesteTabela),
            "tabComparar" => Some(self.tabComparar),
            "tabCamera" => Some(self.tabCamera),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
