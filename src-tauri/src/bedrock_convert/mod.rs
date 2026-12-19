//! 基岩 ↔ Java 资源包结构转换。
//!
//! 子模块：
//! - `mapping`   路径别名与语言键映射
//! - `textures`  贴图目录重组、床/实体、flipbook
//! - `ui`        快捷栏 / HUD / 容器 UI 补全
//! - `potions`   药水物品栏变体铺开
//! - `metadata`  manifest / pack.mcmeta / lang / sounds
//! - `fsutil`    目录合并等文件工具
//! - `j2b` / `b2j` 两个方向的编排入口
//!
//! 调度：通过 [`register_tasks`] 挂到 Scheduler（Exclusive + Surgeon），
//! 版本边 (84,1000) / (1000,84) 触发，不在 invoke_conversion 里写转换逻辑。

pub mod b2j;
pub mod fsutil;
pub mod j2b;
pub mod mapping;
pub mod metadata;
pub mod potions;
pub mod shaders;
pub mod skybox;
pub mod textures;
pub mod ui;

use std::path::Path;

use crate::arom::Tier;
use crate::arom::engine::scheduler::{Scheduler, TaskType};

pub use b2j::convert_bedrock_to_java;
pub use j2b::convert_java_to_bedrock;

/// 解压后的目录是否为 Bedrock 资源包。
pub fn is_bedrock_resource_pack(root: &Path) -> bool {
    metadata::is_bedrock_resource_pack(root)
}

/// 注册 j2b / b2j 到调度器（Exclusive + Surgeon）。
///
/// `workdir` 与 `pack_name` 在注册期捕获：两者在转换开始前就已确定，任务体不需要共享上下文。
pub fn register_tasks(scheduler: &mut Scheduler, workdir: &Path, pack_name: &str) {
    let workdir = workdir.to_path_buf();
    let pack_name = pack_name.to_string();

    let temp = workdir.clone();
    let name_for_j2b = pack_name.clone();
    scheduler.register_task(
        "bedrock_java_to_bedrock",
        TaskType::Exclusive,
        Tier::Surgeon,
        move || {
            convert_java_to_bedrock(&temp, &name_for_j2b).map_err(|e| e)
        },
    );
    scheduler.register_task(
        "bedrock_bedrock_to_java",
        TaskType::Exclusive,
        Tier::Surgeon,
        move || convert_bedrock_to_java(&workdir).map(|_| ()).map_err(|e| e),
    );
}
