    use super::*;
    use crate::scale_factor::determine_scale_factor;

    const TABS: &str =
        "assets/minecraft/textures/gui/container/creative_inventory/tabs.png";

    /// 旧 `extract_region`：越界处留透明（`get_pixel_checked` 失败即保持默认 0）。
    fn extract(img: &RgbaImage, coords: (u32, u32, u32, u32)) -> RgbaImage {
        let (x1, y1, x2, y2) = coords;
        let mut region = RgbaImage::new(x2.saturating_sub(x1), y2.saturating_sub(y1));
        for y in 0..region.height() {
            for x in 0..region.width() {
                if let Some(px) = img.get_pixel_checked(x1 + x, y1 + y) {
                    region.put_pixel(x, y, *px);
                }
            }
        }
        region
    }

    /// 旧 `move_region` / `copy_and_paste_region`（两者实现相同）：逐像素覆盖，越界跳过。
    fn paste(img: &mut RgbaImage, region: &RgbaImage, dst: (u32, u32)) {
        let (dx, dy) = dst;
        for y in 0..region.height() {
            for x in 0..region.width() {
                if let Some(px) = region.get_pixel_checked(x, y) {
                    if let Some(dst_px) = img.get_pixel_mut_checked(dx + x, dy + y) {
                        *dst_px = *px;
                    }
                }
            }
        }
    }

    pub fn decl() -> TaskDecl {
        TaskDecl::new("fix_tabs", Tier::Surgeon)
            .reads(ScopeSet::exact(TABS))
            .writes(ScopeSet::exact(TABS))
            .exclusive(true)
    }

    pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
        if !tx.exists(TABS) {
            crate::log_info!("tabs.png not found, skip");
            return Ok(Outcome::default());
        }
        let mut img: RgbaImage = (*tx.image(TABS)?).clone();
        let (width, height) = img.dimensions();
        let (s, _exact) = determine_scale_factor(width, height);
        let orig = img.clone();

        // 将 6×28px 标签页（0..168）压缩为 7×26px（0..182），保留左右端角标签页并将搜索区右移 14px。
        let right_region = extract(&orig, (168 * s, 0, 196 * s, 128 * s));
        for y in 0..(128 * s) {
            for x in 0..(210 * s) {
                if let Some(px) = img.get_pixel_mut_checked(x, y) {
                    *px = image::Rgba([0, 0, 0, 0]);
                }
            }
        }
        paste(&mut img, &right_region, (182 * s, 0));

        let order = [0u32, 1, 2, 3, 4, 4, 5];
        for (dst_idx, &src_col) in order.iter().enumerate() {
            let src_x = src_col * 28 * s;
            let dst_x = (dst_idx as u32) * 26 * s;
            let left_half = extract(&orig, (src_x, 0, src_x + 13 * s, 128 * s));
            let right_half = extract(&orig, (src_x + 15 * s, 0, src_x + 28 * s, 128 * s));
            paste(&mut img, &left_half, (dst_x, 0));
            paste(&mut img, &right_half, (dst_x + 13 * s, 0));
        }

        tx.put_image(TABS, &img)?;
        Ok(Outcome {
            changed: 1,
            notes: vec![format!("tabs.png rewritten (scale {s})")],
            ..Outcome::default()
        })
    }

    /// 任务名 → (声明, 实现)。
    pub fn lookup(name: &str) -> Option<(TaskDecl, PilotFn)> {
        match name {
            "fix_tabs" => Some((decl(), run)),
            _ => None,
        }
    }
