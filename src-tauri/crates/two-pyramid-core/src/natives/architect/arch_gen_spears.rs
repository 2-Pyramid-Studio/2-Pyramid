//! 1.21.11+（format ≥ 75）7 种材质长矛贴图生成：采样包内剑/工具色阶与木棍色阶，不覆盖已有贴图。

use super::*;
use image::imageops;

pub const TASK_NAME: &str = "generate_spears";

const ITEM: &str = "assets/minecraft/textures/item";
const MATERIALS: [&str; 7] = [
    "wooden",
    "stone",
    "copper",
    "iron",
    "golden",
    "diamond",
    "netherite",
];
const TOOLS: [&str; 5] = ["sword", "shovel", "pickaxe", "axe", "hoe"];

const ICON_GRID_16: [&str; 16] = [
    ".............a..",
    "............acb.",
    "...........adcb.",
    "..........adcb..",
    "..........acb...",
    ".........a1b....",
    "........12a.....",
    ".......132......",
    "......132.......",
    ".....132........",
    "....132.........",
    "...132..........",
    "..132...........",
    ".132............",
    ".12.............",
    "..1.............",
];

pub fn decl() -> TaskDecl {
    TaskDecl::new(TASK_NAME, Tier::Architect)
        .reads(ScopeSet::prefix(ITEM))
        .writes(ScopeSet::prefix(ITEM))
        .exclusive(true)
}

fn first_material_source(tx: &Tx<'_>, mat: &str) -> Option<String> {
    for tool in TOOLS {
        let p = format!("{ITEM}/{mat}_{tool}.png");
        if tx.exists(&p) {
            return Some(p);
        }
    }
    None
}

fn extract_luminance_ramp(img: &RgbaImage, upper_right_bias: bool) -> Option<[[u8; 4]; 4]> {
    let (w, h) = img.dimensions();
    let mut samples: Vec<[u8; 4]> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x, y).0;
            if p[3] < 128 {
                continue;
            }
            if upper_right_bias && (x < w / 3 || y > (h * 2) / 3) {
                continue;
            }
            samples.push([p[0], p[1], p[2], 255]);
        }
    }
    if samples.len() < 4 && upper_right_bias {
        return extract_luminance_ramp(img, false);
    }
    if samples.is_empty() {
        return None;
    }
    samples.sort_by_key(|p| p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114);
    let n = samples.len();
    Some([
        samples[0],
        samples[((n - 1) / 3).min(n - 1)],
        samples[(((n - 1) * 2) / 3).min(n - 1)],
        samples[n - 1],
    ])
}

fn extract_shaft_fallback(img: &RgbaImage) -> [[u8; 4]; 4] {
    let (w, h) = img.dimensions();
    let mut samples: Vec<[u8; 4]> = Vec::new();
    for y in (h / 2)..h {
        for x in 0..(w / 2) {
            let p = img.get_pixel(x, y).0;
            if p[3] >= 128 {
                samples.push([p[0], p[1], p[2], 255]);
            }
        }
    }
    if samples.is_empty() {
        return [
            [40, 30, 11, 255],
            [73, 54, 21, 255],
            [104, 78, 30, 255],
            [137, 103, 39, 255],
        ];
    }
    samples.sort_by_key(|p| p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114);
    let n = samples.len();
    [
        samples[0],
        samples[((n - 1) / 3).min(n - 1)],
        samples[(((n - 1) * 2) / 3).min(n - 1)],
        samples[n - 1],
    ]
}

fn render_grid(grid: &[String], blade: [[u8; 4]; 4], shaft: [[u8; 4]; 4]) -> RgbaImage {
    let h = grid.len() as u32;
    let w = grid[0].len() as u32;
    let mut out = RgbaImage::new(w, h);
    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'1' => Some(shaft[0]),
                b'2' => Some(shaft[1]),
                b'3' => Some(shaft[2]),
                b'4' => Some(shaft[3]),
                b'a' => Some(blade[0]),
                b'b' => Some(blade[1]),
                b'c' => Some(blade[2]),
                b'd' => Some(blade[3]),
                _ => None,
            };
            if let Some(rgba) = col {
                out.put_pixel(x as u32, y as u32, image::Rgba(rgba));
            }
        }
    }
    out
}

fn build_in_hand_grid_32() -> Vec<String> {
    let mut g = [[b'.'; 32]; 32];
    for i in 0..=19 {
        let x = 2 + i;
        let y = 29 - i;
        g[y][x] = b'1';
        if x + 1 < 32 {
            g[y][x + 1] = b'3';
        }
        if y > 0 {
            g[y - 1][x] = b'2';
        }
    }
    let tip = [
        "........a.",
        ".......acb",
        "......adcb",
        ".....adcb.",
        "....adcb..",
        "...adcb...",
        "..adcb....",
        "..acb.....",
        ".a1b......",
        "12a.......",
    ];
    for (ty, row) in tip.iter().enumerate() {
        for (tx, ch) in row.bytes().enumerate() {
            if ch != b'.' {
                g[1 + ty][21 + tx] = ch;
            }
        }
    }
    g.iter()
        .map(|row| String::from_utf8_lossy(row).into_owned())
        .collect()
}

pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
    let stick_path = format!("{ITEM}/stick.png");
    let stick_ramp = if tx.exists(&stick_path) {
        tx.image(&stick_path)
            .ok()
            .and_then(|img| extract_luminance_ramp(&img, false))
    } else {
        None
    };

    let icon_rows: Vec<String> = ICON_GRID_16.iter().map(|s| (*s).to_string()).collect();
    let hand_rows = build_in_hand_grid_32();
    let mut outcome = Outcome::default();

    for mat in MATERIALS {
        let icon_dst = format!("{ITEM}/{mat}_spear.png");
        let hand_dst = format!("{ITEM}/{mat}_spear_in_hand.png");
        if tx.exists(&icon_dst) && tx.exists(&hand_dst) {
            outcome.skipped += 2;
            continue;
        }
        let Some(src_path) = first_material_source(tx, mat) else {
            continue;
        };
        let Ok(src) = tx.image(&src_path) else {
            continue;
        };
        let base_size = src.width().clamp(16, 256);
        let Some(blade_ramp) = extract_luminance_ramp(&src, true) else {
            continue;
        };
        let shaft_ramp = stick_ramp.unwrap_or_else(|| extract_shaft_fallback(&src));

        if !tx.exists(&icon_dst) {
            let mut icon = render_grid(&icon_rows, blade_ramp, shaft_ramp);
            if base_size != 16 {
                icon = imageops::resize(&icon, base_size, base_size, imageops::FilterType::Nearest);
            }
            tx.put_image(&icon_dst, &icon)?;
            copy_sidecar_if_absent(tx, &src_path, &icon_dst)?;
            outcome.changed += 1;
        } else {
            outcome.skipped += 1;
        }

        if !tx.exists(&hand_dst) {
            let mut hand = render_grid(&hand_rows, blade_ramp, shaft_ramp);
            let hand_size = (base_size * 2).min(512);
            if hand_size != 32 {
                hand = imageops::resize(&hand, hand_size, hand_size, imageops::FilterType::Nearest);
            }
            tx.put_image(&hand_dst, &hand)?;
            copy_sidecar_if_absent(tx, &src_path, &hand_dst)?;
            outcome.changed += 1;
        } else {
            outcome.skipped += 1;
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
