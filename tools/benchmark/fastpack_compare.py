#!/usr/bin/env python3
"""Black-box conversion benchmark: 2-Pyramid CLI vs Fast-Pack CLI.

This script only executes already-built binaries; it does not import either
project's source or embed GPL data. Use the same input pack, target version,
fresh output directories, and repeat count for both tools. Results are written
as JSON and printed as a compact table.

Example (Windows):
  python tools/benchmark/fastpack_compare.py ^
    --pack path\\to\\pack.zip ^
    --target 1.21.4 ^
    --two-pyramid-cli src-tauri\\target\\release\\2-pyramid-cli.exe ^
    --fast-pack-cli path\\to\\fast-pack-cli.exe ^
    --runs 5 --out tools\\benchmark\\fastpack-result.json
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import tempfile
import time
from pathlib import Path
from typing import Any


def dir_size(path: Path) -> int:
    if path.is_file():
        return path.stat().st_size
    if not path.is_dir():
        return 0
    return sum(item.stat().st_size for item in path.rglob("*") if item.is_file())


def run_tool(command: list[str], cwd: Path) -> float:
    started = time.perf_counter()
    subprocess.run(command, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    return time.perf_counter() - started


def one_round(tool: str, args: argparse.Namespace, work: Path) -> dict[str, Any]:
    if tool == "2-pyramid":
        out_dir = work / "two-pyramid-out"
        out_dir.mkdir(parents=True, exist_ok=True)
        report = work / "two-pyramid-report.json"
        command = [
            args.two_pyramid_cli,
            "--convert",
            str(args.pack),
            "--to",
            args.target,
            "--out",
            str(out_dir),
            "--report",
            str(report),
        ]
        elapsed = run_tool(command, args.cwd)
        output = out_dir
    else:
        output = work / "fast-pack-out.zip"
        report = work / "fast-pack-report.json"
        command = [
            args.fast_pack_cli,
            str(args.pack),
            str(output),
            "--to",
            args.target,
            "--quiet",
            "--report-json",
            str(report),
        ]
        elapsed = run_tool(command, args.cwd)
    return {
        "tool": tool,
        "elapsed_s": elapsed,
        "output_exists": output.exists(),
        "output_bytes": dir_size(output),
        "output": str(output),
        "report": str(report) if report.exists() else None,
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--pack", required=True, type=Path)
    parser.add_argument("--target", required=True)
    parser.add_argument("--two-pyramid-cli", required=True)
    parser.add_argument("--fast-pack-cli", required=True)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cwd", type=Path, default=Path.cwd())
    args = parser.parse_args()

    results: dict[str, list[dict[str, Any]]] = {"2-pyramid": [], "fast-pack": []}
    for round_index in range(args.runs):
        for tool in ("2-pyramid", "fast-pack"):
            with tempfile.TemporaryDirectory(
                prefix=f"2pyr-bench-{round_index}-{tool}-", ignore_cleanup_errors=True
            ) as temporary:
                work = Path(temporary)
                args.cwd.mkdir(parents=True, exist_ok=True)
                results[tool].append(one_round(tool, args, work))

    summary = {}
    for tool, rounds in results.items():
        times = [item["elapsed_s"] for item in rounds]
        summary[tool] = {
            "runs": len(rounds),
            "median_s": statistics.median(times) if times else None,
            "min_s": min(times) if times else None,
            "max_s": max(times) if times else None,
            "success": all(item["output_exists"] for item in rounds),
            "output_bytes": rounds[-1]["output_bytes"] if rounds else None,
        }

    payload = {
        "pack": str(args.pack),
        "target": args.target,
        "runs": args.runs,
        "summary": summary,
        "rounds": results,
    }
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")

    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
