//! O tempo restante de um treino, estimado pelo ritmo das épocas.
//!
//! Na primeira época vale o ritmo dos passos. Depois, o tempo das épocas inteiras (com a
//! validação), sem a primeira assim que houver outra: ela prepara a GPU e demora mais.
//! Todos os tempos são em segundos desde o começo do treino.

/// Quantas épocas recentes entram na média.
const WINDOW: usize = 5;
/// Antes disto, o ritmo dos passos da primeira época ainda engana.
const WARMUP: f64 = 5.0;

#[derive(Default, Debug)]
pub struct Eta {
    epochs: f64,
    /// As épocas feitas antes de retomar: ficam fora da conta.
    skip: f64,
    /// Quando cada época terminou (`ends[0]`: o começo da primeira).
    ends: Vec<f64>,
    /// O primeiro e o último passo vistos na primeira época: o tempo e a fração dela.
    first: Option<(f64, f64)>,
    last: Option<(f64, f64)>,
    /// O fim das épocas, e quanto o resto (gerar e conferir o ONNX) deve levar.
    finishing: Option<f64>,
    tail: f64,
}

impl Eta {
    /// `tail`: quanto deve levar o que vem depois da última época.
    pub fn new(tail: f64) -> Self {
        Self { tail, ..Self::default() }
    }

    /// O treino retomado segue depois da época `done`.
    pub fn resumed(&mut self, done: f64) {
        self.skip = done;
    }

    /// Um passo: a época (a partir de 1) e quanto dela já foi (de 0 a 1).
    pub fn progress(&mut self, time: f64, epoch: f64, epochs: f64, fraction: f64) {
        let epoch = epoch - self.skip;
        self.epochs = epochs - self.skip;
        self.reached(time, epoch - 1.0);
        if epoch <= 1.0 {
            self.first.get_or_insert((time, fraction));
            self.last = Some((time, fraction));
        }
    }

    /// Uma época terminou (o aviso pode chegar atrasado: vale o primeiro sinal de cada uma).
    pub fn epoch_done(&mut self, time: f64, epoch: f64, epochs: f64) {
        if epoch > self.skip {
            self.epochs = epochs - self.skip;
            self.reached(time, epoch - self.skip);
        }
    }

    fn reached(&mut self, time: f64, done: f64) {
        while self.ends.len() <= done.max(0.0) as usize {
            self.ends.push(time);
        }
    }

    /// As épocas acabaram: falta gerar e conferir o ONNX.
    pub fn finishing(&mut self, time: f64) {
        self.finishing.get_or_insert(time);
    }

    /// Os segundos que faltam (`None`: ainda não dá para saber).
    pub fn remaining(&self, time: f64) -> Option<f64> {
        if let Some(start) = self.finishing {
            return Some((self.tail - (time - start)).max(0.0));
        }
        let done = self.ends.len().checked_sub(1)?;
        let epoch = match done {
            0 => {
                let ((t0, f0), (t1, f1)) = (self.first?, self.last?);
                if t1 - t0 < WARMUP || f1 <= f0 {
                    return None;
                }
                (t1 - t0) / (f1 - f0)
            }
            1 => self.ends[1] - self.ends[0],
            _ => {
                let from = done.saturating_sub(WINDOW).max(1);
                (self.ends[done] - self.ends[from]) / (done - from) as f64
            }
        };
        let left = (self.epochs - done as f64).max(0.0);
        // A época em andamento desconta o que já passou dela, até ela inteira.
        let current = if left > 0.0 { (time - self.ends[done]).clamp(0.0, epoch) } else { 0.0 };
        Some(epoch * left - current + self.tail)
    }
}
