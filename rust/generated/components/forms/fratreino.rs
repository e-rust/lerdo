
/// O form fraTreino: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraTreino {
    pub form: Form,
    pub sbConfig: ScrollBox,
    pub gbTreino: GroupBox,
    pub lyModeloRotulo: Layout,
    pub btnModeloPadrao: Button,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lyEpocasTaxa: Layout,
    pub lyEpocas: Layout,
    pub lyEpocasRotulo: Layout,
    pub btnEpocasPadrao: Button,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lyTaxa: Layout,
    pub lyTaxaRotulo: Layout,
    pub btnTaxaPadrao: Button,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lyTamanhoDisp: Layout,
    pub lyTamanhoImagem: Layout,
    pub lyTamanhoImagemRotulo: Layout,
    pub btnTamanhoImagemPadrao: Button,
    pub lblTamanhoImagem: Label,
    pub cbTamanhoImagem: ComboBox,
    pub lyDispositivo: Layout,
    pub lyDispositivoRotulo: Layout,
    pub btnDispositivoPadrao: Button,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
    pub lyPararValidar: Layout,
    pub lyParar: Layout,
    pub lyPararRotulo: Layout,
    pub btnPararPadrao: Button,
    pub lblParar: Label,
    pub nbParar: NumberBox,
    pub lyValidar: Layout,
    pub lyValidarRotulo: Layout,
    pub btnValidarPadrao: Button,
    pub lblValidar: Label,
    pub nbValidar: NumberBox,
    pub lyDesempenho: Layout,
    pub lyModoDesempenho: Layout,
    pub lyDesempenhoRotulo: Layout,
    pub btnDesempenhoPadrao: Button,
    pub lblDesempenho: Label,
    pub cbDesempenho: ComboBox,
    pub lyPrecisao: Layout,
    pub lyPrecisaoRotulo: Layout,
    pub btnPrecisaoPadrao: Button,
    pub lblPrecisao: Label,
    pub cbPrecisao: ComboBox,
    pub lyLoteProcessos: Layout,
    pub lyLote: Layout,
    pub lyLoteRotulo: Layout,
    pub btnLotePadrao: Button,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lyProcessos: Layout,
    pub lyProcessosRotulo: Layout,
    pub btnProcessosPadrao: Button,
    pub lblProcessos: Label,
    pub nbProcessos: NumberBox,
    pub lyMemoria: Layout,
    pub lyMemoriaRotulo: Layout,
    pub btnMemoriaPadrao: Button,
    pub lblMemoria: Label,
    pub cbMemoria: ComboBox,
    pub lySomarEconomia: Layout,
    pub lySomarLotes: Layout,
    pub lySomarLotesRotulo: Layout,
    pub btnSomarLotesPadrao: Button,
    pub lblSomarLotes: Label,
    pub nbSomarLotes: NumberBox,
    pub lyEconomia: Layout,
    pub lyEconomiaRotulo: Layout,
    pub btnEconomiaPadrao: Button,
    pub lblEconomia: Label,
    pub cbEconomia: ComboBox,
    pub btnTreinoPadroes: Button,
    pub lyAcoes: Layout,
    pub btnTreinar: Button,
    pub btnParar: Button,
    pub btnAbrirPasta: Button,
    pub lyDireita: Layout,
    pub lyProgresso: Layout,
    pub lblEtapa: Label,
    pub pbTreino: ProgressBar,
    pub lblTempo: Label,
    pub lyGrafico: Layout,
    pub chtMetricas: Chart,
    pub lblComoLer: Label,
    pub lblLegenda: Label,
    pub memLog: Memo,
    pub tmTempo: Timer,
    pub data: super::fratreino::Data,
}

/// Os componentes do fraTreino sem o estado, para o código fora dos handlers
/// (`FraTreino::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraTreinoComponents {
    pub form: Form,
    pub sbConfig: ScrollBox,
    pub gbTreino: GroupBox,
    pub lyModeloRotulo: Layout,
    pub btnModeloPadrao: Button,
    pub lblModelo: Label,
    pub cbModelo: ComboBox,
    pub lyEpocasTaxa: Layout,
    pub lyEpocas: Layout,
    pub lyEpocasRotulo: Layout,
    pub btnEpocasPadrao: Button,
    pub lblEpocas: Label,
    pub nbEpocas: NumberBox,
    pub lyTaxa: Layout,
    pub lyTaxaRotulo: Layout,
    pub btnTaxaPadrao: Button,
    pub lblTaxa: Label,
    pub nbTaxa: NumberBox,
    pub lyTamanhoDisp: Layout,
    pub lyTamanhoImagem: Layout,
    pub lyTamanhoImagemRotulo: Layout,
    pub btnTamanhoImagemPadrao: Button,
    pub lblTamanhoImagem: Label,
    pub cbTamanhoImagem: ComboBox,
    pub lyDispositivo: Layout,
    pub lyDispositivoRotulo: Layout,
    pub btnDispositivoPadrao: Button,
    pub lblDispositivo: Label,
    pub cbDispositivo: ComboBox,
    pub lyPararValidar: Layout,
    pub lyParar: Layout,
    pub lyPararRotulo: Layout,
    pub btnPararPadrao: Button,
    pub lblParar: Label,
    pub nbParar: NumberBox,
    pub lyValidar: Layout,
    pub lyValidarRotulo: Layout,
    pub btnValidarPadrao: Button,
    pub lblValidar: Label,
    pub nbValidar: NumberBox,
    pub lyDesempenho: Layout,
    pub lyModoDesempenho: Layout,
    pub lyDesempenhoRotulo: Layout,
    pub btnDesempenhoPadrao: Button,
    pub lblDesempenho: Label,
    pub cbDesempenho: ComboBox,
    pub lyPrecisao: Layout,
    pub lyPrecisaoRotulo: Layout,
    pub btnPrecisaoPadrao: Button,
    pub lblPrecisao: Label,
    pub cbPrecisao: ComboBox,
    pub lyLoteProcessos: Layout,
    pub lyLote: Layout,
    pub lyLoteRotulo: Layout,
    pub btnLotePadrao: Button,
    pub lblLote: Label,
    pub nbLote: NumberBox,
    pub lyProcessos: Layout,
    pub lyProcessosRotulo: Layout,
    pub btnProcessosPadrao: Button,
    pub lblProcessos: Label,
    pub nbProcessos: NumberBox,
    pub lyMemoria: Layout,
    pub lyMemoriaRotulo: Layout,
    pub btnMemoriaPadrao: Button,
    pub lblMemoria: Label,
    pub cbMemoria: ComboBox,
    pub lySomarEconomia: Layout,
    pub lySomarLotes: Layout,
    pub lySomarLotesRotulo: Layout,
    pub btnSomarLotesPadrao: Button,
    pub lblSomarLotes: Label,
    pub nbSomarLotes: NumberBox,
    pub lyEconomia: Layout,
    pub lyEconomiaRotulo: Layout,
    pub btnEconomiaPadrao: Button,
    pub lblEconomia: Label,
    pub cbEconomia: ComboBox,
    pub btnTreinoPadroes: Button,
    pub lyAcoes: Layout,
    pub btnTreinar: Button,
    pub btnParar: Button,
    pub btnAbrirPasta: Button,
    pub lyDireita: Layout,
    pub lyProgresso: Layout,
    pub lblEtapa: Label,
    pub pbTreino: ProgressBar,
    pub lblTempo: Label,
    pub lyGrafico: Layout,
    pub chtMetricas: Chart,
    pub lblComoLer: Label,
    pub lblLegenda: Label,
    pub memLog: Memo,
    pub tmTempo: Timer,
}

impl std::ops::Deref for FraTreino {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraTreino {
    /// Monta a instância de um fraTreino recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            sbConfig: ScrollBox { id: handles::resolve(ui, root, "sbConfig", "ScrollBox", &mut problems) },
            gbTreino: GroupBox { id: handles::resolve(ui, root, "gbTreino", "GroupBox", &mut problems) },
            lyModeloRotulo: Layout { id: handles::resolve(ui, root, "lyModeloRotulo", "Layout", &mut problems) },
            btnModeloPadrao: Button { id: handles::resolve(ui, root, "btnModeloPadrao", "Button", &mut problems) },
            lblModelo: Label { id: handles::resolve(ui, root, "lblModelo", "Label", &mut problems) },
            cbModelo: ComboBox { id: handles::resolve(ui, root, "cbModelo", "ComboBox", &mut problems) },
            lyEpocasTaxa: Layout { id: handles::resolve(ui, root, "lyEpocasTaxa", "Layout", &mut problems) },
            lyEpocas: Layout { id: handles::resolve(ui, root, "lyEpocas", "Layout", &mut problems) },
            lyEpocasRotulo: Layout { id: handles::resolve(ui, root, "lyEpocasRotulo", "Layout", &mut problems) },
            btnEpocasPadrao: Button { id: handles::resolve(ui, root, "btnEpocasPadrao", "Button", &mut problems) },
            lblEpocas: Label { id: handles::resolve(ui, root, "lblEpocas", "Label", &mut problems) },
            nbEpocas: NumberBox { id: handles::resolve(ui, root, "nbEpocas", "NumberBox", &mut problems) },
            lyTaxa: Layout { id: handles::resolve(ui, root, "lyTaxa", "Layout", &mut problems) },
            lyTaxaRotulo: Layout { id: handles::resolve(ui, root, "lyTaxaRotulo", "Layout", &mut problems) },
            btnTaxaPadrao: Button { id: handles::resolve(ui, root, "btnTaxaPadrao", "Button", &mut problems) },
            lblTaxa: Label { id: handles::resolve(ui, root, "lblTaxa", "Label", &mut problems) },
            nbTaxa: NumberBox { id: handles::resolve(ui, root, "nbTaxa", "NumberBox", &mut problems) },
            lyTamanhoDisp: Layout { id: handles::resolve(ui, root, "lyTamanhoDisp", "Layout", &mut problems) },
            lyTamanhoImagem: Layout { id: handles::resolve(ui, root, "lyTamanhoImagem", "Layout", &mut problems) },
            lyTamanhoImagemRotulo: Layout { id: handles::resolve(ui, root, "lyTamanhoImagemRotulo", "Layout", &mut problems) },
            btnTamanhoImagemPadrao: Button { id: handles::resolve(ui, root, "btnTamanhoImagemPadrao", "Button", &mut problems) },
            lblTamanhoImagem: Label { id: handles::resolve(ui, root, "lblTamanhoImagem", "Label", &mut problems) },
            cbTamanhoImagem: ComboBox { id: handles::resolve(ui, root, "cbTamanhoImagem", "ComboBox", &mut problems) },
            lyDispositivo: Layout { id: handles::resolve(ui, root, "lyDispositivo", "Layout", &mut problems) },
            lyDispositivoRotulo: Layout { id: handles::resolve(ui, root, "lyDispositivoRotulo", "Layout", &mut problems) },
            btnDispositivoPadrao: Button { id: handles::resolve(ui, root, "btnDispositivoPadrao", "Button", &mut problems) },
            lblDispositivo: Label { id: handles::resolve(ui, root, "lblDispositivo", "Label", &mut problems) },
            cbDispositivo: ComboBox { id: handles::resolve(ui, root, "cbDispositivo", "ComboBox", &mut problems) },
            lyPararValidar: Layout { id: handles::resolve(ui, root, "lyPararValidar", "Layout", &mut problems) },
            lyParar: Layout { id: handles::resolve(ui, root, "lyParar", "Layout", &mut problems) },
            lyPararRotulo: Layout { id: handles::resolve(ui, root, "lyPararRotulo", "Layout", &mut problems) },
            btnPararPadrao: Button { id: handles::resolve(ui, root, "btnPararPadrao", "Button", &mut problems) },
            lblParar: Label { id: handles::resolve(ui, root, "lblParar", "Label", &mut problems) },
            nbParar: NumberBox { id: handles::resolve(ui, root, "nbParar", "NumberBox", &mut problems) },
            lyValidar: Layout { id: handles::resolve(ui, root, "lyValidar", "Layout", &mut problems) },
            lyValidarRotulo: Layout { id: handles::resolve(ui, root, "lyValidarRotulo", "Layout", &mut problems) },
            btnValidarPadrao: Button { id: handles::resolve(ui, root, "btnValidarPadrao", "Button", &mut problems) },
            lblValidar: Label { id: handles::resolve(ui, root, "lblValidar", "Label", &mut problems) },
            nbValidar: NumberBox { id: handles::resolve(ui, root, "nbValidar", "NumberBox", &mut problems) },
            lyDesempenho: Layout { id: handles::resolve(ui, root, "lyDesempenho", "Layout", &mut problems) },
            lyModoDesempenho: Layout { id: handles::resolve(ui, root, "lyModoDesempenho", "Layout", &mut problems) },
            lyDesempenhoRotulo: Layout { id: handles::resolve(ui, root, "lyDesempenhoRotulo", "Layout", &mut problems) },
            btnDesempenhoPadrao: Button { id: handles::resolve(ui, root, "btnDesempenhoPadrao", "Button", &mut problems) },
            lblDesempenho: Label { id: handles::resolve(ui, root, "lblDesempenho", "Label", &mut problems) },
            cbDesempenho: ComboBox { id: handles::resolve(ui, root, "cbDesempenho", "ComboBox", &mut problems) },
            lyPrecisao: Layout { id: handles::resolve(ui, root, "lyPrecisao", "Layout", &mut problems) },
            lyPrecisaoRotulo: Layout { id: handles::resolve(ui, root, "lyPrecisaoRotulo", "Layout", &mut problems) },
            btnPrecisaoPadrao: Button { id: handles::resolve(ui, root, "btnPrecisaoPadrao", "Button", &mut problems) },
            lblPrecisao: Label { id: handles::resolve(ui, root, "lblPrecisao", "Label", &mut problems) },
            cbPrecisao: ComboBox { id: handles::resolve(ui, root, "cbPrecisao", "ComboBox", &mut problems) },
            lyLoteProcessos: Layout { id: handles::resolve(ui, root, "lyLoteProcessos", "Layout", &mut problems) },
            lyLote: Layout { id: handles::resolve(ui, root, "lyLote", "Layout", &mut problems) },
            lyLoteRotulo: Layout { id: handles::resolve(ui, root, "lyLoteRotulo", "Layout", &mut problems) },
            btnLotePadrao: Button { id: handles::resolve(ui, root, "btnLotePadrao", "Button", &mut problems) },
            lblLote: Label { id: handles::resolve(ui, root, "lblLote", "Label", &mut problems) },
            nbLote: NumberBox { id: handles::resolve(ui, root, "nbLote", "NumberBox", &mut problems) },
            lyProcessos: Layout { id: handles::resolve(ui, root, "lyProcessos", "Layout", &mut problems) },
            lyProcessosRotulo: Layout { id: handles::resolve(ui, root, "lyProcessosRotulo", "Layout", &mut problems) },
            btnProcessosPadrao: Button { id: handles::resolve(ui, root, "btnProcessosPadrao", "Button", &mut problems) },
            lblProcessos: Label { id: handles::resolve(ui, root, "lblProcessos", "Label", &mut problems) },
            nbProcessos: NumberBox { id: handles::resolve(ui, root, "nbProcessos", "NumberBox", &mut problems) },
            lyMemoria: Layout { id: handles::resolve(ui, root, "lyMemoria", "Layout", &mut problems) },
            lyMemoriaRotulo: Layout { id: handles::resolve(ui, root, "lyMemoriaRotulo", "Layout", &mut problems) },
            btnMemoriaPadrao: Button { id: handles::resolve(ui, root, "btnMemoriaPadrao", "Button", &mut problems) },
            lblMemoria: Label { id: handles::resolve(ui, root, "lblMemoria", "Label", &mut problems) },
            cbMemoria: ComboBox { id: handles::resolve(ui, root, "cbMemoria", "ComboBox", &mut problems) },
            lySomarEconomia: Layout { id: handles::resolve(ui, root, "lySomarEconomia", "Layout", &mut problems) },
            lySomarLotes: Layout { id: handles::resolve(ui, root, "lySomarLotes", "Layout", &mut problems) },
            lySomarLotesRotulo: Layout { id: handles::resolve(ui, root, "lySomarLotesRotulo", "Layout", &mut problems) },
            btnSomarLotesPadrao: Button { id: handles::resolve(ui, root, "btnSomarLotesPadrao", "Button", &mut problems) },
            lblSomarLotes: Label { id: handles::resolve(ui, root, "lblSomarLotes", "Label", &mut problems) },
            nbSomarLotes: NumberBox { id: handles::resolve(ui, root, "nbSomarLotes", "NumberBox", &mut problems) },
            lyEconomia: Layout { id: handles::resolve(ui, root, "lyEconomia", "Layout", &mut problems) },
            lyEconomiaRotulo: Layout { id: handles::resolve(ui, root, "lyEconomiaRotulo", "Layout", &mut problems) },
            btnEconomiaPadrao: Button { id: handles::resolve(ui, root, "btnEconomiaPadrao", "Button", &mut problems) },
            lblEconomia: Label { id: handles::resolve(ui, root, "lblEconomia", "Label", &mut problems) },
            cbEconomia: ComboBox { id: handles::resolve(ui, root, "cbEconomia", "ComboBox", &mut problems) },
            btnTreinoPadroes: Button { id: handles::resolve(ui, root, "btnTreinoPadroes", "Button", &mut problems) },
            lyAcoes: Layout { id: handles::resolve(ui, root, "lyAcoes", "Layout", &mut problems) },
            btnTreinar: Button { id: handles::resolve(ui, root, "btnTreinar", "Button", &mut problems) },
            btnParar: Button { id: handles::resolve(ui, root, "btnParar", "Button", &mut problems) },
            btnAbrirPasta: Button { id: handles::resolve(ui, root, "btnAbrirPasta", "Button", &mut problems) },
            lyDireita: Layout { id: handles::resolve(ui, root, "lyDireita", "Layout", &mut problems) },
            lyProgresso: Layout { id: handles::resolve(ui, root, "lyProgresso", "Layout", &mut problems) },
            lblEtapa: Label { id: handles::resolve(ui, root, "lblEtapa", "Label", &mut problems) },
            pbTreino: ProgressBar { id: handles::resolve(ui, root, "pbTreino", "ProgressBar", &mut problems) },
            lblTempo: Label { id: handles::resolve(ui, root, "lblTempo", "Label", &mut problems) },
            lyGrafico: Layout { id: handles::resolve(ui, root, "lyGrafico", "Layout", &mut problems) },
            chtMetricas: Chart { id: handles::resolve(ui, root, "chtMetricas", "Chart", &mut problems) },
            lblComoLer: Label { id: handles::resolve(ui, root, "lblComoLer", "Label", &mut problems) },
            lblLegenda: Label { id: handles::resolve(ui, root, "lblLegenda", "Label", &mut problems) },
            memLog: Memo { id: handles::resolve(ui, root, "memLog", "Memo", &mut problems) },
            tmTempo: Timer { id: handles::resolve(ui, root, "tmTempo", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraTreino não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraTreinoComponents {
            form: instance.form,
            sbConfig: instance.sbConfig,
            gbTreino: instance.gbTreino,
            lyModeloRotulo: instance.lyModeloRotulo,
            btnModeloPadrao: instance.btnModeloPadrao,
            lblModelo: instance.lblModelo,
            cbModelo: instance.cbModelo,
            lyEpocasTaxa: instance.lyEpocasTaxa,
            lyEpocas: instance.lyEpocas,
            lyEpocasRotulo: instance.lyEpocasRotulo,
            btnEpocasPadrao: instance.btnEpocasPadrao,
            lblEpocas: instance.lblEpocas,
            nbEpocas: instance.nbEpocas,
            lyTaxa: instance.lyTaxa,
            lyTaxaRotulo: instance.lyTaxaRotulo,
            btnTaxaPadrao: instance.btnTaxaPadrao,
            lblTaxa: instance.lblTaxa,
            nbTaxa: instance.nbTaxa,
            lyTamanhoDisp: instance.lyTamanhoDisp,
            lyTamanhoImagem: instance.lyTamanhoImagem,
            lyTamanhoImagemRotulo: instance.lyTamanhoImagemRotulo,
            btnTamanhoImagemPadrao: instance.btnTamanhoImagemPadrao,
            lblTamanhoImagem: instance.lblTamanhoImagem,
            cbTamanhoImagem: instance.cbTamanhoImagem,
            lyDispositivo: instance.lyDispositivo,
            lyDispositivoRotulo: instance.lyDispositivoRotulo,
            btnDispositivoPadrao: instance.btnDispositivoPadrao,
            lblDispositivo: instance.lblDispositivo,
            cbDispositivo: instance.cbDispositivo,
            lyPararValidar: instance.lyPararValidar,
            lyParar: instance.lyParar,
            lyPararRotulo: instance.lyPararRotulo,
            btnPararPadrao: instance.btnPararPadrao,
            lblParar: instance.lblParar,
            nbParar: instance.nbParar,
            lyValidar: instance.lyValidar,
            lyValidarRotulo: instance.lyValidarRotulo,
            btnValidarPadrao: instance.btnValidarPadrao,
            lblValidar: instance.lblValidar,
            nbValidar: instance.nbValidar,
            lyDesempenho: instance.lyDesempenho,
            lyModoDesempenho: instance.lyModoDesempenho,
            lyDesempenhoRotulo: instance.lyDesempenhoRotulo,
            btnDesempenhoPadrao: instance.btnDesempenhoPadrao,
            lblDesempenho: instance.lblDesempenho,
            cbDesempenho: instance.cbDesempenho,
            lyPrecisao: instance.lyPrecisao,
            lyPrecisaoRotulo: instance.lyPrecisaoRotulo,
            btnPrecisaoPadrao: instance.btnPrecisaoPadrao,
            lblPrecisao: instance.lblPrecisao,
            cbPrecisao: instance.cbPrecisao,
            lyLoteProcessos: instance.lyLoteProcessos,
            lyLote: instance.lyLote,
            lyLoteRotulo: instance.lyLoteRotulo,
            btnLotePadrao: instance.btnLotePadrao,
            lblLote: instance.lblLote,
            nbLote: instance.nbLote,
            lyProcessos: instance.lyProcessos,
            lyProcessosRotulo: instance.lyProcessosRotulo,
            btnProcessosPadrao: instance.btnProcessosPadrao,
            lblProcessos: instance.lblProcessos,
            nbProcessos: instance.nbProcessos,
            lyMemoria: instance.lyMemoria,
            lyMemoriaRotulo: instance.lyMemoriaRotulo,
            btnMemoriaPadrao: instance.btnMemoriaPadrao,
            lblMemoria: instance.lblMemoria,
            cbMemoria: instance.cbMemoria,
            lySomarEconomia: instance.lySomarEconomia,
            lySomarLotes: instance.lySomarLotes,
            lySomarLotesRotulo: instance.lySomarLotesRotulo,
            btnSomarLotesPadrao: instance.btnSomarLotesPadrao,
            lblSomarLotes: instance.lblSomarLotes,
            nbSomarLotes: instance.nbSomarLotes,
            lyEconomia: instance.lyEconomia,
            lyEconomiaRotulo: instance.lyEconomiaRotulo,
            btnEconomiaPadrao: instance.btnEconomiaPadrao,
            lblEconomia: instance.lblEconomia,
            cbEconomia: instance.cbEconomia,
            btnTreinoPadroes: instance.btnTreinoPadroes,
            lyAcoes: instance.lyAcoes,
            btnTreinar: instance.btnTreinar,
            btnParar: instance.btnParar,
            btnAbrirPasta: instance.btnAbrirPasta,
            lyDireita: instance.lyDireita,
            lyProgresso: instance.lyProgresso,
            lblEtapa: instance.lblEtapa,
            pbTreino: instance.pbTreino,
            lblTempo: instance.lblTempo,
            lyGrafico: instance.lyGrafico,
            chtMetricas: instance.chtMetricas,
            lblComoLer: instance.lblComoLer,
            lblLegenda: instance.lblLegenda,
            memLog: instance.memLog,
            tmTempo: instance.tmTempo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraTreino aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraTreino chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraTreinoComponents> {
        ui.form_components(ui.find_path("fraTreino")?)
    }

    /// Cria o fraTreino (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraTreino")
    }

    /// Cria mais um fraTreino dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraTreino`, `fraTreino2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraTreinoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraTreino")?;
        let name = ui.free_name_in(parent, "fraTreino");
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

    /// Os componentes de uma instância do fraTreino (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraTreinoComponents> {
        ui.form_components(root)
    }

    /// O fraTreino aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraTreino, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraTreino> {
        ui.form_instance(ui.find_path("fraTreino")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraTreino> {
        let form = ui.find_path("fraTreino")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnModeloPadrao" => Some(self.btnModeloPadrao),
            "btnEpocasPadrao" => Some(self.btnEpocasPadrao),
            "btnTaxaPadrao" => Some(self.btnTaxaPadrao),
            "btnTamanhoImagemPadrao" => Some(self.btnTamanhoImagemPadrao),
            "btnDispositivoPadrao" => Some(self.btnDispositivoPadrao),
            "btnPararPadrao" => Some(self.btnPararPadrao),
            "btnValidarPadrao" => Some(self.btnValidarPadrao),
            "btnDesempenhoPadrao" => Some(self.btnDesempenhoPadrao),
            "btnPrecisaoPadrao" => Some(self.btnPrecisaoPadrao),
            "btnLotePadrao" => Some(self.btnLotePadrao),
            "btnProcessosPadrao" => Some(self.btnProcessosPadrao),
            "btnMemoriaPadrao" => Some(self.btnMemoriaPadrao),
            "btnSomarLotesPadrao" => Some(self.btnSomarLotesPadrao),
            "btnEconomiaPadrao" => Some(self.btnEconomiaPadrao),
            "btnTreinoPadroes" => Some(self.btnTreinoPadroes),
            "btnTreinar" => Some(self.btnTreinar),
            "btnParar" => Some(self.btnParar),
            "btnAbrirPasta" => Some(self.btnAbrirPasta),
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
            "chtMetricas" => Some(self.chtMetricas),
            _ => None,
        }
    }

    /// O Chart que disparou o evento (`None` se o `sender` não é um Chart deste form).
    pub fn sender_as_chart(&self, ui: &Ui, sender: ComponentId) -> Option<Chart> {
        self.find_chart(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbModelo" => Some(self.cbModelo),
            "cbTamanhoImagem" => Some(self.cbTamanhoImagem),
            "cbDispositivo" => Some(self.cbDispositivo),
            "cbDesempenho" => Some(self.cbDesempenho),
            "cbPrecisao" => Some(self.cbPrecisao),
            "cbMemoria" => Some(self.cbMemoria),
            "cbEconomia" => Some(self.cbEconomia),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O GroupBox deste form com o nome (`None` se não há um GroupBox com ele).
    pub fn find_group_box(&self, name: &str) -> Option<GroupBox> {
        match name {
            "gbTreino" => Some(self.gbTreino),
            _ => None,
        }
    }

    /// O GroupBox que disparou o evento (`None` se o `sender` não é um GroupBox deste form).
    pub fn sender_as_group_box(&self, ui: &Ui, sender: ComponentId) -> Option<GroupBox> {
        self.find_group_box(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblModelo" => Some(self.lblModelo),
            "lblEpocas" => Some(self.lblEpocas),
            "lblTaxa" => Some(self.lblTaxa),
            "lblTamanhoImagem" => Some(self.lblTamanhoImagem),
            "lblDispositivo" => Some(self.lblDispositivo),
            "lblParar" => Some(self.lblParar),
            "lblValidar" => Some(self.lblValidar),
            "lblDesempenho" => Some(self.lblDesempenho),
            "lblPrecisao" => Some(self.lblPrecisao),
            "lblLote" => Some(self.lblLote),
            "lblProcessos" => Some(self.lblProcessos),
            "lblMemoria" => Some(self.lblMemoria),
            "lblSomarLotes" => Some(self.lblSomarLotes),
            "lblEconomia" => Some(self.lblEconomia),
            "lblEtapa" => Some(self.lblEtapa),
            "lblTempo" => Some(self.lblTempo),
            "lblComoLer" => Some(self.lblComoLer),
            "lblLegenda" => Some(self.lblLegenda),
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
            "lyModeloRotulo" => Some(self.lyModeloRotulo),
            "lyEpocasTaxa" => Some(self.lyEpocasTaxa),
            "lyEpocas" => Some(self.lyEpocas),
            "lyEpocasRotulo" => Some(self.lyEpocasRotulo),
            "lyTaxa" => Some(self.lyTaxa),
            "lyTaxaRotulo" => Some(self.lyTaxaRotulo),
            "lyTamanhoDisp" => Some(self.lyTamanhoDisp),
            "lyTamanhoImagem" => Some(self.lyTamanhoImagem),
            "lyTamanhoImagemRotulo" => Some(self.lyTamanhoImagemRotulo),
            "lyDispositivo" => Some(self.lyDispositivo),
            "lyDispositivoRotulo" => Some(self.lyDispositivoRotulo),
            "lyPararValidar" => Some(self.lyPararValidar),
            "lyParar" => Some(self.lyParar),
            "lyPararRotulo" => Some(self.lyPararRotulo),
            "lyValidar" => Some(self.lyValidar),
            "lyValidarRotulo" => Some(self.lyValidarRotulo),
            "lyDesempenho" => Some(self.lyDesempenho),
            "lyModoDesempenho" => Some(self.lyModoDesempenho),
            "lyDesempenhoRotulo" => Some(self.lyDesempenhoRotulo),
            "lyPrecisao" => Some(self.lyPrecisao),
            "lyPrecisaoRotulo" => Some(self.lyPrecisaoRotulo),
            "lyLoteProcessos" => Some(self.lyLoteProcessos),
            "lyLote" => Some(self.lyLote),
            "lyLoteRotulo" => Some(self.lyLoteRotulo),
            "lyProcessos" => Some(self.lyProcessos),
            "lyProcessosRotulo" => Some(self.lyProcessosRotulo),
            "lyMemoria" => Some(self.lyMemoria),
            "lyMemoriaRotulo" => Some(self.lyMemoriaRotulo),
            "lySomarEconomia" => Some(self.lySomarEconomia),
            "lySomarLotes" => Some(self.lySomarLotes),
            "lySomarLotesRotulo" => Some(self.lySomarLotesRotulo),
            "lyEconomia" => Some(self.lyEconomia),
            "lyEconomiaRotulo" => Some(self.lyEconomiaRotulo),
            "lyAcoes" => Some(self.lyAcoes),
            "lyDireita" => Some(self.lyDireita),
            "lyProgresso" => Some(self.lyProgresso),
            "lyGrafico" => Some(self.lyGrafico),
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
            "memLog" => Some(self.memLog),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbEpocas" => Some(self.nbEpocas),
            "nbTaxa" => Some(self.nbTaxa),
            "nbParar" => Some(self.nbParar),
            "nbValidar" => Some(self.nbValidar),
            "nbLote" => Some(self.nbLote),
            "nbProcessos" => Some(self.nbProcessos),
            "nbSomarLotes" => Some(self.nbSomarLotes),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbTreino" => Some(self.pbTreino),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbConfig" => Some(self.sbConfig),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmTempo" => Some(self.tmTempo),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
