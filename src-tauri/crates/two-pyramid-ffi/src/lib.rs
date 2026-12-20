//! `two-pyramid-ffi`：把 `two-pyramid-core` 暴露成 **C ABI**。
//!
//! 设计原则：
//! - 复杂参数 / 结果全部用 JSON，C ABI 只负责指针、字符串和函数指针；
//! - 所有字符串由库用 [`tp_string_free`] 释放；`tp_last_error` 返回线程局部
//!   的最近错误（生命周期到下一条错误）；
//! - 进度回调收到的是 [`ProgressEvent`] 的 JSON；回调在转换线程上调用，可能
//!   来自并行任务线程，实现方必须自己串行化；
//! - 不跨 FFI 传播 panic。

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::ptr;

use serde::{Deserialize, Serialize};
use two_pyramid_core::{
    BatchRequest, CancelToken, ConvertOptions, ConvertRequest, Engine, EngineConfig, Output,
    ProgressCallback, Target,
};

/// C ABI 主版本。新增字段 / 新函数保持向后兼容；破坏性变化时递增。
pub const TP_API_VERSION: u32 = 1;

/// 不透明引擎句柄。
pub struct TpEngine {
    inner: Engine,
}

/// 不透明取消令牌。可被另一线程调用 [`tp_cancel_token_cancel`]。
pub struct TpCancelToken {
    inner: CancelToken,
}

/// 进度回调：`event_json` 只在回调期间有效，需要保存请自行复制。
pub type TpProgressCallback =
    Option<unsafe extern "C" fn(event_json: *const c_char, user_data: *mut c_void)>;

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::new("").expect("empty CString"));
}

fn set_last_error(message: &str) {
    let sanitized = message.replace('\0', " ");
    let value = CString::new(sanitized).unwrap_or_else(|_| CString::new("error").expect("static"));
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = value;
    });
}

fn json_ptr(value: &serde_json::Value) -> *mut c_char {
    match CString::new(value.to_string()) {
        Ok(text) => text.into_raw(),
        Err(_) => {
            set_last_error("serialized JSON contained a NUL byte");
            ptr::null_mut()
        }
    }
}

fn result_ptr<F>(f: F) -> *mut c_char
where
    F: FnOnce() -> Result<serde_json::Value, String>,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(value)) => json_ptr(&value),
        Ok(Err(error)) => {
            set_last_error(&error);
            ptr::null_mut()
        }
        Err(_) => {
            set_last_error("panic in two-pyramid FFI");
            ptr::null_mut()
        }
    }
}

fn string_arg(ptr: *const c_char, name: &str) -> Result<String, String> {
    if ptr.is_null() {
        return Err(format!("{name} is null"));
    }
    // SAFETY: caller guarantees a valid NUL-terminated string for this call.
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map(ToOwned::to_owned)
        .map_err(|_| format!("{name} is not valid UTF-8"))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct FfiEngineConfig {
    resource_dir: Option<String>,
    generator_version: Option<String>,
    generator_build: Option<String>,
    logging: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum FfiOutput {
    Auto,
    Directory { path: String },
    Zip { path: String },
    Folder { path: String },
}

#[derive(Debug, Deserialize)]
struct FfiConvertRequest {
    source: String,
    target: String,
    #[serde(default)]
    output: Option<FfiOutput>,
    #[serde(default)]
    options: Option<ConvertOptions>,
}

impl FfiConvertRequest {
    fn into_core(self) -> Result<ConvertRequest, String> {
        let target = Target::parse(&self.target).map_err(|e| e.to_string())?;
        let output = match self.output.unwrap_or(FfiOutput::Auto) {
            FfiOutput::Auto => Output::Auto,
            FfiOutput::Directory { path } => Output::Directory(PathBuf::from(path)),
            FfiOutput::Zip { path } => Output::Zip(PathBuf::from(path)),
            FfiOutput::Folder { path } => Output::Folder(PathBuf::from(path)),
        };
        Ok(ConvertRequest {
            source: PathBuf::from(self.source),
            target,
            output,
            options: self.options.unwrap_or_default(),
        })
    }
}

#[derive(Debug, Deserialize)]
struct FfiBatchRequest {
    requests: Vec<FfiConvertRequest>,
}

#[derive(Debug, Serialize)]
struct FfiError {
    message: String,
}

fn make_progress(
    callback: TpProgressCallback,
    user_data: *mut c_void,
) -> Option<ProgressCallback> {
    let callback = callback?;
    let user = user_data as usize;
    Some(ProgressCallback::new(move |event| {
        let Ok(json) = serde_json::to_string(&event) else {
            return;
        };
        let Ok(text) = CString::new(json) else {
            return;
        };
        // SAFETY: callback was supplied by the caller and remains valid for the
        // duration of the conversion call.
        unsafe {
            callback(text.as_ptr(), user as *mut c_void);
        }
    }))
}

fn cancel_ref<'a>(token: *const TpCancelToken) -> Option<&'a CancelToken> {
    if token.is_null() {
        None
    } else {
        // SAFETY: caller must keep the token alive for the duration of this call.
        Some(unsafe { &(*token).inner })
    }
}

fn engine_ref<'a>(engine: *const TpEngine) -> Result<&'a TpEngine, String> {
    if engine.is_null() {
        Err("engine is null".to_string())
    } else {
        // SAFETY: caller must pass a handle still owned by it.
        Ok(unsafe { &*engine })
    }
}

// ── Engine lifecycle ─────────────────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn tp_api_version() -> u32 {
    TP_API_VERSION
}

/// 创建引擎。`config_json` 可为 NULL 或空字符串。
///
/// 支持的配置字段（均可选）：
/// `resource_dir`、`generator_version`、`generator_build`。
#[no_mangle]
pub extern "C" fn tp_engine_new(config_json: *const c_char) -> *mut TpEngine {
    let result = catch_unwind(AssertUnwindSafe(|| -> Result<TpEngine, String> {
        let config = if config_json.is_null() {
            FfiEngineConfig::default()
        } else {
            let text = string_arg(config_json, "config_json")?;
            if text.trim().is_empty() {
                FfiEngineConfig::default()
            } else {
                serde_json::from_str::<FfiEngineConfig>(&text)
                    .map_err(|e| format!("invalid engine config JSON: {e}"))?
            }
        };
        if let (Some(version), Some(build)) = (config.generator_version, config.generator_build) {
            two_pyramid_core::gen_metadata::set_generator_info(version, build);
        }
        let engine = Engine::new(EngineConfig {
            resource_dir: config.resource_dir.map(PathBuf::from),
            logging: config.logging,
        })
        .map_err(|e| e.to_string())?;
        Ok(TpEngine { inner: engine })
    }));

    match result {
        Ok(Ok(engine)) => Box::into_raw(Box::new(engine)),
        Ok(Err(error)) => {
            set_last_error(&error);
            ptr::null_mut()
        }
        Err(_) => {
            set_last_error("panic in tp_engine_new");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn tp_engine_free(engine: *mut TpEngine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

// ── Probe / versions / plan ──────────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn tp_versions(engine: *const TpEngine) -> *mut c_char {
    result_ptr(|| {
        let engine = engine_ref(engine)?;
        serde_json::to_value(engine.inner.versions()).map_err(|e| e.to_string())
    })
}

#[no_mangle]
pub extern "C" fn tp_probe(engine: *const TpEngine, source_path: *const c_char) -> *mut c_char {
    result_ptr(|| {
        let engine = engine_ref(engine)?;
        let source = string_arg(source_path, "source_path")?;
        let info = engine.inner.probe(source).map_err(|e| e.to_string())?;
        serde_json::to_value(info).map_err(|e| e.to_string())
    })
}

#[no_mangle]
pub extern "C" fn tp_plan(engine: *const TpEngine, request_json: *const c_char) -> *mut c_char {
    result_ptr(|| {
        let engine = engine_ref(engine)?;
        let text = string_arg(request_json, "request_json")?;
        let request = serde_json::from_str::<FfiConvertRequest>(&text)
            .map_err(|e| format!("invalid request JSON: {e}"))?
            .into_core()?;
        let plan = engine.inner.plan(&request).map_err(|e| e.to_string())?;
        serde_json::to_value(plan).map_err(|e| e.to_string())
    })
}

// ── Convert ──────────────────────────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn tp_convert(
    engine: *const TpEngine,
    request_json: *const c_char,
    progress: TpProgressCallback,
    user_data: *mut c_void,
    cancel: *const TpCancelToken,
) -> *mut c_char {
    result_ptr(|| {
        let engine = engine_ref(engine)?;
        let text = string_arg(request_json, "request_json")?;
        let request = serde_json::from_str::<FfiConvertRequest>(&text)
            .map_err(|e| format!("invalid request JSON: {e}"))?
            .into_core()?;
        let progress = make_progress(progress, user_data);
        let cancel = cancel_ref(cancel);
        let report = engine
            .inner
            .convert_with(&request, progress.as_ref(), cancel)
            .map_err(|e| e.to_string())?;
        serde_json::to_value(report).map_err(|e| e.to_string())
    })
}

#[no_mangle]
pub extern "C" fn tp_convert_batch(
    engine: *const TpEngine,
    batch_json: *const c_char,
    progress: TpProgressCallback,
    user_data: *mut c_void,
    cancel: *const TpCancelToken,
) -> *mut c_char {
    result_ptr(|| {
        let engine = engine_ref(engine)?;
        let text = string_arg(batch_json, "batch_json")?;
        let batch = serde_json::from_str::<FfiBatchRequest>(&text)
            .map_err(|e| format!("invalid batch JSON: {e}"))?;
        let requests = batch
            .requests
            .into_iter()
            .map(FfiConvertRequest::into_core)
            .collect::<Result<Vec<_>, _>>()?;
        let batch = BatchRequest { requests };
        let progress = make_progress(progress, user_data);
        let cancel = cancel_ref(cancel);
        let report = engine
            .inner
            .convert_batch(&batch, progress.as_ref(), cancel)
            .map_err(|e| e.to_string())?;
        serde_json::to_value(report).map_err(|e| e.to_string())
    })
}

// ── Cancel token ─────────────────────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn tp_cancel_token_new() -> *mut TpCancelToken {
    Box::into_raw(Box::new(TpCancelToken {
        inner: CancelToken::new(),
    }))
}

#[no_mangle]
pub unsafe extern "C" fn tp_cancel_token_cancel(token: *mut TpCancelToken) {
    if let Some(token) = token.as_ref() {
        token.inner.cancel();
    }
}

#[no_mangle]
pub unsafe extern "C" fn tp_cancel_token_free(token: *mut TpCancelToken) {
    if !token.is_null() {
        drop(Box::from_raw(token));
    }
}

// ── Memory / error helpers ───────────────────────────────────────────────────

/// 释放由本库返回的 JSON 字符串。NULL 安全。
#[no_mangle]
pub unsafe extern "C" fn tp_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(CString::from_raw(value));
    }
}

/// 最近一次 FFI 错误的线程局部消息。返回的指针在下一次错误 / 本线程退出前有效。
/// 不要传给 `tp_string_free`。
#[no_mangle]
pub extern "C" fn tp_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| slot.borrow().as_ptr())
}

/// 返回错误 JSON 的便捷序列化（供希望统一 JSON 错误协议的上层使用）。
#[no_mangle]
pub extern "C" fn tp_last_error_json() -> *mut c_char {
    let message = LAST_ERROR.with(|slot| slot.borrow().to_string_lossy().into_owned());
    json_ptr(
        &serde_json::to_value(FfiError { message }).unwrap_or_else(|_| {
            serde_json::json!({"message": "failed to serialize error"})
        }),
    )
}
