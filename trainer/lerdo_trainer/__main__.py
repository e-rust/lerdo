"""Entrada: `python -I -m lerdo_trainer env`, `... train --job job.json`, `... predict`, `... preview`, `... suggest`, `... segment`, `... watch`, `... dataset` ou `... inspect`."""

import argparse
import json
import os
import sys
import traceback
from pathlib import Path

from .events import emit

# As tarefas de tabela: as árvores (LightGBM, XGBoost) e o PyTorch no mesmo processo.
TABLE_TASKS = ("tabular", "forecast", "patterns")


def quiet_openmp() -> None:
    """Os threads parados do OpenMP dormem em vez de girar.

    O PyTorch traz o OpenMP dele, e o LightGBM usa o do Windows: os dois no mesmo processo, com os
    threads girando à espera, brigam pelos núcleos e o treino da árvore fica até 100 vezes mais
    lento (no Adult, 173 s em vez de 2 s). Vale antes de importar qualquer um dos dois.
    """
    os.environ.setdefault("OMP_WAIT_POLICY", "PASSIVE")
    os.environ.setdefault("KMP_BLOCKTIME", "0")


def _onnx_task(job: dict) -> str:
    """A tarefa do ONNX de uma tabela, pelo `.json` ao lado (a Tabela ou a Série no tempo)."""
    try:
        meta = Path(job["onnx"]).with_suffix(".json")
        return json.loads(meta.read_text(encoding="utf-8")).get("task") or ""
    except (KeyError, OSError, ValueError):
        return ""


def main() -> int:
    parser = argparse.ArgumentParser(prog="lerdo_trainer")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("env", help="o PyTorch, a GPU e as bibliotecas instaladas")
    train = sub.add_parser("train", help="treina e exporta o ONNX")
    train.add_argument("--job", required=True, help="o job.json gravado pelo app")
    predict = sub.add_parser("predict", help="roda o ONNX em imagens ou numa tabela (o job com `source`)")
    predict.add_argument("--job", required=True, help="o JSON com o onnx, as imagens e o limiar")
    preview = sub.add_parser("preview", help="a prévia das cópias com filtros de uma imagem")
    preview.add_argument("--job", required=True, help="o JSON com a imagem, as caixas e as receitas")
    suggest = sub.add_parser("suggest", help="caixas sugeridas para anotar (o modelo do projeto, OWLv2, Grounding DINO)")
    suggest.add_argument("--job", required=True, help="o JSON com a fonte, as imagens, as classes e as perguntas")
    segment = sub.add_parser("segment", help="o SAM contorna o objeto clicado (os pedidos chegam pela entrada)")
    segment.add_argument("--job", required=True, help="o JSON com o modelo e o dispositivo")
    watch = sub.add_parser("watch", help="o modelo num vídeo ou numa câmera ao vivo, com o rastreamento e os alertas")
    watch.add_argument("--job", required=True, help="o JSON com o onnx, a fonte, a regra dos alertas e a pasta das fotos")
    dataset = sub.add_parser("dataset", help="baixa um dataset do Hugging Face no formato de um projeto")
    dataset.add_argument("--job", required=True, help="o JSON com o dataset, a pasta, a tarefa e o limite")
    inspect = sub.add_parser("inspect", help="lê uma tabela (CSV, Excel, Parquet, SQLite): os tipos, o resumo e os avisos")
    inspect.add_argument("--job", required=True, help="o JSON com a fonte, a coluna a prever e os tipos escolhidos")
    args = parser.parse_args()

    try:
        if args.command == "env":
            from .envinfo import report

            report()
            return 0

        with open(args.job, encoding="utf-8-sig") as f:  # aceita o BOM de editores do Windows
            job = json.load(f)
        if job.get("task") in TABLE_TASKS or job.get("source") or args.command == "inspect":
            quiet_openmp()
        if args.command == "preview":
            from .augment import preview as preview_run

            preview_run(job)
            return 0
        if args.command == "predict" and job.get("source"):
            task = _onnx_task(job)
            if task == "forecast":
                from .forecast import run_predict
            elif task == "patterns":
                from .patterns import run_predict
            else:
                from .tabular import run_predict

            run_predict(job)
            return 0
        if args.command == "predict":
            from .predict import run as predict_run

            predict_run(job)
            return 0
        if args.command == "inspect":
            from .tabdata import run_inspect

            run_inspect(job)
            return 0
        if args.command == "dataset":
            from .hubdata import run as dataset_run

            dataset_run(job)
            return 0
        if args.command == "watch":
            from .watch import run as watch_run

            watch_run(job)
            return 0
        if args.command == "segment":
            from .segment import run as segment_run

            segment_run(job)
            return 0
        if args.command == "suggest":
            from .suggest import run as suggest_run

            suggest_run(job)
            return 0
        task = job.get("task")
        from . import groups

        groups.configure((job.get("train") or {}).get("split_group", "video"))
        if task in ("classification", "multilabel"):
            from .classify import run
        elif task in ("detection", "segmentation", "keypoints"):
            from .detect import run
        elif task == "anomaly":
            from .anomaly import run
        elif task == "similarity":
            from .similarity import run
        elif task == "motion":
            from .motion import run
        elif task == "tabular":
            from .tabular import run
        elif task == "forecast":
            from .forecast import run
        elif task == "patterns":
            from .patterns import run
        else:
            raise ValueError(f"tarefa desconhecida: {task!r}")
        run(job)
        return 0
    except KeyboardInterrupt:
        emit("error", message="Interrompido.", detail="")
        return 130
    except Exception as exc:  # noqa: BLE001 - tudo vira evento para o app mostrar
        emit("error", message=str(exc) or type(exc).__name__, detail=traceback.format_exc())
        return 1


if __name__ == "__main__":
    code = main()
    # Sai já: uma thread que ainda espera (a leitura das imagens, por exemplo) não segura o
    # processo depois de um erro, e o app vê o fim.
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(code)
