#!/usr/bin/env python3
"""2-Pyramid 版本与 BUILD 单一真源（规范见 docs/version-build-spec.md）。

用法：
    python tools/versioning.py show
    python tools/versioning.py show --variant store --origin local
    python tools/versioning.py build --variant direct --origin actions --grouped

规范摘要：
    版本：MAJOR.MINOR.PATCH[-beta.N]
    BUILD = [BASE 5位][STAGE 2位][VARIANT 2位][ORIGIN 1位]
    BASE = 20000 + minor*10 + patch
    STAGE: beta.N → N；正式版 → 99
    VARIANT: direct→01，store→02，direct-arm64→03，store-arm64→04
    ORIGIN: actions→1，local→2

历史五位 BUILD（如 2.209.1 → 22091）保持只读兼容；新发布从 2.210.0-beta.1
开始使用十位编码。BUILD 只作追溯，更新顺序由完整 SemVer 决定。
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

ROOT = Path(__file__).resolve().parent.parent
VERSION_FILE = ROOT / "version.json"

SEMVER_RE = re.compile(
    r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$"
)

VARIANTS = {
    "direct": 1,
    "store": 2,
    "direct-arm64": 3,
    "store-arm64": 4,
}
ORIGINS = {"actions": 1, "local": 2}
MIN_MINOR = 200
MAX_MINOR = 299
MAX_PATCH = 9
MAX_BETA = 98


@dataclass(frozen=True)
class ParsedVersion:
    major: int
    minor: int
    patch: int
    prerelease: tuple[str, ...] = ()
    build_metadata: tuple[str, ...] = ()

    @property
    def core(self) -> str:
        return f"{self.major}.{self.minor}.{self.patch}"

    @property
    def is_prerelease(self) -> bool:
        return bool(self.prerelease)

    @property
    def text(self) -> str:
        out = self.core
        if self.prerelease:
            out += "-" + ".".join(self.prerelease)
        if self.build_metadata:
            out += "+" + ".".join(self.build_metadata)
        return out


def parse_version(value: str) -> ParsedVersion:
    match = SEMVER_RE.match(value.strip())
    if not match:
        raise ValueError(f"不是合法 SemVer: {value!r}")
    major, minor, patch = (int(match.group(i)) for i in (1, 2, 3))
    pre = tuple(match.group(4).split(".")) if match.group(4) else ()
    meta = tuple(match.group(5).split(".")) if match.group(5) else ()
    return ParsedVersion(major, minor, patch, pre, meta)


def is_valid_version(value: str) -> bool:
    try:
        parse_version(value)
        return True
    except ValueError:
        return False


def is_prerelease(value: str) -> bool:
    return parse_version(value).is_prerelease


def pep440(value: str) -> str:
    """npm/Cargo 的 SemVer → Python 绑定的 PEP 440 版本。"""
    parsed = parse_version(value)
    if not parsed.prerelease:
        return parsed.core
    pre = parsed.prerelease
    if len(pre) == 2 and pre[0] == "beta" and pre[1].isdigit():
        return f"{parsed.core}b{int(pre[1])}"
    raise ValueError(f"无法把 prerelease 映射为 PEP 440: {value!r}")


def msix_numeric(value: str) -> str:
    """MSIX Identity 只能是四段数字；仅正式版允许提交 Store。"""
    parsed = parse_version(value)
    if parsed.prerelease:
        raise ValueError("Beta / prerelease 版本不能生成 Store 身份版本")
    return f"{parsed.major}.{parsed.minor}.{parsed.patch}.0"


def stage_code(value: str) -> int:
    parsed = parse_version(value)
    if not parsed.prerelease:
        return 99
    pre = parsed.prerelease
    if len(pre) != 2 or pre[0] != "beta":
        raise ValueError(f"BUILD 只支持 -beta.N，收到: {value!r}")
    if not pre[1].isdigit() or str(int(pre[1])) != pre[1]:
        raise ValueError(f"Beta 序号必须是 1–98 的无前导零数字: {value!r}")
    number = int(pre[1])
    if not 1 <= number <= MAX_BETA:
        raise ValueError(f"Beta 序号必须在 1–{MAX_BETA}: {value!r}")
    return number


def base_code(value: str) -> int:
    parsed = parse_version(value)
    if parsed.major != 2:
        raise ValueError("当前 BUILD 规范仅定义 major=2")
    if not MIN_MINOR <= parsed.minor <= MAX_MINOR:
        raise ValueError(f"BUILD 规范当前支持 minor {MIN_MINOR}–{MAX_MINOR}")
    if not 0 <= parsed.patch <= MAX_PATCH:
        raise ValueError(f"BUILD 规范要求 patch 0–{MAX_PATCH}；patch ≥10 请提升 minor")
    return 20000 + parsed.minor * 10 + parsed.patch


def derive_build(
    value: str,
    variant: Literal["direct", "store", "direct-arm64", "store-arm64"] = "direct",
    origin: Literal["actions", "local"] = "actions",
) -> dict[str, int | str]:
    if variant not in VARIANTS:
        raise ValueError(f"未知 variant: {variant}")
    if origin not in ORIGINS:
        raise ValueError(f"未知 origin: {origin}")
    base = base_code(value)
    stage = stage_code(value)
    variant_code = VARIANTS[variant]
    origin_code = ORIGINS[origin]
    number = base * 100000 + stage * 1000 + variant_code * 10 + origin_code
    return {
        "version": value,
        "base": base,
        "stage": stage,
        "variant": variant,
        "variantCode": variant_code,
        "origin": origin,
        "originCode": origin_code,
        "build": number,
        "grouped": f"{base:05d}.{stage:02d}.{variant_code:02d}.{origin_code}",
    }


def load_product_version(path: Path = VERSION_FILE) -> str:
    data = json.loads(path.read_text(encoding="utf-8"))
    value = data.get("product")
    if not isinstance(value, str) or not is_valid_version(value):
        raise ValueError(f"{path} 的 product 不是合法 SemVer")
    # 归一化校验：拒绝首尾空白等松散写法。
    if parse_version(value).text != value:
        raise ValueError(f"{path} 的 product 不是规范形式: {value!r}")
    return value


def write_product_version(value: str, path: Path = VERSION_FILE) -> None:
    parsed = parse_version(value)
    if parsed.text != value:
        raise ValueError(f"版本不是规范形式: {value!r}")
    # 先确认 BUILD 编码范围有效，避免把不可发布的版本写进真源。
    base_code(value)
    stage_code(value)
    path.write_text(json.dumps({"product": value}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass
    parser = argparse.ArgumentParser(description="2-Pyramid 版本与 BUILD 派生")
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("show", "build"):
        cmd = sub.add_parser(name)
        cmd.add_argument("--version", help="默认读取 version.json")
        cmd.add_argument("--variant", choices=sorted(VARIANTS), default="direct")
        cmd.add_argument("--origin", choices=sorted(ORIGINS), default="actions")
        if name == "build":
            cmd.add_argument("--grouped", action="store_true")
    args = parser.parse_args()
    try:
        version = args.version or load_product_version()
        info = derive_build(version, args.variant, args.origin)
        info["channel"] = "beta" if is_prerelease(version) else "stable"
        info["pep440"] = pep440(version)
        try:
            info["msix"] = msix_numeric(version)
        except ValueError:
            info["msix"] = None
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"versioning: {exc}", file=sys.stderr)
        return 2
    if args.command == "build":
        print(info["grouped"] if args.grouped else info["build"])
    else:
        print(json.dumps(info, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
