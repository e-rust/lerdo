//! As explicações do gráfico do treino: aparecem inteiras ao parar o mouse no título e na legenda.

use aylis::core::{Canvas, Path, PointF, PointerEvent, RectF, Shadow, SizeF, Stroke, TextStyle, Brush};
use lerdo::generated::{ChartSeries, FraTreino};
use lerdo::generated::fratreino::{explain, how_to_read};
use lerdo::store::Task;

/// Só mede (perto da fonte da dica) e guarda os textos desenhados.
#[derive(Default)]
struct Probe(Vec<String>);

impl Canvas for Probe {
    fn save(&mut self) {}
    fn restore(&mut self) {}
    fn translate(&mut self, _: f32, _: f32) {}
    fn scale(&mut self, _: f32, _: f32) {}
    fn rotate(&mut self, _: f32) {}
    fn clip_rect(&mut self, _: RectF) {}
    fn save_layer(&mut self, _: f32) {}
    fn fill_rect(&mut self, _: RectF, _: f32, _: &Brush) {}
    fn stroke_rect(&mut self, _: RectF, _: f32, _: &Stroke) {}
    fn fill_ellipse(&mut self, _: RectF, _: &Brush) {}
    fn stroke_ellipse(&mut self, _: RectF, _: &Stroke) {}
    fn draw_line(&mut self, _: PointF, _: PointF, _: &Stroke) {}
    fn draw_text(&mut self, text: &str, _: RectF, _: &TextStyle) {
        self.0.push(text.to_string());
    }
    fn measure_text(&mut self, text: &str, _: &TextStyle) -> SizeF {
        SizeF::new(text.chars().count() as f32 * 7.0, 16.0)
    }
    fn fill_path(&mut self, _: &Path, _: &Brush) {}
    fn stroke_path(&mut self, _: &Path, _: &Stroke) {}
    fn draw_shadow(&mut self, _: RectF, _: f32, _: &Shadow) {}
}

#[test]
fn dicas_do_grafico_aparecem_inteiras() {
    let mut app = lerdo::app().unwrap();
    let ui = &mut app.ui;
    let form = ui.add_root(aylis::prelude::Form::new("teste", 1100.0, 800.0));
    let frame = FraTreino::create_in(ui, form).unwrap();
    let detection = serde_json::json!({"train_loss": 12.34, "loss_class": 10.87, "loss_position": 10.24, "loss_overlap": 10.46});
    let classification = serde_json::json!({"loss_guess": 10.69, "loss_floor": 10.33});
    let (det, cls) = (Task::Detection, Task::Classification);
    let mut texts = vec![how_to_read(det), how_to_read(cls)];
    texts.extend(["train_loss", "map50_95", "map50"].map(|k| explain(k, det, Some(&detection))));
    texts.extend(["train_loss", "val_loss", "val_acc"].map(|k| explain(k, cls, Some(&classification))));
    let chart = frame.chtMetricas;
    let series = ["a", "b"].map(|name| ChartSeries { name: name.into(), values: vec![1.0, 2.0], ..Default::default() });
    chart.set_series(ui, &series);
    ui.layout();
    ui.paint(form, &mut Probe::default());
    // O segundo item da legenda, na tela.
    let area = ui.absolute_rect(chart.id).unwrap();
    let item = ui.get::<aylis::prelude::Chart>(chart.id).unwrap().legend_items()[1].0;
    let legend = PointF::new(area.x + item.x + item.width / 2.0, area.y + item.y + item.height / 2.0);
    let mut time = 0.0;
    for on_legend in [false, true] {
        for text in &texts {
            let at = if on_legend {
                chart.set_legend_hints(ui, &["outra", text.as_str()]);
                legend
            } else {
                frame.lblComoLer.set_hint(ui, text.clone());
                ui.layout();
                let area = ui.absolute_rect(frame.lblComoLer.id).unwrap();
                PointF::new(area.x + 5.0, area.y + 5.0)
            };
            ui.pointer_move(form, PointerEvent::default());
            ui.pointer_move(form, PointerEvent { position: at, ..Default::default() });
            time += 5.0;
            ui.set_time(time);
            ui.run_timers();
            assert_eq!(ui.visible_hint(form).map(|h| h.0).as_ref(), Some(text));
            let mut probe = Probe::default();
            ui.paint(form, &mut probe);
            let last = text.split_whitespace().last().unwrap();
            assert!(probe.0.last().unwrap().ends_with(last), "a última linha aparece: {:?}", probe.0.last());
        }
    }
    // O clique no item esconde a curva dele, e outro clique mostra de novo.
    for hidden in [true, false] {
        let event = PointerEvent { position: legend, ..Default::default() };
        ui.pointer_down(form, event);
        ui.pointer_up(form, event);
        let now: Vec<bool> = ui.get::<aylis::prelude::Chart>(chart.id).unwrap().data().iter().map(|s| s.hidden).collect();
        assert_eq!(now, [false, hidden]);
    }
}
