//! 2-Pyramid 转换核心（A-ROM）。
//!
//! 这个 crate 不依赖 Tauri、WebView、更新器或桌面 UI；它提供转换内核、
//! 结构分析、版本转换与原生任务。桌面应用与 CLI 都依赖这里。
//!
//! 当前阶段（Phase 1）先把既有内核原样抽出，公开 API 仍以
//! [`pack::version_converter`] / [`pack::analysis`] 为主；稳定的高层
//! `Engine` 门面会在后续阶段逐步覆盖这些入口。

pub mod arom;
pub mod bedrock_convert;
pub mod config;
mod chest_region;
mod color;
pub mod color_utils;
pub mod engine;
pub mod gen_metadata;
pub mod image_utils;
mod invoke_conversion;
pub mod logger;
pub mod native_run;
pub mod natives;
pub mod pack;
pub mod paths;
pub mod perf;
pub mod progress;
pub mod resource_resolver;
mod scale_factor;
pub mod task_registry;

pub use engine::{
    BatchReport, BatchRequest, CompatOptions, ContentOptions, ConvertOptions, ConvertReport,
    ConvertRequest, Engine, EngineConfig, Error, MetadataOptions, Output, PackInfo, PlanInfo,
    Target, VersionInfo,
};
pub use progress::{CancelToken, ProgressCallback, ProgressEvent, TaskState};

/// 只读资源包结构分析（CLI / Tauri 命令 / 库共用）。
pub use pack::analysis::{analyze_dir, analyze_zip, LayerInfo, PackAnalysis, PackShape};

/// 输出对比 / 质量闸门。
pub use pack::diff as pack_diff;

/// 无界面转换的既有管线入口与版本解析。
pub use pack::version_converter::{
    pack_format_label_for_output, process_zip_timed, process_zip_timed_with, render_target_versions,
    resolve_target_format, ConversionTiming, ProcessOptions,
};

/// 后台临时目录清理的等待接口（短命进程退出前调用）。
pub use pack::io::{pending_cleanups, set_cleanup_mode, wait_for_cleanups, CleanupMode};

/// 刷出核心日志缓冲（短命进程退出前必须调用）。
pub fn flush_logs() {
    logger::GLOBAL_LOGGER.flush();
}
