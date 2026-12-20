//! 转换启动提示（历史名 `invoke_conversion` 保留，避免大面积改调用点与注释）。
//!
//! ## 这个模块现在**不做任何事**
//!
//! 它曾经是任务注册表：把 88 个任务的**元数据**登记进调度器，并提供那些任务的
//! **闭包实现**。M3 收官后两件事都已不复存在：
//!
//! | 曾经 | 现在 |
//! |---|---|
//! | 88 个闭包实现 | 全部删除，改为 `natives/` 下的原生 `TaskDecl` |
//! | 元数据在这里登记 | 移到 [`crate::task_registry::REGISTRY`]（纯数据表） |
//! | Bedrock 边任务在此注册 | 走 `pack::version_converter::run_bedrock_edge_task`，从不经本驱动 | 

use std::path::Path;

use crate::arom::engine::scheduler::Scheduler;

/// 历史入口：曾经在这里注册全部任务。
///
/// [`crate::task_registry::REGISTRY`]，实现由 `native_run::native_for` 提供。
///
/// 保留函数是**为了不改调用点**（`native_run` 的放置规则用例与 `pack::diff` 闸门都调它）。
/// 参数的唯一用途是让启动日志能说明"这份计划是针对哪个包、哪对版本"。
#[allow(clippy::too_many_arguments)]
pub fn register_tasks(
    scheduler: &mut Scheduler,
    target_path: &Path,
    target_version: u32,
    source_version: u32,
    run_gui_surgeon: bool,
    fix_alpha_layers: bool,
    adapt_shaders: bool,
) {
    use crate::log_debug;

    // 计划（哪些任务、什么顺序）由 `ConversionMaps` 决定，与"注册了什么实现"无关；
    // 每个名字的实现由驱动 `native_run::native_for` 提供。
    log_debug!(
        "task plan source ready (registered implementations: driver-native); input={:?} {} -> {}",
        target_path.file_name().unwrap_or_default(),
        source_version,
        target_version
    );
    let _ = (scheduler, target_path, run_gui_surgeon, fix_alpha_layers, adapt_shaders);
}
