"""Antes de qualquer import do PyTorch ou do LightGBM: os threads parados do OpenMP dormem.

O worker faz o mesmo (`lerdo_trainer.__main__.quiet_openmp`); sem isso, com os dois no mesmo
processo, o LightGBM fica dezenas de vezes mais lento.
"""

import os

os.environ.setdefault("OMP_WAIT_POLICY", "PASSIVE")
os.environ.setdefault("KMP_BLOCKTIME", "0")
