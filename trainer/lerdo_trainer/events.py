"""Os eventos para o app: uma linha `@@lerdo {json}` por evento na saída padrão.

As bibliotecas (RF-DETR, Lightning, timm) também escrevem na saída padrão, então o prefixo
separa o que é evento do que é log. O JSON sai só em ASCII, para não depender da página de
código do console no Windows.

Tipos:
- `stage`: a etapa atual (`{"stage": "prepare" | "train" | "export" | "verify", "message"}`);
- `progress`: o andamento dentro da época (`epoch`, `epochs`, `step`, `steps`, `loss`);
- `metric`: o fim de uma época (`epoch`, `epochs` e as métricas da tarefa);
- `env`: o ambiente (`torch`, `device`, `gpu`...);
- `dataset`: o resumo dos dados (`classes`, `train`, `val`);
- `done`: terminou (`onnx`, `metadata`);
- `error`: falhou (`message`, `detail`).
"""

import json
import math
import sys
import time

PREFIX = "@@lerdo "


def _finite(value):
    """NaN e infinito viram `null`: o JSON não tem esses números e o app recusaria a linha."""
    if isinstance(value, float) and not math.isfinite(value):
        return None
    if isinstance(value, dict):
        return {k: _finite(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_finite(v) for v in value]
    return value


def emit(kind: str, **data) -> None:
    data["type"] = kind
    sys.stdout.write(PREFIX + json.dumps(_finite(data), allow_nan=False) + "\n")
    sys.stdout.flush()


class Throttle:
    """Deixa passar no máximo um evento a cada `interval` segundos (o progresso por passo)."""

    def __init__(self, interval: float = 0.5):
        self.interval = interval
        self.last = 0.0

    def ready(self) -> bool:
        now = time.monotonic()
        if now - self.last >= self.interval:
            self.last = now
            return True
        return False
