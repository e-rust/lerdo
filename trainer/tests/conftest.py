"""Antes de qualquer import do PyTorch ou do LightGBM: os threads parados do OpenMP dormem.

O worker faz o mesmo (`lerdo_trainer.__main__.quiet_openmp`); sem isso, com os dois no mesmo
processo, o LightGBM fica dezenas de vezes mais lento.
"""

import os
import sys
from pathlib import Path

# O pacote do repositório, e não a cópia que o app instala no Python dele (`runtime/python/trainer`).
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

os.environ.setdefault("OMP_WAIT_POLICY", "PASSIVE")
os.environ.setdefault("KMP_BLOCKTIME", "0")
