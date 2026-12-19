//! `natives`：全部转换任务的原生实现与分派入口。
//!
//! 各任务按 Tier 分区位于本目录子模块；任务声明与阶段来自 [`crate::task_registry`]，
//! 执行顺序由 [`crate::native_run`] 按计划派发。共享类型与工具（[`Outcome`]、
//! [`custom_model_data_dispatch`]、[`PilotFn`]）在本模块导出。

use std::sync::Arc;

use image::RgbaImage;

use crate::arom::{AromError, ScopeSet, TaskDecl, Tier, Tx};

/// 任务执行结果：改动/跳过计数、说明与延迟删除路径。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub changed: usize,
    pub skipped: usize,
    pub notes: Vec<String>,
    pub deferred_removals: Vec<String>,
}

/// 只登记延迟删除；真正删除由驱动在清理点统一应用。
fn defer_remove_if_present(tx: &Tx<'_>, path: &str) -> Result<Outcome, AromError> {
    if !tx.has_prefix(path)? {
        return Ok(Outcome::default());
    }
    Ok(Outcome {
        deferred_removals: vec![path.to_string()],
        notes: vec![format!("defer removal of {path}")],
        ..Outcome::default()
    })
}

#[path = "eraser/drop_font.rs"]
pub mod drop_font;

/// 存在就整段删除。
fn remove_if_present(tx: &mut Tx<'_>, path: &str) -> Result<Outcome, AromError> {
    if !tx.has_prefix(path)? {
        return Ok(Outcome::default());
    }
    tx.remove(path)?;
    Ok(Outcome {
        changed: 1,
        notes: vec![format!("removed {path}")],
        ..Outcome::default()
    })
}

#[path = "eraser/drop_horse.rs"]
pub mod drop_horse;

#[path = "eraser/drop_shaders.rs"]
pub mod drop_shaders;

#[path = "eraser/drop_glint.rs"]
pub mod drop_glint;

#[path = "eraser/drop_blockstates.rs"]
pub mod drop_blockstates;

#[path = "eraser/legacy_defaults.rs"]
pub mod legacy_defaults;

#[path = "native/rename_blocks_tables.rs"]
mod rename_blocks_tables;

#[path = "eraser/rename_blocks.rs"]
pub mod rename_blocks;

#[path = "eraser/chest.rs"]
pub mod chest;

#[path = "reverse/chest_reverse.rs"]
pub mod chest_reverse;

#[path = "reverse/reverse_trivial.rs"]
pub mod reverse_trivial;

#[path = "reverse/mcpatcher_optifine_reverse.rs"]
pub mod mcpatcher_optifine_reverse;

#[path = "reverse/reverse_defer.rs"]
pub mod reverse_defer;

#[path = "eraser/rename_blocks_reverse.rs"]
pub mod rename_blocks_reverse;

#[path = "eraser/old_paths.rs"]
pub mod old_paths;

#[path = "eraser/animated.rs"]
pub mod animated;

#[path = "architect/mcpatcher_optifine.rs"]
pub mod mcpatcher_optifine;

/// 读取图片尺寸。
pub fn read_dimensions(tx: &Tx<'_>, path: &str) -> Result<(u32, u32), AromError> {
    let img: Arc<RgbaImage> = tx.image(path)?;
    Ok((img.width(), img.height()))
}

const CMD_COMPONENT: &str = "minecraft:custom_model_data";

/// 把 `custom_model_data` 阈值表包成 1.21.4+ 物品定义节点；两个生成任务必须共用。
pub(crate) fn custom_model_data_dispatch(
    base: &serde_json::Value,
    entries: &[(u64, serde_json::Value)],
) -> serde_json::Value {
    let dispatch = serde_json::json!({
        "type": "minecraft:range_dispatch",
        "property": CMD_COMPONENT,
        "index": 0,
        "scale": 1.0,
        "entries": entries
            .iter()
            .map(|(threshold, model)| serde_json::json!({
                "threshold": threshold,
                "model": model,
            }))
            .collect::<Vec<_>>(),
        "fallback": base.clone(),
    });
    serde_json::json!({
        "type": "minecraft:condition",
        "property": "minecraft:has_component",
        "component": CMD_COMPONENT,
        "on_true": dispatch,
        "on_false": base.clone(),
    })
}


#[path = "reverse/reverse_defer_extra.rs"]
pub mod reverse_defer_extra;

#[path = "reverse/reverse_defer_metal.rs"]
pub mod reverse_defer_metal;

#[path = "reverse/reverse_defer_ui.rs"]
pub mod reverse_defer_ui;


#[path = "reverse/reverse_pixels.rs"]
pub mod reverse_pixels;
#[path = "reverse/reverse_compose.rs"]
pub mod reverse_compose;
#[path = "reverse/reverse_survival.rs"]
pub mod reverse_survival;
#[path = "reverse/reverse_armor.rs"]
pub mod reverse_armor;
#[path = "architect/arch_gen.rs"]
pub mod arch_gen;
#[path = "architect/potion_lingering_gen.rs"]
pub mod potion_lingering_gen;

#[path = "architect/arch_gen2.rs"]
pub mod arch_gen2;

#[path = "architect/shulker_box_gen.rs"]
pub mod shulker_box_gen;

#[path = "architect/arch_gen_metal.rs"]
pub mod arch_gen_metal;

#[path = "architect/arch_gen_planks.rs"]
pub mod arch_gen_planks;

#[path = "architect/arch_gen_breeze.rs"]
pub mod arch_gen_breeze;

#[path = "architect/arch_gen3.rs"]
pub mod arch_gen3;

#[path = "architect/item_definitions.rs"]
pub mod item_definitions;

#[path = "surgeon/cit_item_definitions.rs"]
pub mod cit_item_definitions;

#[path = "surgeon/surgeon_early.rs"]
pub mod surgeon_early;

#[path = "surgeon/surgeon_early2.rs"]
pub mod surgeon_early2;

#[path = "surgeon/surgeon_mid.rs"]
pub mod surgeon_mid;

#[path = "surgeon/surgeon_mid2.rs"]
pub mod surgeon_mid2;

#[path = "surgeon/surgeon_mid3.rs"]
pub mod surgeon_mid3;

#[path = "surgeon/surgeon_mid4.rs"]
pub mod surgeon_mid4;

#[path = "surgeon/surgeon_late.rs"]
pub mod surgeon_late;

#[path = "surgeon/surgeon_ui.rs"]
pub mod surgeon_ui;

#[path = "surgeon/surgeon_machinery.rs"]
pub mod surgeon_machinery;

#[path = "surgeon/shader_adapt.rs"]
pub mod shader_adapt;
#[path = "surgeon/surgeon_survival.rs"]
pub mod surgeon_survival;
#[path = "surgeon/surgeon_smithing2.rs"]
pub mod surgeon_smithing2;
#[path = "surgeon/surgeon_cut_gui.rs"]
pub mod surgeon_cut_gui;
#[path = "surgeon/gui_surgeon_tx.rs"]
pub mod gui_surgeon_tx;


#[path = "hygiene.rs"]
pub mod hygiene;

/// 原生任务执行体签名。
pub type PilotFn = fn(&mut Tx<'_>) -> Result<Outcome, AromError>;

/// 旧任务清单（供兼容性测试使用）。
pub fn all() -> Vec<(&'static str, TaskDecl, PilotFn)> {
    vec![
        ("drop_font", drop_font::decl(), drop_font::run as PilotFn),
        (
            "drop_blockstates",
            drop_blockstates::decl(),
            drop_blockstates::run as PilotFn,
        ),
        ("drop_horse", drop_horse::decl(), drop_horse::run as PilotFn),
        (
            "drop_shaders",
            drop_shaders::decl(),
            drop_shaders::run as PilotFn,
        ),
        ("drop_glint", drop_glint::decl(), drop_glint::run as PilotFn),
        (
            "rename_blocks",
            rename_blocks::decl(),
            rename_blocks::run as PilotFn,
        ),
        ("old_paths", old_paths::decl(), old_paths::run as PilotFn),
        (
            "mcpatcher_optifine",
            mcpatcher_optifine::decl(),
            mcpatcher_optifine::run as PilotFn,
        ),
        ("animated", animated::decl(), animated::run as PilotFn),
    ]
}
