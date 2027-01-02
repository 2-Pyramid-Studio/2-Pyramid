# 发布流程（正式版 / 测试版）

> 面向维护者的发布清单。工具链：`tools/build_release.py`（`npm run buildrelease` / `npm run betabuild`）。

## 一、构建前必做核对（缺一不可）

1. **legal 复核** —— `legal/*.md` 与 `legal/en/*.md` 是否仍与实现一致：
   依赖变动（`THIRD-PARTY-NOTICES.md`）、联网/采集行为（`PRIVACY.md`）、生效日期。
   *本版若无新依赖、无新增联网行为，也要在提交信息或 CHANGELOG 里写明"已复核，无变化"。*
2. **CHANGELOG** —— 把 `[Unreleased]` 段整理为 `[规范版本] - 日期（BUILD 分组码）`；2.210 起 BUILD 由版本自动派生，不再人工递增。
3. **README** —— 版本徽章、功能章节、已知限制是否与现状一致。
4. **版本号一键设置 + 守门** —— 用脚本改，别手改（散落在 10 处，手工必漏）：

   ```bash
   python tools/set_version.py 2.8.0 --changelog   # 干跑：列出每处将如何变化（--write 才写入）
   python tools/set_version.py 2.8.0 --write --changelog
   python tools/set_version.py --check             # 校验一致性；不一致退出码 1
   ```

   覆盖范围：主程序 `package.json` / `src-tauri/tauri.conf.json` / `src-tauri/Cargo.toml`、
   **安装器 `installer-app/package.json` / `installer-app/src-tauri/tauri.conf.json` / `installer-app/src-tauri/Cargo.toml`**、
   `tools/msix/package-identity.json`（`x.y.z.0`）、`README.md` 版本徽章、两个 `Cargo.lock` 的 crate 版本；
   `version.json` 是规范 SemVer 单一真源，支持 `x.y.z-beta.N`；`--write` 同时更新 Python PEP 440、MSIX 核心数值与官方 Direct / GitHub Actions 的派生 BUILD。完整规则见 [version-build-spec.md](./version-build-spec.md)。

   > ⚠️ **installer-app 那三处最容易漏**：更新程序界面的「更新程序 · vX」、覆盖更新的「更新到 X」、以及**控制面板登记的已安装版本**都取自
   > `installer-app` 的 `CARGO_PKG_VERSION`，漏改会让安装包显示成旧版本。
   > **`tools/build_release.py` 已内置 `--check` 守门**：任一处不一致会直接中止构建，不会产出错版安装包。
5. 先提交上述改动，**再**构建。`BUILD` 是只读派生标识，构建脚本不再改写它；Direct 与 Store、Actions 与 Local 分别使用不同编码。

## 二、构建与校验

```powershell
npm run buildrelease      # EXE 安装器 + .sha256 + MSIX（Store 用）
```

- `python tools/versioning.py show` 显示当前版本、BUILD 分组码 / 整数、渠道与格式映射；GitHub Actions 发布为 Direct / Actions，本机构建自动标 Local 并生成 `build-info.json`。
- 工具链固定：Rust 1.92.0（`rust-toolchain.toml`）、Node 22.20.0（`.nvmrc`）、npm 10.9.3（`packageManager`）、runner `windows-2022`。
- 发布版二进制冒烟：`release\staging\2-pyramid.exe --analyze <包>` 与 `--convert <小包>`。
- 哈希一致性：本地 `*.sha256` 必须与 GitHub 计算的 digest 相同（`gh release view --json assets`）。
- 合并门禁：发布提交应先通过 PR 合并；确认 `master` 最新提交的 CI `test` 检查为绿色，再创建 Tag/Release。CI 说明见 [ci.md](./ci.md)。
- MSIX：`Identity Version` 正确、`NotSigned`（商店会自行签名）。

## 三、发布 GitHub Release

```powershell
gh release create 2.210.0-beta.1 `
  "release\2-Pyramid-Installer-2.210.0-beta.1.exe" `
  "release\2-Pyramid-Installer-2.210.0-beta.1.exe.sha256" `
  update-policy.json `
  "release\build-info.json" `
  --title "2-Pyramid 2.210.0-beta.1 (BUILD 22100.01.01.1)" `
  --notes-file <notes.md> --verify-tag --prerelease
```

- 新规范 tag：普通版直接使用 `<规范 SemVer>`，不加 `v`；含 `-beta.N` 自动 prerelease；`Safe-` 只保留给紧急强制更新。旧 `Stable-` / `Beta-` / `UnStable-` 前缀不再签发。
- 资产**发 EXE + `.sha256` + `update-policy.json` + `build-info.json`**；新更新器默认自动优先走 `https://dl.2pyr.win`，失败或长时间无数据时回退 GitHub 官方直连并从头校验，设置中可固定下载线路；构建生成 GitHub Artifact Attestation。**MSIX 不进 Releases**，旧客户端会忽略额外 JSON。
- 每版发布前必须更新根目录 `update-policy.json` 的 `appliesBelow` 为本版版本；`python tools/check_update_policy.py update-policy.json --version x.y.z` 会校验，发布工作流也会自动执行并上传。
- `level=important` 表示强烈建议、启动直接进入更新页但允许稍后且下次启动继续提醒；`safe` 不可跳过；`optional` 为普通可选。优先级只升不降，旧 `Safe-*` tag 仍强制。
- 标题格式：`2-Pyramid <规范版本> (BUILD BASE.STAGE.VARIANT.ORIGIN)`；`2.210.0-beta.1` 为 `22100.01.01.1`，`2.210.0` 为 `22100.99.01.1`。
- 发版后必须用**匿名**接口确认更新器能看到它：

```powershell
(Invoke-WebRequest "https://api.github.com/repos/2-Pyramid-Studio/2-Pyramid/releases" -UseBasicParsing `
  -Headers @{ 'User-Agent'='2pyr' }).Content | ConvertFrom-Json |
  Select-Object -First 3 tag_name, draft, prerelease
```

  新版本必须出现在**列表第一条**，且 `/releases/latest` 指向它。

## ⚠️ 不要删除已发布 Release 的 tag

**GitHub 会在 tag 被删除时连带删除其 Release**（Release 页 404，更新器列表里也会消失）。`git push origin :refs/tags/<tag>` 就是在删 tag。

正确做法：

- **发布前**确保 `master` 已推送、HEAD 就是发布提交，再执行 `gh release create --verify-tag`；
- 若 tag 指错了提交，**不要删 tag**：用 API 改 Release 的 tag，或在 Release 页重新指定，或者发布一个补丁版本；
- 万一已经误删，tag 仍在时可直接在原 tag 上重建：
  `gh release create <tag> <资产…> --verify-tag --latest`（本次即以此恢复）。

## 四、Microsoft Store（Partner Center）

1. 新提交 → 使用 `release\2-Pyramid-x.y.z.0.msix`（不需本地签名）。
2. 版本号 `x.y.z.0`；Identity `2-PyramidStudio.2-Pyramid`；Publisher `CN=7BC328FB-A6A3-42E9-A750-326D3BDC3F5F`。
3. 「此版本的新增功能」按 `docs/whats-new-<版本>.md` 粘贴（中英各一份）；字段规则与归档方式见 [store.md](./store.md)。

## 五、仓库目录约定（新增文件放哪）

| 内容 | 位置 | 是否入库 |
|---|---|---|
| 项目文档（规范 / 参考 / 维护者流程） | `docs/`（扁平目录） | ✅ |
| 项目级文档 | 仓库根（`README.md` / `CHANGELOG.md`） | ✅ |
| 发版说明（GitHub Release 正文） | `docs/news-<版本>.md` | ✅ |
| 历史发版说明、商店提交文案与清单 | `docs/release-*.md`、`docs/store-*.md`、`docs/whats-new-*.md` | ✅ |
| 打包输入（清单模板、身份配置） | `tools/msix/`、`tools/msi/` | ✅ |
| 脚本 | `tools/*.py`、`tools/*.mjs`、`tools/convert-report.*` | ✅ |
| 基准页 | `tools/benchmark/index.html` | ✅ |
| 截图 / 导出报告 / 渲染产物 | 与来源同目录，靠 `.gitignore` 隔离（如 `tools/benchmark/*.png`） | ❌ |
| 本地专用材料（测试签名包、证书） | 根 `store/` | ❌（已忽略） |
| 过程记录、临时笔记与草稿 | 根 `_local/`（vibe 文档在 `_local/vibe/`） | ❌（已忽略） |
| 本地发布物（下载页 / 安装包 / 商店图） | `_local/download/` | ❌（已忽略） |
| 构建产物 | `release/`、`dist/` | ❌（已忽略） |

> 新增任何文件前先对照本表；**生成物一律加 `.gitignore` 规则**，不要把截图、报告、导出文件提交进仓库。
