//! 1.6–1.12 旧版语言文件（`assets/<ns>/lang/*.lang`）→ 1.13+ JSON 迁移。

use super::*;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const TASK_NAME: &str = "migrate_legacy_lang";

pub fn decl() -> TaskDecl {
    TaskDecl::new(TASK_NAME, Tier::Eraser)
        .reads(ScopeSet::prefix("assets"))
        .writes(ScopeSet::prefix("assets"))
        .exclusive(true)
}

/// 将 1.8–1.12 常见旧翻译键映射到 1.13+ 键名，其余自定义键保持原样。
pub fn map_legacy_lang_key(key: &str) -> String {
    if let Some(rest) = key.strip_prefix("tile.") {
        if let Some(id) = rest.strip_suffix(".name") {
            if !id.is_empty() && !id.contains('.') {
                return format!("block.minecraft.{id}");
            }
        }
    }
    if let Some(rest) = key.strip_prefix("item.") {
        if let Some(id) = rest.strip_suffix(".name") {
            if !id.is_empty() && !id.contains('.') {
                return format!("item.minecraft.{id}");
            }
        }
    }
    if let Some(rest) = key.strip_prefix("entity.") {
        if let Some(id) = rest.strip_suffix(".name") {
            if !id.is_empty() && !id.contains('.') {
                return format!("entity.minecraft.{id}");
            }
        }
    }
    if let Some(id) = key.strip_prefix("enchantment.") {
        if !id.is_empty() && !id.contains('.') {
            return format!("enchantment.minecraft.{id}");
        }
    }
    if let Some(id) = key.strip_prefix("potion.") {
        let keep_raw = matches!(
            id,
            "empty" | "effects.whenDrank" | "withAmplifier" | "withDuration"
        ) || id.starts_with("potency.")
            || id.starts_with("prefix.");
        if !keep_raw && !id.is_empty() && !id.contains('.') {
            return format!("effect.minecraft.{id}");
        }
    }
    key.to_string()
}

fn decode_text(bytes: &[u8]) -> String {
    let raw = match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    raw.trim_start_matches('\u{feff}').to_string()
}

fn parse_lang_entries(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let Some((raw_key, raw_val)) = line.split_once('=') else {
            continue;
        };
        let key = raw_key.trim();
        if key.is_empty() {
            continue;
        }
        let mapped = map_legacy_lang_key(key);
        map.entry(mapped).or_insert_with(|| raw_val.to_string());
    }
    map
}

pub fn run(tx: &mut Tx<'_>) -> Result<Outcome, AromError> {
    if !tx.has_prefix("assets")? {
        return Ok(Outcome::default());
    }
    let mut outcome = Outcome::default();
    let namespaces = tx.list("assets")?;
    for ns in namespaces {
        if !ns.is_dir {
            continue;
        }
        let lang_dir = format!("{}/lang", ns.path);
        if !tx.has_prefix(&lang_dir)? {
            continue;
        }
        let entries = tx.list(&lang_dir)?;
        for entry in entries {
            if entry.is_dir {
                continue;
            }
            let file_name = entry.path.rsplit('/').next().unwrap_or("");
            let lower = file_name.to_ascii_lowercase();
            let Some(stem) = lower.strip_suffix(".lang") else {
                continue;
            };
            if stem.is_empty() {
                continue;
            }
            let Some(bytes) = tx.read(&entry.path)? else {
                continue;
            };
            let parsed = parse_lang_entries(&decode_text(&bytes));
            let dst = format!("{lang_dir}/{stem}.json");

            let mut merged: Map<String, Value> = if let Some(existing) = tx.read(&dst)? {
                serde_json::from_slice::<Value>(&existing)
                    .ok()
                    .and_then(|v| v.as_object().cloned())
                    .unwrap_or_default()
            } else {
                Map::new()
            };

            let mut inserted = 0usize;
            for (k, v) in parsed {
                if !merged.contains_key(&k) {
                    merged.insert(k, Value::String(v));
                    inserted += 1;
                }
            }

            if inserted > 0 || !tx.exists(&dst) {
                let json = serde_json::to_string_pretty(&Value::Object(merged))
                    .map_err(|e| AromError::internal(format!("serialize lang json: {e}")))?;
                tx.put(&dst, format!("{json}\n").into_bytes())?;
            }
            tx.remove(&entry.path)?;
            outcome.changed += 1;
            outcome
                .notes
                .push(format!("migrated {} -> {}", entry.path, dst));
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
