# 2.210.0

> 2.210 版本与构建治理规范的第一个正式稳定版，由 `2.210.0-beta.1` 与 `2.210.0-beta.2` 验证后转正。这一版的重点是让版本、构建来源、更新提醒与下载链路彼此一致、可核验。

## 正式版与 BUILD

- 规范版本为 **`2.210.0`**，Git tag 直接使用 **`2.210.0`**（不加 `v`，也不再加旧 `Stable-` 前缀），GitHub Release 为正式版并标为 Latest。
- 官方 Direct / GitHub Actions BUILD 为 **`22100.99.01.1`**，合并记为 **`2210099011`**。
- `version.json` 是唯一版本真源；版本工具同步 npm、Tauri、Cargo、安装器、Python 与锁文件等 19 处版本位置，并从版本与构建来源派生十位 BUILD。
- Release 自动按 SemVer 判定 Stable / Beta 渠道；`Safe-` 仅保留给维护者显式标记的紧急强制更新。历史 `Stable-` / `Beta-` / `UnStable-` / `v` tag、旧包名与旧通道值继续兼容读取。

## 强烈建议从旧版升级

- 本版 `update-policy.json` 为 `schema: 1`、`level: important`、`appliesBelow: 2.210.0`。
- 支持策略的旧版（含 2.209.1 桥接版）启动后会直接进入更新页并展示维护者标题与说明。你可以选择稍后处理，但下次启动会继续提醒，不能永久忽略。`important` 是强烈建议，不等同于不可跳过的 `safe`。
- 更旧的客户端会忽略这项附加资产，仍按原有规则获取更新；更新器仍保留对缺失、损坏或超出范围策略的安全回退。
- 下载失败或策略校验失败不会阻断应用使用。资源包转换全程仍在本机离线完成，不上传资源包文件；更新检查与下载仅访问可信 HTTPS 白名单。

## 官方下载与构建溯源

- 官方 Release 同时提供安装包 EXE、同名 `.sha256`、`update-policy.json` 与 `build-info.json`。
- 更新器与官网优先通过 **`https://dl.2pyr.win`** 下载官方资产，由 Cloudflare Worker 做严格白名单代理与不可变边缘缓存；新链路不可用时回退官方 GitHub Release，安装包 SHA-256 强制校验不变。
- 构建固定 Rust 1.92.0、Node 22.20.0、npm 10.9.3 与 windows-2022；`build-info.json` 记录实际工具链、提交、构建前源码干净状态、渠道、VARIANT 与 ORIGIN。
- GitHub Actions 为 Release 资产生成 Artifact Attestation；beta.1 验证中发现并修复的锁文件与 dirty 误报、Worker JSON 白名单问题均已纳入 beta.2 与正式版。

## 验证与升级路径

- beta.2 完成 Beta 通道的官方构建、四类资产哈希与边缘缓存、`/beta` 跳转、构建溯源与 Attestation 验证后，转正 `2.210.0`。
- 稳定通道用户只会看到正式版；Beta 通道按既定语义只接收预发布版本。需要从 Beta 测试线转到正式版时，请确认更新器通道设置为「稳定」或「全部」。
- Beta 验证发布保留为历史 prerelease，不再作为推荐下载；请使用 `2.210.0` 或 `dl.2pyr.win/latest`。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
