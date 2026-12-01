"""O treino do Lerdo: classificação (timm) e detecção (RF-DETR), com o ONNX no fim.

O app em Rust roda `python -I -m lerdo_trainer <comando> --job job.json` e lê a saída:
cada linha que começa com `@@lerdo ` é um evento em JSON (veja `events.py`); o resto é
o log das bibliotecas, mostrado como texto.
"""

__version__ = "0.1.0"
