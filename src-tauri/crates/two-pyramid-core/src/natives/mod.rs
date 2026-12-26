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

/// 目标已存在时不覆盖，返回是否实际写入。
fn put_if_absent(tx: &mut Tx<'_>, path: &str, bytes: &[u8]) -> Result<bool, AromError> {
    if tx.exists(path) {
        return Ok(false);
    }
    tx.put(path, bytes.to_vec())?;
    Ok(true)
}

/// 目标已存在时不覆盖，返回是否实际写入。
fn put_image_if_absent(
    tx: &mut Tx<'_>,
    path: &str,
    img: &RgbaImage,
) -> Result<bool, AromError> {
    if tx.exists(path) {
        return Ok(false);
    }
    tx.put_image(path, img)?;
    Ok(true)
}

/// 只在源有 `.mcmeta` 且目标尚未存在时复制；返回是否实际写入。
fn copy_sidecar_if_absent(tx: &mut Tx<'_>, src: &str, dst: &str) -> Result<bool, AromError> {
    let src_meta = format!("{src}.mcmeta");
    let dst_meta = format!("{dst}.mcmeta");
    if !tx.exists(&src_meta) || tx.exists(&dst_meta) {
        return Ok(false);
    }
    let bytes = tx.read(&src_meta)?.unwrap_or_default();
    tx.put(&dst_meta, bytes)?;
    Ok(true)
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

#[path = "eraser/migrate_lang.rs"]
pub mod migrate_lang;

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

#[path = "architect/arch_gen_spears.rs"]
pub mod arch_gen_spears;

#[path = "architect/arch_gen_oit.rs"]
pub mod arch_gen_oit;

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

#[path = "surgeon/empty_slots.rs"]
pub mod empty_slots;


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

#[cfg(test)]
mod overwrite_guard_tests {
    use super::*;
    use crate::arom::{Pack, SafeLimits};
    use std::path::Path;

    fn png(color: [u8; 4], size: (u32, u32)) -> Vec<u8> {
        let img = RgbaImage::from_pixel(size.0, size.1, image::Rgba(color));
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .expect("encode png");
        buf
    }

    fn write(dir: &Path, rel: &str, bytes: &[u8]) {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(path, bytes).expect("write fixture");
    }

    fn run_task(dir: &Path, task: PilotFn) -> (Outcome, Pack) {
        let mut pack =
            Pack::open_dir(dir, &SafeLimits::preserving_current(), None).expect("open fixture");
        let mut tx = pack.tx("overwrite-guard-test");
        let outcome = task(&mut tx).expect("run task");
        let layer = tx.into_layer();
        pack.commit(layer);
        (outcome, pack)
    }

    fn read(pack: &Pack, rel: &str) -> Vec<u8> {
        pack.view()
            .read(rel)
            .expect("read")
            .unwrap_or_else(|| panic!("missing `{rel}`"))
    }

    fn exists(pack: &Pack, rel: &str) -> bool {
        pack.view().resolve(rel).is_some()
    }

    #[test]
    fn furnace_skips_existing_targets_but_generates_missing_ones() {
        let dir = tempfile::tempdir().expect("tempdir");
        let furnace = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (16, 16));
        write(dir.path(), "assets/minecraft/textures/gui/container/furnace.png", &furnace);
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/blast_furnace.png",
            &custom,
        );

        let (outcome, pack) = run_task(dir.path(), arch_gen::furnace::run);
        assert_eq!(outcome.changed, 1);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/gui/container/blast_furnace.png"),
            custom,
            "已有目标不能被覆盖"
        );
        assert_eq!(
            read(&pack, "assets/minecraft/textures/gui/container/smoker.png"),
            furnace,
            "缺失的目标仍应生成"
        );
    }

    #[test]
    fn boat_skips_existing_variants_and_existing_spruce_rename() {
        let dir = tempfile::tempdir().expect("tempdir");
        let boat = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (16, 16));
        write(dir.path(), "assets/minecraft/textures/items/boat.png", &boat);
        write(dir.path(), "assets/minecraft/textures/items/oak_boat.png", &custom);
        write(dir.path(), "assets/minecraft/textures/items/spruce_boat.png", &custom);

        let (outcome, pack) = run_task(dir.path(), arch_gen::boat::run);
        assert_eq!(outcome.skipped, 2);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/items/oak_boat.png"),
            custom
        );
        assert_eq!(
            read(&pack, "assets/minecraft/textures/items/spruce_boat.png"),
            custom,
            "已有云杉船不能被旧 boat.png 改名覆盖"
        );
        assert!(exists(&pack, "assets/minecraft/textures/items/boat.png"));
        assert!(exists(&pack, "assets/minecraft/textures/items/birch_boat.png"));
    }

    #[test]
    fn fish_bucket_skips_existing_target() {
        let dir = tempfile::tempdir().expect("tempdir");
        let water = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (8, 8));
        write(dir.path(), "assets/minecraft/textures/item/water_bucket.png", &water);
        write(
            dir.path(),
            "assets/minecraft/textures/item/pufferfish_bucket.png",
            &custom,
        );

        let (outcome, pack) = run_task(dir.path(), arch_gen2::fish_bucket::run);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(outcome.changed, 5);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/item/pufferfish_bucket.png"),
            custom
        );
        assert!(exists(&pack, "assets/minecraft/textures/item/cod_bucket.png"));
    }

    #[test]
    fn sidecar_writes_are_skipped_per_target() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (16, 16));
        write(dir.path(), "assets/minecraft/textures/item/iron_ingot.png", &source);
        write(
            dir.path(),
            "assets/minecraft/textures/item/iron_ingot.png.mcmeta",
            b"{\"source\":1}",
        );
        write(
            dir.path(),
            "assets/minecraft/textures/item/copper_ingot.png",
            &custom,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/item/copper_ingot.png.mcmeta",
            b"{\"source\":2}",
        );

        let (outcome, pack) = run_task(dir.path(), arch_gen_metal::copper::ingot);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/item/copper_ingot.png"),
            custom
        );
        assert_eq!(
            read(&pack, "assets/minecraft/textures/item/copper_ingot.png.mcmeta"),
            b"{\"source\":2}".to_vec()
        );
    }

    #[test]
    fn planks_potion_shulker_and_snow_bucket_all_preserve_existing_targets() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (16, 16));

        write(dir.path(), "assets/minecraft/textures/block/oak_planks.png", &source);
        write(dir.path(), "assets/minecraft/textures/block/oak_log.png", &source);
        write(dir.path(), "assets/minecraft/textures/block/oak_log_top.png", &source);
        write(
            dir.path(),
            "assets/minecraft/textures/block/pale_oak_planks.png",
            &custom,
        );
        let (_, pack) = run_task(dir.path(), arch_gen_planks::pale::run);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/block/pale_oak_planks.png"),
            custom
        );
        assert!(exists(&pack, "assets/minecraft/textures/block/pale_oak_log.png"));

        write(dir.path(), "assets/minecraft/textures/items/potion.png", &source);
        write(
            dir.path(),
            "assets/minecraft/textures/items/potion_bottle_drinkable.png",
            &source,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/items/lingering_potion.png",
            &custom,
        );
        let (outcome, pack) = run_task(dir.path(), potion_lingering_gen::run);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(outcome.changed, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/items/lingering_potion.png"),
            custom
        );

        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/generic_54.png",
            &source,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/shulker_box.png",
            &custom,
        );
        let (outcome, pack) = run_task(dir.path(), shulker_box_gen::run);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/gui/container/shulker_box.png"),
            custom
        );

        write(
            dir.path(),
            "assets/minecraft/textures/item/milk_bucket.png",
            &source,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/item/powder_snow_bucket.png",
            &custom,
        );
        let (outcome, pack) = run_task(dir.path(), arch_gen3::snow_bucket::run);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/item/powder_snow_bucket.png"),
            custom
        );
    }

    #[test]
    fn tipped_arrows_skip_when_both_targets_exist() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = png([10, 20, 30, 255], (16, 16));
        let custom = png([200, 100, 50, 255], (16, 16));
        write(
            dir.path(),
            "assets/minecraft/textures/items/arrow.png",
            &source,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/items/tipped_arrow_base.png",
            &custom,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/items/tipped_arrow_head.png",
            &custom,
        );

        let (outcome, pack) = run_task(dir.path(), arch_gen3::tipped_arrows::run);
        assert_eq!(outcome.skipped, 2);
        assert_eq!(
            read(
                &pack,
                "assets/minecraft/textures/items/tipped_arrow_base.png"
            ),
            custom
        );
        assert_eq!(
            read(
                &pack,
                "assets/minecraft/textures/items/tipped_arrow_head.png"
            ),
            custom
        );
    }

    #[test]
    fn smithing_ui_skips_existing_target_before_any_image_work() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = png([10, 20, 30, 255], (256, 256));
        let custom = png([200, 100, 50, 255], (256, 256));
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/anvil.png",
            &source,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/smithing.png",
            &custom,
        );

        let (outcome, pack) = run_task(dir.path(), arch_gen2::smithing::run);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(
            read(&pack, "assets/minecraft/textures/gui/container/smithing.png"),
            custom
        );
    }

    fn encode_rgba(img: &RgbaImage) -> Vec<u8> {
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgba8(img.clone())
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .expect("encode png");
        buf
    }

    fn decode_rgba(pack: &Pack, rel: &str) -> RgbaImage {
        image::load_from_memory(&read(pack, rel))
            .expect("decode png")
            .to_rgba8()
    }

    #[test]
    fn smithing_ui_scales_transparent_clear_rect_on_hd_packs() {
        let dir = tempfile::tempdir().expect("tempdir");
        let anvil512 = png([112, 112, 112, 255], (512, 512));
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/anvil.png",
            &anvil512,
        );

        let (_outcome, pack) = run_task(dir.path(), arch_gen2::smithing::run);
        let sm = decode_rgba(&pack, "assets/minecraft/textures/gui/container/smithing.png");
        assert_eq!(sm.get_pixel(50, 180).0[3], 255);
        assert_eq!(sm.get_pixel(50, 350).0[3], 0);
    }

    #[test]
    fn animated_textures_defaults_frametime_to_one_without_forced_interpolate() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            dir.path(),
            "assets/minecraft/textures/item/ruby_anim.png",
            &png([128, 144, 160, 255], (16, 512)),
        );
        write(
            dir.path(),
            "assets/minecraft/textures/item/ruby_anim.png.mcmeta",
            br#"{"animation":{}}"#,
        );

        let (outcome, pack) = run_task(dir.path(), animated::run);
        assert_eq!(outcome.changed, 1);
        let json: serde_json::Value = serde_json::from_slice(&read(
            &pack,
            "assets/minecraft/textures/item/ruby_anim.png.mcmeta",
        ))
        .expect("mcmeta json");
        assert_eq!(json["animation"]["frametime"], 1);
        assert!(json["animation"].get("interpolate").is_none());
    }

    #[test]
    fn redstone_cross_writes_redstone_dust_dot_for_hd_packs() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            dir.path(),
            "assets/minecraft/textures/blocks/redstone_dust_cross.png",
            &png([176, 96, 96, 255], (32, 32)),
        );

        let (_outcome, pack) = run_task(dir.path(), rename_blocks::run);
        assert!(exists(&pack, "assets/minecraft/textures/block/redstone_dust_dot.png"));
        assert!(!exists(&pack, "assets/minecraft/textures/block/red_dust_dot.png"));
        let dot = decode_rgba(&pack, "assets/minecraft/textures/block/redstone_dust_dot.png");
        assert_eq!(dot.dimensions(), (32, 32));
        assert_eq!(dot.get_pixel(12, 12).0, [176, 96, 96, 255]);
        assert_eq!(dot.get_pixel(0, 0).0[3], 0);
    }

    #[test]
    fn shader_globals_import_keeps_version_first_and_normalizes_include_prefix() {
        let src = "#version 150\n#moj_import <include/fog.glsl>\nvoid main() { float t = GameTime; }\n";
        let (ns, count) = shader_adapt::namespace_moj_imports(src);
        assert_eq!(count, 1);
        assert!(ns.contains("#moj_import <minecraft:fog.glsl>"));
        let injected = shader_adapt::inject_globals_import(&ns, false);
        let ver_pos = injected.find("#version 150").expect("#version");
        let glob_pos = injected
            .find("#moj_import <minecraft:globals.glsl>")
            .expect("globals import");
        assert_eq!(ver_pos, 0);
        assert!(glob_pos > ver_pos);
        assert!(!injected.contains("include/globals.glsl"));
    }

    #[test]
    fn copper_tools_and_armor_support_golden_items_and_modern_equipment_paths() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            dir.path(),
            "pack.mcmeta",
            br#"{"pack":{"min_format":[69,0],"max_format":[69,0],"description":"test"}}"#,
        );
        write(
            dir.path(),
            "assets/minecraft/textures/item/golden_sword.png",
            &png([210, 180, 90, 255], (16, 16)),
        );
        write(
            dir.path(),
            "assets/minecraft/textures/entity/equipment/humanoid/iron.png",
            &png([180, 180, 180, 255], (64, 32)),
        );
        write(
            dir.path(),
            "assets/minecraft/textures/entity/equipment/humanoid_leggings/iron.png",
            &png([180, 180, 180, 255], (64, 32)),
        );

        let (tool_out, pack1) = run_task(dir.path(), arch_gen_metal::copper::tools);
        assert_eq!(tool_out.changed, 1);
        assert!(exists(&pack1, "assets/minecraft/textures/item/copper_sword.png"));

        let (armor_out, pack2) = run_task(dir.path(), arch_gen_metal::copper::armor);
        assert_eq!(armor_out.changed, 2);
        assert!(exists(
            &pack2,
            "assets/minecraft/textures/entity/equipment/humanoid/copper.png"
        ));
        assert!(exists(
            &pack2,
            "assets/minecraft/textures/entity/equipment/humanoid_leggings/copper.png"
        ));
    }

    #[test]
    fn creative_tabs_and_tab_inventory_top_border_are_preserved() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut tabs = RgbaImage::new(256, 256);
        let cols = [
            [192, 128, 128, 255],
            [128, 192, 128, 255],
            [128, 128, 192, 255],
            [192, 192, 128, 255],
            [128, 192, 192, 255],
            [192, 128, 192, 255],
        ];
        for row in 0..4u32 {
            for (col, color) in cols.iter().enumerate() {
                let x0 = (col as u32) * 28;
                let y0 = row * 32;
                for y in y0..(y0 + 32) {
                    tabs.put_pixel(x0, y, image::Rgba(*color));
                    tabs.put_pixel(x0 + 27, y, image::Rgba(*color));
                }
            }
        }
        for y in 0..15u32 {
            for x in 232..244u32 {
                tabs.put_pixel(x, y, image::Rgba([112, 160, 128, 255]));
            }
            for x in 244..256u32 {
                tabs.put_pixel(x, y, image::Rgba([96, 96, 96, 255]));
            }
        }
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/creative_inventory/tabs.png",
            &encode_rgba(&tabs),
        );

        let mut tab_inv = RgbaImage::new(256, 256);
        for x in 0..195u32 {
            tab_inv.put_pixel(x, 0, image::Rgba([80, 96, 112, 255]));
        }
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/creative_inventory/tab_inventory.png",
            &encode_rgba(&tab_inv),
        );

        let mut pack =
            Pack::open_dir(dir.path(), &SafeLimits::preserving_current(), None).expect("open");
        for task in [
            surgeon_ui::creative::run as PilotFn,
            surgeon_mid4::run as PilotFn,
            gui_surgeon_tx::run as PilotFn,
        ] {
            let mut tx = pack.tx("creative-test");
            task(&mut tx).expect("run");
            let layer = tx.into_layer();
            pack.commit(layer);
        }

        let tab1 = decode_rgba(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_1.png",
        );
        let tab7 = decode_rgba(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_7.png",
        );
        assert_eq!(tab1.dimensions(), (26, 32));
        assert_eq!(tab7.dimensions(), (26, 32));
        assert_eq!(tab1.get_pixel(0, 10).0, [192, 128, 128, 255]);
        assert_eq!(tab7.get_pixel(25, 10).0, [192, 128, 192, 255]);
        assert_eq!(
            decode_rgba(
                &pack,
                "assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller.png",
            )
            .dimensions(),
            (12, 15)
        );
        let inv = decode_rgba(
            &pack,
            "assets/minecraft/textures/gui/container/creative_inventory/tab_inventory.png",
        );
        assert_eq!(inv.get_pixel(20, 0).0, [80, 96, 112, 255]);
    }

    #[test]
    fn gui_surgeon_preserves_containers_and_fixes_villager_icons_and_sprite_rects() {
        let dir = tempfile::tempdir().expect("tempdir");

        let mut furnace = RgbaImage::new(256, 256);
        furnace.put_pixel(20, 20, image::Rgba([112, 128, 144, 255]));
        furnace.put_pixel(180, 20, image::Rgba([176, 144, 112, 255]));
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/furnace.png",
            &encode_rgba(&furnace),
        );

        let mut anvil = RgbaImage::new(256, 256);
        for y in 0..21u32 {
            for x in 176..204u32 {
                anvil.put_pixel(x, y, image::Rgba([184, 112, 112, 255]));
            }
        }
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/anvil.png",
            &encode_rgba(&anvil),
        );

        let mut brewing = RgbaImage::new(256, 256);
        brewing.put_pixel(188, 2, image::Rgba([128, 160, 176, 255]));
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/brewing_stand.png",
            &encode_rgba(&brewing),
        );

        let villager = png([120, 120, 120, 255], (256, 256));
        write(
            dir.path(),
            "assets/minecraft/textures/gui/container/villager.png",
            &villager,
        );

        let mut icons = RgbaImage::new(256, 256);
        icons.put_pixel(12, 178, image::Rgba([113, 129, 145, 255]));
        icons.put_pixel(12, 210, image::Rgba([145, 129, 113, 255]));
        icons.put_pixel(162, 2, image::Rgba([160, 144, 96, 255]));
        write(dir.path(), "assets/minecraft/textures/gui/icons.png", &encode_rgba(&icons));

        write(
            dir.path(),
            "assets/minecraft/textures/gui/server_selection.png",
            &png([112, 160, 112, 255], (256, 256)),
        );
        write(
            dir.path(),
            "assets/minecraft/textures/gui/slider.png",
            &png([100, 100, 100, 255], (256, 256)),
        );

        let mut pack =
            Pack::open_dir(dir.path(), &SafeLimits::preserving_current(), None).expect("open");
        let mut tx1 = pack.tx("machinery");
        surgeon_machinery::run(&mut tx1).expect("machinery");
        pack.commit(tx1.into_layer());

        // 1.14–1.20.1 阶段产出 container/villager2.png，红叉未拉伸且位于 (311, 0)
        assert!(exists(&pack, "assets/minecraft/textures/gui/container/villager2.png"));
        let v2 = decode_rgba(&pack, "assets/minecraft/textures/gui/container/villager2.png");
        assert_eq!(v2.dimensions(), (512, 256));
        assert_eq!(v2.get_pixel(315, 5).0, [184, 112, 112, 255]);

        let mut tx2 = pack.tx("gui-surgeon");
        let gui_out = gui_surgeon_tx::run(&mut tx2).expect("gui_surgeon");
        pack.commit(tx2.into_layer());

        // 容器底图不得进入延迟删除清单
        assert!(!gui_out
            .deferred_removals
            .iter()
            .any(|p| p.ends_with("/furnace.png") || p.ends_with("/anvil.png")));
        assert!(exists(&pack, "assets/minecraft/textures/gui/container/furnace.png"));
        assert!(exists(&pack, "assets/minecraft/textures/gui/container/villager.png"));
        let f_trimmed = decode_rgba(&pack, "assets/minecraft/textures/gui/container/furnace.png");
        assert_eq!(f_trimmed.get_pixel(20, 20).0, [112, 128, 144, 255]);
        assert_eq!(f_trimmed.get_pixel(180, 20).0[3], 0);

        // 校验精确尺寸、像素与命名，并禁止占位垃圾文件
        assert_eq!(
            decode_rgba(
                &pack,
                "assets/minecraft/textures/gui/sprites/container/furnace/burn_progress.png",
            )
            .dimensions(),
            (24, 16)
        );
        let bubbles = decode_rgba(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/brewing_stand/bubbles.png",
        );
        assert_eq!(bubbles.dimensions(), (12, 29));
        assert_eq!(bubbles.get_pixel(3, 2).0, [128, 160, 176, 255]);

        let oos = decode_rgba(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/villager/out_of_stock.png",
        );
        assert_eq!(oos.dimensions(), (28, 21));
        assert_eq!(oos.get_pixel(4, 5).0, [184, 112, 112, 255]);
        assert!(exists(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/villager/trade_arrow_out_of_stock.png"
        ));
        assert!(exists(
            &pack,
            "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png"
        ));
        assert!(exists(
            &pack,
            "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_full_blinking.png"
        ));
        assert_eq!(
            decode_rgba(
                &pack,
                "assets/minecraft/textures/gui/sprites/server_list/pinging_1.png",
            )
            .get_pixel(2, 2)
            .0,
            [113, 129, 145, 255]
        );
        assert_eq!(
            decode_rgba(
                &pack,
                "assets/minecraft/textures/gui/sprites/server_list/pinging_5.png",
            )
            .get_pixel(2, 2)
            .0,
            [145, 129, 113, 255]
        );
        assert!(!exists(&pack, "assets/minecraft/textures/gui/sprites/hud/heart/wtf.png"));
        assert!(!exists(&pack, "assets/minecraft/textures/gui/sprites/server_list/emm.png"));
        assert!(!exists(
            &pack,
            "assets/minecraft/textures/gui/sprites/container/villager/out_of_stuck.png"
        ));
    }

    #[test]
    fn legacy_lang_migrates_to_lowercase_json_and_preserves_existing_json() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            dir.path(),
            "assets/minecraft/lang/en_US.lang",
            b"\xEF\xBB\xBF# comment\ntile.stone.name=Custom Stone\nitem.diamond_sword.name=Blade\nenchantment.sharpness=Edge\npotion.speed=Swift\ncustom.key=KeepMe\n",
        );
        write(
            dir.path(),
            "assets/minecraft/lang/en_us.json",
            br#"{"block.minecraft.stone":"Authored Stone"}"#,
        );

        let (outcome, pack) = run_task(dir.path(), migrate_lang::run);
        assert_eq!(outcome.changed, 1);
        assert!(!exists(&pack, "assets/minecraft/lang/en_US.lang"));
        let json: serde_json::Value =
            serde_json::from_slice(&read(&pack, "assets/minecraft/lang/en_us.json"))
                .expect("valid lang json");
        assert_eq!(json["block.minecraft.stone"], "Authored Stone");
        assert_eq!(json["item.minecraft.diamond_sword"], "Blade");
        assert_eq!(json["enchantment.minecraft.sharpness"], "Edge");
        assert_eq!(json["effect.minecraft.speed"], "Swift");
        assert_eq!(json["custom.key"], "KeepMe");
    }

    #[test]
    fn gui_surgeon_slices_bars_toasts_checkbox_advancements_gamemode_stats_and_recipe_book() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(dir.path(), "assets/minecraft/textures/gui/bars.png", &png([200, 80, 120, 255], (256, 256)));
        write(dir.path(), "assets/minecraft/textures/gui/toasts.png", &png([90, 120, 150, 255], (256, 256)));
        write(dir.path(), "assets/minecraft/textures/gui/checkbox.png", &png([80, 160, 100, 255], (64, 64)));
        write(dir.path(), "assets/minecraft/textures/gui/advancements/widgets.png", &png([140, 100, 80, 255], (256, 256)));
        write(dir.path(), "assets/minecraft/textures/gui/advancements/tabs.png", &png([100, 110, 140, 255], (256, 256)));
        write(dir.path(), "assets/minecraft/textures/gui/container/gamemode_switcher.png", &png([70, 70, 90, 255], (128, 128)));
        write(dir.path(), "assets/minecraft/textures/gui/container/stats_icons.png", &png([130, 130, 90, 255], (128, 128)));
        write(dir.path(), "assets/minecraft/textures/gui/recipe_book.png", &png([110, 95, 80, 255], (256, 256)));

        let (_outcome, pack) = run_task(dir.path(), gui_surgeon_tx::run);
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/boss_bar/pink_background.png").dimensions(),
            (182, 5)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/boss_bar/notched_20_progress.png").dimensions(),
            (182, 5)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/toast/advancement.png").dimensions(),
            (160, 32)
        );
        assert!(exists(&pack, "assets/minecraft/textures/gui/sprites/toast/tutorial.png.mcmeta"));
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/widget/checkbox_selected_highlighted.png").dimensions(),
            (20, 20)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/advancements/box_obtained.png").dimensions(),
            (200, 26)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/advancements/tab_right_bottom_selected.png").dimensions(),
            (32, 28)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/gamemode_switcher/selection.png").dimensions(),
            (26, 26)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/statistics/block_mined.png").dimensions(),
            (18, 18)
        );
        assert_eq!(
            decode_rgba(&pack, "assets/minecraft/textures/gui/sprites/recipe_book/overlay_recipe.png").dimensions(),
            (32, 32)
        );
        assert!(exists(&pack, "assets/minecraft/textures/gui/sprites/recipe_book/overlay_recipe.png.mcmeta"));
        assert!(exists(&pack, "assets/minecraft/textures/gui/recipe_book.png"));
    }

    #[test]
    fn empty_slot_icons_migrate_without_overwriting() {
        let dir = tempfile::tempdir().expect("tempdir");
        let legacy = png([120, 130, 140, 255], (16, 16));
        let authored = png([220, 60, 60, 255], (16, 16));
        write(dir.path(), "assets/minecraft/textures/item/empty_armor_slot_helmet.png", &legacy);
        write(dir.path(), "assets/minecraft/textures/item/empty_slot_sword.png", &legacy);
        write(dir.path(), "assets/minecraft/textures/gui/sprites/container/slot/helmet.png", &authored);

        let (outcome, pack) = run_task(dir.path(), empty_slots::run);
        assert_eq!(outcome.changed, 1);
        assert_eq!(outcome.skipped, 1);
        assert_eq!(read(&pack, "assets/minecraft/textures/gui/sprites/container/slot/helmet.png"), authored);
        assert_eq!(read(&pack, "assets/minecraft/textures/gui/sprites/container/slot/sword.png"), legacy);
    }

    #[test]
    fn spears_oit_destroy_stages_and_poplar_gui_signs_generate_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(dir.path(), "assets/minecraft/textures/item/diamond_sword.png", &png([80, 220, 210, 255], (16, 16)));
        write(dir.path(), "assets/minecraft/textures/item/stick.png", &png([110, 80, 40, 255], (16, 16)));
        write(dir.path(), "assets/minecraft/textures/block/oak_planks.png", &png([160, 130, 85, 255], (16, 16)));
        write(dir.path(), "assets/minecraft/textures/gui/signs/oak.png", &png([160, 130, 85, 255], (24, 26)));
        write(dir.path(), "assets/minecraft/textures/gui/hanging_signs/oak.png", &png([160, 130, 85, 255], (16, 16)));
        write(dir.path(), "assets/minecraft/textures/gui/sprites/widget/button.png", &png([120, 120, 120, 255], (200, 20)));

        let mut crack = RgbaImage::from_pixel(16, 16, image::Rgba([255, 255, 255, 1]));
        crack.put_pixel(4, 4, image::Rgba([61, 61, 61, 255]));
        crack.put_pixel(5, 5, image::Rgba([155, 155, 155, 255]));
        write(dir.path(), "assets/minecraft/textures/block/destroy_stage_9.png", &encode_rgba(&crack));

        let (_s_out, pack1) = run_task(dir.path(), arch_gen_spears::run);
        assert_eq!(decode_rgba(&pack1, "assets/minecraft/textures/item/diamond_spear.png").dimensions(), (16, 16));
        assert_eq!(decode_rgba(&pack1, "assets/minecraft/textures/item/diamond_spear_in_hand.png").dimensions(), (32, 32));

        let (_o_out, pack2) = run_task(dir.path(), arch_gen_oit::run);
        let oit = decode_rgba(&pack2, "assets/minecraft/textures/block/destroy_oit_stage_9.png");
        assert_eq!(oit.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert_eq!(oit.get_pixel(4, 4).0, [0, 0, 0, 127]);
        assert!(oit.get_pixel(5, 5).0[0] == 255 && oit.get_pixel(5, 5).0[3] >= 55);
        assert!(exists(&pack2, "assets/minecraft/textures/gui/sprites/widget/realms_button.png"));
        assert!(exists(&pack2, "assets/minecraft/textures/gui/sprites/widget/realms_button.png.mcmeta"));

        let (_p_out, pack3) = run_task(dir.path(), arch_gen_planks::poplar::run);
        assert!(exists(&pack3, "assets/minecraft/textures/block/poplar_planks.png"));
        assert!(exists(&pack3, "assets/minecraft/textures/gui/signs/poplar.png"));
        assert!(exists(&pack3, "assets/minecraft/textures/gui/hanging_signs/poplar.png"));
    }

    #[test]
    fn shader_26_3_include_directive_keeps_minecraft_namespace_and_oit_allowlist() {
        let src = "#version 150\n#moj_import <include/fog.glsl>\nvoid main() { float t = GameTime; }\n";
        let (converted, count) = shader_adapt::convert_moj_import_to_include(src);
        assert_eq!(count, 1);
        assert!(converted.contains("#include <minecraft:fog.glsl>"));
        let allow_97 = shader_adapt::modern_core_allowlist(shader_adapt::FMT_INCLUDE_DIRECTIVE);
        assert!(allow_97.contains(&"integrate_depth"));
        assert!(allow_97.contains(&"oit_depth_bounds_cull"));
    }
}
