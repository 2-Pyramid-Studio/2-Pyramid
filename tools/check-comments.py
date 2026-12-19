#!/usr/bin/env python3
"""代码注释规范检查（默认只警告，不阻断）。

用法：
    python tools/check-comments.py
    python tools/check-comments.py --strict          # 有发现时返回 1
    python tools/check-comments.py --max-block 10    # 连续注释块上限

检查项：
  * 内部章节引用（§9.x）；
  * “旧实现 / 旧闭包 / 旧管线 / 旧转换器”等历史实现叙述；
  * 第一人称与“实测”过程叙述；
  * 注释掉的代码；
  * 过长的连续注释块。

规则说明见 docs/comment-style.md。脚本只做提示，是否保留某条注释由人工判断。
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

EXTENSIONS = {
    ".rs", ".ts", ".vue", ".css", ".html", ".py", ".ps1", ".mjs", ".js", ".yml", ".yaml"
}
SKIP_DIRS = {"node_modules", "target", "dist", "release", ".git", ".worktrees", "_local", "docs", ".mc-cache"}

PATTERNS = {
    "section-ref": re.compile(r"§\d"),
    "historical-impl": re.compile(r"旧实现|旧闭包|旧管线|旧转换器|旧函数|旧表|对应旧|复刻旧|converters/"),
    "first-person": re.compile(r"我(?:们|发现|猜|认为|自己的)?"),
    "measured-narrative": re.compile(r"实测"),
}
COMMENTED_CODE_PREFIX = re.compile(
    r"^\s*(?:(?:let|if|for|while|match|fn|return|const|var|function|class)\b|[A-Za-z_][\w.]*\()"
)


def is_comment_line(line: str, ext: str, state: dict) -> bool:
    s = line.strip()
    if not s:
        return False

    if ext in {".rs", ".ts", ".vue", ".css", ".html", ".mjs", ".js"}:
        if state["c_block"]:
            if "*/" in s:
                state["c_block"] = False
            return True
        if state["html_block"]:
            if "-->" in s:
                state["html_block"] = False
            return True
        if s.startswith("//"):
            return True
        if s.startswith("/*"):
            if "*/" not in s:
                state["c_block"] = True
            return True
        if s.startswith("<!--"):
            if "-->" not in s:
                state["html_block"] = True
            return True
        return False

    # Python / PowerShell / YAML
    return s.startswith("#")


def strip_comment(line: str) -> str:
    s = line.strip()
    for marker in ("//!", "///", "//", "/*", "*/", "*", "<!--", "-->", "#"):
        if s.startswith(marker):
            s = s[len(marker):].strip()
            break
    return s


def scan_file(path: Path, max_block: int) -> list[tuple[int, str, str]]:
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except (UnicodeDecodeError, OSError):
        return []

    ext = path.suffix.lower()
    state = {"c_block": False, "html_block": False}
    findings: list[tuple[int, str, str]] = []
    block_start = 0
    block_len = 0
    in_code_fence = False

    def flush_block():
        nonlocal block_start, block_len
        if block_len > max_block:
            findings.append(
                (block_start, "long-block", f"连续注释块 {block_len} 行（上限 {max_block}）")
            )
        block_start = 0
        block_len = 0

    for lineno, line in enumerate(lines, 1):
        if is_comment_line(line, ext, state):
            if block_len == 0:
                block_start = lineno
            block_len += 1
            text = strip_comment(line)
            if text.startswith("```"):
                in_code_fence = not in_code_fence
            matched = False
            for name, pattern in PATTERNS.items():
                if pattern.search(text):
                    findings.append((lineno, name, text[:120]))
                    matched = True
                    break
            if (
                not matched
                and not in_code_fence
                and COMMENTED_CODE_PREFIX.search(text)
                and text.rstrip().endswith((";", "{", "}", "=", ",", "?", ")", "]", '"', "'"))
            ):
                findings.append((lineno, "commented-code", text[:120]))
        else:
            flush_block()
            in_code_fence = False
    flush_block()
    return findings


def main() -> int:
    parser = argparse.ArgumentParser(description="代码注释规范检查（默认 warn-only）")
    parser.add_argument("--strict", action="store_true", help="有发现时返回非零")
    parser.add_argument("--max-block", type=int, default=12, help="连续注释块行数上限（默认 12）")
    args = parser.parse_args()

    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass

    files = []
    for path in ROOT.rglob("*"):
        if not path.is_file() or path.suffix.lower() not in EXTENSIONS:
            continue
        if any(part in SKIP_DIRS for part in path.relative_to(ROOT).parts):
            continue
        files.append(path)
    files.sort()

    counts: dict[str, int] = {}
    findings = []
    for path in files:
        try:
            file_findings = scan_file(path, args.max_block)
        except OSError:
            continue
        for lineno, kind, text in file_findings:
            counts[kind] = counts.get(kind, 0) + 1
            findings.append((path.relative_to(ROOT), lineno, kind, text))

    for path, lineno, kind, text in findings:
        print(f"{path}:{lineno}: [{kind}] {text}")

    print(f"\n扫描 {len(files)} 个源码文件，发现 {len(findings)} 条提示。")
    for kind, count in sorted(counts.items()):
        print(f"  {kind}: {count}")
    if args.strict and findings:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
