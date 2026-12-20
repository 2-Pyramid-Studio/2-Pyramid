//! 进度事件与协作式取消。
//!
//! 进度回调是线程安全的：任务可能并行执行，事件会从不同线程发出。回调里不要
//! 做重活，也不要直接再次调用 `Engine::convert`；转发到 UI/日志即可。

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::Serialize;

/// 任务级进度状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskState {
    Started,
    Finished,
    Failed,
}

/// 转换进度事件。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
#[non_exhaustive]
pub enum ProgressEvent {
    /// 一次转换（或一批转换）开始。
    Started { total_packs: usize },
    /// 单个包开始。`index` 从 0 开始。
    PackStarted { index: usize, source: PathBuf },
    /// 进入一个管线阶段。`index` 从 1 开始，`total` 是当前阶段总数。
    Phase {
        name: &'static str,
        index: u32,
        total: u32,
    },
    /// 单个原生任务开始、结束或失败。
    Task { name: String, state: TaskState },
    /// 单个包结束。
    PackFinished { index: usize, ok: bool },
    /// 整次转换（或一批）结束。
    Finished,
}

/// 线程安全的进度回调。
#[derive(Clone)]
pub struct ProgressCallback(Arc<dyn Fn(ProgressEvent) + Send + Sync>);

impl ProgressCallback {
    pub fn new<F>(callback: F) -> Self
    where
        F: Fn(ProgressEvent) + Send + Sync + 'static,
    {
        Self(Arc::new(callback))
    }

    pub fn emit(&self, event: ProgressEvent) {
        (self.0)(event);
    }
}

impl fmt::Debug for ProgressCallback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProgressCallback")
    }
}

/// 协作式取消令牌。克隆共享同一状态。
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}
