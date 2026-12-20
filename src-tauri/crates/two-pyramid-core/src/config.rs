//! 核心库需要读取的最小用户配置。
//!
//! Phase 1 保留现有的输出命名偏好读取（`~/.2pyr/configs/settings.json` 的
//! `output_naming` 字段）；后续会由 `ConvertOptions` 的显式字段覆盖，库不
//! 再默认读取宿主配置。

use std::fs;
use std::path::PathBuf;

/// 用户配置文件路径：`~/.2pyr/configs/settings.json`。
pub fn config_path() -> Option<PathBuf> {
    dirs::home_dir().map(|base| base.join(".2pyr").join("configs").join("settings.json"))
}

/// 读取输出命名模板（`output_naming`）。缺失或损坏时返回 `None`。
pub fn read_output_naming() -> Option<String> {
    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    value.get("output_naming")?.as_str().map(ToOwned::to_owned)
}
