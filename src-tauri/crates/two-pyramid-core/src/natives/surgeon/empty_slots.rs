//! 1.21.2+（format ≥ 42）空槽位图标迁移：`textures/item/empty_*.png` → `gui/sprites/container/slot/*.png`。

use super::*;

pub const TASK_NAME: &str = "migrate_empty_slot_icons";

const ITEM: &str = "assets/minecraft/textures/item";
const SLOT: &str = "assets/minecraft/textures/gui/sprites/container/slot";

const SLOT_MAPPINGS: [(&str, &str); 19] = [
    ("empty_armor_slot_helmet.png", "helmet.png"),
    ("empty_armor_slot_chestplate.png", "chestplate.png"),
    ("empty_armor_slot_leggings.png", "leggings.png"),
    ("empty_armor_slot_boots.png", "boots.png"),
    ("empty_armor_slot_shield.png", "shield.png"),
    ("empty_slot_amethyst_shard.png", "amethyst_shard.png"),
    ("empty_slot_axe.png", "axe.png"),
    ("empty_slot_diamond.png", "diamond.png"),
    ("empty_slot_emerald.png", "emerald.png"),
    ("empty_slot_hoe.png", "hoe.png"),
    ("empty_slot_ingot.png", "ingot.png"),
    ("empty_slot_lapis_lazuli.png", "lapis_lazuli.png"),
    ("empty_slot_pickaxe.png", "pickaxe.png"),
    ("empty_slot_quartz.png", "quartz.png"),
    ("empty_slot_redstone_dust.png", "redstone_dust.png"),
    ("empty_slot_shovel.png", "shovel.png"),
    (
        "empty_slot_smithing_template_armor_trim.png",
        "smithing_template_armor_trim.png",
    ),
    (
        "empty_slot_smithing_template_netherite_upgrade.png",
        "smithing_template_netherite_upgrade.png",
    ),
    ("empty_slot_sword.png", "sword.png"),
];

pub fn decl() -> TaskDecl {
    TaskDecl::new(TASK_NAME, Tier::Surgeon)
        .reads(ScopeSet::prefix(ITEM))
        .writes(ScopeSet::prefix(SLOT))
        .exclusive(true)
}

pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
    let mut outcome = Outcome::default();
    for (src_name, dst_name) in SLOT_MAPPINGS {
        let src = format!("{ITEM}/{src_name}");
        let dst = format!("{SLOT}/{dst_name}");
        if !tx.exists(&src) {
            continue;
        }
        if tx.exists(&dst) {
            outcome.skipped += 1;
            continue;
        }
        if let Some(bytes) = tx.read(&src)? {
            tx.put(&dst, bytes)?;
            copy_sidecar_if_absent(tx, &src, &dst)?;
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
