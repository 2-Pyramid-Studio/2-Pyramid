    use super::*;
    use crate::color::utils::{
        adjust_copper_color, apply_netherite_transform, apply_spectral_arrow_transform,
    };

    const ITEM: &str = "assets/minecraft/textures/item";
    const BLOCK: &str = "assets/minecraft/textures/block";
    const ARMOR: &str = "assets/minecraft/textures/models/armor";
    const EQUIPMENT: &str = "assets/minecraft/textures/entity/equipment";
    const HUMANOID: &str = "assets/minecraft/textures/entity/equipment/humanoid";
    const LEGGINGS: &str = "assets/minecraft/textures/entity/equipment/humanoid_leggings";

    fn write_with_sidecar(
        tx: &mut Tx<'_>,
        src: &str,
        dst: &str,
        img: &RgbaImage,
    ) -> Result<bool, AromError> {
        if !put_image_if_absent(tx, dst, img)? {
            return Ok(false);
        }
        if let Some(dir) = parent_of(dst) {
            tx.mkdir(dir)?;
        }
        copy_sidecar_if_absent(tx, src, dst)?;
        Ok(true)
    }

    fn parent_of(path: &str) -> Option<&str> {
        path.rfind('/').map(|i| &path[..i])
    }

    fn first_available(tx: &Tx<'_>, candidates: &[String]) -> Result<Option<(String, RgbaImage)>, AromError> {
        for candidate in candidates {
            if tx.exists(candidate) {
                let img: RgbaImage = (*tx.image(candidate)?).clone();
                return Ok(Some((candidate.clone(), img)));
            }
        }
        Ok(None)
    }

    pub mod copper {
        use super::*;

        const TOOL_MATERIALS: [&str; 5] = ["diamond", "golden", "gold", "stone", "netherite"];
        const TOOL_ITEMS: [&str; 10] = [
            "sword",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "axe",
            "pickaxe",
            "shovel",
            "hoe",
            "horse_armor",
        ];
        const ARMOR_MATERIALS: [&str; 4] = ["diamond", "gold", "chainmail", "leather"];
        const ARMOR_FILES: [&str; 2] = ["layer_1", "layer_2"];

        pub fn ingot_decl() -> TaskDecl {
            TaskDecl::new("generate_copper_ingot", Tier::Architect)
                .reads(ScopeSet::prefix(ITEM))
                .writes(ScopeSet::prefix(ITEM))
                .exclusive(true)
        }

        pub fn ingot(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let src = format!("{ITEM}/iron_ingot.png");
            if !tx.exists(&src) {
                return Ok(Outcome::default());
            }
            let dst = format!("{ITEM}/copper_ingot.png");
            if tx.exists(&dst) {
                return Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target copper_ingot.png exists; skipped".into()],
                    ..Outcome::default()
                });
            }
            let mut img: RgbaImage = (*tx.image(&src)?).clone();
            adjust_copper_color(&mut img);
            if write_with_sidecar(tx, &src, &dst, &img)? {
                Ok(Outcome {
                    changed: 1,
                    notes: vec![format!("iron_ingot.png -> copper_ingot.png")],
                    ..Outcome::default()
                })
            } else {
                Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target copper_ingot.png exists; skipped".into()],
                    ..Outcome::default()
                })
            }
        }

        pub fn block_decl() -> TaskDecl {
            TaskDecl::new("generate_copper_block", Tier::Architect)
                .reads(ScopeSet::prefix(BLOCK))
                .writes(ScopeSet::prefix(BLOCK))
                .exclusive(true)
        }

        pub fn block(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let src = format!("{BLOCK}/iron_block.png");
            if !tx.exists(&src) {
                return Ok(Outcome::default());
            }
            let mut copper: RgbaImage = (*tx.image(&src)?).clone();
            adjust_copper_color(&mut copper);

            // 三个阶段变体：每个都是「铜块像素再按固定配方混色」，逐条照抄
            let mix = |img: &RgbaImage, r: (f32, f32), g: (f32, f32), b: (f32, f32)| {
                let mut out = img.clone();
                for pixel in out.pixels_mut() {
                    if pixel[3] == 0 {
                        continue;
                    }
                    pixel[0] = (pixel[0] as f32 * r.0 + r.1).round().clamp(0.0, 255.0) as u8;
                    pixel[1] = (pixel[1] as f32 * g.0 + g.1).round().clamp(0.0, 255.0) as u8;
                    pixel[2] = (pixel[2] as f32 * b.0 + b.1).round().clamp(0.0, 255.0) as u8;
                }
                out
            };
            let exposed = mix(&copper, (0.8, 20.0), (0.7, 54.0), (0.6, 64.0));
            let weathered = mix(&copper, (0.6, 28.0), (0.5, 95.0), (0.4, 108.0));
            let mut oxidized = copper.clone();
            for pixel in oxidized.pixels_mut() {
                if pixel[3] == 0 {
                    continue;
                }
                pixel[0] = 50;
                pixel[1] = 210;
                pixel[2] = 210;
            }
            let mut outcome = Outcome::default();
            for (name, img) in [
                ("copper_block.png", &copper),
                ("exposed_copper.png", &exposed),
                ("weathered_copper.png", &weathered),
                ("oxidized_copper.png", &oxidized),
            ] {
                let dst = format!("{BLOCK}/{name}");
                if write_with_sidecar(tx, &src, &dst, img)? {
                    outcome.changed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            if outcome.changed > 0 {
                outcome
                    .notes
                    .push("iron_block.png -> copper_block + 3 oxidation stages".into());
            }
            Ok(outcome)
        }

        pub fn tools_decl() -> TaskDecl {
            TaskDecl::new("generate_copper_tools", Tier::Architect)
                .reads(ScopeSet::prefix(ITEM))
                .writes(ScopeSet::prefix(ITEM))
                .exclusive(true)
        }

        pub fn tools(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let mut outcome = Outcome::default();
            for item in TOOL_ITEMS {
                let dst = format!("{ITEM}/copper_{item}.png");
                if tx.exists(&dst) {
                    outcome.skipped += 1;
                    continue;
                }
                let mut candidates = vec![format!("{ITEM}/iron_{item}.png")];
                candidates.extend(
                    TOOL_MATERIALS
                        .iter()
                        .map(|material| format!("{ITEM}/{material}_{item}.png")),
                );
                let Some((src, mut img)) = first_available(tx, &candidates)? else {
                    continue;
                };
                adjust_copper_color(&mut img);
                if write_with_sidecar(tx, &src, &dst, &img)? {
                    outcome.changed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            Ok(outcome)
        }

        pub fn armor_decl() -> TaskDecl {
            let scope = ScopeSet::prefix(ARMOR).union(&ScopeSet::prefix(EQUIPMENT));
            TaskDecl::new("generate_copper_armor_models", Tier::Architect)
                .reads(scope.clone())
                .writes(scope)
                .exclusive(true)
        }

        pub fn armor(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let target = tx
                .view()
                .mcmeta()
                .ok()
                .and_then(|m| m.effective_format())
                .unwrap_or(69);
            let mut outcome = Outcome::default();
            if target >= 46 {
                for (dir, layer) in [(HUMANOID, "layer_1"), (LEGGINGS, "layer_2")] {
                    let dst = format!("{dir}/copper.png");
                    if tx.exists(&dst) {
                        outcome.skipped += 1;
                        continue;
                    }
                    let mut candidates = vec![format!("{dir}/iron.png")];
                    candidates.extend(
                        ARMOR_MATERIALS
                            .iter()
                            .map(|material| format!("{dir}/{material}.png")),
                    );
                    candidates.push(format!("{ARMOR}/iron_{layer}.png"));
                    candidates.extend(
                        ARMOR_MATERIALS
                            .iter()
                            .map(|material| format!("{ARMOR}/{material}_{layer}.png")),
                    );
                    let Some((_src, mut img)) = first_available(tx, &candidates)? else {
                        continue;
                    };
                    adjust_copper_color(&mut img);
                    if put_image_if_absent(tx, &dst, &img)? {
                        outcome.changed += 1;
                    } else {
                        outcome.skipped += 1;
                    }
                }
                return Ok(outcome);
            }
            for layer in ARMOR_FILES {
                let dst = format!("{ARMOR}/copper_{layer}.png");
                if tx.exists(&dst) {
                    outcome.skipped += 1;
                    continue;
                }
                let mut candidates = vec![format!("{ARMOR}/iron_{layer}.png")];
                candidates.extend(
                    ARMOR_MATERIALS
                        .iter()
                        .map(|material| format!("{ARMOR}/{material}_{layer}.png")),
                );
                let Some((_src, mut img)) = first_available(tx, &candidates)? else {
                    continue;
                };
                adjust_copper_color(&mut img);
                if put_image_if_absent(tx, &dst, &img)? {
                    outcome.changed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            Ok(outcome)
        }
    }

    pub mod netherite {
        use super::*;

        const TOOL_ITEMS: [&str; 9] = [
            "sword",
            "helmet",
            "chestplate",
            "leggings",
            "boots",
            "axe",
            "pickaxe",
            "shovel",
            "hoe",
        ];
        const ARMOR_FILES: [&str; 2] = ["layer_1", "layer_2"];

        pub fn block_decl() -> TaskDecl {
            TaskDecl::new("generate_netherite_block", Tier::Architect)
                .reads(ScopeSet::prefix(BLOCK))
                .writes(ScopeSet::prefix(BLOCK))
                .exclusive(true)
        }

        pub fn block(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let src = format!("{BLOCK}/diamond_block.png");
            if !tx.exists(&src) {
                return Ok(Outcome::default());
            }
            let dst = format!("{BLOCK}/netherite_block.png");
            if tx.exists(&dst) {
                return Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target netherite_block.png exists; skipped".into()],
                    ..Outcome::default()
                });
            }
            let mut img: RgbaImage = (*tx.image(&src)?).clone();
            apply_netherite_transform(&mut img);
            if write_with_sidecar(tx, &src, &dst, &img)? {
                Ok(Outcome {
                    changed: 1,
                    notes: vec!["diamond_block.png -> netherite_block.png".into()],
                    ..Outcome::default()
                })
            } else {
                Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target netherite_block.png exists; skipped".into()],
                    ..Outcome::default()
                })
            }
        }

        pub fn ingot_decl() -> TaskDecl {
            TaskDecl::new("generate_netherite_ingot", Tier::Architect)
                .reads(ScopeSet::prefix(ITEM))
                .writes(ScopeSet::prefix(ITEM))
                .exclusive(true)
        }

        pub fn ingot(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let src = format!("{ITEM}/gold_ingot.png");
            if !tx.exists(&src) {
                return Ok(Outcome::default());
            }
            let dst = format!("{ITEM}/netherite_ingot.png");
            if tx.exists(&dst) {
                return Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target netherite_ingot.png exists; skipped".into()],
                    ..Outcome::default()
                });
            }
            let mut img: RgbaImage = (*tx.image(&src)?).clone();
            apply_netherite_transform(&mut img);
            if write_with_sidecar(tx, &src, &dst, &img)? {
                Ok(Outcome {
                    changed: 1,
                    notes: vec!["gold_ingot.png -> netherite_ingot.png".into()],
                    ..Outcome::default()
                })
            } else {
                Ok(Outcome {
                    skipped: 1,
                    notes: vec!["target netherite_ingot.png exists; skipped".into()],
                    ..Outcome::default()
                })
            }
        }

        pub fn tools_decl() -> TaskDecl {
            TaskDecl::new("generate_netherite_tools", Tier::Architect)
                .reads(ScopeSet::prefix(ITEM))
                .writes(ScopeSet::prefix(ITEM))
                .exclusive(true)
        }

        pub fn tools(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let mut outcome = Outcome::default();
            for item in TOOL_ITEMS {
                let dst = format!("{ITEM}/netherite_{item}.png");
                if tx.exists(&dst) {
                    outcome.skipped += 1;
                    continue;
                }
                let src = format!("{ITEM}/diamond_{item}.png");
                if !tx.exists(&src) {
                    continue;
                }
                let mut img: RgbaImage = (*tx.image(&src)?).clone();
                apply_netherite_transform(&mut img);
                if write_with_sidecar(tx, &src, &dst, &img)? {
                    outcome.changed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            let arrow = format!("{ITEM}/arrow.png");
            let spectral = format!("{ITEM}/spectral_arrow.png");
            if tx.exists(&arrow) {
                if tx.exists(&spectral) {
                    outcome.skipped += 1;
                } else {
                    let mut img: RgbaImage = (*tx.image(&arrow)?).clone();
                    apply_spectral_arrow_transform(&mut img);
                    if write_with_sidecar(tx, &arrow, &spectral, &img)? {
                        outcome.changed += 1;
                        outcome.notes.push("arrow.png -> spectral_arrow.png".into());
                    } else {
                        outcome.skipped += 1;
                    }
                }
            }
            Ok(outcome)
        }

        pub fn armor_decl() -> TaskDecl {
            TaskDecl::new("generate_netherite_armor_models", Tier::Architect)
                .reads(ScopeSet::prefix(ARMOR))
                .writes(ScopeSet::prefix(ARMOR))
                .exclusive(true)
        }

        pub fn armor(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
            let mut outcome = Outcome::default();
            for layer in ARMOR_FILES {
                let dst = format!("{ARMOR}/netherite_{layer}.png");
                if tx.exists(&dst) {
                    outcome.skipped += 1;
                    continue;
                }
                let src = format!("{ARMOR}/diamond_{layer}.png");
                if !tx.exists(&src) {
                    continue;
                }
                let mut img: RgbaImage = (*tx.image(&src)?).clone();
                apply_netherite_transform(&mut img);
                if put_image_if_absent(tx, &dst, &img)? {
                    outcome.changed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            Ok(outcome)
        }
    }

    /// 任务名 → (声明, 实现)。
    pub fn lookup(name: &str) -> Option<(TaskDecl, PilotFn)> {
        match name {
            "generate_copper_ingot" => Some((copper::ingot_decl(), copper::ingot)),
            "generate_copper_block" => Some((copper::block_decl(), copper::block)),
            "generate_copper_tools" => Some((copper::tools_decl(), copper::tools)),
            "generate_copper_armor_models" => Some((copper::armor_decl(), copper::armor)),
            "generate_netherite_block" => Some((netherite::block_decl(), netherite::block)),
            "generate_netherite_ingot" => Some((netherite::ingot_decl(), netherite::ingot)),
            "generate_netherite_tools" => Some((netherite::tools_decl(), netherite::tools)),
            "generate_netherite_armor_models" => {
                Some((netherite::armor_decl(), netherite::armor))
            }
            _ => None,
        }
    }
