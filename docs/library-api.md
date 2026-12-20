# 2-Pyramid 对外转换库 API 设计（提案）

- 状态：**Phase 4 收尾（2026-12-20）：资源 embedding / Bedrock 计划 / 输出命名注入 / Python binding / Fast-Pack 冒烟基准已落地**
- 日期：2026-12-20
- 对象：2-Pyramid 2.206.0 / BUILD 22061
- 对标：`LongCold-ColdEternity-Team/Fast-Pack`（本地快照 1.3.26，commit `8d2e0c1`，GPL-3.0-only）
- 相关：[architecture.md](./architecture.md)、[benchmark.md](./benchmark.md)

> 目标不是把 2-Pyramid 的界面塞进一个 DLL，而是把 A-ROM 转换内核做成一个**可独立依赖、可跨语言接入、行为可观测**的底层库。

## 实施进展（2026-12-20）

Phase 1 已完成：

- 抽出 `src-tauri/crates/two-pyramid-core`：A-ROM、原生任务、`native_run`、`pack`、Bedrock、`perf`、日志与资源解析都在纯 Rust 侧；`cargo tree -p two-pyramid-core` 不再包含 Tauri。
- 桌面应用改为依赖 core；`src-tauri/src` 只保留 Tauri 命令、Foray、覆盖包工作台、更新器、资源解析桥接等应用代码。
- Tauri 应用启动时把解析到的 `UImage` 目录注册进 core；core 的 `resource_resolver` 不再需要 `AppHandle`。
- `2pyr-gen.json` 的 `generator_version` / `generator_build` 改为宿主注入（桌面/CLI 保持 2.206.0 / BUILD 值），核心库默认回落自身版本。
- 新增 `Engine` 门面：`probe` / `analyze` / `plan` / `convert` / `convert_with` / `convert_batch` + `ConvertRequest` / 分组 `ConvertOptions` / `PackInfo` / `ConvertReport`；底层模块仍可继续使用，但不作为稳定契约。
- 验证：core 297 passed / 6 ignored（`--features embed-assets` 为 298）；应用库 99 passed；应用二进制 `cargo check --bin 2-pyramid` 通过。

Phase 2 已完成（2026-12-20）：

- **真实进度**：`ProgressEvent` / `TaskState` / `ProgressCallback`；管线发出 extract / preflight / pipeline / post / pack / cleanup 六个阶段事件，原生任务在边界发出 Started / Finished，批量转换发出 Started / PackStarted / PackFinished / Finished。
- **协作式取消**：`CancelToken`；提取 / 重打包循环、管线阶段边界、任务边界都检查。取消时保留已完成批次，单包返回 `Error::Cancelled`。
- **精确输出**：`Output::Zip(PathBuf)` 直接指定目标 ZIP；拒绝覆盖已有文件、拒绝输入自身/输入内路径。
- **计划预览**：`Engine::plan`（Java 源/目标；Bedrock 暂不支持预览）。
- **批量**：`BatchRequest` / `BatchReport` / `Engine::convert_batch`（顺序执行，取消保留已完成部分）。
- **报告**：`ConvertReport.timing` 已包含逐任务画像（`task_profile`）、管线阶段分解与 IO / 清理耗时。

Phase 3 已完成（2026-12-20）：

- **独立 CLI crate**：新增 `src-tauri/crates/two-pyramid-cli`（lib + `2-pyramid-cli` 二进制），只用 `two-pyramid-core`；主程序 `2-pyramid` 的 `--convert` / `--analyze` / `--pack-diff` / `--versions` 改为委托这个 crate。
- **C ABI**：新增 `src-tauri/crates/two-pyramid-ffi`（cdylib / staticlib / rlib）+ C 头文件 `include/two_pyramid.h`；提供 `tp_engine_*` / `tp_probe` / `tp_plan` / `tp_convert` / `tp_convert_batch` / `tp_versions` / 进度回调 / 取消令牌 / 内存释放。复杂参数走 JSON；panic 不跨 FFI。
- **实际跨语言验证**：用 Python `ctypes` 加载 DLL 验证 `tp_versions`、`tp_probe`、`tp_convert`、进度事件和预取消（`conversion cancelled`）。
- `set_version.py` 同步覆盖 CLI / FFI 两个 Cargo.toml。

Phase 4 收尾（2026-12-20）：

- **UImage 资源 embedding**：core 新增 `embed-assets` feature；`build.rs` 把项目内 `assets/UImage` 的 80 个文件编进库，缺失外部资源时解到缓存目录并注册。FFI / 独立 CLI 默认启用；桌面应用仍优先使用安装目录资源。
- **Bedrock 计划预览**：`Engine::plan` 支持 Java ↔ Bedrock 边任务，`PlanInfo.edges` 返回 `bedrock_bedrock_to_java` / `bedrock_java_to_bedrock`；源 Bedrock zip 可识别。
- **输出命名注入**：`ConvertOptions.output_naming` → `ProcessOptions.output_naming` → `build_*_with_naming`；`None` 时才回落到用户配置。旧 `process_zip_timed` 保持原行为。
- **Python binding**：`bindings/python/two_pyramid`（ctypes；`Engine` / `CancelToken` / 进度回调 / 批量 / plan）；用实际 DLL 运行验证。
- **基准工具**：`tools/benchmark/fastpack_compare.py`，黑盒调用两边 CLI，输出 JSON（中位数 / 最小 / 最大 / 成功率 / 输出大小）；2026-12-20 合成冒烟结果记录在 [fastpack-benchmark.md](./fastpack-benchmark.md)。

仍未完成：

- Fast-Pack 同能力矩阵的正式基准（合成冒烟已完成，但输出包含 Fast-Pack 额外生成的 269 个协议物品资源，不能当最终结论）；
- 日志改为进程级开关（`EngineConfig.logging` / FFI `logging`），尚未做 per-engine 注入；输出命名已可显式注入；
- Node / .NET 等更多语言绑定（C ABI 与 Python wrapper 已就绪）；
- 1.0 API 冻结与跨平台预编译产物。

---

## 0. 结论先行

**建议做，但先做“核心库”，不要先做“C 接口大礼包”。**

1. 现在已经具备做库的内核条件：A-ROM 对象模型、任务注册表、原生任务、`native_run` 驱动器、版本转换、结构分析、Java ↔ Bedrock、CLI 与测试都在。
2. 现在不能直接当库用：`two_pyramid_lib` 是 **Tauri 应用库**（rlib/cdylib/staticlib），依赖 Tauri、WebView、更新器、Windows API；入口 `process_zip_timed` 有 16 个位置参数，报错是 `String`，进度是占位参数，取消是全局静态变量，资源靠 Tauri `AppHandle` 解析。
3. Fast-Pack 已经给出了一个可用的 Rust 库基线：`ConversionOptions`、`ConversionReport`、`PackInfo`，以及 `convert_pack` / `probe_pack` / `suggest_target` / `suggest_output`。它的形态值得借鉴，但不应照搬：
   - Fast-Pack 把 `compat`、`overlay`、`tables` 等内部模块都 `pub` 了，外部会耦合到实现细节；
   - 报错用 `anyhow::Result`，跨语言没有稳定错误码；
   - 进度是 `impl FnMut(&str, u8)`，只有步骤文本和百分比；
   - 库 API 没有独立的取消令牌；
   - 许可证是 GPL-3.0-only，代码、数据表和文档都不能拿来直接用。
4. 我们的差异化应该是：**MIT + A-ROM + Java ↔ Bedrock + 结构化报告 + 可取消/可观测 + 跨语言稳定 ABI**。不要为了对标 Fast-Pack 去堆它的表，先把“稳定、干净、可接入”做出来。

建议按三段走：

```text
现在                          Phase 1                         Phase 2/3
Tauri 应用库  ──抽核心──▶  two-pyramid-core  ──包装──▶  C ABI / CLI / 绑定
  (含 Tauri)                   (纯 Rust, 稳定门面)          (可发布、可对标)
```

---

## 1. 现状：离“库”还差什么

### 1.1 已有的资产

| 能力 | 现有位置 | 作为库的价值 |
|---|---|---|
| A-ROM 对象模型 | `src-tauri/src/arom/` | 高：这是内核，不是 UI 附属 |
| 原生任务 | `src-tauri/src/natives/` | 高：转换能力本体 |
| 任务调度/驱动 | `src-tauri/src/native_run.rs` | 高：可独立运行，不依赖 Tauri |
| 结构分析 / 版本转换 | `src-tauri/src/pack/` | 高：probe/analyze/convert 的基础 |
| CLI 报告 | `src-tauri/src/cli.rs` | 中：可以作为第一个外部消费者 |
| Java ↔ Bedrock | `src-tauri/src/bedrock_convert/`、版本转换边任务 | 高：Fast-Pack 没有的差异化 |
| A-ROM 任务计时 | `ConversionTiming` / `PipelinePhases` | 高：可观测性是后端库的卖点 |
| 性能档位 | `src-tauri/src/perf.rs` | 中：库应该允许显式传入，不读全局配置 |

### 1.2 当前不适合外部依赖的点

| 现状 | 问题 | 设计处理 |
|---|---|---|
| `two_pyramid_lib` 同时是 Tauri 库、`cdylib`、`staticlib` | 外部嵌入式用户会拖进 Tauri/WebView/Windows 依赖，体积和平台限制大 | 抽 `two-pyramid-core`，Tauri 应用反过来依赖 core |
| `process_zip_timed` 16 个位置参数 | API 易误用、不可读、不可版本化 | `ConvertRequest` + 分组 `ConvertOptions` |
| `Result<_, String>` | 宿主只能字符串匹配，无法稳定处理 | `Error` + 稳定错误码 |
| 进度参数 `_progress_callback` 基本未用 | UI/FFI 无法展示真实阶段 | `ProgressEvent` 事件流 |
| `CONVERSION_CANCELLED` 全局 `AtomicBool` | 多任务/多实例会互相影响 | 每个 job 一个 `CancelToken` |
| `resource_resolver` 依赖 `tauri::AppHandle` | 库不能在无 Tauri 环境解析 UImage/overlay | `EngineConfig.resources` 注入；库可内嵌资源 |
| 全局日志器、配置读取 | 库会污染宿主状态 | 核心库只产出事件/报告；日志由宿主接入 |
| `lib.rs` 公开 `arom`/`natives`/`perf` | 名称和结构会变成事实上的 API | 稳定门面在外，`raw`/引擎细节另行标注不稳定 |

---

## 2. 目标和非目标

### 目标

- 一个**纯 Rust**、默认无网络、无 GUI、无 Tauri 的转换核心库。
- 覆盖：探测、结构分析、单包转换、批量转换、任务计划/报告、版本目录、能力发现。
- 可用性：
  - Rust 直接依赖；
  - 不要求宿主先初始化 Tauri；
  - 可嵌入 CLI、桌面应用、服务端、CI 或其他语言绑定。
- 可观测：阶段、任务、警告、跳过原因、耗时、输出摘要。
- 可取消：按 job 取消，不影响其他 job。
- 可版本化：API 版本、报告 schema 版本、引擎版本分开。
- 可发布：crates.io 包 + 可选 C ABI + 后续语言绑定。
- 可验证：与 Fast-Pack 的黑盒对比有明确基准方法，不靠口头性能结论。

### 非目标（至少 v1 不做）

- 不把桌面 UI、Foray 工作台、画布、AI、安装器、更新器、商店逻辑塞进核心库。
- 不把 Android 的 OOBE / 法律阅读器 / 设置页搬进通用核心。
- 不承诺 A-ROM 内部任务、`Layer`/`Tx`/`BlobStore` 的稳定性。
- 不复制 Fast-Pack 的 GPL 代码、数据表、资源、文案或界面。
- 不在 v1 做 WASM（文件系统、ZIP、资源和性能约束另算）。

---

## 3. 建议的 crate 结构

```text
code/src-tauri/
├─ crates/
│  ├─ two-pyramid-core/        # 纯 Rust，稳定转换门面；rlib
│  │  ├─ src/lib.rs            # 稳定导出 + 底层模块
│  │  ├─ src/engine.rs         # Engine / 请求 / 报告
│  │  └─ ...
│  ├─ two-pyramid-cli/         # 独立 CLI（lib + 2-pyramid-cli）
│  └─ two-pyramid-ffi/         # C ABI（cdylib + staticlib + header）
├─ src/                        # Tauri 应用；命令适配、Foray、覆盖包、更新器
└─ Cargo.toml                  # 仍为 Cargo workspace 根（保持 Cargo.lock 与 target 路径不变）
```

**第一批只做 `two-pyramid-core`，FFI 放到第二批。**
`two-pyramid-cli` 可以晚一点，但有一个独立 CLI 作为“外部调用样例”很重要；CLI 必须只依赖 core，而不是反过来。

> 实现位置说明：Phase 1 把 core 放在 `src-tauri/crates/` 下，而不是仓库顶层 `code/crates/`，这样不需要移动 workspace 根、`Cargo.lock`、`target/` 与发布脚本路径。对外发布时 crate 名与 API 不受影响。

### 3.1 资源策略

当前 `image_utils` 和 `resource_resolver` 通过 Tauri `AppHandle` 找 `UImage` / `overlay`。库不能复用这套全局缓存。建议：

```rust
pub struct EngineConfig {
    /// 外部资源目录；None 时使用内嵌资源（若启用 embed-assets）。
    pub resource_dir: Option<std::path::PathBuf>,
    /// 是否使用编译进库的资源。桌面应用可以关闭，改用安装目录资源。
    pub use_embedded_assets: bool,
    /// 临时目录与并发上限等。
    pub limits: SafeLimits,
    pub performance: PerformanceOptions,
    pub temp_dir: Option<std::path::PathBuf>,
}

pub enum ResourceSet {
    Embedded,
    Directory(std::path::PathBuf),
    Custom(Box<dyn ResourceProvider>),
}
```

- 库默认：内嵌资源（feature `embed-assets`），开箱即用。
- 桌面应用：显式传安装目录，避免二进制重复打包。
- 资源缺失必须是**结构化错误**，不是日志里的 warning。
- UImage / overlay 的许可证与 NOTICE 继续随包分发；不要把 Fast-Pack 的资产混进来。

---

## 4. 稳定 API 草案

### 4.1 Rust 入口

```rust
use two_pyramid_core::{
    CancelToken, ConvertOptions, ConvertRequest, Engine, EngineConfig,
    Output, ProgressEvent, Target,
};

fn convert_one() -> Result<(), two_pyramid_core::Error> {
    let engine = Engine::new(EngineConfig::default())?;

    // 1) 先探测，不启动转换
    let info = engine.probe("packs/demo.zip")?;
    println!(
        "{} — pack_format {} ({} files)",
        info.version_label.as_deref().unwrap_or("unknown"),
        info.pack_format,
        info.file_count
    );

    // 2) 再转换
    let request = ConvertRequest::builder()
        .source("packs/demo.zip")
        .target(Target::parse("1.21.4")?)
        .output(Output::zip("out/demo-1.21.4.zip"))
        .options(ConvertOptions::default())
        .build()?;

    let cancel = CancelToken::new();
    let report = engine.convert(&request, &cancel, &mut |event| {
        if let ProgressEvent::Phase { name, .. } = event {
            eprintln!("phase: {name}");
        }
    })?;

    println!(
        "{} -> {} ({} files)",
        report.source.file_count,
        report.output.path.display(),
        report.output.file_count
    );
    Ok(())
}
```

核心对象建议保持很小：

| 类型 | 职责 |
|---|---|
| `Engine` | 线程安全、可克隆的引擎句柄，持有资源与默认配置 |
| `EngineConfig` | 资源、临时目录、性能、限额 |
| `ConvertRequest` | 一次转换的输入、目标、输出、选项 |
| `ConvertOptions` | 分组后的转换选项，带 `Default` 与 builder |
| `Target` | 目标类型：Java 版本 / pack_format / Bedrock |
| `Output` | `Zip(path)` / `Folder(path)` / `Auto` |
| `CancelToken` | 每个 job 独立取消 |
| `ProgressEvent` | 阶段、任务、警告、完成等事件 |
| `ConvertReport` | 结构化、可序列化结果 |
| `Error` | 稳定错误码 + 可读信息 + 细节 |

### 4.2 `Engine` 方法建议

```rust
impl Engine {
    pub fn new(config: EngineConfig) -> Result<Self, Error>;
    pub fn api_version(&self) -> ApiVersion;
    pub fn engine_version(&self) -> &str;
    pub fn capabilities(&self) -> Capabilities;
    pub fn versions(&self) -> &VersionCatalog;

    pub fn probe(&self, source: impl AsRef<Path>) -> Result<PackInfo, Error>;
    pub fn analyze(&self, source: impl AsRef<Path>) -> Result<PackAnalysis, Error>;
    pub fn plan(&self, request: &ConvertRequest) -> Result<ConvertPlan, Error>;
    pub fn convert(
        &self,
        request: &ConvertRequest,
        cancel: &CancelToken,
        progress: &mut dyn FnMut(&ProgressEvent),
    ) -> Result<ConvertReport, Error>;
    pub fn convert_batch(
        &self,
        batch: &BatchRequest,
        cancel: &CancelToken,
        progress: &mut dyn FnMut(&ProgressEvent),
    ) -> Result<BatchReport, Error>;
}
```

设计约束：

- `Engine` 不读全局配置、不初始化全局日志、不依赖 Tauri。
- `convert` 可以并发调用；临时目录、取消、性能预算都按 job 隔离。
- `plan` 只产出任务清单和一个 `reason`，不写产物；让宿主 UI/调度器能预览。
- `probe` 必须比 `convert` 便宜得多；不要为了返回 `PackInfo` 把包完整解压。
- 所有公开路径在库内用 `PathBuf` / `Path`，不暴露 `String` 路径约定。

### 4.3 选项：从 16 个 bool 变为分组类型

现有的 `MixedRunOptions` 已经把含义写清楚了，库门面应当沿着它分组，而不是继续平铺：

```rust
#[non_exhaustive]
pub struct ConvertOptions {
    pub content: ContentOptions,
    pub compat: CompatOptions,
    pub output: OutputOptions,
    pub metadata: MetadataOptions,
    pub performance: PerformanceOptions,
    pub limits: SafeLimits,
    pub source_version: Option<u32>,
}

#[non_exhaustive]
pub struct ContentOptions {
    pub generate_content: bool,
    pub convert_item_definitions: bool,
    pub convert_cit: bool,
    pub delete_cit: bool,
}

#[non_exhaustive]
pub struct CompatOptions {
    pub fix_alpha_layers: bool,
    pub adapt_shaders: bool,
    pub delete_shaders: bool,
    pub run_gui_surgeon: bool,
}

#[non_exhaustive]
pub struct OutputOptions {
    pub format: OutputFormat,          // zip / folder / auto
    pub write_gen_metadata: bool,
    pub name_template: Option<String>,
    pub overwrite: OverwritePolicy,    // 默认拒绝覆盖
}
```

- 默认值必须和当前 GUI/CLI 的默认一致，尤其是 `transform` 相关的默认（例如 `convert_cit = false`、`generate_content = true`、`adapt_shaders = true`）。
- 默认值改变属于**破坏性变更**，写进 semver 政策。
- 对 `#[non_exhaustive]` 的 struct，新增字段不算破坏性变更；绑定层用 JSON 容忍未知字段。
- 目标版本用 `Target`，不要继续让 `1000` 代表 Bedrock。

### 4.4 报告：结构化、可序列化、可解释

建议 `ConvertReport` 至少包含：

```rust
#[derive(Serialize)]
pub struct ConvertReport {
    pub schema_version: u32,
    pub engine_version: String,
    pub source: PackInfo,
    pub target: TargetInfo,
    pub output: OutputInfo,
    pub timings: ConversionTiming,
    pub phases: PipelinePhases,
    pub tasks: Vec<TaskReport>,
    pub warnings: Vec<Warning>,
    pub skipped: Vec<SkipReason>,
    pub stats: OutputStats,
}
```

- `PackInfo`：版本、pack_format、文件数、结构、有/无 mcmeta、是否 Bedrock、特征开关、是否需要资源。
- `TaskReport`：任务名、阶段、耗时、是否并行、结果（执行/跳过/失败）。
- `ConversionTiming` / `PipelinePhases` 已有数据可直接复用，不要另造两套计时。
- 报告只包含数据，不拼中文/英文展示文本；展示由宿主做。这样 CLI、GUI、服务端、绑定可以共用一份报告。
- schema 版本单独演进，不能和 crate 版本混为一个。
- 可选摘要：输出 ZIP 的 SHA-256（默认关闭，避免为报告多做一次全文件扫描）。

### 4.5 错误模型

```rust
#[non_exhaustive]
pub enum Error {
    InputNotFound { path: PathBuf },
    UnsupportedInput { detail: String },
    UnsupportedTarget { detail: String },
    OutputConflict { path: PathBuf },
    ResourceMissing { name: String },
    LimitExceeded { detail: String },
    Cancelled,
    Io { detail: String },
    Internal { detail: String },
}
```

每个变体可以通过方法返回稳定错误码，例如：

| 错误码 | 语义 |
|---|---|
| `INPUT_NOT_FOUND` | 输入路径不存在 |
| `UNSUPPORTED_INPUT` | 容器/结构无法识别 |
| `UNSUPPORTED_TARGET` | 目标版本不受支持或对当前输入不适用 |
| `OUTPUT_CONFLICT` | 输出已存在且策略不允许覆盖 |
| `RESOURCE_MISSING` | 内嵌/外部资源缺失 |
| `LIMIT_EXCEEDED` | 安全限额（条目数/深度/总量/压缩比）触发 |
| `CANCELLED` | 调用方取消 |
| `IO` | 文件系统错误 |
| `INTERNAL` | 不应发生的实现错误 |

不要用异常/panic 当错误协议；不要要求绑定层解析中文错误消息。

### 4.6 进度与取消

```rust
#[non_exhaustive]
pub enum ProgressEvent {
    Started { total_packs: usize },
    PackStarted { index: usize, source: PathBuf },
    Phase { name: &'static str, index: u32, total: u32 },
    Task { name: &'static str, state: TaskState },
    Warning { code: &'static str, message: String },
    PackFinished { index: usize, ok: bool },
    Finished,
}
```

- `CancelToken` 是 per-job；取消是协作式，允许在任务边界停止。
- 进度回调**允许乱序/并发**（任务并行），绑定层需要自己串行化再更新 UI。
- 回调不应调用 `Engine` 的阻塞转换方法；回调里只记录/转发。
- 绑定层可以把事件 JSON 化；事件里只放机器可读的 `code` + 数据，不放展示文案。

---

## 5. 与 Fast-Pack 的 API 对照

| 维度 | Fast-Pack 1.3.26 | 本提案 |
|---|---|---|
| Rust 库入口 | `convert_pack(&Path, &Path, &ConversionOptions, FnMut(&str, u8))` | `Engine::convert(&ConvertRequest, &CancelToken, &mut progress)` |
| 探测 | `probe_pack(&Path) -> PackInfo` | `Engine::probe`；`PackInfo` 更明确区分 Bedrock/Java |
| 建议 | `suggest_target` / `suggest_output` | 可提供，但先放 `Target::suggest` / 输出策略 |
| 选项 | 扁平 `ConversionOptions`，公开字段 | 分组 `ConvertOptions`，默认/builder/non_exhaustive |
| 报错 | `anyhow::Result` | `Error` + 稳定错误码 |
| 进度 | 步骤文本 + 百分比 | `ProgressEvent`，阶段/任务/警告/取消 |
| 取消 | 库 API 没有独立令牌 | `CancelToken` per job |
| 模块暴露 | 大量 `pub mod`；内部实现即 API | 稳定门面 + 可选不稳定 `raw` |
| 报告 | `ConversionReport`，含文本渲染 | 纯数据结构 + schema 版本；展示归宿主 |
| UI/客户端逻辑 | 库内包含部分客户端/覆盖逻辑 | 核心库不包含 UI/客户端安装动作 |
| 资源 | 编译期内嵌参考数据 | `Embedded` 或 `Directory` 注入 |
| 跨语言 | 主要 Rust | Rust → C ABI（JSON）→ 可选语言绑定 |
| 许可证 | GPL-3.0-only | MIT（数据/资源各自标注） |

### 可以借鉴的 Fast-Pack 思路

- **单一转换入口 + 明确的 options/report/probe**：外部用户一眼知道怎么调用。
- **版本目录是数据，不是散落在 UI 里的字符串**：`versions()` 应是权威来源。
- **示例程序作为数据/性能审计工具**：先有可重复运行的示例，再有宣传结论。
- **失败后给出可解释的报告**：不要只返回一个 `false` 或一段日志。

### 明确不借鉴的

- 不照搬 `pub mod compat`、`pub mod tables`、`pub mod overlay` 等内部模块。
- 不复制 GPL 代码、内置 JSON/JSONL 数据、着色器、覆盖包、UI/文案。
- 不把“客户端自动设置”这类带环境副作用的行为放进核心库。

---

## 6. 跨语言与 ABI

### 6.1 第一版：C ABI + JSON

建议 FFI crate 只做薄适配，所有复杂参数和报告都用 JSON：

```c
uint32_t tp_api_version(void);

TpEngine *tp_engine_create(const char *config_json, char **error_json);
void tp_engine_destroy(TpEngine *engine);

char *tp_probe(TpEngine *engine, const char *source_path, char **error_json);

char *tp_convert(
    TpEngine *engine,
    const char *request_json,
    TpCancelToken *cancel,
    void (*progress_cb)(const char *event_json, void *user_data),
    void *user_data,
    char **error_json
);

void tp_string_free(char *value);
```

- 返回的字符串由库分配，调用方用 `tp_string_free` 释放；错误通过 `error_json` 输出，不依赖线程局部变量。
- 回调也是 JSON，便于 Python/Node/C#/Go 绑定复用；不要暴露 Rust 泛型、trait 对象或 `PathBuf`。
- 取消令牌显式传入；调用方可以在 C 侧的工作线程里执行 `tp_convert`，另一线程调用 `tp_cancel`。
- 先不提供“异步 job 句柄”的复杂状态机；如果以后需要，再在 C ABI 上增加 `tp_job_*`，不破坏现有同步接口。

### 6.2 语言绑定顺序

1. **Rust crate**：直接依赖，优先保证 `cargo doc`/`cargo test` 与无 Tauri 依赖。
2. **C ABI**：给 C# / Go / C++ / 自研启动器；同时给 Python/Node 的 C 扩展提供基础。
3. **Python（PyO3/maturin）** 或 **Node（napi-rs）**：等有明确接入需求再做；不要一开始维护四套绑定。
4. **UniFFI**：如果主要是移动端/Kotlin/Swift，再评估。

### 6.3 版本协议

- 三个版本分开：
  - `engine_version`：转换引擎版本（如 `2.206.0`）
  - `api_version`：库门面/ABI 主版本
  - `schema_version`：JSON 请求/报告结构版本
- 新增可选字段、枚举新值、错误码新增：小版本/兼容变更。
- 删除字段、改语义、改默认行为：主版本；同时提升 `schema_version`。
- 库进入 `1.0` 前保持 `0.x`；但 `0.x` 也应遵守文档化的兼容策略，避免反复破坏早期采用者。

---

## 7. 对标 Fast-Pack 的基准计划

**先定方法，再跑数字。** 不能拿“我们的桌面应用比它快”当库指标；必须同输入、同目标、同输出形态、同机器。

### 7.1 必测矩阵

| 用例 | 输入 | 目标 | 目的 |
|---|---|---|---|
| 小包 | 16x 资源包，旧版本 | 1.21.4 | 启动/固定开销 |
| 中包 | 64x 资源包 | 26.4 | 常见转换 |
| 大包 | 256x / 多文件 | 26.4 | 内存、解除压缩、ZIP |
| 降级 | 1.21.4 → 1.8.9 | 旧目标 | 反向版本边 |
| 同版本 | 26.4 → 26.4 | 同版本 | 整理/探针路径 |
| Bedrock（可选） | Java → Bedrock | `.mcpack` | 2-Pyramid 差异化，标 N/A 给 Fast-Pack |
| 失败包 | 损坏 ZIP / 不支持的包 | — | 错误协议与安全限额 |

### 7.2 指标

- 冷启动/热缓存 wall-clock；
- CPU 时间、峰值 RSS；
- 阶段耗时（`extract` / `pipeline` / `pack` / `cleanup`；我方已有 `PipelinePhases`）；
- 输出 ZIP 大小与文件数；
- 正确性：
  - 文件清单（忽略 ZIP 顺序/时间戳差异）；
  - JSON/文本语义；
  - PNG 像素差异（尺寸、RGBA、像素哈希）；
  - 目标游戏可加载性（若测试环境可用）；
- 失败率/跳过原因；
- 重复 5 次的中位数，记录机器、系统、磁盘、是否冷缓存、是否并行。

### 7.3 约束

- Fast-Pack 只作为**黑盒二进制**用于性能对比；不把它的 GPL 代码或数据引入本仓库。
- 对比要标注能力差异：Fast-Pack 有更深的 Java 兼容表；2-Pyramid 有 Java ↔ Bedrock、GUI 剥图、不同任务集。不能只比较耗时。
- 结果是“同能力子集”的对比；每条结果都附输入/目标/输出格式/commit/CPU/版本。
- 基准脚本不进发布包；不把测试素材（可能含第三方版权）提交进仓库。

---

## 8. 实施顺序（建议）

### Phase 0：冻结门面（只写设计和骨架）

- 定稿本文件；用一页 API 示例评审命名。
- 建 `crates/two-pyramid-core` 空壳与 `raw` 边界；定 `Error`、`ProgressEvent`、`ConvertReport` 的字段。
- 确定“Tauri 应用 → core”的依赖方向。
- 验收：评审通过；不改变现有构建产物。

### Phase 1：抽核心（最大工作量）

- 把 A-ROM、原生任务、`native_run`、`pack`、`bedrock_convert`、`perf` 等纯逻辑迁到 core。
- 把 Tauri 专属部分留在 app：`commands`、`updater`、`overlay` 编辑器、`foray`、窗口/日志初始化。
- 资源解析改为 `EngineConfig` 注入；日志从核心移除/改为可选；全局取消改 per-job。
- app 与 CLI 都改依赖 core；保持现有 `cargo test` 与 CLI 行为。
- 验收：
  - `cargo tree -p two-pyramid-core` 不含 `tauri` / `webview2` / `windows-sys`（或仅平台可选）；
  - 原应用测试通过；
  - 同一输入与旧管线产出一致（用现有 golden 测试/文件清单对比）。

### Phase 2：库体验

- `ConvertRequest` / `ConvertOptions` / `ProgressEvent` / `CancelToken` 全部落地。
- 增加 `probe`、`plan`、`analyze`、`convert_batch` 的公开 API。
- 独立 CLI 作为样例消费者；输出 JSON 报告。
- `cargo doc` 示例、README、API 稳定性说明、0.1 发布。
- 验收：外部最小示例程序只依赖 core 即可完成探测 + 转换 + 读报告。

### Phase 3：FFI 与绑定

- C ABI + C header + 一个 C/C#/Go 最小样例。
- 根据需求做 Python / Node 绑定；不一次铺开。
- 预编译 Windows/Linux/macOS 产物；写明资源/许可证/NOTICE。
- 验收：跨语言示例能取消任务、读进度、读结构化报告。

### Phase 4：对标与 1.0

- 按第 7 节跑 Fast-Pack 对比。
- 公开结果、限制、未覆盖能力。
- 冻结 1.0 API；此后按 semver 维护。

---

## 9. 风险与取舍

| 风险 | 影响 | 缓解 |
|---|---|---|
| 抽取时改变默认选项 | 产物或旧报告不一致 | 默认值表；旧/新管线同输入对比；失败即回滚 |
| 资源脱离 Tauri 后行为变化 | UImage/overlay 找不到或行为不同 | 先做资源注入与 golden；保留目录模式 |
| 全局状态清除不彻底 | 并发调用串状态 | 搜索 `static`、全局 logger、cancel、config；为并发测试加锁 |
| 公开 A-ROM 导致 API 冻结 | 后续任务重构受限 | 稳定门面只暴露请求/报告；raw 单独标记不稳定 |
| 早期 API 设计过度 | 绑定层难以维护 | 先 Rust+C ABI JSON，后语言专用绑定；schema 版本化 |
| GPL 污染 | 法务风险 | 只做黑盒基准；不复制数据/代码；数据自采 |
| 库体积变大 | 嵌入资源/依赖 | feature 分层：核心/embed-assets/FFI；桌面复用安装目录资源 |

---

## 10. 待确认的决策

1. **先抽 core，还是先给现有 `two_pyramid_lib` 加一个 C ABI？**
   - 推荐：先抽 core。否则外部依赖仍会拖进 Tauri，且全局状态无法清理。
2. **库默认怎么带资源？**
   - 推荐：`two-pyramid-core` 提供 `embed-assets` 默认开启；桌面应用关闭并传目录；FFI 发布版内嵌。
3. **跨语言第一目标？**
   - 推荐：Rust + C ABI；Python/Node 等有真实需求再做。
4. **API 名称与 crate 名？**
   - 建议 `two-pyramid-core` / `two_pyramid_core`，C ABI 前缀 `tp_`；避免以数字开头的 crate 名。
5. **是否接受先发 `0.1`，等基准与绑定稳定后再发 `1.0`？**
   - 推荐接受；但默认值和错误码从第一天起就要文档化。
6. **基准测试素材如何准备？**
   - 建议用自己构造/拥有授权的包，放在仓库外；Fast-Pack 只做独立构建后的黑盒运行。

---

## 附录 A：Fast-Pack 当前对外表面

- `src/lib.rs`：公开 `batch`、`builtin_overlays`、`cli`、`client_audio`、`compat`、`converter`、`crosshair`、`overlay`、`tables`、`tasks`；重导出 `ConversionOptions`、`ConversionReport`、`PackInfo`、`convert_pack`、`probe_pack`、`suggest_output`、`suggest_target` 及版本表函数。
- `convert_pack` 签名：`(source: &Path, destination: &Path, options: &ConversionOptions, progress: impl FnMut(&str, u8)) -> Result<ConversionReport>`。
- `PackInfo` 包含 `ok`、路径、名称、格式、版本标签、文件/贴图数、mcmeta/assets、布局、建议目标、错误、特征。
- `ConversionOptions` 是扁平公开字段；`ConversionReport` 自己有 `render()` 文本输出。
- 许可证：GPL-3.0-only；内部数据/资产另有权利声明。

## 附录 B：当前 2-Pyramid 关键代码索引

| 文件 | 与库设计的关系 |
|---|---|
| `src-tauri/Cargo.toml` | 现在是 Tauri 应用库，同时声明 `staticlib`/`cdylib`/`rlib` |
| `src-tauri/src/lib.rs` | 公开 `arom`/`native_run`/`natives`/`perf`，但整体启动仍依赖 Tauri |
| `src-tauri/src/arom/` | 应成为 core 的底层对象模型 |
| `src-tauri/src/native_run.rs` | 应成为 core 的转换驱动；选项需要门面分组 |
| `src-tauri/src/pack/version_converter.rs` | `process_zip_timed` 是当前事实入口；库应包一层 typed request |
| `src-tauri/src/commands/conversion.rs` | 全局取消/运行标志应移出 core |
| `src-tauri/src/resource_resolver.rs` | Tauri `AppHandle` 解析应替换为 `ResourceSet` 注入 |
| `src-tauri/src/cli.rs` | 可作为第一个 core 外部消费者与基准调用样例 |
| `src-tauri/src/perf.rs` | 性能策略应可显式传给 `EngineConfig` |

---

**结论**：这是一个值得做的方向，而且我们已经有比 Fast-Pack 更独特的内核结构（A-ROM + Java ↔ Bedrock + 结构化计时）。第一步不要急着写 C 头文件，先把 `two-pyramid-core` 抽干净、把选项/报告/错误/取消这四件事定型；库的可信度来自“外部能稳定依赖”，不是“导出的函数多”。
