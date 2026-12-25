    use super::*;
    use image::imageops;

    struct SpriteDef {
        source_name: &'static str,
        target_path: &'static str,
        rect: (u32, u32, u32, u32),
        base_width: u32,
    }

    /// 顺序即语义（同名 target 会被后者覆盖），故照抄原顺序。
    const SPRITE_MAP: &[SpriteDef] = &[
        SpriteDef { source_name: "anvil", target_path: "container/anvil/error", rect: (176, 0, 204, 21), base_width: 256 },
        SpriteDef { source_name: "anvil", target_path: "container/anvil/text_field", rect: (0, 166, 110, 182), base_width: 256 },
        SpriteDef { source_name: "anvil", target_path: "container/anvil/text_field_disabled", rect: (0, 182, 110, 198), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/button", rect: (0, 219, 22, 241), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/button_selected", rect: (22, 219, 44, 241), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/button_disabled", rect: (44, 219, 66, 241), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/button_highlighted", rect: (66, 219, 88, 241), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/confirm", rect: (90, 220, 108, 238), base_width: 256 },
        SpriteDef { source_name: "beacon", target_path: "container/beacon/cancel", rect: (112, 220, 130, 238), base_width: 256 },
        SpriteDef { source_name: "furnace", target_path: "container/furnace/lit_progress", rect: (176, 0, 190, 14), base_width: 256 },
        SpriteDef { source_name: "furnace", target_path: "container/furnace/burn_progress", rect: (176, 14, 200, 30), base_width: 256 },
        SpriteDef { source_name: "blast_furnace", target_path: "container/blast_furnace/lit_progress", rect: (176, 0, 190, 14), base_width: 256 },
        SpriteDef { source_name: "blast_furnace", target_path: "container/blast_furnace/burn_progress", rect: (176, 14, 200, 30), base_width: 256 },
        SpriteDef { source_name: "smoker", target_path: "container/smoker/lit_progress", rect: (176, 0, 190, 14), base_width: 256 },
        SpriteDef { source_name: "smoker", target_path: "container/smoker/burn_progress", rect: (176, 14, 200, 30), base_width: 256 },
        SpriteDef { source_name: "brewing_stand", target_path: "container/brewing_stand/brew_progress", rect: (176, 0, 185, 28), base_width: 256 },
        SpriteDef { source_name: "brewing_stand", target_path: "container/brewing_stand/bubbles", rect: (185, 0, 197, 29), base_width: 256 },
        SpriteDef { source_name: "brewing_stand", target_path: "container/brewing_stand/fuel_length", rect: (176, 29, 194, 33), base_width: 256 },
        SpriteDef { source_name: "inventory", target_path: "container/inventory/effect_background_large", rect: (0, 166, 120, 198), base_width: 256 },
        SpriteDef { source_name: "inventory", target_path: "container/inventory/effect_background_small", rect: (0, 198, 32, 230), base_width: 256 },
        SpriteDef { source_name: "inventory", target_path: "hud/effect_background", rect: (141, 166, 165, 190), base_width: 256 },
        SpriteDef { source_name: "inventory", target_path: "hud/effect_background_ambient", rect: (165, 166, 189, 190), base_width: 256 },
        SpriteDef { source_name: "horse", target_path: "container/horse/armor_slot", rect: (0, 220, 18, 238), base_width: 256 },
        SpriteDef { source_name: "horse", target_path: "container/horse/saddle_slot", rect: (18, 220, 36, 238), base_width: 256 },
        SpriteDef { source_name: "horse", target_path: "container/horse/llama_armor_slot", rect: (36, 220, 54, 238), base_width: 256 },
        SpriteDef { source_name: "horse", target_path: "container/horse/chest_slots", rect: (0, 166, 90, 220), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/enchantment_slot", rect: (0, 166, 108, 185), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/enchantment_slot_disabled", rect: (0, 185, 108, 204), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/enchantment_slot_highlighted", rect: (0, 204, 108, 223), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_1", rect: (0, 223, 16, 239), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_2", rect: (16, 223, 32, 239), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_3", rect: (32, 223, 48, 239), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_1_disabled", rect: (0, 239, 16, 255), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_2_disabled", rect: (16, 239, 32, 255), base_width: 256 },
        SpriteDef { source_name: "enchanting_table", target_path: "container/enchanting_table/level_3_disabled", rect: (32, 239, 48, 255), base_width: 256 },
        SpriteDef { source_name: "stonecutter", target_path: "container/stonecutter/recipe", rect: (0, 166, 16, 184), base_width: 256 },
        SpriteDef { source_name: "stonecutter", target_path: "container/stonecutter/recipe_selected", rect: (0, 184, 16, 202), base_width: 256 },
        SpriteDef { source_name: "stonecutter", target_path: "container/stonecutter/recipe_highlighted", rect: (0, 202, 16, 220), base_width: 256 },
        SpriteDef { source_name: "stonecutter", target_path: "container/stonecutter/scroller", rect: (176, 0, 188, 15), base_width: 256 },
        SpriteDef { source_name: "stonecutter", target_path: "container/stonecutter/scroller_disabled", rect: (188, 0, 200, 15), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/banner_slot", rect: (176, 0, 192, 16), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/dye_slot", rect: (192, 0, 208, 16), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/pattern_slot", rect: (208, 0, 224, 16), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/pattern", rect: (0, 166, 14, 180), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/pattern_selected", rect: (0, 180, 14, 194), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/pattern_highlighted", rect: (0, 194, 14, 208), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/scroller", rect: (232, 0, 244, 15), base_width: 256 },
        SpriteDef { source_name: "loom", target_path: "container/loom/scroller_disabled", rect: (244, 0, 256, 15), base_width: 256 },
        SpriteDef { source_name: "smithing", target_path: "container/smithing/error", rect: (176, 0, 204, 21), base_width: 256 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/discount_strikethrough", rect: (0, 176, 9, 178), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/experience_bar_result", rect: (0, 181, 102, 186), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/experience_bar_background", rect: (0, 186, 102, 191), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/experience_bar_current", rect: (0, 191, 102, 196), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/trade_arrow", rect: (15, 171, 25, 180), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/trade_arrow_out_of_stock", rect: (25, 171, 35, 180), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/out_of_stock", rect: (311, 0, 339, 21), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/scroller", rect: (0, 199, 6, 226), base_width: 512 },
        SpriteDef { source_name: "villager2", target_path: "container/villager/scroller_disabled", rect: (6, 199, 12, 226), base_width: 512 },
        SpriteDef { source_name: "cartography_table", target_path: "container/cartography_table/duplicated_map", rect: (176, 132, 226, 198), base_width: 256 },
        SpriteDef { source_name: "cartography_table", target_path: "container/cartography_table/scaled_map", rect: (176, 66, 242, 132), base_width: 256 },
        SpriteDef { source_name: "cartography_table", target_path: "container/cartography_table/map", rect: (176, 0, 242, 66), base_width: 256 },
        SpriteDef { source_name: "cartography_table", target_path: "container/cartography_table/locked", rect: (52, 214, 62, 228), base_width: 256 },
        SpriteDef { source_name: "cartography_table", target_path: "container/cartography_table/error", rect: (226, 132, 254, 153), base_width: 256 },
        SpriteDef { source_name: "grindstone", target_path: "container/grindstone/error", rect: (176, 0, 204, 21), base_width: 256 },
    ];

    const CONTAINER: &str = "assets/minecraft/textures/gui/container";
    const SPRITES: &str = "assets/minecraft/textures/gui/sprites";

    /// 旧 `scale_from_image_base`。
    fn scale_from_image_base(img: &RgbaImage, base_width: u32) -> f32 {
        let width = img.width().max(1);
        let base = base_width.max(1);
        width as f32 / base as f32
    }

    fn crop_checked(
        img: &RgbaImage,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        what: &str,
    ) -> Option<RgbaImage> {
        if w == 0 || h == 0 || x >= img.width() || y >= img.height() {
            crate::log_warn!(
                "{}: 裁剪越界（源 {}x{}，rect {x},{y},{w},{h}）——跳过",
                what, img.width(), img.height()
            );
            return None;
        }
        Some(imageops::crop_imm(img, x, y, w, h).to_image())
    }
    /// 旧 `scale_coordinate`。
    fn scale_coordinate(scale: f32, coord: u32) -> u32 {
        (coord as f32 * scale).round() as u32
    }

    /// 旧 `scale_rect`（注意第 3/4 个返回值是**宽高**，不是右/下坐标）。
    fn scale_rect(scale: f32, x1: u32, y1: u32, x2: u32, y2: u32) -> (u32, u32, u32, u32) {
        (
            scale_coordinate(scale, x1),
            scale_coordinate(scale, y1),
            scale_coordinate(scale, x2 - x1),
            scale_coordinate(scale, y2 - y1),
        )
    }

    fn load_container_source(tx: &Tx<'_>, source_name: &str) -> Option<Arc<RgbaImage>> {
        let src = format!("{CONTAINER}/{source_name}.png");
        if let Ok(img) = tx.image(&src) {
            return Some(img);
        }
        if source_name == "villager2" {
            let fallback = format!("{CONTAINER}/villager.png");
            if let Ok(img) = tx.image(&fallback) {
                if img.width() == img.height() * 2 {
                    return Some(img);
                }
            }
        }
        None
    }

    pub fn cut_sprite_map(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let mut written = 0usize;
        for def in SPRITE_MAP {
            let Some(img) = load_container_source(tx, def.source_name) else {
                continue;
            };
            let (x1, y1, x2, y2) = def.rect;
            let scale = scale_from_image_base(&img, def.base_width);
            let (rx1, ry1, rw, rh) = scale_rect(scale, x1, y1, x2, y2);
            let sprite = imageops::crop_imm(&*img, rx1, ry1, rw, rh).to_image();
            let target = format!("{SPRITES}/{}.png", def.target_path);
            tx.put_image(&target, &sprite)?;
            written += 1;
        }
        Ok(written)
    }

    /// 旧 `SplitMode`（`save_slices` 的切分方式）。
    #[derive(Clone, Copy)]
    enum SplitMode {
        None,
        Horizontal,
        Vertical,
    }

    /// 旧 `GuiSurgeon::sprite_dir`。
    fn sprite_dir(subdir: &str) -> String {
        format!("{SPRITES}/{subdir}")
    }

    /// 旧 `save_slices`：裁一块 → 按 `split` 切成 `names.len()` 片 → 逐片写 `sprites/<target_dir>/<name>`。
    ///
    /// `pool` 换成 `tx`；旧签名里的 `_res` 本来就**未被使用**（旧代码就带下划线），故不保留。
    fn save_slices(
        tx: &mut Tx<'_>,
        img: &RgbaImage,
        crop: (u32, u32, u32, u32),
        split: SplitMode,
        slice_size: (u32, u32),
        names: &[&str],
        target_dir: &str,
    ) -> Result<usize, AromError> {
        save_slices_base(tx, img, 256, crop, split, slice_size, names, target_dir)
    }

    fn save_slices_base(
        tx: &mut Tx<'_>,
        img: &RgbaImage,
        base_width: u32,
        crop: (u32, u32, u32, u32),
        split: SplitMode,
        slice_size: (u32, u32),
        names: &[&str],
        target_dir: &str,
    ) -> Result<usize, AromError> {
        let scale = scale_from_image_base(img, base_width);
        let (x1, y1, x2, y2) = crop;
        let (rx, ry, rw, rh) = scale_rect(scale, x1, y1, x2, y2);
        // （转换照常完成，只是少一个 sprite）；`Tx` 形态若直接 `?` 会把**整次转换**打断。
        if rw == 0 || rh == 0 {
            crate::log_warn!(
                "save_slices: 裁剪越界（源 {}x{}，scale {:.3}，rect {rx},{ry},{rw},{rh}）——跳过",
                img.width(), img.height(), scale
            );
            return Ok(0);
        }
        let cropped = imageops::crop_imm(img, rx, ry, rw, rh).to_image();

        let slice_w = scale_coordinate(scale, slice_size.0);
        let slice_h = scale_coordinate(scale, slice_size.1);

        let mut slices: Vec<RgbaImage> = Vec::new();
        match split {
            SplitMode::None => slices.push(cropped),
            SplitMode::Horizontal => {
                for i in 0..names.len() {
                    let sx = i as u32 * slice_w;
                    slices.push(imageops::crop_imm(&cropped, sx, 0, slice_w, slice_h).to_image());
                }
            }
            SplitMode::Vertical => {
                for i in 0..names.len() {
                    let sy = i as u32 * slice_h;
                    slices.push(imageops::crop_imm(&cropped, 0, sy, slice_w, slice_h).to_image());
                }
            }
        }

        let root = sprite_dir(target_dir);
        let mut written = 0usize;
        for (idx, name) in names.iter().enumerate() {
            if name.is_empty() {
                continue;
            }
            if let Some(slice) = slices.get(idx) {
                tx.put_image(&format!("{root}/{name}"), slice)?;
                written += 1;
            }
        }
        Ok(written)
    }

    /// 旧 `process_resource_packs`。源图缺失 → 静默跳过（旧侧先 `exists()` 再 `load_texture`）。
    pub fn process_resource_packs(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/resource_packs.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("resource_packs.png not found, skip");
            return Ok(0);
        };
        let mut n = 0usize;
        n += save_slices(
            tx, &*img, (0, 0, 128, 32), SplitMode::Horizontal, (32, 32),
            &["select.png", "unselect.png", "move_down.png", "move_up.png"],
            "transferable_list",
        )?;
        n += save_slices(
            tx, &*img, (0, 32, 128, 64), SplitMode::Horizontal, (32, 32),
            &["select_highlighted.png", "unselect_highlighted.png",
              "move_down_highlighted.png", "move_up_highlighted.png"],
            "transferable_list",
        )?;
        Ok(n)
    }

    /// 旧 `process_server_selection`。源图缺失 → 静默跳过。
    pub fn process_server_selection(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/server_selection.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("server_selection.png not found, skip");
            return Ok(0);
        };
        let mut n = 0usize;
        n += save_slices(
            tx, &*img, (0, 0, 128, 32), SplitMode::Horizontal, (32, 32),
            &["join.png", "", "move_down.png", "move_up.png"],
            "server_list",
        )?;
        n += save_slices(
            tx, &*img, (0, 32, 128, 64), SplitMode::Horizontal, (32, 32),
            &["join_highlighted.png", "",
              "move_down_highlighted.png", "move_up_highlighted.png"],
            "server_list",
        )?;
        Ok(n)
    }
    /// 旧 `process_slider`：由 `gui/slider.png`（vanilla 基准 200 宽）产出 3 个 widget sprite。
    ///
    /// 注意 `scale_from_image`（基准 **256**）与 slider 自身的 200 宽基准**不是一回事**——
    pub fn process_slider(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/slider.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("slider.png not found, skip");
            return Ok(0);
        };
        let scale = scale_from_image_base(&img, 256);
        let mut n = 0usize;

        // 滑块主体与高亮滑块
        let (x1, y1, w, h) = scale_rect(scale, 0, 0, 200, 20);
        let Some(slider) = crop_checked(&img, x1, y1, w, h, "slider") else { return Ok(0) };
        tx.put_image("assets/minecraft/textures/gui/sprites/widget/slider.png", &slider)?;
        n += 1;
        let (sx, sy, sw, sh) = scale_rect(scale, 0, 20, 200, 40);
        if let Some(slider_hl) = crop_checked(&img, sx, sy, sw, sh, "slider_highlighted") {
            tx.put_image("assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png", &slider_hl)?;
            n += 1;
        }

        // 手柄 = 左片(0,40)-(4,60) 与 右片(196,40)-(200,60) 横向拼接
        let (lx, ly, lw, lh) = scale_rect(scale, 0, 40, 4, 60);
        let (rx, ry, rw, rh) = scale_rect(scale, 196, 40, 200, 60);
        let (Some(left), Some(right)) = (crop_checked(&img, lx, ly, lw, lh, "slider_handle_l"), crop_checked(&img, rx, ry, rw, rh, "slider_handle_r")) else {
            return Ok(n);
        };
        let mut handle = RgbaImage::new(left.width() + right.width(), left.height());
        for y in 0..left.height() {
            for x in 0..left.width() {
                handle.put_pixel(x, y, *left.get_pixel(x, y));
            }
            for x in 0..right.width() {
                handle.put_pixel(x + left.width(), y, *right.get_pixel(x, y));
            }
        }
        tx.put_image(
            "assets/minecraft/textures/gui/sprites/widget/slider_handle.png",
            &handle,
        )?;
        n += 1;

        // 高亮手柄 = 同样的拼法，取 y=60..80 那一行
        let (hx, hy, hw, hh) = scale_rect(scale, 0, 60, 4, 80);
        let (hrx, hry, hrw, hrh) = scale_rect(scale, 196, 60, 200, 80);
        let (Some(hl), Some(hr)) = (crop_checked(&img, hx, hy, hw, hh, "slider_hl_l"), crop_checked(&img, hrx, hry, hrw, hrh, "slider_hl_r")) else {
            return Ok(n);
        };
        let mut h_handle = RgbaImage::new(hl.width() + hr.width(), hl.height());
        for y in 0..hl.height() {
            for x in 0..hl.width() {
                h_handle.put_pixel(x, y, *hl.get_pixel(x, y));
            }
            for x in 0..hr.width() {
                h_handle.put_pixel(x + hl.width(), y, *hr.get_pixel(x, y));
            }
        }
        tx.put_image(
            "assets/minecraft/textures/gui/sprites/widget/slider_handle_highlighted.png",
            &h_handle,
        )?;
        n += 1;

        Ok(n)
    }

    /// 旧 `process_title`：由 `gui/title/minecraft.png` 产出 `sprites/title/{realms,minecraft}.png`，
    /// **并且把拼接结果回写到源文件 `gui/title/minecraft.png` 本身**。
    ///
    /// 在 `Tx` 形态下它表现为"同一路径既读又写"，层会以最后一次写为准。
    pub fn process_title(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/title/minecraft.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("title/minecraft.png not found, skip");
            return Ok(0);
        };
        let scale = scale_from_image_base(&img, 256);
        let mut n = 0usize;

        // realms：直接裁一块
        let (rx, ry, rw, rh) = scale_rect(scale, 0, 94, 200, 194);
        let Some(realms) = crop_checked(&img, rx, ry, rw, rh, "title/realms") else { return Ok(0) };
        tx.put_image("assets/minecraft/textures/gui/sprites/title/realms.png", &realms)?;
        n += 1;

        // 两片横向拼接，再补一段透明底
        let (x1, y1, w1, h1) = scale_rect(scale, 0, 0, 155, 44);
        let Some(part1) = crop_checked(&img, x1, y1, w1, h1, "title/part1") else { return Ok(n) };
        let (x2, y2, w2, h2) = scale_rect(scale, 0, 45, 119, 89);
        let Some(part2) = crop_checked(&img, x2, y2, w2, h2, "title/part2") else { return Ok(n) };

        let concat_w = part1.width() + part2.width();
        let concat_h = part1.height().max(part2.height());
        let mut concatenated = RgbaImage::new(concat_w, concat_h);
        imageops::overlay(&mut concatenated, &part1, 0, 0);
        imageops::overlay(&mut concatenated, &part2, part1.width() as i64, 0);

        let tw = scale_coordinate(scale, 274);
        let th = scale_coordinate(scale, 25);
        let final_w = tw.max(concatenated.width());
        let final_h = concatenated.height() + th;
        let mut final_img = RgbaImage::new(final_w, final_h);
        imageops::overlay(&mut final_img, &concatenated, 0, 0);

        tx.put_image("assets/minecraft/textures/gui/sprites/title/minecraft.png", &final_img)?;
        n += 1;
        tx.put_image(src, &final_img)?;
        n += 1;

        Ok(n)
    }
    /// 旧 `process_widgets`：由 `gui/widgets.png` 产出 HUD / icon / widget 三组 sprite。
    ///
    /// **照抄未改的一处**：`language.png` 被**写两次**（旧代码里是两段完全相同的
    /// `save_slices`）—— 幂等，但照抄。
    ///
    /// **已回滚的一处**：按钮族原本套了一道 `equalize_nine_slice_frame` 统一边厚
    /// （05c7717 引入）。它把最外 1 行复制成 `b` 行，等于用描边行覆盖掉倒角的高光行，
    /// 按钮因此失去立体倒角。九宫格的边厚该由 sprite 的 `gui.scaling` 声明，
    /// 不该改像素 —— 现已改为原样输出。
    pub fn process_widgets(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/widgets.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("widgets.png not found, skip");
            return Ok(0);
        };
        let mut n = 0usize;

        n += save_slices(tx, &*img, (0, 0, 182, 22), SplitMode::None, (182, 22), &["hotbar.png"], "hud")?;
        n += save_slices(tx, &*img, (0, 22, 24, 45), SplitMode::None, (24, 23), &["hotbar_selection.png"], "hud")?;
        n += save_slices(tx, &*img, (24, 22, 53, 46), SplitMode::None, (29, 24), &["hotbar_offhand_left.png"], "hud")?;
        n += save_slices(tx, &*img, (53, 22, 82, 46), SplitMode::None, (29, 24), &["hotbar_offhand_right.png"], "hud")?;

        // 按钮族：**原样输出**，不做边厚统一。
        //
        // 这里原本有一道 `equalize_nine_slice_frame`（见 05c7717「nine-slice
        // frame equalization」），把 sprite 四周统一加厚到 `(2*scale).max(2)` 像素，
        // 意图是让 1.21 的九宫格不因某侧偏薄而错位。**它改坏的是图的本身**：
        //
        //   原版按钮边框是「1px 深色描边 + 1px 高光」的立体倒角，`b=2` 时
        //   该函数把最外 1 行复制成 2 行 —— 倒角的第 2 行（高光）被覆盖成第 1 行
        //   （深色描边），于是四边由「描边+高光」变成「2px 纯深色」。
        //   按钮失去倒角，看上去就是一张描边加粗、内缘发黑的方块。
        //
        // 九宫格的边厚应当由 sprite 的 `gui.scaling` 声明，不该去改像素。
        {
            let bscale = scale_from_image_base(&img, 256);
            for (crop_y, name) in [
                (46u32, "button_disabled.png"),
                (66, "button.png"),
                (86, "button_highlighted.png"),
            ] {
                let (x1, y1, w, h) = scale_rect(bscale, 0, crop_y, 200, crop_y + 20);
                let Some(raw) = crop_checked(&img, x1, y1, w, h, "widgets/button") else { continue };
                tx.put_image(&format!("{SPRITES}/widget/{name}"), &raw)?;
                n += 1;
            }
        }

        n += save_slices(tx, &*img, (3, 109, 18, 124), SplitMode::None, (15, 15), &["language.png"], "icon")?;

        // locked / unlocked 按钮族：竖直切成 3 片，**原样输出**。
        //
        // 与上面的按钮族同理 —— 这里原本也做边厚统一，同样会把倒角的高光行
        // 覆盖成描边行。这两族是同一批 sprite，处理方式必须一致，
        // 否则同一界面里的按钮与锁定按钮会呈现两种边框。
        {
            let bscale = scale_from_image_base(&img, 256);
            for (x1, x2, names) in [
                (0u32, 20u32, ["locked_button.png", "locked_button_highlighted.png", "locked_button_disabled.png"]),
                (20, 40, ["unlocked_button.png", "unlocked_button_highlighted.png", "unlocked_button_disabled.png"]),
            ] {
                let (rx1, ry1, rw, rh) = scale_rect(bscale, x1, 146, x2, 206);
                let Some(strip) = crop_checked(&img, rx1, ry1, rw, rh, "widgets/strip") else { continue };
                let slice_h = scale_coordinate(bscale, 20);
                let slice_w = scale_coordinate(bscale, 20);
                for (i, name) in names.iter().enumerate() {
                    let sy = i as u32 * slice_h;
                    let Some(raw) = crop_checked(&strip, 0, sy, slice_w, slice_h, "widgets/locked") else { continue };
                    tx.put_image(&format!("{SPRITES}/widget/{name}"), &raw)?;
                    n += 1;
                }
            }
        }

        Ok(n)
    }
    /// 由 `gui/container/creative_inventory/tabs.png` 产出 4 行 × 7 个 26×32 标签页及滚动条。
    pub fn process_tabs(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/container/creative_inventory/tabs.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("tabs.png not found, skip");
            return Ok(0);
        };

        let (w, h) = img.dimensions();
        let scale = match (w.max(h), w == h) {
            (256, true) => 1u32,
            (512, true) => 2,
            (1024, true) => 4,
            (2048, true) => 8,
            _ => {
                crate::log_info!("unsupported tabs.png size {}x{}, skip", w, h);
                return Ok(0);
            }
        };

        const OUT: &str = "assets/minecraft/textures/gui/sprites/container/creative_inventory";
        let mut n = 0usize;

        let store_tabs =
            |tx: &mut Tx<'_>, cy: u32, ch: u32, names: [&str; 7]| -> Result<usize, AromError> {
                let slice_w = 26 * scale;
                let slice_h = ch * scale;
                let mut k = 0usize;
                for (i, name) in names.iter().enumerate() {
                    let tab = imageops::crop_imm(
                        &*img,
                        (i as u32) * slice_w,
                        cy * scale,
                        slice_w,
                        slice_h,
                    )
                    .to_image();
                    tx.put_image(&format!("{OUT}/{name}"), &tab)?;
                    k += 1;
                }
                Ok(k)
            };

        n += store_tabs(tx, 0, 32, [
            "tab_top_unselected_1.png", "tab_top_unselected_2.png", "tab_top_unselected_3.png",
            "tab_top_unselected_4.png", "tab_top_unselected_5.png", "tab_top_unselected_6.png",
            "tab_top_unselected_7.png",
        ])?;
        n += store_tabs(tx, 32, 32, [
            "tab_top_selected_1.png", "tab_top_selected_2.png", "tab_top_selected_3.png",
            "tab_top_selected_4.png", "tab_top_selected_5.png", "tab_top_selected_6.png",
            "tab_top_selected_7.png",
        ])?;
        n += store_tabs(tx, 64, 32, [
            "tab_bottom_unselected_1.png", "tab_bottom_unselected_2.png", "tab_bottom_unselected_3.png",
            "tab_bottom_unselected_4.png", "tab_bottom_unselected_5.png", "tab_bottom_unselected_6.png",
            "tab_bottom_unselected_7.png",
        ])?;
        n += store_tabs(tx, 96, 32, [
            "tab_bottom_selected_1.png", "tab_bottom_selected_2.png", "tab_bottom_selected_3.png",
            "tab_bottom_selected_4.png", "tab_bottom_selected_5.png", "tab_bottom_selected_6.png",
            "tab_bottom_selected_7.png",
        ])?;

        let scroller = imageops::crop_imm(&*img, 232 * scale, 0, 12 * scale, 15 * scale).to_image();
        tx.put_image(&format!("{OUT}/scroller.png"), &scroller)?;
        n += 1;
        let scroller_disabled =
            imageops::crop_imm(&*img, 244 * scale, 0, 12 * scale, 15 * scale).to_image();
        tx.put_image(&format!("{OUT}/scroller_disabled.png"), &scroller_disabled)?;
        n += 1;

        Ok(n)
    }
    /// 由 `gui/icons.png` 产出 HUD / icon / server_list 三组 sprite（跳过未使用空槽位）。
    pub fn process_icons(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/icons.png";
        let Ok(img) = tx.image(src) else {
            crate::log_info!("icons.png not found, skip");
            return Ok(0);
        };
        let img = &*img;
        let mut n = 0usize;

        n += save_slices(tx, img, (0, 0, 15, 15), SplitMode::None, (15, 15),
            &["crosshair.png"], "hud")?;

        n += save_slices(tx, img, (16, 0, 196, 9), SplitMode::Horizontal, (9, 9),
            &["container.png", "container_blinking.png", "", "",
              "full.png", "half.png", "full_blinking.png", "half_blinking.png",
              "poisoned_full.png", "poisoned_half.png", "poisoned_full_blinking.png",
              "poisoned_half_blinking.png", "withered_full.png", "withered_half.png",
              "withered_full_blinking.png", "withered_half_blinking.png",
              "absorbing_full.png", "absorbing_half.png", "frozen_full.png",
              "frozen_half.png"], "hud/heart")?;

        n += save_slices(tx, img, (160, 0, 196, 9), SplitMode::Horizontal, (9, 9),
            &["absorbing_full_blinking.png", "absorbing_half_blinking.png",
              "frozen_full_blinking.png", "frozen_half_blinking.png"], "hud/heart")?;

        n += save_slices(tx, img, (16, 9, 52, 18), SplitMode::Horizontal, (9, 9),
            &["armor_empty.png", "armor_half.png", "armor_full.png", ""], "hud")?;

        n += save_slices(tx, img, (52, 9, 124, 18), SplitMode::Horizontal, (9, 9),
            &["vehicle_container.png", "", "", "",
              "vehicle_full.png", "vehicle_half.png", "", ""], "hud/heart")?;

        n += save_slices(tx, img, (16, 18, 52, 27), SplitMode::Horizontal, (9, 9),
            &["air.png", "air_bursting.png", "", ""], "hud")?;

        n += save_slices(tx, img, (16, 27, 142, 36), SplitMode::Horizontal, (9, 9),
            &["food_empty.png", "", "", "", "food_full.png",
              "food_half.png", "", "", "food_full_hunger.png",
              "food_half_hunger.png", "", "", "",
              "food_empty_hunger.png"], "hud")?;

        n += save_slices(tx, img, (16, 45, 196, 54), SplitMode::Horizontal, (9, 9),
            &["container_hardcore.png", "container_hardcore_blinking.png", "",
              "", "hardcore_full.png", "hardcore_half.png",
              "hardcore_full_blinking.png", "hardcore_half_blinking.png",
              "poisoned_hardcore_full.png", "poisoned_hardcore_half.png",
              "poisoned_hardcore_full_blinking.png", "poisoned_hardcore_half_blinking.png",
              "withered_hardcore_full.png", "withered_hardcore_half.png",
              "withered_hardcore_full_blinking.png", "withered_hardcore_half_blinking.png",
              "absorbing_hardcore_full.png", "absorbing_hardcore_half.png",
              "frozen_hardcore_full.png", "frozen_hardcore_half.png"], "hud/heart")?;

        n += save_slices(tx, img, (160, 45, 196, 54), SplitMode::Horizontal, (9, 9),
            &["absorbing_hardcore_full_blinking.png", "absorbing_hardcore_half_blinking.png",
              "frozen_hardcore_full_blinking.png", "frozen_hardcore_half_blinking.png"], "hud/heart")?;

        n += save_slices(tx, img, (0, 15, 10, 63), SplitMode::Vertical, (10, 8),
            &["ping_5.png", "ping_4.png", "ping_3.png", "ping_2.png", "ping_1.png",
              "ping_unknown.png"], "icon")?;

        n += save_slices(tx, img, (0, 64, 182, 94), SplitMode::Vertical, (182, 5),
            &["experience_bar_background.png", "experience_bar_progress.png",
              "jump_bar_cooldown.png", "", "jump_bar_background.png",
              "jump_bar_progress.png"], "hud")?;

        n += save_slices(tx, img, (0, 94, 18, 112), SplitMode::None, (18, 18),
            &["hotbar_attack_indicator_background.png"], "hud")?;
        n += save_slices(tx, img, (18, 94, 36, 112), SplitMode::None, (18, 18),
            &["hotbar_attack_indicator_progress.png"], "hud")?;
        n += save_slices(tx, img, (36, 94, 52, 98), SplitMode::None, (16, 4),
            &["crosshair_attack_indicator_background.png"], "hud")?;
        n += save_slices(tx, img, (52, 94, 68, 98), SplitMode::None, (16, 4),
            &["crosshair_attack_indicator_progress.png"], "hud")?;
        n += save_slices(tx, img, (68, 94, 84, 110), SplitMode::None, (16, 16),
            &["crosshair_attack_indicator_full.png"], "hud")?;

        n += save_slices(tx, img, (0, 176, 10, 224), SplitMode::Vertical, (10, 8),
            &["ping_5.png", "ping_4.png", "ping_3.png", "ping_2.png", "ping_1.png",
              "unreachable.png"], "server_list")?;
        n += save_slices(tx, img, (10, 176, 20, 216), SplitMode::Vertical, (10, 8),
            &["pinging_1.png", "pinging_2.png", "pinging_3.png", "pinging_4.png",
              "pinging_5.png"], "server_list")?;

        Ok(n)
    }

    const TOAST_TUTORIAL_MCMETA: &str = "{\n  \"gui\": {\n    \"scaling\": {\n      \"type\": \"nine_slice\",\n      \"width\": 160,\n      \"height\": 32,\n      \"border\": 3\n    }\n  }\n}\n";
    const ADV_BOX_MCMETA: &str = "{\n  \"gui\": {\n    \"scaling\": {\n      \"type\": \"nine_slice\",\n      \"width\": 200,\n      \"height\": 26,\n      \"border\": 10\n    }\n  }\n}\n";
    const RECIPE_OVERLAY_MCMETA: &str = "{\n  \"gui\": {\n    \"scaling\": {\n      \"type\": \"nine_slice\",\n      \"width\": 32,\n      \"height\": 32,\n      \"border\": 4\n    }\n  }\n}\n";

    /// 切分 `gui/bars.png`（256×256）→ 22 张 `sprites/boss_bar/*.png`（182×5）。
    pub fn process_bars(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/bars.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        for (y, name) in [
            (0u32, "pink_background.png"),
            (5, "pink_progress.png"),
            (10, "blue_background.png"),
            (15, "blue_progress.png"),
            (20, "red_background.png"),
            (25, "red_progress.png"),
            (30, "green_background.png"),
            (35, "green_progress.png"),
            (40, "yellow_background.png"),
            (45, "yellow_progress.png"),
            (50, "purple_background.png"),
            (55, "purple_progress.png"),
            (60, "white_background.png"),
            (65, "white_progress.png"),
            (80, "notched_6_background.png"),
            (85, "notched_6_progress.png"),
            (90, "notched_10_background.png"),
            (95, "notched_10_progress.png"),
            (100, "notched_12_background.png"),
            (105, "notched_12_progress.png"),
            (110, "notched_20_background.png"),
            (115, "notched_20_progress.png"),
        ] {
            n += save_slices(tx, &*img, (0, y, 182, y + 5), SplitMode::None, (182, 5), &[name], "boss_bar")?;
        }
        Ok(n)
    }

    /// 切分 `gui/toasts.png`（256×256）→ 10 张 `sprites/toast/*.png`。
    pub fn process_toasts(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/toasts.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        for (rect, size, name) in [
            ((0u32, 0u32, 160u32, 32u32), (160, 32), "advancement.png"),
            ((0, 32, 160, 64), (160, 32), "recipe.png"),
            ((0, 64, 160, 96), (160, 32), "system.png"),
            ((0, 96, 160, 128), (160, 32), "tutorial.png"),
            ((176, 0, 196, 20), (20, 20), "movement_keys.png"),
            ((196, 0, 216, 20), (20, 20), "mouse.png"),
            ((216, 0, 236, 20), (20, 20), "tree.png"),
            ((176, 20, 196, 40), (20, 20), "recipe_book.png"),
            ((216, 20, 236, 40), (20, 20), "social_interactions.png"),
            ((236, 20, 256, 40), (20, 20), "right_click.png"),
        ] {
            n += save_slices(tx, &*img, rect, SplitMode::None, size, &[name], "toast")?;
        }
        put_if_absent(tx, &format!("{SPRITES}/toast/tutorial.png.mcmeta"), TOAST_TUTORIAL_MCMETA.as_bytes())?;
        Ok(n)
    }

    /// 切分 `gui/checkbox.png`（基准 64×64）→ 4 张 `sprites/widget/checkbox*.png`（20×20）。
    pub fn process_checkbox(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/checkbox.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        for (rect, name) in [
            ((0u32, 0u32, 20u32, 20u32), "checkbox.png"),
            ((20, 0, 40, 20), "checkbox_highlighted.png"),
            ((0, 20, 20, 40), "checkbox_selected.png"),
            ((20, 20, 40, 40), "checkbox_selected_highlighted.png"),
        ] {
            n += save_slices_base(tx, &*img, 64, rect, SplitMode::None, (20, 20), &[name], "widget")?;
        }
        Ok(n)
    }

    /// 切分 `gui/advancements/widgets.png` 与 `tabs.png` → 33 张 `sprites/advancements/*.png`。
    pub fn process_advancements(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let mut n = 0usize;
        if let Ok(img) = tx.image("assets/minecraft/textures/gui/advancements/widgets.png") {
            for (rect, size, name) in [
                ((0u32, 0u32, 200u32, 26u32), (200, 26), "box_obtained.png"),
                ((0, 26, 200, 52), (200, 26), "box_unobtained.png"),
                ((0, 52, 200, 78), (200, 26), "title_box.png"),
                ((0, 128, 26, 154), (26, 26), "task_frame_obtained.png"),
                ((0, 154, 26, 180), (26, 26), "task_frame_unobtained.png"),
                ((26, 128, 52, 154), (26, 26), "challenge_frame_obtained.png"),
                ((26, 154, 52, 180), (26, 26), "challenge_frame_unobtained.png"),
                ((52, 128, 78, 154), (26, 26), "goal_frame_obtained.png"),
                ((52, 154, 78, 180), (26, 26), "goal_frame_unobtained.png"),
            ] {
                n += save_slices(tx, &*img, rect, SplitMode::None, size, &[name], "advancements")?;
            }
            for meta_name in ["box_obtained.png.mcmeta", "box_unobtained.png.mcmeta", "title_box.png.mcmeta"] {
                put_if_absent(tx, &format!("{SPRITES}/advancements/{meta_name}"), ADV_BOX_MCMETA.as_bytes())?;
            }
        }
        if let Ok(tabs) = tx.image("assets/minecraft/textures/gui/advancements/tabs.png") {
            n += save_slices(
                tx, &*tabs, (0, 0, 168, 32), SplitMode::Horizontal, (28, 32),
                &["tab_above_left.png", "tab_above_middle.png", "tab_above_right.png",
                  "tab_below_left.png", "tab_below_middle.png", "tab_below_right.png"],
                "advancements",
            )?;
            n += save_slices(
                tx, &*tabs, (0, 32, 168, 64), SplitMode::Horizontal, (28, 32),
                &["tab_above_left_selected.png", "tab_above_middle_selected.png", "tab_above_right_selected.png",
                  "tab_below_left_selected.png", "tab_below_middle_selected.png", "tab_below_right_selected.png"],
                "advancements",
            )?;
            n += save_slices(
                tx, &*tabs, (0, 64, 192, 92), SplitMode::Horizontal, (32, 28),
                &["tab_left_top.png", "tab_left_middle.png", "tab_left_bottom.png",
                  "tab_right_top.png", "tab_right_middle.png", "tab_right_bottom.png"],
                "advancements",
            )?;
            n += save_slices(
                tx, &*tabs, (0, 92, 192, 120), SplitMode::Horizontal, (32, 28),
                &["tab_left_top_selected.png", "tab_left_middle_selected.png", "tab_left_bottom_selected.png",
                  "tab_right_top_selected.png", "tab_right_middle_selected.png", "tab_right_bottom_selected.png"],
                "advancements",
            )?;
        }
        Ok(n)
    }

    /// 切分 `gui/container/gamemode_switcher.png`（128×128）→ `slot` / `selection`。
    pub fn process_gamemode_switcher(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/container/gamemode_switcher.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        n += save_slices_base(tx, &*img, 128, (0, 75, 26, 101), SplitMode::None, (26, 26), &["slot.png"], "gamemode_switcher")?;
        n += save_slices_base(tx, &*img, 128, (26, 75, 52, 101), SplitMode::None, (26, 26), &["selection.png"], "gamemode_switcher")?;
        Ok(n)
    }

    /// 切分 `gui/container/stats_icons.png`（128×128）→ 9 张 `sprites/statistics/*.png`（18×18）。
    pub fn process_stats_icons(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/container/stats_icons.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        n += save_slices_base(
            tx, &*img, 128, (18, 0, 54, 18), SplitMode::Horizontal, (18, 18),
            &["sort_down.png", "sort_up.png"], "statistics",
        )?;
        n += save_slices_base(
            tx, &*img, 128, (0, 18, 126, 36), SplitMode::Horizontal, (18, 18),
            &["header.png", "item_crafted.png", "item_used.png", "block_mined.png",
              "item_broken.png", "item_picked_up.png", "item_dropped.png"],
            "statistics",
        )?;
        Ok(n)
    }

    /// 切分 `gui/recipe_book.png`（256×256）→ 27 张 `sprites/recipe_book/*.png`（保留底图）。
    pub fn process_recipe_book(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let src = "assets/minecraft/textures/gui/recipe_book.png";
        let Ok(img) = tx.image(src) else {
            return Ok(0);
        };
        let mut n = 0usize;
        for (rect, size, name) in [
            ((152u32, 78u32, 176u32, 102u32), (24, 24), "crafting_overlay.png"),
            ((178, 78, 202, 102), (24, 24), "crafting_overlay_disabled.png"),
            ((178, 104, 202, 128), (24, 24), "crafting_overlay_disabled_highlighted.png"),
            ((152, 104, 176, 128), (24, 24), "crafting_overlay_highlighted.png"),
            ((152, 41, 178, 57), (26, 16), "filter_disabled.png"),
            ((152, 59, 178, 75), (26, 16), "filter_disabled_highlighted.png"),
            ((180, 41, 206, 57), (26, 16), "filter_enabled.png"),
            ((180, 59, 206, 75), (26, 16), "filter_enabled_highlighted.png"),
            ((152, 182, 178, 198), (26, 16), "furnace_filter_disabled.png"),
            ((152, 200, 178, 216), (26, 16), "furnace_filter_disabled_highlighted.png"),
            ((180, 182, 206, 198), (26, 16), "furnace_filter_enabled.png"),
            ((180, 200, 206, 216), (26, 16), "furnace_filter_enabled_highlighted.png"),
            ((152, 130, 176, 154), (24, 24), "furnace_overlay.png"),
            ((178, 130, 202, 154), (24, 24), "furnace_overlay_disabled.png"),
            ((178, 156, 202, 180), (24, 24), "furnace_overlay_disabled_highlighted.png"),
            ((152, 156, 176, 180), (24, 24), "furnace_overlay_highlighted.png"),
            ((82, 208, 114, 240), (32, 32), "overlay_recipe.png"),
            ((14, 208, 26, 225), (12, 17), "page_backward.png"),
            ((14, 226, 26, 243), (12, 17), "page_backward_highlighted.png"),
            ((1, 208, 13, 225), (12, 17), "page_forward.png"),
            ((1, 226, 13, 243), (12, 17), "page_forward_highlighted.png"),
            ((29, 206, 54, 231), (25, 25), "slot_craftable.png"),
            ((29, 231, 54, 256), (25, 25), "slot_many_craftable.png"),
            ((54, 206, 79, 231), (25, 25), "slot_uncraftable.png"),
            ((54, 231, 79, 256), (25, 25), "slot_many_uncraftable.png"),
            ((153, 2, 188, 29), (35, 27), "tab.png"),
            ((188, 2, 223, 29), (35, 27), "tab_selected.png"),
        ] {
            n += save_slices(tx, &*img, rect, SplitMode::None, size, &[name], "recipe_book")?;
        }
        put_if_absent(tx, &format!("{SPRITES}/recipe_book/overlay_recipe.png.mcmeta"), RECIPE_OVERLAY_MCMETA.as_bytes())?;
        Ok(n)
    }

    const CONTAINER_WINDOWS: &[(&str, u32, u32, u32)] = &[
        ("anvil.png", 176, 166, 256),
        ("beacon.png", 230, 219, 256),
        ("furnace.png", 176, 166, 256),
        ("blast_furnace.png", 176, 166, 256),
        ("smoker.png", 176, 166, 256),
        ("brewing_stand.png", 176, 166, 256),
        ("inventory.png", 176, 166, 256),
        ("horse.png", 176, 166, 256),
        ("enchanting_table.png", 176, 166, 256),
        ("stonecutter.png", 176, 166, 256),
        ("loom.png", 176, 166, 256),
        ("smithing.png", 176, 166, 256),
        ("villager.png", 276, 166, 512),
        ("cartography_table.png", 176, 166, 256),
        ("grindstone.png", 176, 166, 256),
        ("gamemode_switcher.png", 125, 75, 128),
    ];

    /// 清除容器背景图窗体范围之外已切出的子 sprite 区域，保留容器底图本身。
    fn trim_container_windows(tx: &mut Tx<'_>) -> Result<usize, AromError> {
        let mut trimmed = 0usize;
        for &(file, win_w, win_h, base_w) in CONTAINER_WINDOWS {
            let path = format!("{CONTAINER}/{file}");
            let Ok(orig) = tx.image(&path) else {
                continue;
            };
            if file == "villager.png" && orig.width() != orig.height() * 2 {
                continue;
            }
            let scale = scale_from_image_base(&orig, base_w);
            let keep_w = scale_coordinate(scale, win_w).min(orig.width());
            let keep_h = scale_coordinate(scale, win_h).min(orig.height());
            let mut img = (*orig).clone();
            let mut modified = false;
            for y in 0..img.height() {
                let x_start = if y < keep_h { keep_w } else { 0 };
                for x in x_start..img.width() {
                    let px = img.get_pixel_mut(x, y);
                    if px.0 != [0, 0, 0, 0] {
                        *px = image::Rgba([0, 0, 0, 0]);
                        modified = true;
                    }
                }
            }
            if modified {
                tx.put_image(&path, &img)?;
                trimmed += 1;
            }
        }
        Ok(trimmed)
    }

    pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
        let mut outcome = Outcome::default();

        outcome.changed += cut_sprite_map(tx)?;
        outcome.changed += process_slider(tx)?;
        outcome.changed += process_icons(tx)?;
        outcome.changed += process_widgets(tx)?;
        outcome.changed += process_tabs(tx)?;
        outcome.changed += process_resource_packs(tx)?;
        outcome.changed += process_server_selection(tx)?;
        outcome.changed += process_title(tx)?;
        outcome.changed += process_bars(tx)?;
        outcome.changed += process_toasts(tx)?;
        outcome.changed += process_checkbox(tx)?;
        outcome.changed += process_advancements(tx)?;
        outcome.changed += process_gamemode_switcher(tx)?;
        outcome.changed += process_stats_icons(tx)?;
        outcome.changed += process_recipe_book(tx)?;

        // 1.20.2+ 将 container/villager2.png（512×256）改回 container/villager.png。
        let v2 = format!("{CONTAINER}/villager2.png");
        let v1 = format!("{CONTAINER}/villager.png");
        if tx.exists(&v2) {
            if !tx.exists(&v1) {
                let bytes = tx.read(&v2)?.unwrap_or_default();
                tx.put(&v1, bytes)?;
                outcome.changed += 1;
            }
            outcome.deferred_removals.push(v2);
        }

        outcome.changed += trim_container_windows(tx)?;

        // 仅清理 1.20.2+ 已废弃的纯图集文件；保留全部容器窗口背景图。
        for path in cleanup_list().iter().copied() {
            if tx.has_prefix(path)? {
                outcome.deferred_removals.push(path.to_string());
                outcome.notes.push(format!("defer removal of {path}"));
            }
        }

        Ok(outcome)
    }

    /// 1.20.2+ 已废弃的纯 sprite 图集清理清单（保留全部容器窗口背景图）。
    pub fn cleanup_list() -> &'static [&'static str] {
        const CLEANUP: [&str; 13] = [
            "assets/minecraft/textures/gui/icons.png",
            "assets/minecraft/textures/gui/widgets.png",
            "assets/minecraft/textures/gui/slider.png",
            "assets/minecraft/textures/gui/container/creative_inventory/tabs.png",
            "assets/minecraft/textures/gui/resource_packs.png",
            "assets/minecraft/textures/gui/server_selection.png",
            "assets/minecraft/textures/gui/container/villager_backup.png",
            "assets/minecraft/textures/gui/bars.png",
            "assets/minecraft/textures/gui/toasts.png",
            "assets/minecraft/textures/gui/checkbox.png",
            "assets/minecraft/textures/gui/advancements/widgets.png",
            "assets/minecraft/textures/gui/advancements/tabs.png",
            "assets/minecraft/textures/gui/container/stats_icons.png",
        ];
        &CLEANUP
    }
    /// `SPRITE_MAP` 的条目数（供测试断言"表没被漏抄"）。
    pub fn sprite_map_len() -> usize {
        SPRITE_MAP.len()
    }
