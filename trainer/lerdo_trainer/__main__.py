"""Entrada: `python -I -m lerdo_trainer env`, `... train --job job.json`, `... predict` ou `... preview`."""

import argparse
import json
import sys
import traceback

from .events import emit


def main() -> int:
    parser = argparse.ArgumentParser(prog="lerdo_trainer")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("env", help="o PyTorch, a GPU e as bibliotecas instaladas")
    train = sub.add_parser("train", help="treina e exporta o ONNX")
    train.add_argument("--job", required=True, help="o job.json gravado pelo app")
    predict = sub.add_parser("predict", help="roda o ONNX em imagens")
    predict.add_argument("--job", required=True, help="o JSON com o onnx, as imagens e o limiar")
    preview = sub.add_parser("preview", help="a prévia das cópias com filtros de uma imagem")
    preview.add_argument("--job", required=True, help="o JSON com a imagem, as caixas e as receitas")
    args = parser.parse_args()

    try:
        if args.command == "env":
            from .envinfo import report

            report()
            return 0

        with open(args.job, encoding="utf-8-sig") as f:  # aceita o BOM de editores do Windows
            job = json.load(f)
        if args.command == "preview":
            from .augment import preview as preview_run

            preview_run(job)
            return 0
        if args.command == "predict":
            from .predict import run as predict_run

            predict_run(job)
            return 0
        task = job.get("task")
        if task == "classification":
            from .classify import run
        elif task == "detection":
            from .detect import run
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
    sys.exit(main())
