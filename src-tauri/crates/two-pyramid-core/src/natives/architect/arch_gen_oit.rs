//! 26.3+（format ≥ 97）新增资产衍生：OIT 挖掘裂纹 `destroy_oit_stage_0..9` 与 `realms_button` 精灵。

use super::*;

pub const TASK_NAME: &str = "generate_oit_destroy_stages";

const BLOCK: &str = "assets/minecraft/textures/block";
const WIDGET: &str = "assets/minecraft/textures/gui/sprites/widget";

const REALMS_BUTTON_MCMETA: &str = "{\n  \"gui\": {\n    \"scaling\": {\n      \"type\": \"nine_slice\",\n      \"width\": 200,\n      \"height\": 20,\n      \"border\": 3\n    }\n  }\n}\n";
const REALMS_BUTTON_DISABLED_MCMETA: &str = "{\n  \"gui\": {\n    \"scaling\": {\n      \"type\": \"nine_slice\",\n      \"width\": 200,\n      \"height\": 20,\n      \"border\": 1\n    }\n  }\n}\n";

pub fn decl() -> TaskDecl {
    TaskDecl::new(TASK_NAME, Tier::Architect)
        .reads(ScopeSet::prefix("assets/minecraft/textures"))
        .writes(ScopeSet::prefix("assets/minecraft/textures"))
        .exclusive(true)
}

/// 将旧乘法混合 `destroy_stage_N` 像素转为 26.3 OIT Alpha 混合裂纹像素。
pub fn convert_destroy_stage_to_oit(src: &RgbaImage) -> RgbaImage {
    let mut out = RgbaImage::new(src.width(), src.height());
    for y in 0..src.height() {
        for x in 0..src.width() {
            let [r, g, b, a] = src.get_pixel(x, y).0;
            if a <= 1 {
                out.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
                continue;
            }
            let luma = (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) as f32 / 1000.0;
            let a_scale = a as f32 / 255.0;
            if luma < 128.0 {
                let alpha = ((128.0 - luma) / 128.0 * 255.0 * a_scale * 0.95)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                out.put_pixel(x, y, image::Rgba([0, 0, 0, alpha]));
            } else {
                let alpha = ((luma - 128.0) / 127.0 * 255.0 * a_scale * 1.15)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                out.put_pixel(x, y, image::Rgba([255, 255, 255, alpha]));
            }
        }
    }
    out
}

pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
    let mut outcome = Outcome::default();

    for i in 0..10u32 {
        let src = format!("{BLOCK}/destroy_stage_{i}.png");
        let dst = format!("{BLOCK}/destroy_oit_stage_{i}.png");
        if !tx.exists(&src) {
            continue;
        }
        if tx.exists(&dst) {
            outcome.skipped += 1;
            continue;
        }
        let img = tx.image(&src)?;
        let oit = convert_destroy_stage_to_oit(&img);
        tx.put_image(&dst, &oit)?;
        copy_sidecar_if_absent(tx, &src, &dst)?;
        outcome.changed += 1;
    }

    let legacy_widgets = tx.image("assets/minecraft/textures/gui/widgets.png").ok();
    for (src_name, crop_y, dst_name, mcmeta) in [
        ("button.png", 66u32, "realms_button.png", REALMS_BUTTON_MCMETA),
        (
            "button_disabled.png",
            46,
            "realms_button_disabled.png",
            REALMS_BUTTON_DISABLED_MCMETA,
        ),
        (
            "button_highlighted.png",
            86,
            "realms_button_highlighted.png",
            REALMS_BUTTON_MCMETA,
        ),
    ] {
        let src = format!("{WIDGET}/{src_name}");
        let dst = format!("{WIDGET}/{dst_name}");
        if tx.exists(&dst) {
            continue;
        }
        let mut wrote = false;
        if let Some(bytes) = tx.read(&src)? {
            tx.put(&dst, bytes)?;
            wrote = true;
        } else if let Some(ref widgets) = legacy_widgets {
            let scale = widgets.width().max(1) as f32 / 256.0;
            let ry = (crop_y as f32 * scale).round() as u32;
            let rw = (200.0 * scale).round() as u32;
            let rh = (20.0 * scale).round() as u32;
            if rw > 0 && rh > 0 && ry + rh <= widgets.height() && rw <= widgets.width() {
                let cropped = image::imageops::crop_imm(&**widgets, 0, ry, rw, rh).to_image();
                tx.put_image(&dst, &cropped)?;
                wrote = true;
            }
        }
        if wrote {
            let meta_dst = format!("{dst}.mcmeta");
            if !tx.exists(&meta_dst) {
                tx.put(&meta_dst, mcmeta.as_bytes().to_vec())?;
            }
            outcome.changed += 1;
        }
    }

    Ok(outcome)
}

pub fn lookup(name: &str) -> Option<(TaskDecl, PilotFn)> {
    match name {
        TASK_NAME => Some((decl(), run)),
        _ => None,
    }
}
