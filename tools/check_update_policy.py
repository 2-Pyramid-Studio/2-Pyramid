#!/usr/bin/env python3
"""校验随 Release 发布的 update-policy.json（更新优先级策略）。

用法：
    python tools/check_update_policy.py update-policy.json --version 2.209.1

这份文件是独立 Release 资产：旧客户端会忽略它；2.209.1+ 的更新器读取它，
把维护者显式设置的 important / safe 意图与旧 tag 优先级合并。
每版发布前必须更新 appliesBelow，避免把上一版的策略原样带到下一版。
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

SEMVER_RE = re.compile(
    r"^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)"
    r"(?:-(?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)"
    r"(?:\.(?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*))*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$"
)
LEVELS = {"optional", "important", "safe"}
LOCALE_KEYS = {"zh-CN", "en-US"}
MAX_BYTES = 16 * 1024


def validate(policy: object, release_version: str) -> list[str]:
    errors: list[str] = []
    if not isinstance(policy, dict):
        return ["顶层必须是 JSON 对象"]
    if policy.get("schema") != 1:
        errors.append("schema 必须是整数 1")
    level = policy.get("level")
    if level not in LEVELS:
        errors.append("level 必须是 optional / important / safe 之一")
    applies_below = policy.get("appliesBelow")
    if not isinstance(applies_below, str) or not SEMVER_RE.match(applies_below):
        errors.append("appliesBelow 必须是合法 SemVer 字符串")
    elif applies_below != release_version:
        errors.append(
            f"appliesBelow={applies_below!r} 与本次发布 {release_version!r} 不一致；"
            "每次发布都应把策略目标更新为本版版本"
        )
    for field in ("title", "message"):
        value = policy.get(field)
        if value is None:
            continue
        if not isinstance(value, dict):
            errors.append(f"{field} 必须是本地化文案对象")
            continue
        unknown = set(value) - LOCALE_KEYS
        if unknown:
            errors.append(f"{field} 含未知语言键: {', '.join(sorted(unknown))}")
        for locale, text in value.items():
            if not isinstance(text, str) or not text.strip():
                errors.append(f"{field}.{locale} 必须是非空字符串")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description="校验 update-policy.json")
    parser.add_argument("path", nargs="?", default="update-policy.json")
    parser.add_argument("--version", required=True, help="本次发布的规范版本")
    args = parser.parse_args()

    path = Path(args.path)
    try:
        raw = path.read_bytes()
    except OSError as exc:
        print(f"[FAIL] 无法读取 {path}: {exc}", file=sys.stderr)
        return 1
    if len(raw) > MAX_BYTES:
        print(f"[FAIL] {path} 超过 {MAX_BYTES} 字节上限（{len(raw)}）", file=sys.stderr)
        return 1
    try:
        policy = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        print(f"[FAIL] {path} 不是合法 UTF-8 JSON: {exc}", file=sys.stderr)
        return 1
    errors = validate(policy, args.version)
    if errors:
        for error in errors:
            print(f"[FAIL] {error}", file=sys.stderr)
        return 1
    print(
        f"[OK] update-policy schema=1 level={policy['level']} "
        f"appliesBelow={policy['appliesBelow']} ({len(raw)} bytes)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
