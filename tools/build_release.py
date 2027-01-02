#!/usr/bin/env python3
"""2-Pyramid 自建发布流水线（Windows 专用）。

流程：
  1. 前端构建（vue-tsc + vite）
  2. `tauri build --no-bundle`：编译主程序并嵌入前端资源（不打包）。
     BUILD 由 tools/versioning.py 从规范版本 + VARIANT + ORIGIN 自动派生，
     通过 2PYR_BUILD_NUMBER 注入；不读写递增仓库 BUILD 文件
  3. 收集产物到 release/staging/（exe、UImage、overlay、legal）
  4. 把 staging 打成 payload.zip，内嵌进独立安装器项目
     （installer-app —— Tauri 2 + Vue 3，自定义安装界面与注册表逻辑）
  5. 编译安装器项目（tauri build --no-bundle，便携版）
  6. 输出单文件安装包 release/2-Pyramid-Installer-{version}.exe
      （版本含 -beta.N 时自动走 Beta 注册表 / 标识，文件名不重复拼 beta）
     → GitHub Releases
  7. 输出 MS Store 规范 MSIX：release/2-Pyramid-{version}.msix
     （makeappx + AppxManifest；身份来自 tools/msix/package-identity.json）
     → Microsoft Store。不再产出 MSI。

便携版不对外发布，只作为安装器内嵌 payload。
仅支持 Windows 平台。

用法：
  python tools/build_release.py              # staging + Direct EXE + Store MSIX
  python tools/build_release.py --skip-msix  # GitHub Releases Direct（CI 使用）
  # 渠道由 version.json 是否含 -beta.N 自动决定；ORIGIN 由 GITHUB_ACTIONS 自动决定
  python tools/build_release.py --skip-installer  # 只出 staging
  python tools/build_release.py --skip-msix       # 不打 MSIX
  python tools/build_release.py --sign-msix       # 签名 MSIX（sideload 测试）

需要：Node.js、Rust 工具链、Windows SDK（makeappx）。
签名（可选）环境变量：
  2PYR_MSIX_PFX      .pfx 路径
  2PYR_MSIX_PFX_PASS 密码
"""

import argparse
import datetime as _dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

import versioning

ROOT = Path(__file__).resolve().parent.parent
TAURI_DIR = ROOT / "src-tauri"
INSTALLER_APP = ROOT / "installer-app"
STAGING = ROOT / "release" / "staging"
OUTPUT = ROOT / "release"
BUILD_FILE = ROOT / "BUILD"
MSIX_SRC = ROOT / "tools" / "msix"
TOOLS = ROOT / "tools"
ICON_DIR = TAURI_DIR / "icons"
SOURCE_DIRTY: bool | None = None


def run(cmd: list[str], cwd: Path, label: str, env: dict | None = None) -> None:
    print(f"\n==> {label}: {' '.join(cmd)}")
    # Windows 下 npm/npx 是 .cmd 包装器，必须经 shell 才能被
    # CreateProcess 找到（本项目仅支持 Windows）。
    merged = dict(os.environ)
    if env:
        merged.update(env)
    result = subprocess.run(cmd, cwd=str(cwd), shell=True, env=merged)
    if result.returncode != 0:
        print(f"[FAILED] {label} (exit {result.returncode})", file=sys.stderr)
        sys.exit(1)


def read_build() -> int:
    if BUILD_FILE.exists():
        try:
            return int(BUILD_FILE.read_text(encoding="utf-8").strip())
        except ValueError:
            return 0
    return 0


def read_version() -> str:
    return versioning.load_product_version()


def _command_version(cmd: list[str], cwd: Path) -> str | None:
    """记录构建机器上的真实工具版本；缺失工具不阻断，只省略该字段。"""
    try:
        result = subprocess.run(
            cmd,
            cwd=str(cwd),
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=20,
            shell=True,
        )
        if result.returncode == 0:
            return (result.stdout or result.stderr).strip().splitlines()[0]
    except Exception:
        pass
    return None


def _git_output(args: list[str]) -> str | None:
    try:
        result = subprocess.run(
            ["git", *args],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=20,
            shell=True,
        )
        return result.stdout.strip() if result.returncode == 0 else None
    except Exception:
        return None


def write_build_info(version: str, variant: str, origin: str, info: dict, root_name: str) -> None:
    """写 release/build-info.json 并复制进 staging，随安装器 payload / Release 资产发布。"""
    commit = _git_output(["rev-parse", "HEAD"])
    dirty = SOURCE_DIRTY if SOURCE_DIRTY is not None else bool(_git_output(["status", "--porcelain"]))
    toolchain = {
        "rustc": _command_version(["rustc", "--version"], ROOT),
        "cargo": _command_version(["cargo", "--version"], ROOT),
        "node": _command_version(["node", "--version"], ROOT),
        "npm": _command_version(["npm", "--version"], ROOT),
        "tauriCli": _command_version(["npx", "tauri", "--version"], ROOT),
    }
    producer = {"kind": origin}
    if origin == "actions":
        producer.update({
            "repository": os.environ.get("GITHUB_REPOSITORY"),
            "workflow": os.environ.get("GITHUB_WORKFLOW_REF"),
            "runId": os.environ.get("GITHUB_RUN_ID"),
            "runnerImage": os.environ.get("ImageOS") or os.environ.get("RUNNER_OS"),
        })
        producer = {k: v for k, v in producer.items() if v is not None}
    data = {
        "schema": 1,
        "version": version,
        "build": info["build"],
        "buildGrouped": info["grouped"],
        "base": info["base"],
        "stage": f"beta.{info['stage']}" if info["stage"] != 99 else "stable",
        "variant": variant,
        "origin": origin,
        "official": origin == "actions",
        "channel": "beta" if versioning.is_prerelease(version) else "stable",
        "distribution": "microsoft-store" if variant == "store" else "github-releases",
        "autoUpdateEligible": origin == "actions" and variant == "direct",
        "target": "x86_64-pc-windows-msvc",
        "profile": "release",
        "features": ["store"] if variant == "store" else [],
        "toolchain": toolchain,
        "source": {"gitCommit": commit, "gitDirty": bool(dirty)},
        "producer": producer,
        "builtAt": _dt.datetime.now(_dt.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z"),
    }
    OUTPUT.mkdir(parents=True, exist_ok=True)
    target = OUTPUT / root_name
    target.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    if STAGING.exists():
        shutil.copy2(target, STAGING / "build-info.json")
    print(f"    build-info -> {target.name}（{variant} / {origin} / BUILD {info['grouped']}）")


def collect_staging() -> None:
    print(f"\n==> 收集产物 -> {STAGING}")
    if STAGING.exists():
        shutil.rmtree(STAGING)
    STAGING.mkdir(parents=True, exist_ok=True)

    target = TAURI_DIR / "target" / "release"
    files = [
        (target / "2-pyramid.exe", STAGING / "2-pyramid.exe"),
    ]
    for src, dst in files:
        if not src.exists():
            print(f"[FAILED] 缺少构建产物: {src}", file=sys.stderr)
            sys.exit(1)
        shutil.copy2(src, dst)

    for asset in ("UImage", "overlay"):
        src_dir = TAURI_DIR / asset
        if src_dir.is_dir():
            shutil.copytree(src_dir, STAGING / asset)

    legal_src = ROOT / "legal"
    if legal_src.is_dir():
        shutil.copytree(legal_src, STAGING / "legal")
        print(f"    legal/ -> {STAGING / 'legal'}")
    license_src = ROOT / "LICENSE"
    if license_src.exists():
        shutil.copy2(license_src, STAGING / "legal" / "LICENSE")

    collect_third_party_licenses()


# （保留版权与许可声明）。安装包里必须真的有这些正文，不能让用户自己去 node_modules 或 crates.io 找。
_LICENSE_FILE_RE = re.compile(
    r"^(licen[cs]e|copying|notice|copyright)(\.(md|txt|rst|html?))?$", re.IGNORECASE
)

# 收集到的许可证文件统一的修改时间（1980-01-01 UTC，ZIP 能表达的最早时刻）。
# 见 `_copy_license_files` 的说明：crates.io 上部分文件的原始时间戳早于 1980，
# 会让 `zipfile.write` 直接抛错，把发布流水线断在生成 payload.zip 这一步。
_LICENSE_MTIME = 315532800.0

# 无许可证文件时的兜底：许可证标识符 → 完整文本来源。
_LICENSE_URLS = {
    "Apache-2.0": "https://www.apache.org/licenses/LICENSE-2.0.txt",
    "MPL-2.0": "https://www.mozilla.org/media/MPL/2.0/index.txt",
    "MIT": "https://opensource.org/license/mit",
    "BSD-2-Clause": "https://opensource.org/license/bsd-2-clause",
    "BSD-3-Clause": "https://opensource.org/license/bsd-3-clause",
    "ISC": "https://opensource.org/license/isc-license-txt",
    "Unlicense": "https://unlicense.org/UNLICENSE",
}


def _copy_license_files(src_dir: Path, dest_dir: Path, label: str) -> int:
    """把一个依赖目录里的 LICENSE/COPYING/NOTICE 复制到 dest_dir。返回复制数。

    时间戳统一到 `_LICENSE_MTIME`：**必须**，不是洁癖——
    crates.io 上若干包（`zstd`、`zip`、`winreg`、`option-ext`…）的许可证文件带着
    1970/1973 的时间戳，`zipfile.write` 会对 1980 年前的时间直接抛
    `ValueError: ZIP does not support timestamps before 1980`，整个发布流水线会断在
    生成 `payload.zip` 这一步。统一之后顺带让产物可复现（同样的输入 → 同样的 zip）。
    """
    copied = 0
    try:
        entries = list(src_dir.iterdir())
    except OSError:
        return 0
    for f in entries:
        if f.is_file() and _LICENSE_FILE_RE.match(f.name):
            dest_dir.mkdir(parents=True, exist_ok=True)
            dst = dest_dir / f.name
            # copyfile 而非 copy2：不带走源文件的元数据（时间戳/权限），随后统一设置。
            shutil.copyfile(f, dst)
            os.utime(dst, (_LICENSE_MTIME, _LICENSE_MTIME))
            copied += 1
    return copied


def _collect_cargo_licenses(dest: Path) -> int:
    """从 cargo registry 缓存里收集 Rust 依赖的许可证正文。

    按 **`(name, version)` 精确匹配**：`Cargo.lock` 里有 42 个包同时存在多个版本，
    只按包名匹配会把用不到的旧版本也搬进安装包。
    """
    registry = Path.home() / ".cargo" / "registry" / "src"
    if not registry.is_dir():
        print("    [warn] 找不到 cargo registry 缓存，跳过 Rust 依赖许可证收集")
        return 0
    # 只收集 lockfile 里真实出现的 (name, version)。
    wanted: set[str] = set()
    for lock in (TAURI_DIR / "Cargo.lock", INSTALLER_APP / "src-tauri" / "Cargo.lock"):
        if not lock.exists():
            continue
        txt = lock.read_text(encoding="utf-8", errors="replace")
        for m in re.finditer(
            r'\[\[package\]\]\s*\nname\s*=\s*"([^"]+)"\s*\nversion\s*=\s*"([^"]+)"', txt
        ):
            # registry 目录名就是 `{name}-{version}`
            wanted.add(f"{m.group(1)}-{m.group(2)}")
    total = 0
    for index_dir in registry.iterdir():
        if not index_dir.is_dir():
            continue
        for crate in index_dir.iterdir():
            if not crate.is_dir() or crate.name not in wanted:
                continue
            total += _copy_license_files(crate, dest / crate.name, "cargo")
    return total


def _collect_npm_licenses(dest: Path) -> int:
    """从前端依赖目录收集许可证正文。

    注意**依赖提升**：在 git worktree 里跑构建时，`ROOT/node_modules` 往往只放了 `.vite`，
    真正的依赖被提升到上层检出（本仓库为此专门修过 `vite.config.ts`）。
    因此这里按 `ROOT` → 各层父目录的顺序找 `node_modules`，取第一个**含真实包**的。
    """
    candidates = [ROOT / "node_modules"] + [p / "node_modules" for p in ROOT.parents]
    node_modules = None
    for cand in candidates:
        if not cand.is_dir():
            continue
        if any(c.is_dir() and not c.name.startswith(".") for c in cand.iterdir()):
            node_modules = cand
            break
    if node_modules is None:
        print("    [warn] 找不到含依赖的 node_modules，跳过前端依赖许可证收集")
        return 0
    if node_modules != ROOT / "node_modules":
        print(f"    [info] 前端依赖被提升到 {node_modules}")
    total = 0
    for pkg_json in node_modules.rglob("package.json"):
        pkg_dir = pkg_json.parent
        parts = pkg_dir.relative_to(node_modules).parts
        # 只收一层依赖与 @scope/name，不收嵌套副本（同一包会重复几十次）。
        if len(parts) > 2 or "node_modules" in parts:
            continue
        if parts[0].startswith("."):
            continue
        name = "/".join(parts)
        total += _copy_license_files(pkg_dir, dest / name.replace("/", "__"), "npm")
    return total


def collect_third_party_licenses() -> None:
    """把随包分发依赖的许可证正文收集进安装包的 legal/third-party-licenses/。

    背景：`legal/THIRD-PARTY-NOTICES.md` 原先让用户"自己去 node_modules 或 cargo license 查"，
    但安装包 staging 里只有 exe / UImage / overlay / legal，**一条许可证正文都没有** ——
    对 Apache-2.0（§4(a) 要求随附副本）与 MPL-2.0（`option-ext`，经 dirs→dirs-sys）是不合规的。
    """
    dest = STAGING / "legal" / "third-party-licenses"
    if dest.exists():
        shutil.rmtree(dest)
    n_cargo = _collect_cargo_licenses(dest / "rust")
    n_npm = _collect_npm_licenses(dest / "npm")
    if n_cargo == 0 and n_npm == 0:
        print("    [warn] 未收集到任何第三方许可证正文")
        return
    # 附带一份索引，说明缺正文时去哪里取（含 Apache-2.0 / MPL-2.0 的官方 URL）。
    lines = [
        "# 第三方许可证正文 / Third-party license texts",
        "",
        "本目录由 `tools/build_release.py` 在打包时自动生成，**不要手工编辑**。",
        "",
        f"- `rust/` — {n_cargo} 个文件，来自 cargo registry 缓存，覆盖 `Cargo.lock` 中的包",
        f"- `npm/` — {n_npm} 个文件，来自 `node_modules`，覆盖直接依赖",
        "",
        "多数依赖同时以 `MIT OR Apache-2.0` 双许可发布，其目录下会看到两份正文。",
        "",
        "## 若某组件缺少正文",
        "",
        "少数 crate/npm 包不随源码附带许可证文件。此时请按 `legal/THIRD-PARTY-NOTICES.md` 的清单",
        "到下列官方地址取全文：",
        "",
    ]
    for spdx, url in _LICENSE_URLS.items():
        lines.append(f"- `{spdx}` — {url}")
    lines += [
        "",
        "权威依赖清单：`src-tauri/Cargo.lock`、`installer-app/src-tauri/Cargo.lock`、`package-lock.json`。",
        "",
    ]
    (dest / "README.md").write_text("\n".join(lines), encoding="utf-8")
    print(f"    legal/third-party-licenses/ -> rust {n_cargo} 个 / npm {n_npm} 个许可证文件")


def make_payload_zip() -> Path:
    print(f"\n==> 生成 payload.zip -> installer-app/src-tauri/")
    payload = INSTALLER_APP / "src-tauri" / "payload.zip"
    if payload.exists():
        payload.unlink()
    # 防御：ZIP 时间戳的合法下界是 1980，早于它的文件会让 `zf.write` 抛
    # `ValueError: ZIP does not support timestamps before 1980`。许可证收集已统一时间戳
    # （见 `_LICENSE_MTIME`），但 staging 里任何一个来源都可能带入这种时间，所以在写入前
    # 统一夹一次——发布流水线不该因为一个文件的元数据而中断。
    floor = 315532800.0  # 1980-01-01 UTC
    clamped = 0
    with zipfile.ZipFile(payload, "w", zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(STAGING.rglob("*")):
            if not path.is_file():
                continue
            st = path.stat()
            if st.st_mtime < floor:
                os.utime(path, (floor, floor))
                clamped += 1
            zf.write(path, path.relative_to(STAGING))
    if clamped:
        print(f"    [info] 已把 {clamped} 个早于 1980 的时间戳夹到 1980-01-01")
    print(f"    {payload} ({payload.stat().st_size} bytes)")
    return payload


def build_installer(version: str, beta: bool) -> None:
    channel = "beta" if beta else "stable"
    print(f"\n==> 编译安装器项目 (installer-app, tauri build --no-bundle, 渠道: {channel})")
    make_payload_zip()
    run(
        ["npx", "tauri", "build", "--no-bundle"],
        INSTALLER_APP,
        "tauri build installer-app",
        env={"2PYR_CHANNEL": channel},
    )

    installer_exe = INSTALLER_APP / "src-tauri" / "target" / "release" / "two-pyr-installer-app.exe"
    if not installer_exe.exists():
        print("[FAILED] 安装器未编译成功", file=sys.stderr)
        sys.exit(1)

    OUTPUT.mkdir(parents=True, exist_ok=True)
    # 新协议：Beta 身份已写入规范版本（2.210.0-beta.1），文件名不再重复拼
    # `-beta.{BUILD}`；BUILD 只放构建溯源与发布标题，不参与资产名。
    final = OUTPUT / f"2-Pyramid-Installer-{version}.exe"
    shutil.copy2(installer_exe, final)
    write_sha256_sidecar(final)
    print(f"    GitHub Releases 资产: {final.name}")


def find_makeappx() -> Path | None:
    """定位 Windows SDK 的 makeappx.exe（x64 优先）。"""
    env_path = os.environ.get("MAKEAPPX")
    if env_path and Path(env_path).exists():
        return Path(env_path)

    kits = Path(r"C:\Program Files (x86)\Windows Kits\10\bin")
    candidates: list[Path] = []
    if kits.is_dir():
        for ver_dir in sorted(kits.glob("10.*"), reverse=True):
            for arch in ("x64", "x86", "arm64"):
                p = ver_dir / arch / "makeappx.exe"
                if p.exists():
                    candidates.append(p)
    return candidates[0] if candidates else None


def find_signtool() -> Path | None:
    env_path = os.environ.get("SIGNTOOL")
    if env_path and Path(env_path).exists():
        return Path(env_path)
    kits = Path(r"C:\Program Files (x86)\Windows Kits\10\bin")
    if kits.is_dir():
        for ver_dir in sorted(kits.glob("10.*"), reverse=True):
            for arch in ("x64", "x86"):
                p = ver_dir / arch / "signtool.exe"
                if p.exists():
                    return p
    return None


def load_package_identity() -> dict:
    path = MSIX_SRC / "package-identity.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    # 粗校验：占位符未替换时仍可打本地包，但会警告
    for key in ("identity_name", "publisher", "display_name", "publisher_display_name"):
        val = str(data.get(key, ""))
        if (
            "REPLACE" in val
            or "Placeholder" in val
            or "00000000-0000-0000-0000-000000000000" in val
            or not val.strip()
        ):
            print(
                f"[WARN] package-identity.json 的 {key} 仍是占位/空值：{val!r}\n"
                f"       上架 MS Store 前必须换成 Partner Center 真实身份。",
                file=sys.stderr,
            )
    return data


def package_version(version: str) -> str:
    """AppxManifest Version 必须是 4 段 major.minor.patch.revision。

    MS Store 要求 revision（第 4 段）为 0；Store 侧自行递增。
    BUILD 构建号不进入包版本，避免包接受校验失败。
    """
    ver = version.split("-")[0]
    parts = ver.split(".")
    while len(parts) < 3:
        parts.append("0")
    return f"{parts[0]}.{parts[1]}.{parts[2]}.0"


def render_manifest(identity: dict, version4: str) -> str:
    template = (MSIX_SRC / "AppxManifest.template.xml").read_text(encoding="utf-8")
    mapping = {
        "IDENTITY_NAME": identity["identity_name"],
        "PUBLISHER": identity["publisher"],
        "PUBLISHER_DISPLAY_NAME": identity["publisher_display_name"],
        "DISPLAY_NAME": identity["display_name"],
        "DESCRIPTION": identity.get("description", identity["display_name"]),
        "VERSION": version4,
        "MIN_VERSION": identity.get("min_version", "10.0.17763.0"),
        "MAX_VERSION_TESTED": identity.get("max_version_tested", "10.0.22621.0"),
    }
    out = template
    for key, val in mapping.items():
        out = out.replace("{{" + key + "}}", str(val))
    return out


def build_msix(version: str, staging: Path, beta: bool) -> Path | None:
    """把 staging 打成 MS Store 规范 MSIX（makeappx）。

    产物：release/2-Pyramid-{version}.msix
    上传 Microsoft Store（Partner Center）→ 商店侧签名分发。
    """
    makeappx = find_makeappx()
    if not makeappx:
        print(
            "[WARN] 未找到 Windows SDK makeappx.exe，跳过 MSIX。\n"
            "       安装 Windows 10/11 SDK，或设置环境变量 MAKEAPPX=路径。",
            file=sys.stderr,
        )
        return None

    identity = load_package_identity()
    # 商店包版本可独立于 Cargo：每次 Partner Center 提交必须递增，且 revision=0
    version4 = str(identity.get("package_version") or package_version(version))
    if not re.match(r"^\d+\.\d+\.\d+\.0$", version4):
        print(
            f"[WARN] MSIX package_version 应为 major.minor.patch.0，当前: {version4}",
            file=sys.stderr,
        )

    pkg_dir = OUTPUT / "msix-build"
    if pkg_dir.exists():
        shutil.rmtree(pkg_dir)
    pkg_dir.mkdir(parents=True, exist_ok=True)

    # payload：staging 全量（exe / UImage / overlay / legal）
    for item in staging.iterdir():
        dest = pkg_dir / item.name
        if item.is_dir():
            shutil.copytree(item, dest)
        else:
            shutil.copy2(item, dest)

    # MS Store 资产
    assets = pkg_dir / "Assets"
    assets.mkdir(parents=True, exist_ok=True)
    for name in (
        "StoreLogo.png",
        "Square150x150Logo.png",
        "Square44x44Logo.png",
        "Square71x71Logo.png",
        "Square310x310Logo.png",
        "Wide310x150Logo.png",
        "SplashScreen.png",
    ):
        src = ICON_DIR / name
        if src.exists():
            shutil.copy2(src, assets / name)
        else:
            print(f"[WARN] 缺少 MSIX 资产: {src}", file=sys.stderr)

    # Manifest
    manifest_text = render_manifest(identity, version4)
    (pkg_dir / "AppxManifest.xml").write_text(manifest_text, encoding="utf-8")
    print(f"    AppxManifest Version={version4} Identity={identity['identity_name']}")

    if beta:
        out_name = f"2-Pyramid-{version4}-beta.msix"
    else:
        out_name = f"2-Pyramid-{version4}.msix"
    msix_path = OUTPUT / out_name

    run(
        [
            str(makeappx),
            "pack",
            "/d",
            str(pkg_dir),
            "/p",
            str(msix_path),
            "/o",
        ],
        ROOT,
        "makeappx pack MSIX",
    )

    if not msix_path.exists():
        print("[FAILED] MSIX 未生成", file=sys.stderr)
        return None

    write_sha256_sidecar(msix_path)
    print(f"    MS Store 资产: {msix_path.name}")

    if os.environ.get("2PYR_SIGN_MSIX") == "1":
        sign_msix(msix_path)

    return msix_path


def sign_msix(msix_path: Path) -> None:
    """用环境变量证书签名（仅 sideload / 本地测试；Store 提交由商店侧签名）。"""
    signtool = find_signtool()
    pfx = os.environ.get("2PYR_MSIX_PFX")
    pfx_pass = os.environ.get("2PYR_MSIX_PFX_PASS", "")
    if not signtool:
        print("[WARN] 未找到 signtool，跳过签名", file=sys.stderr)
        return
    if not pfx or not Path(pfx).exists():
        print("[WARN] 2PYR_MSIX_PFX 未设置或文件不存在，跳过签名", file=sys.stderr)
        return

    cmd = [
        str(signtool),
        "sign",
        "/fd",
        "SHA256",
        "/f",
        pfx,
    ]
    if pfx_pass:
        cmd.extend(["/p", pfx_pass])
    cmd.append(str(msix_path))
    run(cmd, ROOT, "signtool sign MSIX")


def write_sha256_sidecar(final: Path) -> None:
    digest = hashlib.sha256()
    with open(final, "rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            digest.update(chunk)
    hex_digest = digest.hexdigest()
    sidecar = Path(str(final) + ".sha256")
    sidecar.write_text(hex_digest + "\n", encoding="utf-8")
    print(f"    {sidecar.name}: {hex_digest}")


def main() -> None:
    global SOURCE_DIRTY
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass

    parser = argparse.ArgumentParser(
        description="2-Pyramid 发布流水线（Windows：EXE → GitHub Releases，MSIX → Microsoft Store）"
    )
    parser.add_argument(
        "--no-bump",
        action="store_true",
        help="[保留兼容] BUILD 默认已不自增，此开关不再有作用",
    )
    parser.add_argument(
        "--bump",
        action="store_true",
        help="[已废弃] BUILD 现在按版本 / 变体 / 来源自动派生，此开关不产生任何效果",
    )
    parser.add_argument("--skip-installer", action="store_true", help="只构建产物，不生成安装器 EXE")
    parser.add_argument("--skip-msix", action="store_true", help="不生成 MSIX")
    parser.add_argument(
        "--sign-msix",
        action="store_true",
        help="用 2PYR_MSIX_PFX 签名 MSIX（sideload 测试；商店提交无需本地签）",
    )
    parser.add_argument("--beta", action="store_true", help="[兼容校验] 仅当规范版本已是 -beta.N 时与自动渠道一致")
    args = parser.parse_args()

    version = read_version()
    # 记录“开始构建前”工作树状态；后续生成的 ignored 产物不应把官方构建误标为 dirty，
    # 而构建前已有的未提交改动必须如实写入溯源。
    SOURCE_DIRTY = bool(_git_output(["status", "--porcelain"]))
    is_beta = versioning.is_prerelease(version)
    if args.beta and not is_beta:
        print("✗ --beta 仅用于已有 prerelease 后缀的规范版本；请升级为 x.y.z-beta.N。", file=sys.stderr)
        sys.exit(2)
    channel = "beta" if is_beta else "stable"
    origin = "actions" if os.environ.get("GITHUB_ACTIONS") == "true" else "local"
    primary_variant = "direct" if not args.skip_installer else "store"
    direct_info = versioning.derive_build(version, "direct", origin)
    store_info = versioning.derive_build(version, "store", origin)
    primary_info = direct_info if primary_variant == "direct" else store_info
    channel_env = {"2PYR_CHANNEL": channel, "VITE_CHANNEL": channel}
    # BUILD 完全由 规范版本 + VARIANT + ORIGIN 派生；不再读写递增 BUILD 文件。
    # Direct 与 Store 是不同产物变体，分别拿到不同 BUILD；本机构建 ORIGIN=2。
    channel_env["2PYR_BUILD_NUMBER"] = str(primary_info["build"])

    if args.sign_msix:
        os.environ["2PYR_SIGN_MSIX"] = "1"
    print(
        f"==> 2-Pyramid 发布流水线 · 版本 {version} · 渠道 {channel} · 来源 {origin}\n"
        f"    BUILD {primary_info['grouped']} ({primary_info['build']}) · {primary_variant}"
    )

    # ── 版本号守门：七处 + 两个 Cargo.lock + README 徽章必须一致 ──────────
    # installer-app 的三处最容易漏：更新程序界面、覆盖更新目标、控制面板登记的已安装版本
    # 全都取自它。编译前拦截：任何一处不一致直接拒绝出包。
    guard = subprocess.run(
        [sys.executable, str(TOOLS / "set_version.py"), "--check"],
        cwd=ROOT,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if guard.returncode != 0:
        print(
            "\n✗ 版本号校验未通过，已中止构建。\n"
            "  修复：python tools/set_version.py <版本> --write\n"
            "  （提醒：installer-app 的三处最容易漏，它决定更新程序界面与注册表登记的版本）"
        )
        sys.exit(guard.returncode)

    run(["npm", "run", "build"], ROOT, "主项目前端构建", env=channel_env)
    run(
        ["npx", "tauri", "build", "--no-bundle"],
        ROOT,
        "编译主程序 (tauri build --no-bundle, 含 updater)",
        env=channel_env,
    )

    collect_staging()

    if args.skip_installer and args.skip_msix:
        write_build_info(version, primary_variant, origin, primary_info, "build-info.json")
        print(f"\n完成（跳过打包）。产物位于 {STAGING}")
        return

    if not args.skip_installer:
        write_build_info(version, "direct", origin, direct_info, "build-info.json")
        # GitHub Releases 安装器内嵌「完整版」staging（含 updater 与 Direct build-info）
        github_staging = OUTPUT / "staging-github"
        if github_staging.exists():
            shutil.rmtree(github_staging)
        shutil.copytree(STAGING, github_staging)
        build_installer(version, is_beta)
    else:
        print("\n[skip] 安装器 EXE（GitHub Releases）")

    if not args.skip_msix:
        try:
            # 商店包：feature=store，不含 updater / explorer 外部进程调用。
            # 与 Direct 不同 VARIANT，因此注入不同的规范 BUILD（结尾 02，而非 01）。
            store_env = {**channel_env, "2PYR_BUILD_NUMBER": str(store_info["build"])}
            run(
                ["npx", "tauri", "build", "--no-bundle", "--features", "store"],
                ROOT,
                "编译主程序 (tauri build --no-bundle --features store)",
                env=store_env,
            )
            collect_staging()
            write_build_info(
                version,
                "store",
                origin,
                store_info,
                "build-info.json" if args.skip_installer else "build-info.store.json",
            )
            build_msix(version.split("-")[0], STAGING, is_beta)
        except Exception as e:
            print(f"[WARN] MSIX build failed: {e}", file=sys.stderr)
    else:
        print("\n[skip] MSIX（Microsoft Store）")

    print(
        "\n分发约定：\n"
        "  · GitHub Releases ← 2-Pyramid-Installer-*.exe（+ .sha256）\n"
        "  · Microsoft Store ← 2-Pyramid-*.msix（Partner Center 提交）\n"
        "  · 不再产出 MSI"
    )


if __name__ == "__main__":
    main()
