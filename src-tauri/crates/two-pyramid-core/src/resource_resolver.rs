//! 共享资源路径解析器
//!
//! 为 UImage / overlay 等打包资源提供统一的多策略路径定位能力。
//! 注册缓存 → 可执行文件/工作目录搜索 → 用户文档回退。
//! 桌面应用在启动时把 Tauri 资源目录注册进来；库使用者也可以直接调用
//! [`register_resource`]。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[cfg(feature = "embed-assets")]
include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

/// 把内嵌的 UImage 资源解到临时目录；首次调用时写盘。
#[cfg(feature = "embed-assets")]
fn embedded_uimage_dir() -> Result<PathBuf, String> {
    if EMBEDDED_UIMAGE.is_empty() {
        return Err("embedded UImage asset list is empty".to_string());
    }
    let dir = std::env::temp_dir().join("2pyr-embedded-uimage-v1");
    fs::create_dir_all(&dir)
        .map_err(|e| format!("create embedded UImage dir {}: {e}", dir.display()))?;
    for &(name, bytes) in EMBEDDED_UIMAGE {
        let dest = dir.join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create embedded UImage dir {}: {e}", parent.display()))?;
        }
        let up_to_date = fs::metadata(&dest)
            .map(|meta| meta.len() as usize == bytes.len())
            .unwrap_or(false);
        if !up_to_date {
            fs::write(&dest, bytes)
                .map_err(|e| format!("write embedded UImage {}: {e}", dest.display()))?;
        }
    }
    Ok(dir)
}

// ── 全局缓存 ──────────────────────────────────────────────────────────

/// 资源路径缓存条目：名称 → 解析后的绝对路径
static RESOURCE_PATH_CACHE: RwLock<Option<Vec<(String, PathBuf)>>> = RwLock::new(None);

// ── 公共 API ──────────────────────────────────────────────────────────

/// 注册（或覆盖）一个资源目录。由桌面应用启动时或库使用者显式调用。
pub fn register_resource(name: &str, path: &Path) {
    if !path.exists() {
        crate::log_warn!("resource '{}' register skipped: {} does not exist", name, path.display());
        return;
    }
    let path = path.to_path_buf();
    if let Ok(mut cache) = RESOURCE_PATH_CACHE.write() {
        let mut entries = cache.take().unwrap_or_default();
        entries.retain(|(n, _)| n != name);
        entries.push((name.to_string(), path.clone()));
        *cache = Some(entries);
    }
    crate::log_info!("resource '{}' registered: {}", name, path.display());
}

/// 按名称查找已缓存的资源路径
pub fn get_cached_resource(name: &str) -> Option<PathBuf> {
    if let Ok(cache) = RESOURCE_PATH_CACHE.read() {
        if let Some(ref entries) = *cache {
            for (n, p) in entries {
                if n == name && p.exists() {
                    return Some(p.clone());
                }
            }
        }
    }
    None
}

/// 多策略解析资源目录路径（不缓存，仅查找）。
///
/// `validate` 闭包用于校验候选目录确实是目标资源。
/// 对 overlay 而言需要包含 `lang/zh_cn.json`；对 UImage 而言目录存在即可。
pub fn resolve_resource_dir(
    name: &str,
    validate: impl Fn(&Path) -> bool,
) -> Result<PathBuf, String> {
    // 1. 优先从缓存获取
    if let Some(cached) = get_cached_resource(name) {
        if validate(&cached) {
            crate::log_info!("resource '{}' found in cache: {}", name, cached.display());
            return Ok(cached);
        }
    }

    // 2. 文件系统搜索
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe_path.parent().ok_or("无法获取可执行文件目录")?;
    let cwd = std::env::current_dir().ok();

    let mut search_bases: Vec<PathBuf> = vec![exe_dir.to_path_buf()];
    if let Some(ref cwd) = cwd {
        search_bases.push(cwd.clone());
    }
    // 向上查找项目根（开发环境）
    if let Some(cwd) = &cwd {
        let mut dir = cwd.clone();
        for _ in 0..10 {
            if dir.join("Cargo.toml").exists() {
                search_bases.push(dir.clone());
                break;
            }
            if !dir.pop() {
                break;
            }
        }
    }

    for base in &search_bases {
        // 候选路径列表（按优先级）
        let candidates: Vec<PathBuf> = vec![
            base.join(name),                               // exe 同级
            base.join("resources").join(name),             // resources/<name>/
            base.join("_up_").join(name),                  // 旧版安装目录兼容
            base.join("_up_"),                             // _up_/ 本身（当其内容直接是资源时）
            base.join(name).join(name),                    // <name>/<name>/（嵌套情况，如 overlay/overlay/）
        ];

        for c in &candidates {
            crate::log_info!("checking resource '{}': {}", name, c.display());
            if c.exists() && validate(c) {
                crate::log_info!("resource '{}' found at: {}", name, c.display());
                return Ok(c.clone());
            }
        }
    }

    // 3. 用户文档目录回退
    if let Ok(user_dir) = crate::paths::user_data_root_dir() {
        let fallback = user_dir.join(name);
        if fallback.exists() && validate(&fallback) {
            crate::log_info!("resource '{}' found in user data: {}", name, fallback.display());
            return Ok(fallback);
        }
    }

    // 4. 内嵌 UImage（仅 embed-assets feature）；桌面应用仍优先使用外部资源。
    #[cfg(feature = "embed-assets")]
    if name == "UImage" {
        match embedded_uimage_dir() {
            Ok(dir) => {
                register_resource("UImage", &dir);
                crate::log_info!("resource 'UImage' extracted from embedded assets: {}", dir.display());
                return Ok(dir);
            }
            Err(error) => {
                crate::log_warn!("embedded UImage extraction failed: {error}");
            }
        }
    }

    Err(format!("在已知位置中找不到资源目录: {}", name))
}

// ── 便捷构造 ──────────────────────────────────────────────────────────

/// 为 overlay 资源构造校验闭包
pub fn overlay_validator() -> impl Fn(&Path) -> bool {
    |p: &Path| p.join("lang").join("zh_cn.json").exists()
}

/// 为 UImage 资源构造校验闭包
pub fn uimage_validator() -> impl Fn(&Path) -> bool {
    |p: &Path| p.is_dir()
}

// ── 向后兼容：确保资源在 exe 同级 ────────────────────────────────────

/// 确保 overlay 和 UImage 资源在 exe 同级目录存在。
/// 用于向后兼容：如果旧版 MSI 将资源放到了 _up_/ 下，则复制到 exe 同级。
pub fn ensure_resources_at_exe_level() -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe_path.parent().ok_or("无法获取可执行文件目录")?;

    for name in &["overlay", "UImage"] {
        let at_exe = exe_dir.join(name);
        let in_up = exe_dir.join("_up_").join(name);
        if !at_exe.exists() && in_up.exists() {
            crate::log_info!("向后兼容: 从 _up_/ 复制 {}/ 到 exe 同级", name);
            copy_dir_all(&in_up, &at_exe)
                .map_err(|e| format!("复制 {} 失败: {}", name, e))?;
        }
    }

    Ok(())
}

// ── 工具函数 ──────────────────────────────────────────────────────────

/// 递归复制目录
pub fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(all(test, feature = "embed-assets"))]
mod embed_tests {
    use super::*;

    #[test]
    fn embedded_uimage_extracts_into_a_cache_dir() {
        let dir = embedded_uimage_dir().expect("embedded UImage");
        assert!(dir.is_dir());
        let count = fs::read_dir(&dir).expect("read embedded UImage").count();
        assert!(count > 0, "embedded UImage should contain files");
    }
}
