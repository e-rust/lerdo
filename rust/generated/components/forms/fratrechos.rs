
/// O form fraTrechos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraTrechos {
    pub form: Form,
    pub lyTreVideos: Layout,
    pub lblTreVideos: Label,
    pub btnTreRevisto: Button,
    pub lblTreResumo: Label,
    pub lbTreVideos: ListBox,
    pub lyTreLista: Layout,
    pub lblTreTrechos: Label,
    pub lyTrePose: Layout,
    pub lblTrePose: Label,
    pub cbTrePose: ComboBox,
    pub lyTreApagar: Layout,
    pub btnTreIr: Button,
    pub btnTreApagar: Button,
    pub lbTreTrechos: ListBox,
    pub lyTreMarcar: Layout,
    pub btnTreInicio: Button,
    pub btnTreFim: Button,
    pub lblTreTrecho: Label,
    pub cbTreClasse: ComboBox,
    pub edtTreClasse: Edit,
    pub chkTreReferencia: CheckBox,
    pub btnTreAdicionar: Button,
    pub lyTreTempo: Layout,
    pub btnTreTocar: Button,
    pub btnTreVoltar: Button,
    pub btnTreAvancar: Button,
    pub sbTreTempo: SeekBar,
    pub vpTreVideo: VideoPlayer,
    pub data: super::fratrechos::Data,
}

/// Os componentes do fraTrechos sem o estado, para o código fora dos handlers
/// (`FraTrechos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraTrechosComponents {
    pub form: Form,
    pub lyTreVideos: Layout,
    pub lblTreVideos: Label,
    pub btnTreRevisto: Button,
    pub lblTreResumo: Label,
    pub lbTreVideos: ListBox,
    pub lyTreLista: Layout,
    pub lblTreTrechos: Label,
    pub lyTrePose: Layout,
    pub lblTrePose: Label,
    pub cbTrePose: ComboBox,
    pub lyTreApagar: Layout,
    pub btnTreIr: Button,
    pub btnTreApagar: Button,
    pub lbTreTrechos: ListBox,
    pub lyTreMarcar: Layout,
    pub btnTreInicio: Button,
    pub btnTreFim: Button,
    pub lblTreTrecho: Label,
    pub cbTreClasse: ComboBox,
    pub edtTreClasse: Edit,
    pub chkTreReferencia: CheckBox,
    pub btnTreAdicionar: Button,
    pub lyTreTempo: Layout,
    pub btnTreTocar: Button,
    pub btnTreVoltar: Button,
    pub btnTreAvancar: Button,
    pub sbTreTempo: SeekBar,
    pub vpTreVideo: VideoPlayer,
}

impl std::ops::Deref for FraTrechos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraTrechos {
    /// Monta a instância de um fraTrechos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lyTreVideos: Layout { id: handles::resolve(ui, root, "lyTreVideos", "Layout", &mut problems) },
            lblTreVideos: Label { id: handles::resolve(ui, root, "lblTreVideos", "Label", &mut problems) },
            btnTreRevisto: Button { id: handles::resolve(ui, root, "btnTreRevisto", "Button", &mut problems) },
            lblTreResumo: Label { id: handles::resolve(ui, root, "lblTreResumo", "Label", &mut problems) },
            lbTreVideos: ListBox { id: handles::resolve(ui, root, "lbTreVideos", "ListBox", &mut problems) },
            lyTreLista: Layout { id: handles::resolve(ui, root, "lyTreLista", "Layout", &mut problems) },
            lblTreTrechos: Label { id: handles::resolve(ui, root, "lblTreTrechos", "Label", &mut problems) },
            lyTrePose: Layout { id: handles::resolve(ui, root, "lyTrePose", "Layout", &mut problems) },
            lblTrePose: Label { id: handles::resolve(ui, root, "lblTrePose", "Label", &mut problems) },
            cbTrePose: ComboBox { id: handles::resolve(ui, root, "cbTrePose", "ComboBox", &mut problems) },
            lyTreApagar: Layout { id: handles::resolve(ui, root, "lyTreApagar", "Layout", &mut problems) },
            btnTreIr: Button { id: handles::resolve(ui, root, "btnTreIr", "Button", &mut problems) },
            btnTreApagar: Button { id: handles::resolve(ui, root, "btnTreApagar", "Button", &mut problems) },
            lbTreTrechos: ListBox { id: handles::resolve(ui, root, "lbTreTrechos", "ListBox", &mut problems) },
            lyTreMarcar: Layout { id: handles::resolve(ui, root, "lyTreMarcar", "Layout", &mut problems) },
            btnTreInicio: Button { id: handles::resolve(ui, root, "btnTreInicio", "Button", &mut problems) },
            btnTreFim: Button { id: handles::resolve(ui, root, "btnTreFim", "Button", &mut problems) },
            lblTreTrecho: Label { id: handles::resolve(ui, root, "lblTreTrecho", "Label", &mut problems) },
            cbTreClasse: ComboBox { id: handles::resolve(ui, root, "cbTreClasse", "ComboBox", &mut problems) },
            edtTreClasse: Edit { id: handles::resolve(ui, root, "edtTreClasse", "Edit", &mut problems) },
            chkTreReferencia: CheckBox { id: handles::resolve(ui, root, "chkTreReferencia", "CheckBox", &mut problems) },
            btnTreAdicionar: Button { id: handles::resolve(ui, root, "btnTreAdicionar", "Button", &mut problems) },
            lyTreTempo: Layout { id: handles::resolve(ui, root, "lyTreTempo", "Layout", &mut problems) },
            btnTreTocar: Button { id: handles::resolve(ui, root, "btnTreTocar", "Button", &mut problems) },
            btnTreVoltar: Button { id: handles::resolve(ui, root, "btnTreVoltar", "Button", &mut problems) },
            btnTreAvancar: Button { id: handles::resolve(ui, root, "btnTreAvancar", "Button", &mut problems) },
            sbTreTempo: SeekBar { id: handles::resolve(ui, root, "sbTreTempo", "SeekBar", &mut problems) },
            vpTreVideo: VideoPlayer { id: handles::resolve(ui, root, "vpTreVideo", "VideoPlayer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraTrechos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraTrechosComponents {
            form: instance.form,
            lyTreVideos: instance.lyTreVideos,
            lblTreVideos: instance.lblTreVideos,
            btnTreRevisto: instance.btnTreRevisto,
            lblTreResumo: instance.lblTreResumo,
            lbTreVideos: instance.lbTreVideos,
            lyTreLista: instance.lyTreLista,
            lblTreTrechos: instance.lblTreTrechos,
            lyTrePose: instance.lyTrePose,
            lblTrePose: instance.lblTrePose,
            cbTrePose: instance.cbTrePose,
            lyTreApagar: instance.lyTreApagar,
            btnTreIr: instance.btnTreIr,
            btnTreApagar: instance.btnTreApagar,
            lbTreTrechos: instance.lbTreTrechos,
            lyTreMarcar: instance.lyTreMarcar,
            btnTreInicio: instance.btnTreInicio,
            btnTreFim: instance.btnTreFim,
            lblTreTrecho: instance.lblTreTrecho,
            cbTreClasse: instance.cbTreClasse,
            edtTreClasse: instance.edtTreClasse,
            chkTreReferencia: instance.chkTreReferencia,
            btnTreAdicionar: instance.btnTreAdicionar,
            lyTreTempo: instance.lyTreTempo,
            btnTreTocar: instance.btnTreTocar,
            btnTreVoltar: instance.btnTreVoltar,
            btnTreAvancar: instance.btnTreAvancar,
            sbTreTempo: instance.sbTreTempo,
            vpTreVideo: instance.vpTreVideo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraTrechos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraTrechos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraTrechosComponents> {
        ui.form_components(ui.find_path("fraTrechos")?)
    }

    /// Cria o fraTrechos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraTrechos")
    }

    /// Cria mais um fraTrechos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraTrechos`, `fraTrechos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraTrechosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraTrechos")?;
        let name = ui.free_name_in(parent, "fraTrechos");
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

    /// Os componentes de uma instância do fraTrechos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraTrechosComponents> {
        ui.form_components(root)
    }

    /// O fraTrechos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraTrechos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraTrechos> {
        ui.form_instance(ui.find_path("fraTrechos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraTrechos> {
        let form = ui.find_path("fraTrechos")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnTreRevisto" => Some(self.btnTreRevisto),
            "btnTreIr" => Some(self.btnTreIr),
            "btnTreApagar" => Some(self.btnTreApagar),
            "btnTreInicio" => Some(self.btnTreInicio),
            "btnTreFim" => Some(self.btnTreFim),
            "btnTreAdicionar" => Some(self.btnTreAdicionar),
            "btnTreTocar" => Some(self.btnTreTocar),
            "btnTreVoltar" => Some(self.btnTreVoltar),
            "btnTreAvancar" => Some(self.btnTreAvancar),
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
            "chkTreReferencia" => Some(self.chkTreReferencia),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbTrePose" => Some(self.cbTrePose),
            "cbTreClasse" => Some(self.cbTreClasse),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtTreClasse" => Some(self.edtTreClasse),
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
            "lblTreVideos" => Some(self.lblTreVideos),
            "lblTreResumo" => Some(self.lblTreResumo),
            "lblTreTrechos" => Some(self.lblTreTrechos),
            "lblTrePose" => Some(self.lblTrePose),
            "lblTreTrecho" => Some(self.lblTreTrecho),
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
            "lyTreVideos" => Some(self.lyTreVideos),
            "lyTreLista" => Some(self.lyTreLista),
            "lyTrePose" => Some(self.lyTrePose),
            "lyTreApagar" => Some(self.lyTreApagar),
            "lyTreMarcar" => Some(self.lyTreMarcar),
            "lyTreTempo" => Some(self.lyTreTempo),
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
            "lbTreVideos" => Some(self.lbTreVideos),
            "lbTreTrechos" => Some(self.lbTreTrechos),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O SeekBar deste form com o nome (`None` se não há um SeekBar com ele).
    pub fn find_seek_bar(&self, name: &str) -> Option<SeekBar> {
        match name {
            "sbTreTempo" => Some(self.sbTreTempo),
            _ => None,
        }
    }

    /// O SeekBar que disparou o evento (`None` se o `sender` não é um SeekBar deste form).
    pub fn sender_as_seek_bar(&self, ui: &Ui, sender: ComponentId) -> Option<SeekBar> {
        self.find_seek_bar(ui.name(sender)?)
    }

    /// O VideoPlayer deste form com o nome (`None` se não há um VideoPlayer com ele).
    pub fn find_video_player(&self, name: &str) -> Option<VideoPlayer> {
        match name {
            "vpTreVideo" => Some(self.vpTreVideo),
            _ => None,
        }
    }

    /// O VideoPlayer que disparou o evento (`None` se o `sender` não é um VideoPlayer deste form).
    pub fn sender_as_video_player(&self, ui: &Ui, sender: ComponentId) -> Option<VideoPlayer> {
        self.find_video_player(ui.name(sender)?)
    }
}
