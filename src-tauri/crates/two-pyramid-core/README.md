# two-pyramid-core

2-Pyramid 的纯 Rust 转换核心：A-ROM 对象模型、原生任务、`native_run`、资源包 I/O / 结构分析、版本转换与 Bedrock 转换。

这个 crate **不依赖 Tauri、WebView、更新器或桌面 UI**。桌面应用、CLI 和后续的 C ABI / 语言绑定都依赖它。

## 当前状态（Phase 2）

- 已从 `src-tauri` 抽出，桌面应用反向依赖本 crate。
- 现有公开 API 仍包括 `process_zip_timed`、`analyze_zip`、`analyze_dir`、`pack_diff` 等底层入口；这些入口保持可用。
- 稳定门面：`Engine` / `ConvertRequest` / 分组 `ConvertOptions` / `PackInfo` / `ConvertReport` / `PlanInfo`。
- 已接入：`ProgressEvent` / `ProgressCallback`（阶段与任务事件）、`CancelToken`（协作式取消）、`Output::Zip(path)`、`Engine::plan`、`PlanInfo.edges`（Bedrock 边任务）、`Engine::convert_with`、`Engine::convert_batch`。
- 资源：外部 `resource_dir` 优先；开启 `embed-assets` 时内嵌 `assets/UImage`（FFI / 独立 CLI 默认启用）。
- 输出命名：`ConvertOptions.output_naming` 可显式覆盖；未设置时仍读取原用户配置。
- C ABI / 独立 CLI / Python binding 位于 `../two-pyramid-ffi`、`../two-pyramid-cli`、`../../../bindings/python`。

完整设计（含 Fast-Pack 对标和基准计划）见仓库内的 [`docs/library-api.md`](../../../docs/library-api.md)。

## 最小示例

```rust
use two_pyramid_core::{ConvertOptions, ConvertRequest, Engine, EngineConfig, Output, Target};

fn main() -> Result<(), two_pyramid_core::Error> {
    let engine = Engine::new(EngineConfig::default())?;

    let info = engine.probe("demo.zip")?;
    println!(
        "format={:?} files={} label={:?}",
        info.pack_format, info.file_count, info.version_label
    );

    let report = engine.convert(&ConvertRequest {
        source: "demo.zip".into(),
        target: Target::parse("1.21.4")?,
        output: Output::Directory("out".into()),
        options: ConvertOptions::default(),
    })?;

    println!("{}", report.output.display());
    Ok(())
}
```

进度与取消：

```rust
let cancel = two_pyramid_core::CancelToken::new();
let progress = two_pyramid_core::ProgressCallback::new(|event| {
    eprintln!("{event:?}");
});

let report = engine.convert_with(&request, Some(&progress), Some(&cancel))?;
```

- 进度事件：`Started`、`PackStarted`、`Phase`、`Task`、`PackFinished`、`Finished`。
- 取消是协作式的：在提取 / 重打包循环、阶段边界与任务边界检查。
- `Output::Zip(path)` 精确指定 ZIP，已存在时拒绝覆盖。
- `Engine::plan` 只读预览任务计划；Bedrock 源/目标的边任务在 `PlanInfo.edges` 中返回。

`EngineConfig::default()` 使用核心的默认资源查找；桌面包可在 `resource_dir` 中传入包含 `UImage/` 的目录。生成器版本 / 构建号默认使用 core 自身版本，宿主可在转换前调用 `gen_metadata::set_generator_info` 注入自己的版本。

## 验证

在 `src-tauri/` 下：

```bash
cargo test -p two-pyramid-core --lib
cargo test --lib
cargo check --bin 2-pyramid
```

当前：core 默认 feature 下 297 passed / 6 ignored；应用库 99 passed；核心 crate 的依赖树不包含 Tauri。`--features embed-assets` 为 298 passed（多一条内嵌资源测试）。
