//! 核心库使用的最小路径约定。
//!
//! 这里只提供资源回退与输出命名配置需要的路径；桌面应用的 UI 配置、备份、
//! 日志路径等仍由应用自己维护。

use std::fs;
use std::path::PathBuf;

/// 用户文档目录下的 `2-Pyramid` 根目录（必要时创建）。
pub fn user_data_root_dir() -> Result<PathBuf, String> {
    if let Some(docs) = dirs::document_dir() {
        let two_pyramid_docs = docs.join("2-Pyramid");
        if !two_pyramid_docs.exists() {
            fs::create_dir_all(&two_pyramid_docs).map_err(|e| e.to_string())?;
        }
        return Ok(two_pyramid_docs);
    }
    Err("无法获取用户文档目录".to_string())
}
