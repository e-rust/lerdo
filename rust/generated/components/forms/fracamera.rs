
/// O form fraCamera: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraCamera {
    pub form: Form,
    pub lyCamFonte: Layout,
    pub lblCamFonte: Label,
    pub btnCamVideo: Button,
    pub btnCamAnalisar: Button,
    pub edtCamFonte: Edit,
    pub lyCamRegra: Layout,
    pub lblCamClasses: Label,
    pub edtCamClasses: Edit,
    pub lblCamCadeia: Label,
    pub edtCamCadeia: Edit,
    pub lblCamMin: Label,
    pub nbCamMin: NumberBox,
    pub lblCamIntervalo: Label,
    pub nbCamIntervalo: NumberBox,
    pub lyCamAviso: Layout,
    pub lblCamCada: Label,
    pub nbCamCada: NumberBox,
    pub lblCamLimiar: Label,
    pub nbCamLimiar: NumberBox,
    pub pbCam: ProgressBar,
    pub lblCamStatus: Label,
    pub pnlCamFoto: Panel,
    pub lblCamAlerta: Label,
    pub lblCamAlertaDetalhe: Label,
    pub lyCamRevisao: Layout,
    pub btnCamConfirmar: Button,
    pub btnCamDescartar: Button,
    pub frCamFoto: Frame,
    pub lblCamAlertas: Label,
    pub lbCamAlertas: ListBox,
    pub dlgCamVideo: OpenDialog,
    pub data: super::fracamera::Data,
}

/// Os componentes do fraCamera sem o estado, para o código fora dos handlers
/// (`FraCamera::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCameraComponents {
    pub form: Form,
    pub lyCamFonte: Layout,
    pub lblCamFonte: Label,
    pub btnCamVideo: Button,
    pub btnCamAnalisar: Button,
    pub edtCamFonte: Edit,
    pub lyCamRegra: Layout,
    pub lblCamClasses: Label,
    pub edtCamClasses: Edit,
    pub lblCamCadeia: Label,
    pub edtCamCadeia: Edit,
    pub lblCamMin: Label,
    pub nbCamMin: NumberBox,
    pub lblCamIntervalo: Label,
    pub nbCamIntervalo: NumberBox,
    pub lyCamAviso: Layout,
    pub lblCamCada: Label,
    pub nbCamCada: NumberBox,
    pub lblCamLimiar: Label,
    pub nbCamLimiar: NumberBox,
    pub pbCam: ProgressBar,
    pub lblCamStatus: Label,
    pub pnlCamFoto: Panel,
    pub lblCamAlerta: Label,
    pub lblCamAlertaDetalhe: Label,
    pub lyCamRevisao: Layout,
    pub btnCamConfirmar: Button,
    pub btnCamDescartar: Button,
    pub frCamFoto: Frame,
    pub lblCamAlertas: Label,
    pub lbCamAlertas: ListBox,
    pub dlgCamVideo: OpenDialog,
}

impl std::ops::Deref for FraCamera {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraCamera {
    /// Monta a instância de um fraCamera recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyCamFonte: Layout { id: handles::resolve(ui, root, "lyCamFonte", "Layout", &mut problems) },
            lblCamFonte: Label { id: handles::resolve(ui, root, "lblCamFonte", "Label", &mut problems) },
            btnCamVideo: Button { id: handles::resolve(ui, root, "btnCamVideo", "Button", &mut problems) },
            btnCamAnalisar: Button { id: handles::resolve(ui, root, "btnCamAnalisar", "Button", &mut problems) },
            edtCamFonte: Edit { id: handles::resolve(ui, root, "edtCamFonte", "Edit", &mut problems) },
            lyCamRegra: Layout { id: handles::resolve(ui, root, "lyCamRegra", "Layout", &mut problems) },
            lblCamClasses: Label { id: handles::resolve(ui, root, "lblCamClasses", "Label", &mut problems) },
            edtCamClasses: Edit { id: handles::resolve(ui, root, "edtCamClasses", "Edit", &mut problems) },
            lblCamCadeia: Label { id: handles::resolve(ui, root, "lblCamCadeia", "Label", &mut problems) },
            edtCamCadeia: Edit { id: handles::resolve(ui, root, "edtCamCadeia", "Edit", &mut problems) },
            lblCamMin: Label { id: handles::resolve(ui, root, "lblCamMin", "Label", &mut problems) },
            nbCamMin: NumberBox { id: handles::resolve(ui, root, "nbCamMin", "NumberBox", &mut problems) },
            lblCamIntervalo: Label { id: handles::resolve(ui, root, "lblCamIntervalo", "Label", &mut problems) },
            nbCamIntervalo: NumberBox { id: handles::resolve(ui, root, "nbCamIntervalo", "NumberBox", &mut problems) },
            lyCamAviso: Layout { id: handles::resolve(ui, root, "lyCamAviso", "Layout", &mut problems) },
            lblCamCada: Label { id: handles::resolve(ui, root, "lblCamCada", "Label", &mut problems) },
            nbCamCada: NumberBox { id: handles::resolve(ui, root, "nbCamCada", "NumberBox", &mut problems) },
            lblCamLimiar: Label { id: handles::resolve(ui, root, "lblCamLimiar", "Label", &mut problems) },
            nbCamLimiar: NumberBox { id: handles::resolve(ui, root, "nbCamLimiar", "NumberBox", &mut problems) },
            pbCam: ProgressBar { id: handles::resolve(ui, root, "pbCam", "ProgressBar", &mut problems) },
            lblCamStatus: Label { id: handles::resolve(ui, root, "lblCamStatus", "Label", &mut problems) },
            pnlCamFoto: Panel { id: handles::resolve(ui, root, "pnlCamFoto", "Panel", &mut problems) },
            lblCamAlerta: Label { id: handles::resolve(ui, root, "lblCamAlerta", "Label", &mut problems) },
            lblCamAlertaDetalhe: Label { id: handles::resolve(ui, root, "lblCamAlertaDetalhe", "Label", &mut problems) },
            lyCamRevisao: Layout { id: handles::resolve(ui, root, "lyCamRevisao", "Layout", &mut problems) },
            btnCamConfirmar: Button { id: handles::resolve(ui, root, "btnCamConfirmar", "Button", &mut problems) },
            btnCamDescartar: Button { id: handles::resolve(ui, root, "btnCamDescartar", "Button", &mut problems) },
            frCamFoto: Frame { id: handles::resolve(ui, root, "frCamFoto", "Frame", &mut problems) },
            lblCamAlertas: Label { id: handles::resolve(ui, root, "lblCamAlertas", "Label", &mut problems) },
            lbCamAlertas: ListBox { id: handles::resolve(ui, root, "lbCamAlertas", "ListBox", &mut problems) },
            dlgCamVideo: OpenDialog { id: handles::resolve(ui, root, "dlgCamVideo", "OpenDialog", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraCamera não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCameraComponents {
            form: instance.form,
            lyCamFonte: instance.lyCamFonte,
            lblCamFonte: instance.lblCamFonte,
            btnCamVideo: instance.btnCamVideo,
            btnCamAnalisar: instance.btnCamAnalisar,
            edtCamFonte: instance.edtCamFonte,
            lyCamRegra: instance.lyCamRegra,
            lblCamClasses: instance.lblCamClasses,
            edtCamClasses: instance.edtCamClasses,
            lblCamCadeia: instance.lblCamCadeia,
            edtCamCadeia: instance.edtCamCadeia,
            lblCamMin: instance.lblCamMin,
            nbCamMin: instance.nbCamMin,
            lblCamIntervalo: instance.lblCamIntervalo,
            nbCamIntervalo: instance.nbCamIntervalo,
            lyCamAviso: instance.lyCamAviso,
            lblCamCada: instance.lblCamCada,
            nbCamCada: instance.nbCamCada,
            lblCamLimiar: instance.lblCamLimiar,
            nbCamLimiar: instance.nbCamLimiar,
            pbCam: instance.pbCam,
            lblCamStatus: instance.lblCamStatus,
            pnlCamFoto: instance.pnlCamFoto,
            lblCamAlerta: instance.lblCamAlerta,
            lblCamAlertaDetalhe: instance.lblCamAlertaDetalhe,
            lyCamRevisao: instance.lyCamRevisao,
            btnCamConfirmar: instance.btnCamConfirmar,
            btnCamDescartar: instance.btnCamDescartar,
            frCamFoto: instance.frCamFoto,
            lblCamAlertas: instance.lblCamAlertas,
            lbCamAlertas: instance.lbCamAlertas,
            dlgCamVideo: instance.dlgCamVideo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraCamera aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraCamera chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCameraComponents> {
        ui.form_components(ui.find_path("fraCamera")?)
    }

    /// Cria o fraCamera (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraCamera")
    }

    /// Cria mais um fraCamera dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraCamera`, `fraCamera2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCameraComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraCamera")?;
        let name = ui.free_name_in(parent, "fraCamera");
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

    /// Os componentes de uma instância do fraCamera (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCameraComponents> {
        ui.form_components(root)
    }

    /// O fraCamera aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraCamera, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraCamera> {
        ui.form_instance(ui.find_path("fraCamera")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraCamera> {
        let form = ui.find_path("fraCamera")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnCamVideo" => Some(self.btnCamVideo),
            "btnCamAnalisar" => Some(self.btnCamAnalisar),
            "btnCamConfirmar" => Some(self.btnCamConfirmar),
            "btnCamDescartar" => Some(self.btnCamDescartar),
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
            "edtCamFonte" => Some(self.edtCamFonte),
            "edtCamClasses" => Some(self.edtCamClasses),
            "edtCamCadeia" => Some(self.edtCamCadeia),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frCamFoto" => Some(self.frCamFoto),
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
            "lblCamFonte" => Some(self.lblCamFonte),
            "lblCamClasses" => Some(self.lblCamClasses),
            "lblCamCadeia" => Some(self.lblCamCadeia),
            "lblCamMin" => Some(self.lblCamMin),
            "lblCamIntervalo" => Some(self.lblCamIntervalo),
            "lblCamCada" => Some(self.lblCamCada),
            "lblCamLimiar" => Some(self.lblCamLimiar),
            "lblCamStatus" => Some(self.lblCamStatus),
            "lblCamAlerta" => Some(self.lblCamAlerta),
            "lblCamAlertaDetalhe" => Some(self.lblCamAlertaDetalhe),
            "lblCamAlertas" => Some(self.lblCamAlertas),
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
            "lyCamFonte" => Some(self.lyCamFonte),
            "lyCamRegra" => Some(self.lyCamRegra),
            "lyCamAviso" => Some(self.lyCamAviso),
            "lyCamRevisao" => Some(self.lyCamRevisao),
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
            "lbCamAlertas" => Some(self.lbCamAlertas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbCamMin" => Some(self.nbCamMin),
            "nbCamIntervalo" => Some(self.nbCamIntervalo),
            "nbCamCada" => Some(self.nbCamCada),
            "nbCamLimiar" => Some(self.nbCamLimiar),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgCamVideo" => Some(self.dlgCamVideo),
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
            "pnlCamFoto" => Some(self.pnlCamFoto),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbCam" => Some(self.pbCam),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }
}
