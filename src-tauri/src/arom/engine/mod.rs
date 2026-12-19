//! 计划与分桶执行，只做三件事，全部与"转换实现"无关：
//!
//! - [`conversion_maps`]：版本对 → 该跑哪些任务（纯数据，顺序即语义）
//! - [`scheduler`]：按阶段分桶执行已注册任务（`plan` 取顺序、`execute_version_conversion` 执行）
//! - [`error`]：`EngineError` / `EngineResult`
//!
//! 转换实现在 [`crate::natives`]，任务声明在 [`crate::task_registry`]；本模块负责计划本身
//! （`plan` 是驱动取任务顺序的唯一来源），以及 Bedrock 边任务（j2b/b2j，
//! `pack::version_converter::run_bedrock_edge_task`）。

pub mod conversion_maps;
pub mod error;
pub mod scheduler;
