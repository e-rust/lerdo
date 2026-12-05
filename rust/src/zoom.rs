//! O zoom de uma imagem mostrada inteira (`contain`) numa área: a escala e o deslocamento da
//! folha, que tem o tamanho da área e leva a imagem e as caixas juntas.

/// A ampliação máxima.
pub const MAX: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Self { scale: 1.0, x: 0.0, y: 0.0 }
    }
}

impl Zoom {
    /// Amplia em volta do ponto `at`, que fica no lugar.
    pub fn around(&mut self, at: (f32, f32), factor: f32) {
        let new = (self.scale * factor).clamp(1.0, MAX);
        let ratio = new / self.scale;
        self.x = at.0 - (at.0 - self.x) * ratio;
        self.y = at.1 - (at.1 - self.y) * ratio;
        self.scale = new;
    }

    /// Não deixa a imagem sair da área: a que cabe fica no meio, a maior não abre vão na borda.
    pub fn keep_inside(&mut self, area: (f32, f32), image: Option<(u32, u32)>) {
        let (w, h) = image.filter(|(w, h)| *w > 0 && *h > 0).map_or(area, |(w, h)| {
            let fit = (area.0 / w as f32).min(area.1 / h as f32);
            (w as f32 * fit, h as f32 * fit)
        });
        let axis = |offset: f32, area: f32, shown: f32| {
            // A faixa vazia antes da imagem, dentro da folha.
            let band = self.scale * (area - shown) / 2.0;
            let len = self.scale * shown;
            let start = if len <= area { (area - len) / 2.0 } else { (offset + band).clamp(area - len, 0.0) };
            start - band
        };
        let (x, y) = (axis(self.x, area.0, w), axis(self.y, area.1, h));
        (self.x, self.y) = (x, y);
    }
}
