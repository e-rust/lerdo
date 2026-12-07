
/// O form frmNovoProjeto: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmNovoProjeto {
    pub form: Form,
    pub dlgPasta: OpenDialog,
    pub dlgArquivo: OpenDialog,
    pub lyCabecalho: Layout,
    pub lblTituloNovo: Label,
    pub lblExplica: Label,
    pub sbNovo: ScrollBox,
    pub pnlCartao: Panel,
    pub lyBotoes: Layout,
    pub btnCriar: Button,
    pub btnCancelar: Button,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub rgTipo: RadioGroup,
    pub lblTipoDescricao: Label,
    pub lyClassificacao: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBase: Layout,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub lblDicaClassificacao: Label,
    pub lyDeteccao: Layout,
    pub rgFormato: RadioGroup,
    pub lblImagens: Label,
    pub lyImagens: Layout,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lblAnotacoes: Label,
    pub lyAnotacoes: Layout,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lblClasses: Label,
    pub lyClasses: Layout,
    pub btnClasses: Button,
    pub edtClasses: Edit,
    pub data: super::novo_projeto::Data,
}

/// Os componentes do frmNovoProjeto sem o estado, para o código fora dos handlers
/// (`FrmNovoProjeto::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmNovoProjetoComponents {
    pub form: Form,
    pub dlgPasta: OpenDialog,
    pub dlgArquivo: OpenDialog,
    pub lyCabecalho: Layout,
    pub lblTituloNovo: Label,
    pub lblExplica: Label,
    pub sbNovo: ScrollBox,
    pub pnlCartao: Panel,
    pub lyBotoes: Layout,
    pub btnCriar: Button,
    pub btnCancelar: Button,
    pub lblNome: Label,
    pub edtNome: Edit,
    pub rgTipo: RadioGroup,
    pub lblTipoDescricao: Label,
    pub lyClassificacao: Layout,
    pub lblPastaBase: Label,
    pub lyPastaBase: Layout,
    pub btnPastaBase: Button,
    pub edtPastaBase: Edit,
    pub lblDicaClassificacao: Label,
    pub lyDeteccao: Layout,
    pub rgFormato: RadioGroup,
    pub lblImagens: Label,
    pub lyImagens: Layout,
    pub btnImagens: Button,
    pub edtImagens: Edit,
    pub lblAnotacoes: Label,
    pub lyAnotacoes: Layout,
    pub btnAnotacoes: Button,
    pub edtAnotacoes: Edit,
    pub lblClasses: Label,
    pub lyClasses: Layout,
    pub btnClasses: Button,
    pub edtClasses: Edit,
}

impl std::ops::Deref for FrmNovoProjeto {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmNovoProjeto {
    /// Monta a instância de um frmNovoProjeto recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgPasta: OpenDialog { id: handles::resolve(ui, root, "dlgPasta", "OpenDialog", &mut problems) },
            dlgArquivo: OpenDialog { id: handles::resolve(ui, root, "dlgArquivo", "OpenDialog", &mut problems) },
            lyCabecalho: Layout { id: handles::resolve(ui, root, "lyCabecalho", "Layout", &mut problems) },
            lblTituloNovo: Label { id: handles::resolve(ui, root, "lblTituloNovo", "Label", &mut problems) },
            lblExplica: Label { id: handles::resolve(ui, root, "lblExplica", "Label", &mut problems) },
            sbNovo: ScrollBox { id: handles::resolve(ui, root, "sbNovo", "ScrollBox", &mut problems) },
            pnlCartao: Panel { id: handles::resolve(ui, root, "pnlCartao", "Panel", &mut problems) },
            lyBotoes: Layout { id: handles::resolve(ui, root, "lyBotoes", "Layout", &mut problems) },
            btnCriar: Button { id: handles::resolve(ui, root, "btnCriar", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            rgTipo: RadioGroup { id: handles::resolve(ui, root, "rgTipo", "RadioGroup", &mut problems) },
            lblTipoDescricao: Label { id: handles::resolve(ui, root, "lblTipoDescricao", "Label", &mut problems) },
            lyClassificacao: Layout { id: handles::resolve(ui, root, "lyClassificacao", "Layout", &mut problems) },
            lblPastaBase: Label { id: handles::resolve(ui, root, "lblPastaBase", "Label", &mut problems) },
            lyPastaBase: Layout { id: handles::resolve(ui, root, "lyPastaBase", "Layout", &mut problems) },
            btnPastaBase: Button { id: handles::resolve(ui, root, "btnPastaBase", "Button", &mut problems) },
            edtPastaBase: Edit { id: handles::resolve(ui, root, "edtPastaBase", "Edit", &mut problems) },
            lblDicaClassificacao: Label { id: handles::resolve(ui, root, "lblDicaClassificacao", "Label", &mut problems) },
            lyDeteccao: Layout { id: handles::resolve(ui, root, "lyDeteccao", "Layout", &mut problems) },
            rgFormato: RadioGroup { id: handles::resolve(ui, root, "rgFormato", "RadioGroup", &mut problems) },
            lblImagens: Label { id: handles::resolve(ui, root, "lblImagens", "Label", &mut problems) },
            lyImagens: Layout { id: handles::resolve(ui, root, "lyImagens", "Layout", &mut problems) },
            btnImagens: Button { id: handles::resolve(ui, root, "btnImagens", "Button", &mut problems) },
            edtImagens: Edit { id: handles::resolve(ui, root, "edtImagens", "Edit", &mut problems) },
            lblAnotacoes: Label { id: handles::resolve(ui, root, "lblAnotacoes", "Label", &mut problems) },
            lyAnotacoes: Layout { id: handles::resolve(ui, root, "lyAnotacoes", "Layout", &mut problems) },
            btnAnotacoes: Button { id: handles::resolve(ui, root, "btnAnotacoes", "Button", &mut problems) },
            edtAnotacoes: Edit { id: handles::resolve(ui, root, "edtAnotacoes", "Edit", &mut problems) },
            lblClasses: Label { id: handles::resolve(ui, root, "lblClasses", "Label", &mut problems) },
            lyClasses: Layout { id: handles::resolve(ui, root, "lyClasses", "Layout", &mut problems) },
            btnClasses: Button { id: handles::resolve(ui, root, "btnClasses", "Button", &mut problems) },
            edtClasses: Edit { id: handles::resolve(ui, root, "edtClasses", "Edit", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmNovoProjeto não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmNovoProjetoComponents {
            form: instance.form,
            dlgPasta: instance.dlgPasta,
            dlgArquivo: instance.dlgArquivo,
            lyCabecalho: instance.lyCabecalho,
            lblTituloNovo: instance.lblTituloNovo,
            lblExplica: instance.lblExplica,
            sbNovo: instance.sbNovo,
            pnlCartao: instance.pnlCartao,
            lyBotoes: instance.lyBotoes,
            btnCriar: instance.btnCriar,
            btnCancelar: instance.btnCancelar,
            lblNome: instance.lblNome,
            edtNome: instance.edtNome,
            rgTipo: instance.rgTipo,
            lblTipoDescricao: instance.lblTipoDescricao,
            lyClassificacao: instance.lyClassificacao,
            lblPastaBase: instance.lblPastaBase,
            lyPastaBase: instance.lyPastaBase,
            btnPastaBase: instance.btnPastaBase,
            edtPastaBase: instance.edtPastaBase,
            lblDicaClassificacao: instance.lblDicaClassificacao,
            lyDeteccao: instance.lyDeteccao,
            rgFormato: instance.rgFormato,
            lblImagens: instance.lblImagens,
            lyImagens: instance.lyImagens,
            btnImagens: instance.btnImagens,
            edtImagens: instance.edtImagens,
            lblAnotacoes: instance.lblAnotacoes,
            lyAnotacoes: instance.lyAnotacoes,
            btnAnotacoes: instance.btnAnotacoes,
            edtAnotacoes: instance.edtAnotacoes,
            lblClasses: instance.lblClasses,
            lyClasses: instance.lyClasses,
            btnClasses: instance.btnClasses,
            edtClasses: instance.edtClasses,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmNovoProjeto aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmNovoProjeto chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmNovoProjetoComponents> {
        ui.form_components(ui.find_path("frmNovoProjeto")?)
    }

    /// Cria o frmNovoProjeto (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmNovoProjeto")
    }

    /// Cria mais um frmNovoProjeto dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmNovoProjeto`, `frmNovoProjeto2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmNovoProjetoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmNovoProjeto")?;
        let name = ui.free_name_in(parent, "frmNovoProjeto");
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

    /// Os componentes de uma instância do frmNovoProjeto (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmNovoProjetoComponents> {
        ui.form_components(root)
    }

    /// O frmNovoProjeto aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmNovoProjeto, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmNovoProjeto> {
        ui.form_instance(ui.find_path("frmNovoProjeto")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmNovoProjeto> {
        let form = ui.find_path("frmNovoProjeto")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnCriar" => Some(self.btnCriar),
            "btnCancelar" => Some(self.btnCancelar),
            "btnPastaBase" => Some(self.btnPastaBase),
            "btnImagens" => Some(self.btnImagens),
            "btnAnotacoes" => Some(self.btnAnotacoes),
            "btnClasses" => Some(self.btnClasses),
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
            "edtNome" => Some(self.edtNome),
            "edtPastaBase" => Some(self.edtPastaBase),
            "edtImagens" => Some(self.edtImagens),
            "edtAnotacoes" => Some(self.edtAnotacoes),
            "edtClasses" => Some(self.edtClasses),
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
            "lblTituloNovo" => Some(self.lblTituloNovo),
            "lblExplica" => Some(self.lblExplica),
            "lblNome" => Some(self.lblNome),
            "lblTipoDescricao" => Some(self.lblTipoDescricao),
            "lblPastaBase" => Some(self.lblPastaBase),
            "lblDicaClassificacao" => Some(self.lblDicaClassificacao),
            "lblImagens" => Some(self.lblImagens),
            "lblAnotacoes" => Some(self.lblAnotacoes),
            "lblClasses" => Some(self.lblClasses),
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
            "lyBotoes" => Some(self.lyBotoes),
            "lyClassificacao" => Some(self.lyClassificacao),
            "lyPastaBase" => Some(self.lyPastaBase),
            "lyDeteccao" => Some(self.lyDeteccao),
            "lyImagens" => Some(self.lyImagens),
            "lyAnotacoes" => Some(self.lyAnotacoes),
            "lyClasses" => Some(self.lyClasses),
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
            "dlgPasta" => Some(self.dlgPasta),
            "dlgArquivo" => Some(self.dlgArquivo),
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
            "pnlCartao" => Some(self.pnlCartao),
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
            "rgTipo" => Some(self.rgTipo),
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
            "sbNovo" => Some(self.sbNovo),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }
}
