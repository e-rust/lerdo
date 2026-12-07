
/// O form fraAnotar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraAnotar {
    pub form: Form,
    pub lyAnotarTopo: Layout,
    pub btnAnterior: Button,
    pub btnProxima: Button,
    pub btnProximaNaoAnotada: Button,
    pub btnSemObjetos: Button,
    pub lblPosicao: Label,
    pub btnSugerir: Button,
    pub btnDuvidosas: Button,
    pub btnAssistida: Button,
    pub btnDesfazer: Button,
    pub btnRefazer: Button,
    pub pnlAnotarLado: Panel,
    pub lblClassesTitulo: Label,
    pub lblClassesDica: Label,
    pub lbClasses: ListBox,
    pub lyNovaClasse: Layout,
    pub btnAdicionarClasse: Button,
    pub edtClasse: Edit,
    pub btnRenomearClasse: Button,
    pub lblPergunta: Label,
    pub lyPergunta: Layout,
    pub edtPergunta: Edit,
    pub btnMedir: Button,
    pub lyPontos: Layout,
    pub lblPontosTitulo: Label,
    pub lbPontos: ListBox,
    pub lyNovoPonto: Layout,
    pub btnRenomearPonto: Button,
    pub btnAdicionarPonto: Button,
    pub edtPonto: Edit,
    pub lyEsqueleto: Layout,
    pub btnEsqueleto: Button,
    pub edtEsqueleto: Edit,
    pub lblCaixasTitulo: Label,
    pub lbCaixas: ListBox,
    pub btnApagarCaixa: Button,
    pub lblAtalhos: Label,
    pub lyEsquerda: Layout,
    pub lySugestoes: Layout,
    pub btnAceitarSugestoes: Button,
    pub btnDescartarSugestoes: Button,
    pub lblSugestoes: Label,
    pub lblDicaAnotar: Label,
    pub lyArea: Layout,
    pub lyFolha: Layout,
    pub imgFoto: Image,
    pub data: super::fraanotar::Data,
}

/// Os componentes do fraAnotar sem o estado, para o código fora dos handlers
/// (`FraAnotar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraAnotarComponents {
    pub form: Form,
    pub lyAnotarTopo: Layout,
    pub btnAnterior: Button,
    pub btnProxima: Button,
    pub btnProximaNaoAnotada: Button,
    pub btnSemObjetos: Button,
    pub lblPosicao: Label,
    pub btnSugerir: Button,
    pub btnDuvidosas: Button,
    pub btnAssistida: Button,
    pub btnDesfazer: Button,
    pub btnRefazer: Button,
    pub pnlAnotarLado: Panel,
    pub lblClassesTitulo: Label,
    pub lblClassesDica: Label,
    pub lbClasses: ListBox,
    pub lyNovaClasse: Layout,
    pub btnAdicionarClasse: Button,
    pub edtClasse: Edit,
    pub btnRenomearClasse: Button,
    pub lblPergunta: Label,
    pub lyPergunta: Layout,
    pub edtPergunta: Edit,
    pub btnMedir: Button,
    pub lyPontos: Layout,
    pub lblPontosTitulo: Label,
    pub lbPontos: ListBox,
    pub lyNovoPonto: Layout,
    pub btnRenomearPonto: Button,
    pub btnAdicionarPonto: Button,
    pub edtPonto: Edit,
    pub lyEsqueleto: Layout,
    pub btnEsqueleto: Button,
    pub edtEsqueleto: Edit,
    pub lblCaixasTitulo: Label,
    pub lbCaixas: ListBox,
    pub btnApagarCaixa: Button,
    pub lblAtalhos: Label,
    pub lyEsquerda: Layout,
    pub lySugestoes: Layout,
    pub btnAceitarSugestoes: Button,
    pub btnDescartarSugestoes: Button,
    pub lblSugestoes: Label,
    pub lblDicaAnotar: Label,
    pub lyArea: Layout,
    pub lyFolha: Layout,
    pub imgFoto: Image,
}

impl std::ops::Deref for FraAnotar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraAnotar {
    /// Monta a instância de um fraAnotar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyAnotarTopo: Layout { id: handles::resolve(ui, root, "lyAnotarTopo", "Layout", &mut problems) },
            btnAnterior: Button { id: handles::resolve(ui, root, "btnAnterior", "Button", &mut problems) },
            btnProxima: Button { id: handles::resolve(ui, root, "btnProxima", "Button", &mut problems) },
            btnProximaNaoAnotada: Button { id: handles::resolve(ui, root, "btnProximaNaoAnotada", "Button", &mut problems) },
            btnSemObjetos: Button { id: handles::resolve(ui, root, "btnSemObjetos", "Button", &mut problems) },
            lblPosicao: Label { id: handles::resolve(ui, root, "lblPosicao", "Label", &mut problems) },
            btnSugerir: Button { id: handles::resolve(ui, root, "btnSugerir", "Button", &mut problems) },
            btnDuvidosas: Button { id: handles::resolve(ui, root, "btnDuvidosas", "Button", &mut problems) },
            btnAssistida: Button { id: handles::resolve(ui, root, "btnAssistida", "Button", &mut problems) },
            btnDesfazer: Button { id: handles::resolve(ui, root, "btnDesfazer", "Button", &mut problems) },
            btnRefazer: Button { id: handles::resolve(ui, root, "btnRefazer", "Button", &mut problems) },
            pnlAnotarLado: Panel { id: handles::resolve(ui, root, "pnlAnotarLado", "Panel", &mut problems) },
            lblClassesTitulo: Label { id: handles::resolve(ui, root, "lblClassesTitulo", "Label", &mut problems) },
            lblClassesDica: Label { id: handles::resolve(ui, root, "lblClassesDica", "Label", &mut problems) },
            lbClasses: ListBox { id: handles::resolve(ui, root, "lbClasses", "ListBox", &mut problems) },
            lyNovaClasse: Layout { id: handles::resolve(ui, root, "lyNovaClasse", "Layout", &mut problems) },
            btnAdicionarClasse: Button { id: handles::resolve(ui, root, "btnAdicionarClasse", "Button", &mut problems) },
            edtClasse: Edit { id: handles::resolve(ui, root, "edtClasse", "Edit", &mut problems) },
            btnRenomearClasse: Button { id: handles::resolve(ui, root, "btnRenomearClasse", "Button", &mut problems) },
            lblPergunta: Label { id: handles::resolve(ui, root, "lblPergunta", "Label", &mut problems) },
            lyPergunta: Layout { id: handles::resolve(ui, root, "lyPergunta", "Layout", &mut problems) },
            edtPergunta: Edit { id: handles::resolve(ui, root, "edtPergunta", "Edit", &mut problems) },
            btnMedir: Button { id: handles::resolve(ui, root, "btnMedir", "Button", &mut problems) },
            lyPontos: Layout { id: handles::resolve(ui, root, "lyPontos", "Layout", &mut problems) },
            lblPontosTitulo: Label { id: handles::resolve(ui, root, "lblPontosTitulo", "Label", &mut problems) },
            lbPontos: ListBox { id: handles::resolve(ui, root, "lbPontos", "ListBox", &mut problems) },
            lyNovoPonto: Layout { id: handles::resolve(ui, root, "lyNovoPonto", "Layout", &mut problems) },
            btnRenomearPonto: Button { id: handles::resolve(ui, root, "btnRenomearPonto", "Button", &mut problems) },
            btnAdicionarPonto: Button { id: handles::resolve(ui, root, "btnAdicionarPonto", "Button", &mut problems) },
            edtPonto: Edit { id: handles::resolve(ui, root, "edtPonto", "Edit", &mut problems) },
            lyEsqueleto: Layout { id: handles::resolve(ui, root, "lyEsqueleto", "Layout", &mut problems) },
            btnEsqueleto: Button { id: handles::resolve(ui, root, "btnEsqueleto", "Button", &mut problems) },
            edtEsqueleto: Edit { id: handles::resolve(ui, root, "edtEsqueleto", "Edit", &mut problems) },
            lblCaixasTitulo: Label { id: handles::resolve(ui, root, "lblCaixasTitulo", "Label", &mut problems) },
            lbCaixas: ListBox { id: handles::resolve(ui, root, "lbCaixas", "ListBox", &mut problems) },
            btnApagarCaixa: Button { id: handles::resolve(ui, root, "btnApagarCaixa", "Button", &mut problems) },
            lblAtalhos: Label { id: handles::resolve(ui, root, "lblAtalhos", "Label", &mut problems) },
            lyEsquerda: Layout { id: handles::resolve(ui, root, "lyEsquerda", "Layout", &mut problems) },
            lySugestoes: Layout { id: handles::resolve(ui, root, "lySugestoes", "Layout", &mut problems) },
            btnAceitarSugestoes: Button { id: handles::resolve(ui, root, "btnAceitarSugestoes", "Button", &mut problems) },
            btnDescartarSugestoes: Button { id: handles::resolve(ui, root, "btnDescartarSugestoes", "Button", &mut problems) },
            lblSugestoes: Label { id: handles::resolve(ui, root, "lblSugestoes", "Label", &mut problems) },
            lblDicaAnotar: Label { id: handles::resolve(ui, root, "lblDicaAnotar", "Label", &mut problems) },
            lyArea: Layout { id: handles::resolve(ui, root, "lyArea", "Layout", &mut problems) },
            lyFolha: Layout { id: handles::resolve(ui, root, "lyFolha", "Layout", &mut problems) },
            imgFoto: Image { id: handles::resolve(ui, root, "imgFoto", "Image", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraAnotar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraAnotarComponents {
            form: instance.form,
            lyAnotarTopo: instance.lyAnotarTopo,
            btnAnterior: instance.btnAnterior,
            btnProxima: instance.btnProxima,
            btnProximaNaoAnotada: instance.btnProximaNaoAnotada,
            btnSemObjetos: instance.btnSemObjetos,
            lblPosicao: instance.lblPosicao,
            btnSugerir: instance.btnSugerir,
            btnDuvidosas: instance.btnDuvidosas,
            btnAssistida: instance.btnAssistida,
            btnDesfazer: instance.btnDesfazer,
            btnRefazer: instance.btnRefazer,
            pnlAnotarLado: instance.pnlAnotarLado,
            lblClassesTitulo: instance.lblClassesTitulo,
            lblClassesDica: instance.lblClassesDica,
            lbClasses: instance.lbClasses,
            lyNovaClasse: instance.lyNovaClasse,
            btnAdicionarClasse: instance.btnAdicionarClasse,
            edtClasse: instance.edtClasse,
            btnRenomearClasse: instance.btnRenomearClasse,
            lblPergunta: instance.lblPergunta,
            lyPergunta: instance.lyPergunta,
            edtPergunta: instance.edtPergunta,
            btnMedir: instance.btnMedir,
            lyPontos: instance.lyPontos,
            lblPontosTitulo: instance.lblPontosTitulo,
            lbPontos: instance.lbPontos,
            lyNovoPonto: instance.lyNovoPonto,
            btnRenomearPonto: instance.btnRenomearPonto,
            btnAdicionarPonto: instance.btnAdicionarPonto,
            edtPonto: instance.edtPonto,
            lyEsqueleto: instance.lyEsqueleto,
            btnEsqueleto: instance.btnEsqueleto,
            edtEsqueleto: instance.edtEsqueleto,
            lblCaixasTitulo: instance.lblCaixasTitulo,
            lbCaixas: instance.lbCaixas,
            btnApagarCaixa: instance.btnApagarCaixa,
            lblAtalhos: instance.lblAtalhos,
            lyEsquerda: instance.lyEsquerda,
            lySugestoes: instance.lySugestoes,
            btnAceitarSugestoes: instance.btnAceitarSugestoes,
            btnDescartarSugestoes: instance.btnDescartarSugestoes,
            lblSugestoes: instance.lblSugestoes,
            lblDicaAnotar: instance.lblDicaAnotar,
            lyArea: instance.lyArea,
            lyFolha: instance.lyFolha,
            imgFoto: instance.imgFoto,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraAnotar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraAnotar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraAnotarComponents> {
        ui.form_components(ui.find_path("fraAnotar")?)
    }

    /// Cria o fraAnotar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraAnotar")
    }

    /// Cria mais um fraAnotar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraAnotar`, `fraAnotar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraAnotarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraAnotar")?;
        let name = ui.free_name_in(parent, "fraAnotar");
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

    /// Os componentes de uma instância do fraAnotar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraAnotarComponents> {
        ui.form_components(root)
    }

    /// O fraAnotar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraAnotar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraAnotar> {
        ui.form_instance(ui.find_path("fraAnotar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraAnotar> {
        let form = ui.find_path("fraAnotar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAnterior" => Some(self.btnAnterior),
            "btnProxima" => Some(self.btnProxima),
            "btnProximaNaoAnotada" => Some(self.btnProximaNaoAnotada),
            "btnSemObjetos" => Some(self.btnSemObjetos),
            "btnSugerir" => Some(self.btnSugerir),
            "btnDuvidosas" => Some(self.btnDuvidosas),
            "btnAssistida" => Some(self.btnAssistida),
            "btnDesfazer" => Some(self.btnDesfazer),
            "btnRefazer" => Some(self.btnRefazer),
            "btnAdicionarClasse" => Some(self.btnAdicionarClasse),
            "btnRenomearClasse" => Some(self.btnRenomearClasse),
            "btnMedir" => Some(self.btnMedir),
            "btnRenomearPonto" => Some(self.btnRenomearPonto),
            "btnAdicionarPonto" => Some(self.btnAdicionarPonto),
            "btnEsqueleto" => Some(self.btnEsqueleto),
            "btnApagarCaixa" => Some(self.btnApagarCaixa),
            "btnAceitarSugestoes" => Some(self.btnAceitarSugestoes),
            "btnDescartarSugestoes" => Some(self.btnDescartarSugestoes),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtClasse" => Some(self.edtClasse),
            "edtPergunta" => Some(self.edtPergunta),
            "edtPonto" => Some(self.edtPonto),
            "edtEsqueleto" => Some(self.edtEsqueleto),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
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
            "lblPosicao" => Some(self.lblPosicao),
            "lblClassesTitulo" => Some(self.lblClassesTitulo),
            "lblClassesDica" => Some(self.lblClassesDica),
            "lblPergunta" => Some(self.lblPergunta),
            "lblPontosTitulo" => Some(self.lblPontosTitulo),
            "lblCaixasTitulo" => Some(self.lblCaixasTitulo),
            "lblAtalhos" => Some(self.lblAtalhos),
            "lblSugestoes" => Some(self.lblSugestoes),
            "lblDicaAnotar" => Some(self.lblDicaAnotar),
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
            "lyAnotarTopo" => Some(self.lyAnotarTopo),
            "lyNovaClasse" => Some(self.lyNovaClasse),
            "lyPergunta" => Some(self.lyPergunta),
            "lyPontos" => Some(self.lyPontos),
            "lyNovoPonto" => Some(self.lyNovoPonto),
            "lyEsqueleto" => Some(self.lyEsqueleto),
            "lyEsquerda" => Some(self.lyEsquerda),
            "lySugestoes" => Some(self.lySugestoes),
            "lyArea" => Some(self.lyArea),
            "lyFolha" => Some(self.lyFolha),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lbClasses" => Some(self.lbClasses),
            "lbPontos" => Some(self.lbPontos),
            "lbCaixas" => Some(self.lbCaixas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlAnotarLado" => Some(self.pnlAnotarLado),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
