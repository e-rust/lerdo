
/// O form fraTesteTabela: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraTesteTabela {
    pub form: Form,
    pub lyTesteTopo: Layout,
    pub btnTesteValidacao: Button,
    pub btnTesteArquivo: Button,
    pub btnTesteSalvar: Button,
    pub lblTesteResumo: Label,
    pub lyCorte: Layout,
    pub lblCorte: Label,
    pub edtCorte: Edit,
    pub btnCorteAplicar: Button,
    pub btnCorteMelhor: Button,
    pub lblCorteDica: Label,
    pub lySerieTeste: Layout,
    pub lySerieEscolha: Layout,
    pub lblSerieTeste: Label,
    pub cbSerieTeste: ComboBox,
    pub lblSerieMetricas: Label,
    pub chtSerie: Chart,
    pub pnlPadroes: Panel,
    pub lblPadroes: Label,
    pub chtImportancia: Chart,
    pub splPadroes: Splitter,
    pub chtPrevisto: Chart,
    pub memMatriz: Memo,
    pub splTeste: Splitter,
    pub dgTeste: DataGrid,
    pub dlgTesteTabela: OpenDialog,
    pub dlgSalvarPrevisoes: SaveDialog,
    pub cdsTeste: ClientDataSet,
    pub dsTeste: DataSource,
    pub data: super::fratestetabela::Data,
}

/// Os componentes do fraTesteTabela sem o estado, para o código fora dos handlers
/// (`FraTesteTabela::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraTesteTabelaComponents {
    pub form: Form,
    pub lyTesteTopo: Layout,
    pub btnTesteValidacao: Button,
    pub btnTesteArquivo: Button,
    pub btnTesteSalvar: Button,
    pub lblTesteResumo: Label,
    pub lyCorte: Layout,
    pub lblCorte: Label,
    pub edtCorte: Edit,
    pub btnCorteAplicar: Button,
    pub btnCorteMelhor: Button,
    pub lblCorteDica: Label,
    pub lySerieTeste: Layout,
    pub lySerieEscolha: Layout,
    pub lblSerieTeste: Label,
    pub cbSerieTeste: ComboBox,
    pub lblSerieMetricas: Label,
    pub chtSerie: Chart,
    pub pnlPadroes: Panel,
    pub lblPadroes: Label,
    pub chtImportancia: Chart,
    pub splPadroes: Splitter,
    pub chtPrevisto: Chart,
    pub memMatriz: Memo,
    pub splTeste: Splitter,
    pub dgTeste: DataGrid,
    pub dlgTesteTabela: OpenDialog,
    pub dlgSalvarPrevisoes: SaveDialog,
    pub cdsTeste: ClientDataSet,
    pub dsTeste: DataSource,
}

impl std::ops::Deref for FraTesteTabela {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraTesteTabela {
    /// Monta a instância de um fraTesteTabela recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyTesteTopo: Layout { id: handles::resolve(ui, root, "lyTesteTopo", "Layout", &mut problems) },
            btnTesteValidacao: Button { id: handles::resolve(ui, root, "btnTesteValidacao", "Button", &mut problems) },
            btnTesteArquivo: Button { id: handles::resolve(ui, root, "btnTesteArquivo", "Button", &mut problems) },
            btnTesteSalvar: Button { id: handles::resolve(ui, root, "btnTesteSalvar", "Button", &mut problems) },
            lblTesteResumo: Label { id: handles::resolve(ui, root, "lblTesteResumo", "Label", &mut problems) },
            lyCorte: Layout { id: handles::resolve(ui, root, "lyCorte", "Layout", &mut problems) },
            lblCorte: Label { id: handles::resolve(ui, root, "lblCorte", "Label", &mut problems) },
            edtCorte: Edit { id: handles::resolve(ui, root, "edtCorte", "Edit", &mut problems) },
            btnCorteAplicar: Button { id: handles::resolve(ui, root, "btnCorteAplicar", "Button", &mut problems) },
            btnCorteMelhor: Button { id: handles::resolve(ui, root, "btnCorteMelhor", "Button", &mut problems) },
            lblCorteDica: Label { id: handles::resolve(ui, root, "lblCorteDica", "Label", &mut problems) },
            lySerieTeste: Layout { id: handles::resolve(ui, root, "lySerieTeste", "Layout", &mut problems) },
            lySerieEscolha: Layout { id: handles::resolve(ui, root, "lySerieEscolha", "Layout", &mut problems) },
            lblSerieTeste: Label { id: handles::resolve(ui, root, "lblSerieTeste", "Label", &mut problems) },
            cbSerieTeste: ComboBox { id: handles::resolve(ui, root, "cbSerieTeste", "ComboBox", &mut problems) },
            lblSerieMetricas: Label { id: handles::resolve(ui, root, "lblSerieMetricas", "Label", &mut problems) },
            chtSerie: Chart { id: handles::resolve(ui, root, "chtSerie", "Chart", &mut problems) },
            pnlPadroes: Panel { id: handles::resolve(ui, root, "pnlPadroes", "Panel", &mut problems) },
            lblPadroes: Label { id: handles::resolve(ui, root, "lblPadroes", "Label", &mut problems) },
            chtImportancia: Chart { id: handles::resolve(ui, root, "chtImportancia", "Chart", &mut problems) },
            splPadroes: Splitter { id: handles::resolve(ui, root, "splPadroes", "Splitter", &mut problems) },
            chtPrevisto: Chart { id: handles::resolve(ui, root, "chtPrevisto", "Chart", &mut problems) },
            memMatriz: Memo { id: handles::resolve(ui, root, "memMatriz", "Memo", &mut problems) },
            splTeste: Splitter { id: handles::resolve(ui, root, "splTeste", "Splitter", &mut problems) },
            dgTeste: DataGrid { id: handles::resolve(ui, root, "dgTeste", "DataGrid", &mut problems) },
            dlgTesteTabela: OpenDialog { id: handles::resolve(ui, root, "dlgTesteTabela", "OpenDialog", &mut problems) },
            dlgSalvarPrevisoes: SaveDialog { id: handles::resolve(ui, root, "dlgSalvarPrevisoes", "SaveDialog", &mut problems) },
            cdsTeste: ClientDataSet { id: handles::resolve(ui, root, "cdsTeste", "ClientDataSet", &mut problems) },
            dsTeste: DataSource { id: handles::resolve(ui, root, "dsTeste", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraTesteTabela não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraTesteTabelaComponents {
            form: instance.form,
            lyTesteTopo: instance.lyTesteTopo,
            btnTesteValidacao: instance.btnTesteValidacao,
            btnTesteArquivo: instance.btnTesteArquivo,
            btnTesteSalvar: instance.btnTesteSalvar,
            lblTesteResumo: instance.lblTesteResumo,
            lyCorte: instance.lyCorte,
            lblCorte: instance.lblCorte,
            edtCorte: instance.edtCorte,
            btnCorteAplicar: instance.btnCorteAplicar,
            btnCorteMelhor: instance.btnCorteMelhor,
            lblCorteDica: instance.lblCorteDica,
            lySerieTeste: instance.lySerieTeste,
            lySerieEscolha: instance.lySerieEscolha,
            lblSerieTeste: instance.lblSerieTeste,
            cbSerieTeste: instance.cbSerieTeste,
            lblSerieMetricas: instance.lblSerieMetricas,
            chtSerie: instance.chtSerie,
            pnlPadroes: instance.pnlPadroes,
            lblPadroes: instance.lblPadroes,
            chtImportancia: instance.chtImportancia,
            splPadroes: instance.splPadroes,
            chtPrevisto: instance.chtPrevisto,
            memMatriz: instance.memMatriz,
            splTeste: instance.splTeste,
            dgTeste: instance.dgTeste,
            dlgTesteTabela: instance.dlgTesteTabela,
            dlgSalvarPrevisoes: instance.dlgSalvarPrevisoes,
            cdsTeste: instance.cdsTeste,
            dsTeste: instance.dsTeste,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraTesteTabela aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraTesteTabela chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraTesteTabelaComponents> {
        ui.form_components(ui.find_path("fraTesteTabela")?)
    }

    /// Cria o fraTesteTabela (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraTesteTabela")
    }

    /// Cria mais um fraTesteTabela dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraTesteTabela`, `fraTesteTabela2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraTesteTabelaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraTesteTabela")?;
        let name = ui.free_name_in(parent, "fraTesteTabela");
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

    /// Os componentes de uma instância do fraTesteTabela (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraTesteTabelaComponents> {
        ui.form_components(root)
    }

    /// O fraTesteTabela aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraTesteTabela, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraTesteTabela> {
        ui.form_instance(ui.find_path("fraTesteTabela")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraTesteTabela> {
        let form = ui.find_path("fraTesteTabela")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTesteValidacao" => Some(self.btnTesteValidacao),
            "btnTesteArquivo" => Some(self.btnTesteArquivo),
            "btnTesteSalvar" => Some(self.btnTesteSalvar),
            "btnCorteAplicar" => Some(self.btnCorteAplicar),
            "btnCorteMelhor" => Some(self.btnCorteMelhor),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Chart deste form com o nome (`None` se não há um Chart com ele).
    pub fn find_chart(&self, name: &str) -> Option<Chart> {
        match name {
            "chtSerie" => Some(self.chtSerie),
            "chtImportancia" => Some(self.chtImportancia),
            "chtPrevisto" => Some(self.chtPrevisto),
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
            "cdsTeste" => Some(self.cdsTeste),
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
            "cbSerieTeste" => Some(self.cbSerieTeste),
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
            "dgTeste" => Some(self.dgTeste),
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
            "dsTeste" => Some(self.dsTeste),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtCorte" => Some(self.edtCorte),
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
            "lblTesteResumo" => Some(self.lblTesteResumo),
            "lblCorte" => Some(self.lblCorte),
            "lblCorteDica" => Some(self.lblCorteDica),
            "lblSerieTeste" => Some(self.lblSerieTeste),
            "lblSerieMetricas" => Some(self.lblSerieMetricas),
            "lblPadroes" => Some(self.lblPadroes),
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
            "lyTesteTopo" => Some(self.lyTesteTopo),
            "lyCorte" => Some(self.lyCorte),
            "lySerieTeste" => Some(self.lySerieTeste),
            "lySerieEscolha" => Some(self.lySerieEscolha),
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
            "memMatriz" => Some(self.memMatriz),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgTesteTabela" => Some(self.dlgTesteTabela),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlPadroes" => Some(self.pnlPadroes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O SaveDialog deste form com o nome (`None` se não há um SaveDialog com ele).
    pub fn find_save_dialog(&self, name: &str) -> Option<SaveDialog> {
        match name {
            "dlgSalvarPrevisoes" => Some(self.dlgSalvarPrevisoes),
            _ => None,
        }
    }

    /// O SaveDialog que disparou o evento (`None` se o `sender` não é um SaveDialog deste form).
    pub fn sender_as_save_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<SaveDialog> {
        self.find_save_dialog(ui.name(sender)?)
    }

    /// O Splitter deste form com o nome (`None` se não há um Splitter com ele).
    pub fn find_splitter(&self, name: &str) -> Option<Splitter> {
        match name {
            "splPadroes" => Some(self.splPadroes),
            "splTeste" => Some(self.splTeste),
            _ => None,
        }
    }

    /// O Splitter que disparou o evento (`None` se o `sender` não é um Splitter deste form).
    pub fn sender_as_splitter(&self, ui: &Ui, sender: ComponentId) -> Option<Splitter> {
        self.find_splitter(ui.name(sender)?)
    }
}
