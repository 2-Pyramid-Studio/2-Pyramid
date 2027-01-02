# 2.210.0-beta.1

> 这一版不靠新功能刷版本号，主题就是 **把 2.210 的规范真正落到工程里**：版本/BUILD 单一真源、构建来源与工具链、可信发布，以及 `dl.2pyr.win` 新下载链路。

## 规范版本与 BUILD

- `version.json` 成为规范 SemVer 单一真源；`set_version.py` 一次同步 manifests、Python PEP 440、MSIX 核心数值、Cargo.lock 与派生 BUILD。
- BUILD 改为十位 `BASE.STAGE.VARIANT.ORIGIN`：本版 Default Beta 为 **`22100.01.01.1` / `2210001011`**；正式版将为 `22100.99.01.1` / `2210099011`。
- Direct 与 Store 是不同产物变体，分别派生 BUILD；GitHub Actions 与个人本机构建使用不同 ORIGIN，本机构建不会冒充官方产物。
- Cargo 构建脚本不再自动递增 BUILD；BUILD 由构建流水线根据版本与来源注入。

## 新下载链路

- 更新器下载官方安装包、`.sha256` 与 `update-policy.json` 时优先走 **`https://dl.2pyr.win`**，由 Cloudflare Worker 做严格白名单代理与不可变边缘缓存；仍只信任 HTTPS 白名单，SHA-256 强制校验不变。
- 旧客户端继续从 GitHub 官方 Release 下载，不强制升级下载域；`dl.2pyr.win` 源码归档到仓库 `cloudflare/2pyr-downloads`。

## 构建溯源与发布

- 构建生成 `build-info.json`：规范版本、完整 BUILD、VARIANT / ORIGIN、实际 Rust / Cargo / Node / npm / Tauri CLI 版本、commit、dirty、渠道与产物用途；随 staging、安装器 payload 与 Release 资产发布。
- 发布 tag 直接使用规范 SemVer（本版 **`2.210.0-beta.1`**，不加 `v`）；`Safe-` 仍只保留为紧急强制优先级。
- Release 自动识别 prerelease 并走 Beta 注册表 / 标识；资产名不再重复拼 `-beta.BUILD`。CI 固定 Rust 1.92.0、Node 22.20.0、npm 10.9.3、windows-2022。
- GitHub Actions 生成 Artifact Attestation，可用于验证 EXE、`.sha256`、`build-info.json` 与 `update-policy.json` 的来源。

## 兼容与验证

- 更新器继续识别旧 `Safe-` / `Stable-` / `UnStable-` / `Beta-` 与旧 `v` tag；旧安装包命名回退、`master` / `unstable` / `both` 配置值保持可读。
- 本版策略为 `optional` 测试预览；稳定版 `2.210.0` 将切换为规范的 `important` 迁移提醒。
- 本地验证：版本规范单测 5/5、Rust 库测试 70/70、前端构建通过。远端 Release 的 Attestation、资产哈希与 Worker 下载将在打 tag 后核验。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
