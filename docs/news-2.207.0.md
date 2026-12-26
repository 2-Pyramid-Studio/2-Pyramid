# 2.207.0

> 本次主题：**转换内核独立成库，并移除转换期的着色器适配**。核心转换能力现在以纯 Rust crate、独立 CLI 和 C ABI 对外提供；转换页 / CLI / 配置里的 `adapt_shaders`、`delete_shaders` 开关与相关任务全部删除，Java 包内着色器改为原样保留。
> 本版是普通 `Stable-` 更新，**不是强制更新**。

## 主要变化

### 转换内核独立成库

- 新增纯 Rust crate `two-pyramid-core`（`src-tauri/crates/two-pyramid-core`），A-ROM 对象模型、原生任务、驱动、版本转换、结构分析、Bedrock 转换与 UImage 资源不再依赖 Tauri。
- 稳定门面 `Engine` 支持 `probe` / `analyze` / `plan` / `convert` / `convert_with` / `convert_batch`，提供阶段 / 任务进度事件与协作式取消；`PlanInfo.edges` 可预览 Java ↔ Bedrock 边任务。
- 新增独立 CLI `2-pyramid-cli`（`--versions` / `--analyze` / `--convert` / `--pack-diff`）。
- 新增 C ABI 动态库 `two-pyramid-ffi`（JSON 协议、进度回调、取消令牌、批量）与 C 头文件；另提供 `bindings/python` 的 ctypes 封装。
- core 的 `embed-assets` 内嵌项目自有的 UImage 资源（80 个文件），FFI / CLI 没有外部资源目录时也能工作；桌面应用仍优先使用安装目录资源。

### 移除转换期着色器适配

- 删除 `adapt_java_shaders` 任务、`shader_adapt.rs`、`drop_shaders.rs` 与 Bedrock 的 Java shader 结构转存；版本图中的边仍保留，但不再携带着色器任务。
- 移除 GUI、CLI、C ABI、core 与配置中的 `adapt_shaders` / `delete_shaders` 开关（旧配置中的这些键会被忽略）。
- **Java 转换现在原样保留包内的 `shaders/` / `post_effect/`，不再改写或删除**；目标版本兼容性由着色器自身决定。Bedrock 转换仍会剥离 Java-only 目录。
- `2pyr-gen.json` 的转换开关记录由七个改为五个，界面帮助、EULA、隐私声明与商店文案同步更新；历史 Release Notes 保留当时的记录。

### 开发与发布流程

- 新增 Windows GitHub Actions CI（`.github/workflows/ci.yml`）与 PR 模板、CODEOWNERS；`master` 引入 `protect-master` ruleset，要求 `test` 检查通过、分支最新，并禁止删除与 force push。
- 新增 `docs/ci.md`，贡献指南和发布清单同步更新；修正 core 抽取后的模块路径。
- 修复 GitHub Windows runner 上 `fs_browse` 长路径测试对短路径临时目录的依赖。

## 验证

- `npm run build` 通过；
- `cargo test --workspace --lib --no-fail-fast`：**96 app passed / 292 core passed / 6 ignored**；
- `cargo check --workspace --bins` 通过；
- `npm test` 覆盖的 workspace 测试与 CI 一致，发布前 CI `test` 通过。

## 已知边界

- `two-pyramid-core` 仍为 0.x；C ABI 版本为 `tp_api_version() == 1`；
- 日志开关仍是进程级（`EngineConfig.logging` / FFI `logging`）；
- overlay 模板里的 shader 制作与 Foray 对 shader 文件的读取 / 分析保留，不属于转换期适配；
- 正式的同能力 Fast-Pack 基准矩阵仍待补齐，合成冒烟结果见 [`fastpack-benchmark.md`](./fastpack-benchmark.md)；
- Bedrock 转换仍为实验性功能。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
