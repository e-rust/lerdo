
/// O form fraDados: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraDados {
    pub form: Form,
    pub lyProjetoBotoes: Layout,
    pub btnSalvarProjeto: Button,
    pub btnDesfazerProjeto: Button,
    pub btnVerificar: Button,
    pub btnExcluir: Button,
    pub sbProjeto: ScrollBox,
    pub pnlProjeto: Panel,
    pub lblNomeProj: Label,
    pub edtNome: Edit,
    pub lblTipoProj: Label,
    pub lyBaseProj: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBaseLinha: Layout,
    pub btnAbrirBase: Button,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub rgFormato: RadioGroup,
    pub lyImagensProj: Layout,
    pub lblImagens: Label,
    pub lyImagensLinha: Layout,
    pub btnAbrirImagens: Button,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lyAnotacoesProj: Layout,
    pub lblAnotacoes: Label,
    pub lyAnotacoesLinha: Layout,
    pub btnAbrirAnotacoes: Button,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lyClassesProj: Layout,
    pub lblClasses: Label,
    pub lyClassesLinha: Layout,
    pub btnAbrirClasses: Button,
    pub btnClasses: Button,
    pub edtClasses: Edit,
    pub chkSoAnotadas: CheckBox,
    pub lyOnnxProj: Layout,
    pub lblOnnxDestino: Label,
    pub lyOnnxLinha: Layout,
    pub btnAbrirOnnxDir: Button,
    pub btnOnnxDir: Button,
    pub edtOnnxDir: Edit,
    pub lblOnnxArquivo: Label,
    pub lblDadosProj: Label,
    pub dlgPastaProj: OpenDialog,
    pub dlgArquivoProj: OpenDialog,
    pub data: super::fradados::Data,
}

/// Os componentes do fraDados sem o estado, para o código fora dos handlers
/// (`FraDados::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraDadosComponents {
    pub form: Form,
    pub lyProjetoBotoes: Layout,
    pub btnSalvarProjeto: Button,
    pub btnDesfazerProjeto: Button,
    pub btnVerificar: Button,
    pub btnExcluir: Button,
    pub sbProjeto: ScrollBox,
    pub pnlProjeto: Panel,
    pub lblNomeProj: Label,
    pub edtNome: Edit,
    pub lblTipoProj: Label,
    pub lyBaseProj: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBaseLinha: Layout,
    pub btnAbrirBase: Button,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub rgFormato: RadioGroup,
    pub lyImagensProj: Layout,
    pub lblImagens: Label,
    pub lyImagensLinha: Layout,
    pub btnAbrirImagens: Button,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lyAnotacoesProj: Layout,
    pub lblAnotacoes: Label,
    pub lyAnotacoesLinha: Layout,
    pub btnAbrirAnotacoes: Button,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lyClassesProj: Layout,
    pub lblClasses: Label,
    pub lyClassesLinha: Layout,
    pub btnAbrirClasses: Button,
    pub btnClasses: Button,
    pub edtClasses: Edit,
    pub chkSoAnotadas: CheckBox,
    pub lyOnnxProj: Layout,
    pub lblOnnxDestino: Label,
    pub lyOnnxLinha: Layout,
    pub btnAbrirOnnxDir: Button,
    pub btnOnnxDir: Button,
    pub edtOnnxDir: Edit,
    pub lblOnnxArquivo: Label,
    pub lblDadosProj: Label,
    pub dlgPastaProj: OpenDialog,
    pub dlgArquivoProj: OpenDialog,
}

impl std::ops::Deref for FraDados {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraDados {
    /// Monta a instância de um fraDados recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyProjetoBotoes: Layout { id: handles::resolve(ui, root, "lyProjetoBotoes", "Layout", &mut problems) },
            btnSalvarProjeto: Button { id: handles::resolve(ui, root, "btnSalvarProjeto", "Button", &mut problems) },
            btnDesfazerProjeto: Button { id: handles::resolve(ui, root, "btnDesfazerProjeto", "Button", &mut problems) },
            btnVerificar: Button { id: handles::resolve(ui, root, "btnVerificar", "Button", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            sbProjeto: ScrollBox { id: handles::resolve(ui, root, "sbProjeto", "ScrollBox", &mut problems) },
            pnlProjeto: Panel { id: handles::resolve(ui, root, "pnlProjeto", "Panel", &mut problems) },
            lblNomeProj: Label { id: handles::resolve(ui, root, "lblNomeProj", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblTipoProj: Label { id: handles::resolve(ui, root, "lblTipoProj", "Label", &mut problems) },
            lyBaseProj: Layout { id: handles::resolve(ui, root, "lyBaseProj", "Layout", &mut problems) },
            lblPastaBase: Label { id: handles::resolve(ui, root, "lblPastaBase", "Label", &mut problems) },
            lyPastaBaseLinha: Layout { id: handles::resolve(ui, root, "lyPastaBaseLinha", "Layout", &mut problems) },
            btnAbrirBase: Button { id: handles::resolve(ui, root, "btnAbrirBase", "Button", &mut problems) },
            btnPastaBase: Button { id: handles::resolve(ui, root, "btnPastaBase", "Button", &mut problems) },
            edtPastaBase: Edit { id: handles::resolve(ui, root, "edtPastaBase", "Edit", &mut problems) },
            rgFormato: RadioGroup { id: handles::resolve(ui, root, "rgFormato", "RadioGroup", &mut problems) },
            lyImagensProj: Layout { id: handles::resolve(ui, root, "lyImagensProj", "Layout", &mut problems) },
            lblImagens: Label { id: handles::resolve(ui, root, "lblImagens", "Label", &mut problems) },
            lyImagensLinha: Layout { id: handles::resolve(ui, root, "lyImagensLinha", "Layout", &mut problems) },
            btnAbrirImagens: Button { id: handles::resolve(ui, root, "btnAbrirImagens", "Button", &mut problems) },
            btnImagens: Button { id: handles::resolve(ui, root, "btnImagens", "Button", &mut problems) },
            edtImagens: Edit { id: handles::resolve(ui, root, "edtImagens", "Edit", &mut problems) },
            lyAnotacoesProj: Layout { id: handles::resolve(ui, root, "lyAnotacoesProj", "Layout", &mut problems) },
            lblAnotacoes: Label { id: handles::resolve(ui, root, "lblAnotacoes", "Label", &mut problems) },
            lyAnotacoesLinha: Layout { id: handles::resolve(ui, root, "lyAnotacoesLinha", "Layout", &mut problems) },
            btnAbrirAnotacoes: Button { id: handles::resolve(ui, root, "btnAbrirAnotacoes", "Button", &mut problems) },
            btnAnotacoes: Button { id: handles::resolve(ui, root, "btnAnotacoes", "Button", &mut problems) },
            edtAnotacoes: Edit { id: handles::resolve(ui, root, "edtAnotacoes", "Edit", &mut problems) },
            lyClassesProj: Layout { id: handles::resolve(ui, root, "lyClassesProj", "Layout", &mut problems) },
            lblClasses: Label { id: handles::resolve(ui, root, "lblClasses", "Label", &mut problems) },
            lyClassesLinha: Layout { id: handles::resolve(ui, root, "lyClassesLinha", "Layout", &mut problems) },
            btnAbrirClasses: Button { id: handles::resolve(ui, root, "btnAbrirClasses", "Button", &mut problems) },
            btnClasses: Button { id: handles::resolve(ui, root, "btnClasses", "Button", &mut problems) },
            edtClasses: Edit { id: handles::resolve(ui, root, "edtClasses", "Edit", &mut problems) },
            chkSoAnotadas: CheckBox { id: handles::resolve(ui, root, "chkSoAnotadas", "CheckBox", &mut problems) },
            lyOnnxProj: Layout { id: handles::resolve(ui, root, "lyOnnxProj", "Layout", &mut problems) },
            lblOnnxDestino: Label { id: handles::resolve(ui, root, "lblOnnxDestino", "Label", &mut problems) },
            lyOnnxLinha: Layout { id: handles::resolve(ui, root, "lyOnnxLinha", "Layout", &mut problems) },
            btnAbrirOnnxDir: Button { id: handles::resolve(ui, root, "btnAbrirOnnxDir", "Button", &mut problems) },
            btnOnnxDir: Button { id: handles::resolve(ui, root, "btnOnnxDir", "Button", &mut problems) },
            edtOnnxDir: Edit { id: handles::resolve(ui, root, "edtOnnxDir", "Edit", &mut problems) },
            lblOnnxArquivo: Label { id: handles::resolve(ui, root, "lblOnnxArquivo", "Label", &mut problems) },
            lblDadosProj: Label { id: handles::resolve(ui, root, "lblDadosProj", "Label", &mut problems) },
            dlgPastaProj: OpenDialog { id: handles::resolve(ui, root, "dlgPastaProj", "OpenDialog", &mut problems) },
            dlgArquivoProj: OpenDialog { id: handles::resolve(ui, root, "dlgArquivoProj", "OpenDialog", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraDados não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraDadosComponents {
            form: instance.form,
            lyProjetoBotoes: instance.lyProjetoBotoes,
            btnSalvarProjeto: instance.btnSalvarProjeto,
            btnDesfazerProjeto: instance.btnDesfazerProjeto,
            btnVerificar: instance.btnVerificar,
            btnExcluir: instance.btnExcluir,
            sbProjeto: instance.sbProjeto,
            pnlProjeto: instance.pnlProjeto,
            lblNomeProj: instance.lblNomeProj,
            edtNome: instance.edtNome,
            lblTipoProj: instance.lblTipoProj,
            lyBaseProj: instance.lyBaseProj,
            lblPastaBase: instance.lblPastaBase,
            lyPastaBaseLinha: instance.lyPastaBaseLinha,
            btnAbrirBase: instance.btnAbrirBase,
            btnPastaBase: instance.btnPastaBase,
            edtPastaBase: instance.edtPastaBase,
            rgFormato: instance.rgFormato,
            lyImagensProj: instance.lyImagensProj,
            lblImagens: instance.lblImagens,
            lyImagensLinha: instance.lyImagensLinha,
            btnAbrirImagens: instance.btnAbrirImagens,
            btnImagens: instance.btnImagens,
            edtImagens: instance.edtImagens,
            lyAnotacoesProj: instance.lyAnotacoesProj,
            lblAnotacoes: instance.lblAnotacoes,
            lyAnotacoesLinha: instance.lyAnotacoesLinha,
            btnAbrirAnotacoes: instance.btnAbrirAnotacoes,
            btnAnotacoes: instance.btnAnotacoes,
            edtAnotacoes: instance.edtAnotacoes,
            lyClassesProj: instance.lyClassesProj,
            lblClasses: instance.lblClasses,
            lyClassesLinha: instance.lyClassesLinha,
            btnAbrirClasses: instance.btnAbrirClasses,
            btnClasses: instance.btnClasses,
            edtClasses: instance.edtClasses,
            chkSoAnotadas: instance.chkSoAnotadas,
            lyOnnxProj: instance.lyOnnxProj,
            lblOnnxDestino: instance.lblOnnxDestino,
            lyOnnxLinha: instance.lyOnnxLinha,
            btnAbrirOnnxDir: instance.btnAbrirOnnxDir,
            btnOnnxDir: instance.btnOnnxDir,
            edtOnnxDir: instance.edtOnnxDir,
            lblOnnxArquivo: instance.lblOnnxArquivo,
            lblDadosProj: instance.lblDadosProj,
            dlgPastaProj: instance.dlgPastaProj,
            dlgArquivoProj: instance.dlgArquivoProj,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraDados aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraDados chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraDadosComponents> {
        ui.form_components(ui.find_path("fraDados")?)
    }

    /// Cria o fraDados (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraDados")
    }

    /// Cria mais um fraDados dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraDados`, `fraDados2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraDadosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraDados")?;
        let name = ui.free_name_in(parent, "fraDados");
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

    /// Os componentes de uma instância do fraDados (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraDadosComponents> {
        ui.form_components(root)
    }

    /// O fraDados aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraDados, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraDados> {
        ui.form_instance(ui.find_path("fraDados")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraDados> {
        let form = ui.find_path("fraDados")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvarProjeto" => Some(self.btnSalvarProjeto),
            "btnDesfazerProjeto" => Some(self.btnDesfazerProjeto),
            "btnVerificar" => Some(self.btnVerificar),
            "btnExcluir" => Some(self.btnExcluir),
            "btnAbrirBase" => Some(self.btnAbrirBase),
            "btnPastaBase" => Some(self.btnPastaBase),
            "btnAbrirImagens" => Some(self.btnAbrirImagens),
            "btnImagens" => Some(self.btnImagens),
            "btnAbrirAnotacoes" => Some(self.btnAbrirAnotacoes),
            "btnAnotacoes" => Some(self.btnAnotacoes),
            "btnAbrirClasses" => Some(self.btnAbrirClasses),
            "btnClasses" => Some(self.btnClasses),
            "btnAbrirOnnxDir" => Some(self.btnAbrirOnnxDir),
            "btnOnnxDir" => Some(self.btnOnnxDir),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkSoAnotadas" => Some(self.chkSoAnotadas),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtPastaBase" => Some(self.edtPastaBase),
            "edtImagens" => Some(self.edtImagens),
            "edtAnotacoes" => Some(self.edtAnotacoes),
            "edtClasses" => Some(self.edtClasses),
            "edtOnnxDir" => Some(self.edtOnnxDir),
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
            "lblNomeProj" => Some(self.lblNomeProj),
            "lblTipoProj" => Some(self.lblTipoProj),
            "lblPastaBase" => Some(self.lblPastaBase),
            "lblImagens" => Some(self.lblImagens),
            "lblAnotacoes" => Some(self.lblAnotacoes),
            "lblClasses" => Some(self.lblClasses),
            "lblOnnxDestino" => Some(self.lblOnnxDestino),
            "lblOnnxArquivo" => Some(self.lblOnnxArquivo),
            "lblDadosProj" => Some(self.lblDadosProj),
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
            "lyProjetoBotoes" => Some(self.lyProjetoBotoes),
            "lyBaseProj" => Some(self.lyBaseProj),
            "lyPastaBaseLinha" => Some(self.lyPastaBaseLinha),
            "lyImagensProj" => Some(self.lyImagensProj),
            "lyImagensLinha" => Some(self.lyImagensLinha),
            "lyAnotacoesProj" => Some(self.lyAnotacoesProj),
            "lyAnotacoesLinha" => Some(self.lyAnotacoesLinha),
            "lyClassesProj" => Some(self.lyClassesProj),
            "lyClassesLinha" => Some(self.lyClassesLinha),
            "lyOnnxProj" => Some(self.lyOnnxProj),
            "lyOnnxLinha" => Some(self.lyOnnxLinha),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgPastaProj" => Some(self.dlgPastaProj),
            "dlgArquivoProj" => Some(self.dlgArquivoProj),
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
            "pnlProjeto" => Some(self.pnlProjeto),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O RadioGroup deste form com o nome (`None` se não há um RadioGroup com ele).
    pub fn find_radio_group(&self, name: &str) -> Option<RadioGroup> {
        match name {
            "rgFormato" => Some(self.rgFormato),
            _ => None,
        }
    }

    /// O RadioGroup que disparou o evento (`None` se o `sender` não é um RadioGroup deste form).
    pub fn sender_as_radio_group(&self, ui: &Ui, sender: ComponentId) -> Option<RadioGroup> {
        self.find_radio_group(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbProjeto" => Some(self.sbProjeto),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}
