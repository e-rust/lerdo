//! Os eventos do form fraAvancado: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Avançado: as opções do treino que valem para a tarefa do projeto, por grupo, cada uma
//! com o padrão no nome e a dica. A lista vem de `options::SPECS` (a mesma do MCP).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FraAvancado, FraGrupoOpcoes, FraOpcao};
use crate::options;
use crate::session;
use crate::store::Advanced;

/// O tamanho de uma opção (o fraOpcao) e os espaços entre elas (o FlowLayout do grupo).
/// A largura mínima de uma opção (elas esticam para preencher a linha).
const OPTION_W: f32 = 290.0;
const OPTION_H: f32 = 60.0;
const GAP: f32 = 16.0;
const LINE_GAP: f32 = 10.0;
/// O que o GroupBox ocupa em volta das opções (o título em cima e a margem embaixo).
const GROUP_EXTRA: f32 = 34.0;
/// A largura quando a aba ainda não apareceu.
const FALLBACK_W: f32 = 980.0;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os grupos na tela (saem ao refazer).
    groups: Vec<ComponentId>,
    /// A largura com que a página foi montada.
    width: f32,
    /// O `on_resize` já está ligado.
    resize_bound: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FraAvancado {
    /// Monta as opções do projeto aberto.
    pub fn load(&mut self, ui: &mut Ui) {
        if !self.data.resize_bound {
            self.data.resize_bound = true;
            let form = self.form.id;
            // Outra largura muda o número de colunas (só remonta se mudou mesmo).
            ui.on(self.sbAvancado.id, "on_resize", move |ui, _, _| {
                ui.with_form(form, |f: &mut FraAvancado, ui| f.resized(ui));
            });
        }
        self.build(ui);
    }

    /// A aba apareceu: remonta (os treinos para a destilação podem ter mudado, e a largura).
    pub fn set_active(&mut self, ui: &mut Ui, active: bool) {
        if active {
            self.build(ui);
        }
    }

    /// Com um treino em andamento, as opções ficam só para ler. O Restaurar os padrões só fica
    /// ligado com alguma opção fora do padrão (a dica diz quantas).
    pub fn update_buttons(&mut self, ui: &mut Ui) {
        let project = session::project();
        let changed = options::changed(&project.train.advanced, project.task).len();
        self.btnRestaurarPadroes.set_enabled(ui, !session::training() && changed > 0);
        let hint = match changed {
            0 => "Todas as opções estão no padrão.".to_string(),
            1 => "Volta ao padrão a opção marcada.".to_string(),
            n => format!("Volta ao padrão as {n} opções marcadas."),
        };
        self.btnRestaurarPadroes.set_hint(ui, hint);
    }

    fn resized(&mut self, ui: &mut Ui) {
        let width = crate::gallery::size_of(ui, self.sbAvancado.id).0 - 18.0;
        if width > OPTION_W && (width - self.data.width).abs() > 1.0 {
            self.build(ui);
        }
    }

    fn build(&mut self, ui: &mut Ui) {
        let old = std::mem::take(&mut self.data.groups);
        ui.free_many(&old);
        let project = session::project();
        let task = project.task;
        let specs = options::for_task(task);
        let measured = crate::gallery::size_of(ui, self.sbAvancado.id).0 - 18.0;
        let width = if measured > OPTION_W { measured } else { FALLBACK_W };
        self.data.width = width;
        // 24: o padding do GroupBox dos lados.
        let cols = (((width - 24.0 + GAP) / (OPTION_W + GAP)).floor() as usize).max(1);
        let option_w = ((width - 24.0 - GAP * (cols as f32 - 1.0)) / cols as f32).floor().max(OPTION_W);
        let mut total = 0.0;
        for group in options::GROUPS {
            let in_group: Vec<_> = specs.iter().copied().filter(|s| s.group == *group).collect();
            if in_group.is_empty() {
                continue;
            }
            let Ok(frame) = FraGrupoOpcoes::create_in(ui, self.lyGrupos.id) else { continue };
            frame.gbGrupo.set_caption(ui, *group);
            let rows = in_group.len().div_ceil(cols);
            let flow_h = rows as f32 * (OPTION_H + LINE_GAP) - LINE_GAP;
            frame.flowOpcoes.set_height(ui, f64::from(flow_h));
            frame.form.set_width(ui, f64::from(width));
            frame.form.set_height(ui, f64::from(flow_h + GROUP_EXTRA));
            total += flow_h + GROUP_EXTRA + 12.0;
            for spec in in_group {
                let Ok(option) = FraOpcao::create_in(ui, frame.flowOpcoes.id) else { continue };
                option.form.set_width(ui, f64::from(option_w));
                let value = options::get(&project.train.advanced, spec.key);
                ui.with_form(option.form.id, move |f: &mut FraOpcao, ui| f.setup(ui, spec, task, &value));
            }
            self.data.groups.push(frame.form.id);
        }
        self.lyGrupos.set_height(ui, f64::from(total.max(1.0)));
        self.update_buttons(ui);
    }

    pub fn btnRestaurarPadroes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) -> Result<(), String> {
        let _ = sender;
        if session::training() {
            return Err("Espere o treino terminar para mudar as opções.".into());
        }
        let mut project = session::project();
        project.train.advanced = Advanced::defaults(project.task);
        project.save()?;
        session::change(|p| p.train.advanced = project.train.advanced);
        self.build(ui);
        Ok(())
    }
}
