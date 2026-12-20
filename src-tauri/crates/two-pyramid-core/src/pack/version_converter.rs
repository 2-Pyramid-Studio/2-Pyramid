use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use lazy_static::lazy_static;
use regex::Regex;
use serde_json::{json, Value};
use walkdir::WalkDir;

use crate::pack::io::{
    extract_resource_pack, extract_resource_pack_with_cancel, repack_resource_pack,
    repack_resource_pack_with_cancel,
};
use crate::progress::{CancelToken, ProgressCallback, ProgressEvent};
use crate::{log_info, log_warn};

const PACK_FORMAT_LABELS: [&str; 28] = [
    "Java 1.6-1.8",
    "Java 1.9-1.10",
    "Java 1.11-1.12",
    "Java 1.13-1.14",
    "Java 1.15-1.16.1",
    "Java 1.16.2-1.16.5",
    "Java 1.17",
    "Java 1.18",
    "Java 1.19-1.19.2",
    "Java 1.19.3",
    "Java 1.19.4",
    "Java 1.20-1.20.1",
    "Java 1.20.2",
    "Java 1.20.3-1.20.4",
    "Java 1.20.5-1.20.6",
    "Java 1.21-1.21.1",
    "Java 1.21.2-1.21.3",
    "Java 1.21.4",
    "Java 1.21.5",
    "Java 1.21.6",
    "Java 1.21.7-1.21.8",
    "Java 1.21.9-1.21.10",
    "Java 1.21.11",
    "Java 26.1-26.1.2",
    "Java 26.2",
    "Java 26.3",
    "Java 26.4-26.4.1",
    "Bedrock Latest",
];

fn pack_format_label(pack_format: u32) -> &'static str {
    match pack_format {
        1 => "Java 1.6-1.8",
        2 => "Java 1.9-1.10",
        3 => "Java 1.11-1.12",
        4 => "Java 1.13-1.14",
        5 => "Java 1.15-1.16.1",
        6 => "Java 1.16.2-1.16.5",
        7 => "Java 1.17",
        8 => "Java 1.18",
        9 => "Java 1.19-1.19.2",
        12 => "Java 1.19.3",
        13 => "Java 1.19.4",
        15 => "Java 1.20-1.20.1",
        18 => "Java 1.20.2",
        22 => "Java 1.20.3-1.20.4",
        32 => "Java 1.20.5-1.20.6",
        34 => "Java 1.21-1.21.1",
        42 => "Java 1.21.2-1.21.3",
        46 => "Java 1.21.4",
        55 => "Java 1.21.5",
        63 => "Java 1.21.6",
        64 => "Java 1.21.7-1.21.8",
        69 => "Java 1.21.9-1.21.10",
        75 => "Java 1.21.11",
        84 => "Java 26.1-26.1.2",
        88 => "Java 26.2",
        97 => "Java 26.3",
        104 => "Java 26.4-26.4.1",
        1000 => "Bedrock Latest",
        _ => "Unknown",
    }
}

pub fn pack_format_label_for_output(pack_format: u32) -> &'static str {
    pack_format_label(pack_format)
}

/// **是否在产物根写入 `2pyr-gen.json`**（[`process_zip_timed`] 的元数据开关）。
///
/// 规则：只有「Java 目标 + 用户开启」才写。
///
/// ## 为什么判据必须是"对外目标格式"，而不能是 `target_version`
///
/// Bedrock 目标（1000）在管线内部先转成 Java 26.4-26.4.1（104）再跑 j2b；如果拿
/// `MixedRunOptions::target_version` 来判断，Bedrock 目标看到的会是 **104**，
/// 与真正的 Java 26.4-26.4.1 目标**完全无法区分**——于是 `.mcpack` 产物根里会多出一个
/// Java 工具生成的 JSON。判据只能放在知道"用户到底选了哪个目标"的这一层。
///
/// ## 为什么 Bedrock 不写
fn should_write_gen_metadata(target_format: u32, enabled: bool) -> bool {
    enabled && target_format != 1000
}

/// 已知目标版本标签 → pack_format（与前端 `MINECRAFT_VERSIONS` 一致）。
const TARGET_LABELS: &[(&str, u32)] = &[
    ("1.6-1.8", 1),
    ("1.9-1.10", 2),
    ("1.11-1.12", 3),
    ("1.13-1.14", 4),
    ("1.15-1.16.1", 5),
    ("1.16.2-1.16.5", 6),
    ("1.17", 7),
    ("1.18", 8),
    ("1.19-1.19.2", 9),
    ("1.19.3", 12),
    ("1.19.4", 13),
    ("1.20-1.20.1", 15),
    ("1.20.2", 18),
    ("1.20.3-1.20.4", 22),
    ("1.20.5-1.20.6", 32),
    ("1.21-1.21.1", 34),
    ("1.21.2-1.21.3", 42),
    ("1.21.4", 46),
    ("1.21.5", 55),
    ("1.21.6", 63),
    ("1.21.7-1.21.8", 64),
    ("1.21.9-1.21.10", 69),
    ("1.21.11", 75),
    ("26.1-26.1.2", 84),
    ("26.2", 88),
    ("26.3", 97),
    ("26.4-26.4.1", 104),
];

/// 把命令行/脚本书写的目标版本解析成 pack_format。
///
/// 接受：纯数字（`34`）、标签（`1.21-1.21.1`）、短版本（`1.21`）、
/// `26.3`、`26.4` / `26.4.1`、`bedrock` / `bedrock latest`（→ 1000）。大小写与空格不敏感。
pub fn resolve_target_format(spec: &str) -> Result<u32, String> {
    let raw = spec.trim();
    if raw.is_empty() {
        return Err("未指定目标版本（--to <版本|pack_format>）".to_string());
    }
    if let Ok(n) = raw.parse::<u32>() {
        if n > 0 {
            return Ok(n);
        }
    }
    let lower = raw.to_ascii_lowercase();
    let s = lower.strip_prefix("java").unwrap_or(&lower).trim();
    if s.starts_with("bedrock") {
        return Ok(1000);
    }
    // 合并标签是 `26.4-26.4.1`，两个短版本不能只靠前缀匹配（`"26.4.1"` 不是它的前缀）。
    if s == "26.4" || s == "26.4.1" {
        return Ok(104);
    }
    // 1) 完整标签精确匹配
    for (label, fmt) in TARGET_LABELS {
        if s == *label {
            return Ok(*fmt);
        }
    }
    // 2) 前缀匹配（"1.21" → "1.21-1.21.1"，"1.20" → "1.20-1.20.1"）
    for (label, fmt) in TARGET_LABELS {
        if label.starts_with(s) {
            return Ok(*fmt);
        }
    }
    Err(format!(
        "未知目标版本：{}（可用：pack_format 数字如 34、版本如 1.21.4 / 26.3 / 26.4、bedrock）",
        spec
    ))
}

lazy_static! {
    static ref VERSION_PREFIX_RE: Regex = {
        let patterns = PACK_FORMAT_LABELS
            .iter()
            .map(|label| regex::escape(label))
            .collect::<Vec<_>>()
            .join("|");
        // 不锚定开头：命名模板改版后，[版本标签] 可能出现在名称中间
        // 全部替换才能避免再转换时新旧前缀堆叠。
        Regex::new(&format!(r"\[({})\]", patterns)).unwrap()
    };
}

fn strip_version_prefix(name: &str) -> String {
    let cleaned = VERSION_PREFIX_RE.replace_all(name, "");
    // 标签被移除后压缩多余空白（两侧与中间的双空格）
    let mut collapsed = String::with_capacity(cleaned.len());
    let mut pending_space = false;
    for ch in cleaned.trim().chars() {
        if ch.is_whitespace() {
            pending_space = true;
        } else {
            if pending_space {
                collapsed.push(' ');
                pending_space = false;
            }
            collapsed.push(ch);
        }
    }
    collapsed
}

fn read_text_with_fallback(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
    let text = match String::from_utf8(bytes.clone()) {
        Ok(text) => text,
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    // 去掉 UTF-8 BOM 与首尾空白（部分来源的 mcmeta 带 BOM，serde 会解析失败）
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

fn find_pack_mcmeta(temp_dir: &Path) -> Option<PathBuf> {
    let direct = temp_dir.join("pack.mcmeta");
    if direct.exists() {
        return Some(direct);
    }

    for entry in WalkDir::new(temp_dir).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case("pack.mcmeta") {
            return Some(entry.into_path());
        }
    }

    None
}

/// 严格解析 pack.mcmeta：必须能取出 pack.pack_format 数值才返回 Some。
/// 与 read_pack_format（缺省回退 1）不同，这里用于「候选文件是否为
/// 真正的 mcmeta」判定，解析失败一律 None。
fn parse_pack_format_strict(path: &Path) -> Option<u32> {
    let content = read_text_with_fallback(path).ok()?;
    let data: Value = serde_json::from_str(&content).ok()?;
    let value = data
        .get("pack")
        .and_then(|p| p.get("pack_format"))
        .or_else(|| data.get("pack").and_then(|p| p.get("format")));
    match value {
        Some(Value::Number(n)) => n.as_u64().map(|v| v as u32),
        Some(Value::String(s)) => s.trim().parse::<u32>().ok(),
        _ => None,
    }
}

/// 目录规整（优先级最高、转换开始前最先执行）：
///
/// 定位真正的 pack.mcmeta 并统一提升到解压根目录（对齐原 Python 版
/// 「将 pack.mcmeta 复制到根目录」的结构修复步骤）。
///
/// 防呆规则：
///   * 根目录已有 pack.mcmeta（不区分大小写）→ 直接使用；
///   * 否则递归查找候选：文件名精确为 pack.mcmeta，或文件名形如
///     `pack.mcmeta.*`（任意后缀，如 pack.mcmeta.txt / pack.mcmeta.json ——
///     部分用户或下载工具会给文件多加一个扩展名）；
///   * 候选必须能解析出 pack_format 数值才认定为真 mcmeta；
///   * 认定后：根目录内的多扩展名文件直接改名为 pack.mcmeta，
fn normalize_pack_structure(temp_dir: &Path) -> Option<PathBuf> {
    let root_meta = temp_dir.join("pack.mcmeta");
    if root_meta.is_file() {
        return Some(root_meta);
    }

    // 递归收集候选：先精确名（pack.mcmeta），后多扩展名（pack.mcmeta.*）
    let mut exact: Vec<PathBuf> = Vec::new();
    let mut fuzzy: Vec<PathBuf> = Vec::new();
    for entry in WalkDir::new(temp_dir).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.eq_ignore_ascii_case("pack.mcmeta") {
            exact.push(entry.into_path());
        } else if Path::new(&name)
            .file_stem()
            .map(|s| s.to_string_lossy().eq_ignore_ascii_case("pack.mcmeta"))
            .unwrap_or(false)
        {
            fuzzy.push(entry.into_path());
        }
    }
    // WalkDir 顺序不稳定：按路径层级从浅到深排序，根目录候选优先
    exact.sort_by_key(|p| p.components().count());
    fuzzy.sort_by_key(|p| p.components().count());

    for candidate in exact.into_iter().chain(fuzzy) {
        // 内容必须能解析出 format 数值才视为真正的 mcmeta
        if parse_pack_format_strict(&candidate).is_none() {
            continue;
        }
        if candidate == root_meta {
            return Some(root_meta);
        }
        let _ = fs::copy(&candidate, &root_meta);
        if root_meta.is_file() {
            // 已统一为根目录 pack.mcmeta：原位文件删除，避免重复进包
            let _ = fs::remove_file(&candidate);
            crate::log_info!(
                "OKAY normalize_pack_structure [{} -> pack.mcmeta]",
                candidate.display()
            );
            return Some(root_meta);
        }
        // 复制失败（文件被占用等）：退回原位路径，仍可继续转换
        crate::log_info!(
            "promote pack.mcmeta copy failed, fallback to {}",
            candidate.display()
        );
        return Some(candidate);
    }

    None
}

fn read_pack_format(pack_meta_path: &Path) -> Result<u32, String> {
    let content = read_text_with_fallback(pack_meta_path)?;
    let data: Value = serde_json::from_str(&content)
        .map_err(|e| format!("failed to parse {}: {}", pack_meta_path.display(), e))?;

    let pack = data.get("pack");

    // ① 经典字段：`pack_format`（标量，或能被解析成数字的字符串）
    if let Some(value) = pack.and_then(|p| p.get("pack_format")) {
        if let Some(num) = value.as_u64() {
            return Ok(num as u32);
        }
        if let Some(text) = value.as_str() {
            if let Ok(num) = text.parse::<u32>() {
                return Ok(num);
            }
        }
    }

    // ② **现代 bundle 字段**：`min_format` / `max_format`（数组 `[主, 次]`）。
    //
    // 而 `bedrock_convert::write_pack_mcmeta` 正是这种写法（如 `{min_format:[97,0], max_format:[97,1]}`）。
    // 修这里之前，本函数对这类文件**一律回落成 1** ⇒ b2j 明明把树转成了 format 97，
    // `detected pack_format: 1`），随后管线按 "1 → 97" 跑成一次**多余的升级转换**。
    //
    // 取 `min_format[0]`（主版本）：它表示"这份包**至少**是哪个版本"，
    // 与"基础层是哪个版本"同义；`max_format` 只说明它还兼容到哪。
    let major_of = |key: &str| -> Option<u32> {
        let v = pack.and_then(|p| p.get(key))?;
        if let Some(n) = v.as_u64() {
            return Some(n as u32);
        }
        if let Some(arr) = v.as_array() {
            if let Some(first) = arr.first().and_then(|x| x.as_u64()) {
                return Some(first as u32);
            }
        }
        None
    };
    if let Some(major) = major_of("min_format") {
        return Ok(major);
    }
    if let Some(major) = major_of("max_format") {
        return Ok(major);
    }

    Ok(1)
}

fn normalize_description(value: &Value) -> String {
    let raw = match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::String(text) => text.clone(),
                _ => item.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" "),
        _ => value.to_string(),
    };

    raw.replace('\n', " ").replace('\r', " ")
}

/// 游戏识别用的资源包版本 major.minor。
/// 26.3 官方 Resource Pack 为 **97.1**（只写 97 / [97,0] 会显示不兼容）；
/// 26.4 / 26.4.1 的 `version.json` 自报 `resource_minor: 0`，因此写 `[104, 0]`。
fn pack_format_major_minor(target: u32) -> (u32, u32) {
    match target {
        97 => (97, 1), // Java 26.3 Wilderness Bound
        _ => (target, 0),
    }
}

/// 收尾改写 `pack.mcmeta` 的版本字段（≥69 只写 `min_format`/`max_format`，且只改 `pack` 对象内部）。
///
/// M2 起由 [`crate::native_run`] 在 A-ROM 接管序列化后调用，因此放开可见性
/// （仅扩大可见范围，行为不变）。
///
/// 拆开的理由是让 `tail` 能直接在 `Tx` 上工作（读包里的文本→改→写回），
pub fn write_pack_format(pack_meta_path: &Path, target_version: u32) -> Result<(), String> {
    let content = if pack_meta_path.exists() {
        read_text_with_fallback(pack_meta_path)?
    } else {
        String::new()
    };
    let pretty = rewrite_pack_mcmeta_text(&content, target_version)?;
    fs::write(pack_meta_path, pretty)
        .map_err(|e| format!("failed to write {}: {}", pack_meta_path.display(), e))
}

/// **纯函数**：把 `pack.mcmeta` 的文本改写到目标版本，返回改写后的文本。
///
/// 与 [`write_pack_format`] 的行为**逐字相同**（后者只是"读文件→调本函数→写文件"），
/// 但不需要文件系统——这样 `tail` 可以在 `Tx` 里对包内的文本直接调用它。
pub fn rewrite_pack_mcmeta_text(content: &str, target_version: u32) -> Result<String, String> {
    let mut data: Value = if content.trim().is_empty() {
        json!({"pack": {"pack_format": target_version, "description": "Converted by 2-Pyramid"}})
    } else {
        serde_json::from_str(content).unwrap_or_else(|_| {
            json!({"pack": {"pack_format": target_version, "description": "Converted by 2-Pyramid"}})
        })
    };

    let description = data
        .get("pack")
        .and_then(|pack| pack.get("description"))
        .map(normalize_description)
        .unwrap_or_else(|| "Converted by 2-Pyramid".to_string());

    let (maj, min) = pack_format_major_minor(target_version);
    if target_version >= 69 {
        // 26.x 用 min/max_format；不要塞 pack_format:34 + 跨大版本 supported_formats
        // （26.3 上会显示不兼容）。min 与 max 落在同一 major，minor 覆盖 0..=目标。
        //
        // 注意：只改 pack 对象内部，**不要整体重建文档** —— 重建会抹掉顶层
        // 的 overlays / filter 等字段，用 overlays 的包转换后失效。
        if data.get("pack").is_none() {
            data["pack"] = json!({});
        }
        if let Some(pack) = data["pack"].as_object_mut() {
            pack.remove("pack_format");
            pack.remove("supported_formats");
            pack.insert("min_format".to_string(), json!([maj, 0]));
            pack.insert("max_format".to_string(), json!([maj, min]));
            pack.insert("description".to_string(), json!(description));
        }
    } else {
        if data.get("pack").is_none() {
            data["pack"] = json!({});
        }
        data["pack"]["pack_format"] = json!(target_version);
        data["pack"]["description"] = json!(description);
    }

    let pretty = serde_json::to_string_pretty(&data)
        .map_err(|e| format!("failed to serialize pack.mcmeta: {}", e))?;
    Ok(pretty)
}

pub fn build_output_path_for_batch(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    build_output_path(input_zip, target_version, parent_folder_path, output_dir_override)
}

/// Render the user's output-naming template.
///
/// Supported placeholders:
///   * `[Ver]`  — target version label in brackets, e.g. `[Java 1.20-1.20.1]`
///   * `[Time]` — timestamp `YYYYMMDD-HHMMSS`
///   * `[Date]` — date `YYYY-MM-DD`
///   * `[Name]` — source pack name (kept for legacy templates)
///
/// Unknown text passes through verbatim (sanitised for the filesystem),
/// so `[Ver]欢迎使用2-Pyramid` → `[Java 1.20-1.20.1]欢迎使用2-Pyramid`.
/// An empty/whitespace-only template falls back to the pack name alone.
fn apply_naming_template(template: &str, name: &str, version: &str, time: &str, date: &str) -> String {
    let rendered = template
        .replace("[Ver]", &format!("[{}]", version))
        .replace("[Name]", name)
        .replace("[Time]", time)
        .replace("[Date]", date);
    let trimmed = sanitize_filename_component(rendered.trim());
    if trimmed.is_empty() {
        name.to_string()
    } else {
        trimmed
    }
}

/// Replace characters that are illegal in Windows file names so a
/// user-supplied template can never produce an uncreatable path.
fn sanitize_filename_component(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c => c,
        })
        .collect()
}

/// `build_output_path` 与 `build_folder_output_path` 共用的**命名与输出目录**计算。
///
/// 两者只有"末尾是文件（带扩展名 + 冲突加序号）"还是"目录（无扩展名 + 已存在则报错）"
/// 的差别；命名模板、`[Ver]/[Name]/[Time]/[Date]` 替换、`--out`/固定目录、
/// `parent_folder_path` 规则必须在**同一处**，否则 zip 与 folder 两种产物会起不同的名字。
///
/// 返回 `(output_dir, stem)`；`output_dir` 已 `create_dir_all`（它是**容器目录**，
/// 创建它不覆盖任何东西；真正的目标是否是已存在目录由调用方判定）。
fn output_target_dir_and_stem(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
    naming_override: Option<&str>,
) -> Result<(PathBuf, String), String> {
    let label = pack_format_label(target_version);
    let base_name = input_zip
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("resource_pack");
    let cleaned_base = strip_version_prefix(base_name);

    // User-configurable naming template. Legacy values from before the
    // template system are migrated on read:
    //   "default" / empty → "[Ver][Name]"
    //   "timestamp"       → "[Ver][Time]"
    //   "overwrite"       → "[Name]"
    let naming = naming_override
        .map(ToOwned::to_owned)
        .or_else(crate::config::read_output_naming)
        .unwrap_or_default();
    let template = match naming.as_str() {
        "" | "default" => "[Ver][Name]".to_string(),
        "timestamp" => "[Ver][Time]".to_string(),
        "overwrite" => "[Name]".to_string(),
        other => other.to_string(),
    };

    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let date = Local::now().format("%Y-%m-%d").to_string();
    let stem = apply_naming_template(&template, &cleaned_base, label, &stamp, &date);

    let output_dir = if let Some(override_dir) = output_dir_override {
        Path::new(override_dir).to_path_buf()
    } else if let Some(parent_folder) = parent_folder_path {
        let parent_path = Path::new(parent_folder);
        let parent_name = parent_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("resource_packs");
        let cleaned_parent = strip_version_prefix(parent_name);
        let grandparent = parent_path.parent().unwrap_or(parent_path);
        grandparent.join(format!("[{}]{}", label, cleaned_parent))
    } else {
        input_zip.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
    };

    fs::create_dir_all(&output_dir)
        .map_err(|e| format!("failed to create output directory {}: {}", output_dir.display(), e))?;

    Ok((output_dir, stem))
}

pub fn build_output_path(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    build_output_path_with_naming(
        input_zip,
        target_version,
        parent_folder_path,
        output_dir_override,
        None,
    )
}

/// 带显式命名模板的 ZIP 路径计算；`naming_override` 为空时仍读取用户配置。
pub fn build_output_path_with_naming(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
    naming_override: Option<&str>,
) -> Result<PathBuf, String> {
    let (output_dir, stem) = output_target_dir_and_stem(
        input_zip,
        target_version,
        parent_folder_path,
        output_dir_override,
        naming_override,
    )?;
    // 基岩版产物为 .mcpack（本质仍是 zip）
    let ext = if target_version == 1000 { "mcpack" } else { "zip" };
    let mut file_name = format!("{}.{}", stem, ext);

    // Collision handling is always "append a numeric suffix" — the
    // user chose never to overwrite (see naming settings discussion).
    let mut output_path = output_dir.join(&file_name);
    let mut counter = 1;
    while output_path.exists() {
        file_name = format!("{} ({}).{}", stem, counter, ext);
        output_path = output_dir.join(&file_name);
        counter += 1;
    }

    Ok(output_path)
}

/// 精确 ZIP 输出路径的安全门。显式路径不参与命名模板，也不覆盖已有文件。
fn prepare_explicit_zip_output(input: &Path, output: &Path) -> Result<(), String> {
    if is_same_or_under(output, input) {
        return Err(format!(
            "explicit output must not be the input or inside it: input={}, output={}",
            input.display(),
            output.display()
        ));
    }
    if output.exists() {
        return Err(format!(
            "explicit output already exists (refusing to overwrite): {}",
            output.display()
        ));
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "failed to create explicit output directory {}: {}",
                    parent.display(),
                    e
                )
            })?;
        }
    }
    Ok(())
}

/// 文件夹输出的目标目录：命名规则与 [`build_output_path`] **完全相同**，
/// 只是把 `{stem}.zip` 换成目录 `{stem}`（目录名 = zip 名去 `.zip`）。
///
/// **不做冲突加序号**：folder 输出"目标已存在"由调用方显式报错
/// （见 [`prepare_folder_output`]），因为物化目录会**先清空**目标
/// （`native_run` 的 `Output::Dir` 语义），静默删除用户已有目录的风险
/// 远大于多按一次删除/改名。zip 路径的"加 (n)" 规则在这里**不适用**。
pub fn build_folder_output_path(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    build_folder_output_path_with_naming(
        input_zip,
        target_version,
        parent_folder_path,
        output_dir_override,
        None,
    )
}

/// 带显式命名模板的文件夹路径计算；`naming_override` 为空时仍读取用户配置。
pub fn build_folder_output_path_with_naming(
    input_zip: &Path,
    target_version: u32,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
    naming_override: Option<&str>,
) -> Result<PathBuf, String> {
    let (output_dir, stem) = output_target_dir_and_stem(
        input_zip,
        target_version,
        parent_folder_path,
        output_dir_override,
        naming_override,
    )?;
    Ok(output_dir.join(stem))
}

/// 路径比较用的归一化键：绝对化（相对路径按当前目录）→ 去掉 `.`/`..` →
/// 统一分隔符 → 小写（Windows 文件系统大小写不敏感；在 Linux 上小写只会让比较更严）。
fn path_key(path: &Path) -> String {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut parts: Vec<String> = Vec::new();
    for comp in absolute.components() {
        use std::path::Component;
        match comp {
            Component::Prefix(p) => parts.push(p.as_os_str().to_string_lossy().to_lowercase()),
            Component::RootDir => parts.push(String::new()),
            Component::CurDir => {}
            Component::ParentDir => {
                // 绝对路径里 `..` 越不过根；弹出最后一个普通段即可。
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            Component::Normal(s) => parts.push(s.to_string_lossy().to_lowercase()),
        }
    }
    parts.join("/")
}

/// `path` 是否等于 `ancestor` 或位于其下（按 [`path_key`] 归一化后比较）。
fn is_same_or_under(path: &Path, ancestor: &Path) -> bool {
    let p = path_key(path);
    let a = path_key(ancestor);
    p == a || p.starts_with(&format!("{a}/"))
}

/// **folder 输出路径安全门**（写盘前调用）。
///
/// 必须挡住三类会毁数据的输入（契约明确要求）：
/// 1. **输出 == 输入**（同一路径：会把输入当产物目录清空）；
/// 2. **输出在输入内部**（输入是目录时，产物写进输入树，harvest 会把源当产物）；
/// 3. **输入在输出内部**（物化目录会先清空目标 ⇒ 输入包会被删除）。
///
/// 4. 以及 **目标目录已存在**：这里直接报错而不覆盖。理由：
///    `native_run` 的 `Output::Dir` 会先清空目标目录再物化，而任意一个同名目录
///    都可能是用户自己的文件夹；zip 路径的既有策略也是**从不覆盖**（冲突时加 `(n)`），
///    folder 路径沿用"不覆盖"精神，但改为显式报错（加序号会让用户以为产物丢了）。
fn prepare_folder_output(input: &Path, output_dir: &Path) -> Result<(), String> {
    if is_same_or_under(output_dir, input) {
        return Err(format!(
            "文件夹输出路径非法：输出目录 {} 与输入 {} 相同或位于其内部",
            output_dir.display(),
            input.display()
        ));
    }
    if is_same_or_under(input, output_dir) {
        return Err(format!(
            "文件夹输出路径非法：输出目录 {} 包含输入 {}（物化会先清空目标目录，输入包会被删除）",
            output_dir.display(),
            input.display()
        ));
    }
    if output_dir.exists() {
        return Err(format!(
            "输出目录已存在：{}（folder 输出不覆盖已有目录；请先删除/改名，或换一个输出目录）",
            output_dir.display()
        ));
    }
    Ok(())
}

/// **受支持的目标版本标签 + pack_format**（`--versions` 的单一数据源）。
///
/// 直接复用 [`TARGET_LABELS`]（`resolve_target_format` 的同一张表），末尾补
/// Bedrock：它不在 `TARGET_LABELS` 里（走 `bedrock` 特判），但它确实是一个可选的
/// "目标"，`--versions` 必须能列出来，否则脚本无法枚举全部目标。
pub fn supported_target_versions() -> Vec<(&'static str, u32)> {
    let mut versions: Vec<(&'static str, u32)> = TARGET_LABELS.to_vec();
    versions.push(("Bedrock Latest", 1000));
    versions
}

/// CLI `--versions` 的输出文本。
///
/// 格式刻意保持**机器可读**：`#` 开头注释行 + 三列 TAB 分隔
/// （`spec` / `pack_format` / 显示标签）。`spec` 可以直接传给 `--to`。
pub fn render_target_versions() -> String {
    let mut out = String::new();
    out.push_str("# 2-Pyramid supported target versions\n");
    out.push_str("# spec\tpack_format\tlabel\n");
    for (spec, format) in supported_target_versions() {
        out.push_str(&format!(
            "{spec}\t{format}\t{}\n",
            pack_format_label_for_output(format)
        ));
    }
    out
}


///
/// 注意 `input_zip` 这个名字是**历史遗留的误称**——实际传进来的只是一个 `pack.mcmeta` 路径
/// （唯一的调用点传的是 `<rp_root>/pack.mcmeta`）。因此**不能**把它当 zip 交给新驱动，
/// 否则会把一个文本文件当压缩包解析。
///
/// 打成一个临时 zip，交给 `run_native`，再把产物解回原目录——即
/// 「目录 → zip → A-ROM → 目录」这一圈，**只为让测试与生产走同一条引擎**。
pub fn process_extracted_dir_only(
    _input_zip: &Path,
    temp_dir: &Path,
    target_version: u32,
) -> Result<(), String> {
    // 目录规整最先执行：定位/提升 pack.mcmeta（含 pack.mcmeta.txt 防呆）
    let pack_meta_path = normalize_pack_structure(temp_dir)
        .or_else(|| find_pack_mcmeta(temp_dir))
        .unwrap_or_else(|| temp_dir.join("pack.mcmeta"));
    let source_version = read_pack_format(&pack_meta_path).unwrap_or(1);

    // ① 已解压目录 → 临时 zip（`run_native` 的输入形态是 zip）
    let staged = tempfile::Builder::new()
        .prefix("2pyr_stage_")
        .tempdir()
        .map_err(|e| format!("create staging dir failed: {e}"))?;
    let staged_zip = staged.path().join("staged.zip");
    crate::pack::io::repack_resource_pack(
        &temp_dir.to_string_lossy(),
        &staged_zip.to_string_lossy(),
    )?;

    // ② 跑 A-ROM 原生管线（与生产入口同一条路径）
    let scratch = tempfile::Builder::new()
        .prefix("2pyr_pipeline_")
        .tempdir()
        .map_err(|e| format!("create pipeline scratch failed: {e}"))?;
    let out_dir = staged.path().join("out");
    let mut mopts = crate::native_run::MixedRunOptions::default();
    mopts.source_version = source_version;
    mopts.target_version = target_version;
    mopts.run_gui_surgeon = true;
    mopts.native = crate::native_run::NativeSwitches::all();
    crate::native_run::run_native(
        &staged_zip,
        scratch.path(),
        &crate::native_run::Output::Dir(out_dir.clone()),
        &mopts,
        |tx| {
            if tx.exists("pack.mcmeta") {
                let cur = tx.text("pack.mcmeta").map_err(|e| e.to_string())?;
                let next = rewrite_pack_mcmeta_text(&cur, target_version)?;
                tx.put("pack.mcmeta", next.into_bytes())
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        },
    )
    .map_err(|e| format!("conversion pipeline failed: {}", e))?;

    // ③ 产物解回原目录（保持本函数"就地改写 temp_dir"的契约不变）
    crate::pack::io::repack_resource_pack(
        &out_dir.to_string_lossy(),
        &staged_zip.to_string_lossy(),
    )?;
    for entry in fs::read_dir(temp_dir).map_err(|e| e.to_string())? {
        let p = entry.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            let _ = fs::remove_dir_all(&p);
        } else {
            let _ = fs::remove_file(&p);
        }
    }
    crate::pack::io::extract_resource_pack(
        &staged_zip.to_string_lossy(),
        &temp_dir.to_string_lossy(),
    )?;

    // 与改动前逐字一致：最后把 pack_format 再写一次（幂等）
    write_pack_format(&pack_meta_path, target_version)?;

    Ok(())
}

pub fn convert_resource_pack(file_path: &str, target_version: u32) -> Result<String, String> {
    // 单包兼容入口不暴露 shaders 删除与物品定义 / CIT / 内容生成 / 元数据 / folder 输出开关，
    // 一律走**默认值**：`delete_shaders = false`、`convert_item_definitions = true`、
    // `convert_cit = false`（A1 止血之后的新默认）、`delete_cit = false`、
    // `generate_content = true`、`write_gen_metadata = true`（与 GUI 一致）、
    // `folder_output = false`（输出 zip）。
    process_zip(
        file_path,
        target_version,
        None,
        1.0,
        None,
        None,
        false,
        true,
        false,
        true,
        false,
        false,
        true,
        true,
        false,
    )
}

/// 仅执行 Bedrock 结构转换边任务（j2b: 84→1000 / b2j: 1000→84）。
/// 任务注册与逻辑均在 bedrock_convert；此处只驱动 Scheduler。
fn run_bedrock_edge_task(
    work_dir: &Path,
    source_version: u32,
    target_version: u32,
    pack_name: &str,
) -> Result<(), String> {
    use crate::arom::engine::scheduler::Scheduler;

    let mut scheduler = Scheduler::new();
    // `execute_version_conversion` 也不再需要 context / texture_pool。
    crate::bedrock_convert::register_tasks(&mut scheduler, work_dir, pack_name);

    scheduler
        .execute_version_conversion(source_version, target_version, pack_name)
        .map_err(|e| format!("bedrock edge task failed: {}", e))?;
    Ok(())
}

/// 转换耗时（秒）。`pure` = 纯转换（引擎），`total` = 含 IO 的总时间。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionTiming {
    pub pure_s: f32,
    pub total_s: f32,
    /// IO：解压、重新打包与临时目录清理
    pub extract_s: f32,
    pub pack_s: f32,
    /// 临时目录清理（删除解压出来的整棵树；几千个小文件时不可忽略）
    pub cleanup_s: f32,
    /// 引擎内部分段：预检（基岩探测/结构规整/结构分析）、转换管线、收尾（mcmeta/edge）
    pub preflight_s: f32,
    pub pipeline_s: f32,
    pub post_s: f32,
    /// 逐任务画像（按耗时降序；并行任务含线程争用）。随返回值一起给出，
    /// 便于 CLI/报告使用（全局画像表在日志输出时已被取走）。
    pub task_profile: Vec<crate::arom::engine::scheduler::TaskTiming>,
    /// 真实包上任务仅占流水线的约 13%，这个分解才是"优化了多少"的依据。
    pub phases: crate::native_run::PipelinePhases,
}

fn check_cancel(cancel: Option<&CancelToken>) -> Result<(), String> {
    if cancel.is_some_and(|token| token.is_cancelled()) {
        Err("cancelled".to_string())
    } else {
        Ok(())
    }
}

/// 完整管线的选项（Phase 2 起的核心内部入口）。
///
/// 旧 [`process_zip_timed`] 仍保留位置参数签名；它只是构造这个结构后转发。
#[derive(Debug, Clone)]
pub struct ProcessOptions {
    pub target_format: u32,
    pub parent_folder_path: Option<String>,
    pub output_dir_override: Option<String>,
    /// 显式输出命名模板；None 时沿用用户配置。
    pub output_naming: Option<String>,
    pub fix_alpha_layers: bool,
    pub adapt_shaders: bool,
    pub run_gui_surgeon: bool,
    pub delete_shaders: bool,
    pub convert_item_definitions: bool,
    pub convert_cit: bool,
    pub delete_cit: bool,
    pub generate_content: bool,
    pub write_gen_metadata: bool,
    pub folder_output: bool,
    /// 精确 ZIP 输出路径；设置后忽略命名模板与 output_dir_override。
    pub explicit_zip_output: Option<PathBuf>,
    pub progress: Option<ProgressCallback>,
    pub cancel: Option<CancelToken>,
}

impl Default for ProcessOptions {
    fn default() -> Self {
        Self {
            target_format: 104,
            parent_folder_path: None,
            output_dir_override: None,
            output_naming: None,
            fix_alpha_layers: false,
            adapt_shaders: true,
            run_gui_surgeon: true,
            delete_shaders: false,
            convert_item_definitions: true,
            convert_cit: false,
            delete_cit: false,
            generate_content: true,
            write_gen_metadata: true,
            folder_output: false,
            explicit_zip_output: None,
            progress: None,
            cancel: None,
        }
    }
}

/// 兼容入口：只关心输出路径的调用方（单文件转换、单测）用这个。
///
/// `delete_shaders` 见 [`process_zip_timed`] 的说明：**默认必须传 false**，
/// 它是用户在转换页显式打开的"删掉 shaders"选项，不是默认行为。
/// 末尾参数是物品定义 / CIT 的开关、2pyr-gen 元数据开关与**folder 输出开关**，
/// 见 [`process_zip_timed`] 的说明。
#[allow(clippy::too_many_arguments)]
pub fn process_zip(
    original_file_path: &str,
    pack_format2: u32,
    _progress_callback: Option<fn(f64, &str)>,
    _file_weight: f64,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
    fix_alpha_layers: bool,
    adapt_shaders: bool,
    delete_shaders: bool,
    convert_item_definitions: bool,
    convert_cit: bool,
    delete_cit: bool,
    generate_content: bool,
    write_gen_metadata: bool,
    folder_output: bool,
) -> Result<String, String> {
    process_zip_timed(
        original_file_path,
        pack_format2,
        _progress_callback,
        _file_weight,
        parent_folder_path,
        output_dir_override,
        fix_alpha_layers,
        adapt_shaders,
        // 兼容入口保持「完整转换」语义（GUI 手术开）
        true,
        delete_shaders,
        convert_item_definitions,
        convert_cit,
        delete_cit,
        generate_content,
        write_gen_metadata,
        folder_output,
    )
    .map(|(path, _timing)| path)
}

/// 完整转换：返回 `(输出路径, 耗时)`。日志里同时记录「纯转换时间」与
/// 「总时间（含 IO）」两个口径。
///
/// 护甲槽等切图），因此默认开；关它是"用产物完整性换时间"的显式选择。
///
/// **`delete_shaders`**：用户开关（默认 false）。为 true 时，`run_native` 会在**全部任务
/// 之后**的清理点把 `assets/minecraft/shaders` 与顶层 `shaders/` 整棵删掉（删除时机与理由
/// 写在 `native_run` 里那段注释）。这里只做透传——删除**不**在本函数里发生，因为本函数
/// 之后还有 Bedrock 边任务会读那棵树，删早了 `j2b` 就搬不出任何着色器。
///
/// **物品定义 / CIT 三项**（`convert_item_definitions` / `convert_cit` / `delete_cit`）：
/// 全部透传给 [`crate::native_run::MixedRunOptions`]，生效点在 `run_native`：
#[allow(clippy::too_many_arguments)]
pub fn process_zip_timed(
    original_file_path: &str,
    pack_format2: u32,
    _progress_callback: Option<fn(f64, &str)>,
    _file_weight: f64,
    parent_folder_path: Option<&str>,
    output_dir_override: Option<&str>,
    fix_alpha_layers: bool,
    adapt_shaders: bool,
    run_gui_surgeon: bool,
    delete_shaders: bool,
    convert_item_definitions: bool,
    convert_cit: bool,
    delete_cit: bool,
    generate_content: bool,
    write_gen_metadata: bool,
    folder_output: bool,
) -> Result<(String, ConversionTiming), String> {
    let options = ProcessOptions {
        target_format: pack_format2,
        parent_folder_path: parent_folder_path.map(ToOwned::to_owned),
        output_dir_override: output_dir_override.map(ToOwned::to_owned),
        output_naming: None,
        fix_alpha_layers,
        adapt_shaders,
        run_gui_surgeon,
        delete_shaders,
        convert_item_definitions,
        convert_cit,
        delete_cit,
        generate_content,
        write_gen_metadata,
        folder_output,
        explicit_zip_output: None,
        progress: None,
        cancel: None,
    };
    process_zip_timed_with(original_file_path, &options)
}

pub fn process_zip_timed_with(
    original_file_path: &str,
    options: &ProcessOptions,
) -> Result<(String, ConversionTiming), String> {
    let pack_format2 = options.target_format;
    let parent_folder_path = options.parent_folder_path.as_deref();
    let output_dir_override = options.output_dir_override.as_deref();
    let fix_alpha_layers = options.fix_alpha_layers;
    let adapt_shaders = options.adapt_shaders;
    let run_gui_surgeon = options.run_gui_surgeon;
    let delete_shaders = options.delete_shaders;
    let convert_item_definitions = options.convert_item_definitions;
    let convert_cit = options.convert_cit;
    let delete_cit = options.delete_cit;
    let generate_content = options.generate_content;
    let write_gen_metadata = options.write_gen_metadata;
    let folder_output = options.folder_output;
    let progress = options.progress.as_ref();
    let cancel = options.cancel.as_ref();
    let explicit_zip_output = options.explicit_zip_output.as_deref();
    let input_zip = Path::new(original_file_path);
    if !input_zip.exists() {
        return Err(format!("input file not found: {}", input_zip.display()));
    }
    check_cancel(cancel)?;

    let emit_phase = |name: &'static str, index: u32, total: u32| {
        if let Some(progress) = progress {
            progress.emit(ProgressEvent::Phase { name, index, total });
        }
    };

    // 目标为 Bedrock（1000）或输入为 Bedrock 包时的编排。
    // 结构转换逻辑在 bedrock_convert/*；此处只调度 Scheduler 边任务。
    let is_bedrock_target = pack_format2 == 1000;
    // **folder 输出只对 Java 目标存在**：Bedrock 产物是单文件 `.mcpack`。
    // 这里必须**显式报错**而不是静默退回 zip——脚本/前端是按产物形态分配后续动作的。
    if folder_output && is_bedrock_target {
        return Err(
            "Bedrock 目标不支持文件夹输出（.mcpack 是单文件产物；请去掉 --folder / outputFormat=folder）"
                .to_string(),
        );
    }
    if folder_output && explicit_zip_output.is_some() {
        return Err(
            "explicit ZIP output cannot be combined with folder output; choose one output mode"
                .to_string(),
        );
    }
    // Bedrock 中间态统一到最新 Java 26.4-26.4.1（pack_format 104），再经边 (104→1000) 重组
    let java_target = if is_bedrock_target { 104 } else { pack_format2 };

    // ── 计时：总时间（含 IO） / 纯转换时间（引擎） / IO 分解 ──────────
    // total = extract(IO) + engine(纯转换) + repack(IO)
    let total_start = std::time::Instant::now();

    let temp_dir = tempfile::Builder::new()
        .prefix(crate::pack::io::WORK_DIR_PREFIX)
        .tempdir()
        .map_err(|e| format!("failed to create temp dir: {}", e))?;
    let temp_dir_path = temp_dir.path().to_string_lossy().to_string();

    // 启动时顺手清理陈旧残留（异常退出/后台删除未完成的 .2pyr-work-*）；
    // 只删超过 2 小时的目录，避免误伤正在并发的其他转换。
    let swept = crate::pack::io::sweep_stale_work_dirs(
        &std::env::temp_dir(),
        std::time::Duration::from_secs(2 * 60 * 60),
    );
    if swept > 0 {
        log_info!("swept {} stale work dir(s) from previous runs", swept);
    }

    emit_phase("extract", 1, 6);
    let extract_start = std::time::Instant::now();
    extract_resource_pack_with_cancel(original_file_path, &temp_dir_path, cancel)?;
    let extract_elapsed = extract_start.elapsed();
    check_cancel(cancel)?;

    // 纯转换区段：b2j 预转换（若有）、结构分析、引擎管线、mcmeta 改写、j2b
    emit_phase("preflight", 2, 6);
    let engine_start = std::time::Instant::now();

    let mut source_version: u32;
    //
    // 没有 `pack.mcmeta`/`assets/`。原因：`run_native(…, Output::Dir(temp_dir))` 会**先清空
    // `temp_dir`**，再从**它自己的输入**（`input_zip`，即原始 Bedrock 包）物化——
    // 于是 b2j 辛苦产出的 Java 树被整棵丢掉，`source_version` 也随之读成 1。
    //
    // 修法：b2j 之后把转换好的树**打成临时 zip**，让管线以它为输入（`Input::Dir` 那套
    // 在 `process_extracted_dir_only` 里已是成熟用法）。这样 `Output::Dir` 清空 `temp_dir`
    // 后物化出来的是**转换后的**树，语义才自洽。
    let staged_input: Option<tempfile::TempDir>;
    if crate::bedrock_convert::is_bedrock_resource_pack(temp_dir.path()) {
        log_info!("detected Bedrock resource pack source; running b2j first");
        // b2j 产出 Java 26.4-26.4.1（104）树
        run_bedrock_edge_task(temp_dir.path(), 1000, 104, "Converted Pack")?;
        source_version = 104;
        let pack_meta_path = temp_dir.path().join("pack.mcmeta");
        if pack_meta_path.exists() {
            if let Ok(v) = read_pack_format(&pack_meta_path) {
                source_version = v;
            }
        }
        // 把已转换的树落成 zip，供管线当作输入
        let staging = tempfile::Builder::new()
            .prefix("2pyr_b2j_")
            .tempdir()
            .map_err(|e| format!("create b2j staging dir failed: {e}"))?;
        let converted_zip = staging.path().join("converted.zip");
        repack_resource_pack_with_cancel(&temp_dir_path, &converted_zip.to_string_lossy(), cancel)?;
        staged_input = Some(staging);
    } else {
        let pack_meta_path = normalize_pack_structure(temp_dir.path())
            .or_else(|| find_pack_mcmeta(temp_dir.path()))
            .unwrap_or_else(|| temp_dir.path().join("pack.mcmeta"));
        if !pack_meta_path.exists() {
            log_warn!("pack.mcmeta not found, creating a new one at {}", pack_meta_path.display());
        }
        source_version = read_pack_format(&pack_meta_path).unwrap_or(1);
        staged_input = None;
    }
    // 管线要读的输入：
    // * Bedrock 源：b2j 已经把树转好，走那份 zip；
    // * 其余：走**原始输入 zip**。
    //
    //
    //     走 zip（原样）      纯 0.44-0.45s  墙钟 4.08-4.67s
    //     走目录（DirSource） 纯 0.63-0.64s  墙钟 4.25-4.89s
    //
    // 三次全部更慢，且 `open`+`materialize` 的涨幅超过省下的 `pack`。原因：`DirSource::open`
    // 要 `walkdir` 扫全树建索引（`open` 0.03s → 0.08s），而 zip 的中央目录是一次顺序读；
    // 并且预检刚写下的文件此时多在系统缓存里，直接读树反而每次都要经文件系统。
    // `DirSource` 本身保留（已实现并有单测覆盖），只是这条路径上无收益。
    let converted_zip_path: Option<PathBuf> = staged_input
        .as_ref()
        .map(|dir| dir.path().join("converted.zip"));
    let pipeline_input: &Path = match &converted_zip_path {
        Some(p) => p.as_path(),
        None => input_zip,
    };
    log_info!("detected pack_format: {}", source_version);

    // 结构分析（只读、只记录，不改变本次转换行为）：
    // 多版本包（overlays / supported_formats / 版本折叠目录 / 一包多根）目前
    // 只转换基础层，覆盖层原样保留——先把真实结构打进日志，便于据此定语义。
    match crate::pack::analysis::analyze_dir(temp_dir.path()) {
        Ok(report) => {
            log_info!("pack structure: {}", report.summary());
            for layer in &report.layers {
                if layer.directory.is_empty() {
                    continue;
                }
                log_info!(
                    "  layer {} formats={:?} files={} overrides={}",
                    layer.directory,
                    layer.formats,
                    layer.file_count,
                    layer.override_count
                );
            }
            for dir in &report.folding_dirs {
                log_info!("  folding dir {} files={}", dir.directory, dir.file_count);
            }
            for w in &report.warnings {
                log_warn!("  pack analysis: {}", w);
            }
        }
        Err(e) => log_warn!("pack analysis failed: {}", e),
    }

    if is_bedrock_target {
        log_info!("bedrock target: convert to Java 26.4-26.4.1 (format 104) first, then j2b");
    }

    // 预检阶段结束：基岩探测 / 结构规整 / 结构分析 / 源格式读取
    let preflight_elapsed = engine_start.elapsed();
    check_cancel(cancel)?;

    // Bedrock 目标时 Java 中间态跳过 GuiSurgeon，避免 sprite 手术干扰 j2b
    //
    //
    // 原先是 `invoke_conversion::invoke_conversion_ex(input_zip, temp_dir, …)`——即
    // 现在直接调用 `native_run::run_native`：**不再经过旧调度器**，46 个任务全部原生执行，
    //
    // **为什么输出到目录而不是 zip**：本函数在管线之后**还要继续改这棵树**
    // （写 `pack.mcmeta` 的 `pack_format`、可选的 Bedrock 边任务），最后才重打包。
    // `Output::Dir` 把 A-ROM 的最终视图直接物化回 `temp_dir`，**省掉一次 zip 往返**；
    // 它内部会先清空目标（原 `temp_dir` 里是解压出的源树，不清空会留下陈旧条目）。
    //
    // **为什么另开一个 workdir**：`run_native` 要求 workdir 为空（它自己会从输入 zip 落盘），
    let _pipeline_scratch = tempfile::Builder::new()
        .prefix("2pyr_pipeline_")
        .tempdir()
        .map_err(|e| format!("create pipeline scratch dir failed: {}", e))?;
    let mut pipeline_phases = crate::native_run::PipelinePhases::default();
    emit_phase("pipeline", 3, 6);
    let pipeline_start = std::time::Instant::now();

    //
    // 原流程对**所有**目标都让管线把最终视图物化到 `temp_dir`，随后无条件
    // `output`（物化目录）**2.30s** + `pack`（重打包）**0.41s**——整包被写了两遍。
    //
    // 那趟物化**只为 Bedrock 目标而存在**：只有它需要在管线之后、以**目录**形态
    // 继续跑 `run_bedrock_edge_task(temp_dir, 104, 1000, …)`。Java 目标在管线之后
    // 只剩下两次幂等动作（`pack.mcmeta` 的复核与重打包），`pack.mcmeta` 本就由
    // 管线内的 `tail` 写好，因此物化那棵树没有任何读者。
    //
    // 条目数 4138 = 4138、字节数 19874509 = 19874509、**排序后内容逐条相同**
    // （路径/大小/CRC 全等）。唯一差别是 zip 内条目顺序——而重打包那条路走
    // `walkdir` 的枚举顺序，本来就不确定；`write_zip` 的顺序由 `OrderPolicy` 决定，
    let java_output: Option<PathBuf> = if is_bedrock_target {
        None
    } else if folder_output {
        let dir = build_folder_output_path_with_naming(
            input_zip,
            pack_format2,
            parent_folder_path,
            output_dir_override,
            options.output_naming.as_deref(),
        )?;
        // 安全门：输出==输入 / 输出在输入内 / 输入在输出内 / 目标已存在 → 报错。
        // 必须在 `run_native(Output::Dir)` 之前——它会先清空目标目录。
        prepare_folder_output(input_zip, &dir)?;
        log_info!("folder output: materialize to {}", dir.display());
        Some(dir)
    } else if let Some(path) = explicit_zip_output {
        prepare_explicit_zip_output(input_zip, path)?;
        Some(path.to_path_buf())
    } else {
        Some(build_output_path_with_naming(
            input_zip,
            pack_format2,
            parent_folder_path,
            output_dir_override,
            options.output_naming.as_deref(),
        )?)
    };
    {
        let mut mopts = crate::native_run::MixedRunOptions::default();
        mopts.source_version = source_version;
        mopts.target_version = java_target;
        mopts.run_gui_surgeon = run_gui_surgeon && !is_bedrock_target;
        mopts.fix_alpha_layers = fix_alpha_layers;
        mopts.adapt_shaders = adapt_shaders;
        // 用户开关：删掉 shaders 两棵树（时机与理由见 `native_run` 的清理点注释）。
        // 默认 false —— 关着的时候驱动里那一段一条语句都不执行。
        mopts.delete_shaders = delete_shaders;
        // 物品定义 / CIT 三项：默认值由上层（Tauri 命令 / CLI）归一化后传入。
        // 这里不再二次猜测——三个 bool 一路透传，产物差异只由调用方决定。
        mopts.convert_item_definitions = convert_item_definitions;
        mopts.convert_cit = convert_cit;
        mopts.delete_cit = delete_cit;
        mopts.generate_content = generate_content;
        // **2pyr-gen：构造在转换开始时，落盘在 `run_native` 的 tail。**
        //
        // 时间戳语义是"这次转换何时发起"（与产物落盘最多差一条管线的时长）。
        // 只对 Java 目标构造；`None` 时驱动里那一行**一条语句都不执行**，
        // 因此 overlay / foray / 单测等其它 `run_native` 调用方的产物完全不变。
        mopts.gen_metadata = if should_write_gen_metadata(pack_format2, write_gen_metadata) {
            // 标签用与日志/报告同一个映射；未知格式会得到 "Unknown"——那是占位符
            // 不是版本，按契约省略该字段，绝不写 "unknown" 之类的假值。
            let label = pack_format_label_for_output(pack_format2);
            let target_label = (label != "Unknown").then(|| label.to_string());
            Some(crate::gen_metadata::build(
                source_version,
                pack_format2,
                target_label.as_deref(),
                crate::gen_metadata::GenOptions {
                    fix_alpha_layers,
                    adapt_shaders,
                    delete_shaders,
                    convert_item_definitions,
                    convert_cit,
                    delete_cit,
                    generate_content,
                },
            ))
        } else {
            None
        };
        match (&mopts.gen_metadata, write_gen_metadata) {
            (Some(meta), _) => log_info!(
                "2pyr-gen: 将在产物根写入 2pyr-gen.json（source={} target={}，构建 {}）",
                meta.source_pack_format,
                meta.target_pack_format,
                meta.generator_build
            ),
            (None, true) => log_info!("2pyr-gen: Bedrock 目标不写元数据文件"),
            (None, false) => log_info!("2pyr-gen: 用户已关闭，不写元数据文件"),
        }
        mopts.native = crate::native_run::NativeSwitches::all();
        mopts.progress = options.progress.clone();
        mopts.cancel = options.cancel.clone();
        // `tail`：把 `pack.mcmeta` 的 `pack_format` 改写到目标版本。
        let java_target_for_tail = java_target;
        let output_sink = match &java_output {
            // Java + folder：最终视图直接物化到用户目录（无 zip 往返）。
            Some(p) if folder_output => crate::native_run::Output::Dir(p.clone()),
            Some(p) => crate::native_run::Output::Zip(p.clone()),
            // Bedrock 目标：物化回 temp_dir，管线之后还要跑 j2b 边任务。
            None => crate::native_run::Output::Dir(temp_dir.path().to_path_buf()),
        };
        let report = crate::native_run::run_native(
            pipeline_input,
            _pipeline_scratch.path(),
            &output_sink,
            &mopts,
            |tx| {
                if tx.exists("pack.mcmeta") {
                    let cur = tx.text("pack.mcmeta").map_err(|e| e.to_string())?;
                    let next = rewrite_pack_mcmeta_text(&cur, java_target_for_tail)?;
                    tx.put("pack.mcmeta", next.into_bytes())
                        .map_err(|e| e.to_string())?;
                }
                Ok(())
            },
        )
        .map_err(|e| format!("conversion pipeline failed: {}", e))?;
        pipeline_phases = report.phases;
    }
    let pipeline_elapsed = pipeline_start.elapsed();
    check_cancel(cancel)?;

    // 收尾阶段：mcmeta 改写 + 可选 j2b
    //
    // 使行为与改动前**逐字相同**——若 `pack.mcmeta` 存在而版本不符，这里会再写一次。
    //
    // （zip 模式直接写 zip，folder 模式直接物化到用户目录），因此 `temp_dir` 里是
    // **源树**，不该也不能在这里改写它的 `pack.mcmeta`——改的会是输入而不是产物。
    // 产物的 `pack.mcmeta` 已由管线内的 `tail` 写为目标版本。
    emit_phase("post", 4, 6);
    let post_start = std::time::Instant::now();
    if is_bedrock_target {
        let pack_meta_path = temp_dir.path().join("pack.mcmeta");
        if pack_meta_path.exists() {
            write_pack_format(&pack_meta_path, java_target)?;
        }
        let base_name = input_zip
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("resource_pack");
        let pack_name = strip_version_prefix(base_name);
        // 26.4-26.4.1 → Bedrock
        run_bedrock_edge_task(temp_dir.path(), 104, 1000, &pack_name)?;
    }
    let post_elapsed = post_start.elapsed();
    check_cancel(cancel)?;

    // 纯转换区段结束（预检 + 引擎管线 + 收尾）
    let engine_elapsed = engine_start.elapsed();

    emit_phase("pack", 5, 6);
    let pack_start = std::time::Instant::now();
    // Bedrock 目标仍走"目录 → 边任务 → 重打包"。
    let output_path = match &java_output {
        Some(p) => p.clone(),
        None => {
            let p = if let Some(path) = explicit_zip_output {
                prepare_explicit_zip_output(input_zip, path)?;
                path.to_path_buf()
            } else {
                build_output_path_with_naming(
                    input_zip,
                    pack_format2,
                    parent_folder_path,
                    output_dir_override,
                    options.output_naming.as_deref(),
                )?
            };
            repack_resource_pack_with_cancel(&temp_dir_path, &p.to_string_lossy(), cancel)?;
            p
        }
    };
    let pack_elapsed = pack_start.elapsed();

    if !output_path.exists() {
        return Err(format!("output not found after conversion: {}", output_path.display()));
    }

    let total_elapsed = total_start.elapsed();

    // 临时目录清理：默认交给后台（GUI 用后台线程；CLI/脚本用脱离进程的
    // `rmdir`，进程立即退出、删除继续在系统里完成），删除 4000+ 文件在
    // Windows 上要 1.5–2.5s，全部是杀软逐个扫描的开销，不该占用等待时间；
    // `2PYR_SYNC_CLEANUP=1` 可强制同步删除以便基准测试。
    emit_phase("cleanup", 6, 6);
    let cleanup_start = std::time::Instant::now();
    let work_path = temp_dir.into_path();
    let cleanup_done_inline = crate::pack::io::dispatch_cleanup(&work_path);
    let cleanup_elapsed = if cleanup_done_inline {
        cleanup_start.elapsed()
    } else {
        std::time::Duration::ZERO
    };
    let cleanup_async = !cleanup_done_inline;
    let total_elapsed = total_elapsed + cleanup_elapsed;

    // 逐任务画像：取走本次转换的任务耗时，输出 top-N（并行任务含线程争用，
    // 属"墙钟占用"而非纯 CPU 时间）。取走的列表随 timing 一起返回，供 CLI 报告。
    let task_timings = crate::arom::engine::scheduler::take_task_timings();
    if !task_timings.is_empty() {
        let task_sum: f32 = task_timings.iter().map(|t| t.seconds).sum();
        log_info!(
            "task profile: {} tasks, sum={:.2}s (parallel wall time, incl. contention)",
            task_timings.len(),
            task_sum
        );
        for t in task_timings.iter().take(8) {
            log_info!(
                "  task {:<28} {:>7.2}s  [{}]{}{}",
                t.task,
                t.seconds,
                t.tier,
                if t.parallel { " parallel" } else { "" },
                if t.seconds >= 1.0 { "  ← 大头" } else { "" }
            );
        }
    }

    let timing = ConversionTiming {
        pure_s: engine_elapsed.as_secs_f32(),
        total_s: total_elapsed.as_secs_f32(),
        extract_s: extract_elapsed.as_secs_f32(),
        pack_s: pack_elapsed.as_secs_f32(),
        cleanup_s: cleanup_elapsed.as_secs_f32(),
        preflight_s: preflight_elapsed.as_secs_f32(),
        pipeline_s: pipeline_elapsed.as_secs_f32(),
        post_s: post_elapsed.as_secs_f32(),
        task_profile: task_timings,
        phases: pipeline_phases,
    };
    // 一行同时给出两个口径：pure = 纯转换（引擎），total = 含 IO 的总时间。
    // 括号里是 IO 分解与引擎分段，便于判断瓶颈在引擎哪一段还是磁盘。
    log_info!(
        "conversion timing: pure={:.2}s total={:.2}s (extract={:.2}s, pack={:.2}s, cleanup={}, io={:.2}s)",
        timing.pure_s,
        timing.total_s,
        timing.extract_s,
        timing.pack_s,
        if cleanup_async {
            "async".to_string()
        } else {
            format!("{:.2}s", timing.cleanup_s)
        },
        timing.extract_s + timing.pack_s + timing.cleanup_s
    );
    log_info!(
        "engine breakdown: preflight={:.2}s pipeline={:.2}s post={:.2}s | tasks: {} runs, sum={:.2}s, scheduler+worker overhead={:.2}s",
        timing.preflight_s,
        timing.pipeline_s,
        timing.post_s,
        timing.task_profile.len(),
        timing.task_profile.iter().map(|t| t.seconds).sum::<f32>(),
        (timing.pipeline_s - timing.task_profile.iter().map(|t| t.seconds).sum::<f32>()).max(0.0)
    );
    // 曾把整条流水线的 18.86s 都吞掉（因为那时任务画像恒为空），是个没有解释力的读数。
    // 这一行把流水线内部的真实构成摆出来：任务只占其中一小部分，大头在容器读写与
    // workdir 往返上——优化的着力点应当据此选择，而不是猜。
    log_info!(
        "pipeline phases: open={:.2}s materialize={:.2}s tasks={:.2}s direct={:.2}s harvest={:.2}s tail={:.2}s output={:.2}s other={:.2}s",
        timing.phases.open_s,
        timing.phases.materialize_s,
        timing.phases.tasks_s,
        timing.phases.direct_s,
        timing.phases.harvest_s,
        timing.phases.tail_s,
        timing.phases.output_s,
        timing.phases.other_s
    );

    Ok((output_path.to_string_lossy().to_string(), timing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    /// 耗时口径回归：`process_zip_timed` 必须同时给出「纯转换」与「总时间」
    /// 两个数，且 total ≥ pure（total 额外含解压与打包 IO）。
    #[test]
    fn resolve_target_format_accepts_common_forms() {
        // 数字
        assert_eq!(resolve_target_format("34").unwrap(), 34);
        assert_eq!(resolve_target_format("1000").unwrap(), 1000);
        // 完整标签（前端同款）
        assert_eq!(resolve_target_format("1.21-1.21.1").unwrap(), 34);
        assert_eq!(resolve_target_format("Java 1.20-1.20.1").unwrap(), 15);
        // 短版本前缀
        assert_eq!(resolve_target_format("1.21").unwrap(), 34);
        assert_eq!(resolve_target_format("1.20").unwrap(), 15);
        assert_eq!(resolve_target_format("26.1").unwrap(), 84);
        assert_eq!(resolve_target_format("26.3").unwrap(), 97);
        // 26.4 / 26.4.1 共用资源格式 104（合并标签 + 两个短版本都可解析）
        assert_eq!(resolve_target_format("26.4").unwrap(), 104);
        assert_eq!(resolve_target_format("26.4.1").unwrap(), 104);
        assert_eq!(resolve_target_format("26.4-26.4.1").unwrap(), 104);
        // 基岩
        assert_eq!(resolve_target_format("bedrock").unwrap(), 1000);
        assert_eq!(resolve_target_format("Bedrock Latest").unwrap(), 1000);
        // 空白/大小写
        assert_eq!(resolve_target_format("  1.21.4 ").unwrap(), 46);
        // 错误
        assert!(resolve_target_format("").is_err());
        assert!(resolve_target_format("9.99").is_err());
    }

    /// 造一个最小但合法（含可解码 PNG）的源包 zip，源格式 15。
    ///
    /// 共用给两条端到端用例：耗时口径（`timing_reports_pure_and_total`）与
    /// 2pyr-gen 元数据（`gen_metadata_file_is_written_only_when_enabled`）。
    ///
    /// 注意 PNG 必须是**可解码**的：管线里的贴图任务会真的解它，坏 PNG 会让
    /// "转换成功"这个前提不成立（而不是安静跳过）。
    fn tiny_pack_zip(dir: &Path) -> PathBuf {
        use std::io::Write;

        let zip_path = dir.join("tiny.zip");
        let png = {
            let img = image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 40, 40, 255]));
            let mut buf = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(img)
                .write_to(&mut buf, image::ImageFormat::Png)
                .expect("encode png");
            buf.into_inner()
        };
        let file = std::fs::File::create(&zip_path).expect("create zip");
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::FileOptions::default();
        zip.start_file("pack.mcmeta", opts).expect("start");
        zip.write_all(br#"{"pack":{"pack_format":15,"description":"tiny"}}"#)
            .expect("write");
        zip.start_file("pack.png", opts).expect("start");
        zip.write_all(&png).expect("write");
        zip.start_file("assets/minecraft/textures/item/apple.png", opts)
            .expect("start");
        zip.write_all(&png).expect("write");
        zip.start_file("assets/minecraft/textures/block/stone.png", opts)
            .expect("start");
        zip.write_all(&png).expect("write");
        zip.finish().expect("finish");
        zip_path
    }

    /// 递归列出目录下所有**文件**的相对路径（`/` 分隔、排序；目录条目不算）。
    fn list_dir_files(root: &Path) -> Vec<String> {
        fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
            for entry in fs::read_dir(dir).expect("read_dir") {
                let entry = entry.expect("dir entry");
                let path = entry.path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else {
                    let rel = path
                        .strip_prefix(root)
                        .expect("strip prefix")
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(rel);
                }
            }
        }
        let mut files = Vec::new();
        walk(root, root, &mut files);
        files.sort();
        files
    }

    /// 读 zip 里的全部**文件**条目 `(路径, 内容)`，按路径排序（目录条目跳过）。
    fn zip_file_entries(path: &Path) -> Vec<(String, Vec<u8>)> {
        use std::io::Read as _;
        let f = fs::File::open(path).expect("open zip");
        let mut ar = zip::ZipArchive::new(f).expect("read zip");
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for i in 0..ar.len() {
            let mut e = ar.by_index(i).expect("entry");
            if e.is_dir() {
                continue;
            }
            let name = e.name().to_string();
            let mut bytes = Vec::new();
            e.read_to_end(&mut bytes).expect("read entry");
            files.push((name, bytes));
        }
        files.sort_by(|a, b| a.0.cmp(&b.0));
        files
    }

    #[test]
    fn timing_reports_pure_and_total() {
        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());

        let out_dir = dir.path().join("out");
        fs::create_dir_all(&out_dir).expect("mkdir out");

        let (_path, timing) = process_zip_timed(
            zip_path.to_str().expect("path"),
            34,
            None,
            1.0,
            None,
            Some(out_dir.to_str().expect("out path")),
            false,
            true,
            true,   // §9.138：测试保持「完整转换」语义（GUI 手术开）
            false,  // delete_shaders：本用例只关心耗时口径，保持默认关
            true,   // convert_item_definitions：默认开
            false,  // convert_cit：A1 之后默认关（夹具没有 CIT 文件，取值不影响断言）
            false,  // delete_cit：默认关
            true,   // generate_content：默认开
            true,   // write_gen_metadata：默认开（产物多一个 2pyr-gen.json，本用例不数条目）
            false,  // folder_output：本用例验证 zip 输出
        )
        .expect("conversion should succeed");

        assert!(timing.total_s > 0.0, "total time must be measured");
        assert!(timing.pure_s > 0.0, "pure time must be measured");
        assert!(
            timing.total_s >= timing.pure_s,
            "total ({}) must be >= pure ({})",
            timing.total_s,
            timing.pure_s
        );
        assert!(
            timing.extract_s >= 0.0 && timing.pack_s >= 0.0,
            "IO breakdown must be non-negative"
        );

        // 这里直接检查**输出 zip 的内容**。原先本用例只断言耗时，**改道后产物若有问题它抓不到**；
        // 补上结构断言才能让这条"唯一覆盖生产入口的用例"真正起到把关作用。
        let out_zip = Path::new(&_path);
        assert!(out_zip.is_file(), "输出 zip 不存在：{}", out_zip.display());
        {
            use std::io::Read as _;
            let f = fs::File::open(out_zip).expect("open out zip");
            let mut ar = zip::ZipArchive::new(f).expect("read out zip");
            let names: Vec<String> = (0..ar.len())
                .filter_map(|i| ar.by_index(i).ok().map(|e| e.name().to_string()))
                .collect();
            assert!(
                names.iter().any(|n| n == "pack.mcmeta"),
                "产物缺少 pack.mcmeta：{names:?}"
            );
            assert!(
                names.iter().any(|n| n == "pack.png"),
                "产物缺少 pack.png（输入里有，说明落盘/序列化漏了条目）：{names:?}"
            );
            assert!(
                names.iter().any(|n| n.starts_with("assets/minecraft/textures/")),
                "产物缺少 assets/minecraft/textures/**：{names:?}"
            );
            // 目标版本必须被写进 mcmeta（原先由 `invoke_conversion_ex` 之后的收尾步骤负责，
            // 改道后由 `run_native` 的 `tail` 负责——这条断言同时守住那条路径）
            let mut mc = String::new();
            ar.by_name("pack.mcmeta")
                .expect("by_name")
                .read_to_string(&mut mc)
                .expect("read mcmeta");
            assert!(
                mc.contains("\"pack_format\": 34") || mc.contains("\"pack_format\":34"),
                "pack.mcmeta 未写入目标版本 34：{mc}"
            );
        }
    }

    /// **`should_write_gen_metadata` 的判据**：Java 目标才写，Bedrock 目标（1000）不写。
    ///
    /// 判据必须是"对外目标格式"：Bedrock 内部会先转 Java 26.4-26.4.1（104），拿
    /// `MixedRunOptions::target_version` 判断会把它误当成 Java 97（见函数注释）。
    #[test]
    fn gen_metadata_is_only_written_for_java_targets() {
        assert!(should_write_gen_metadata(34, true));
        assert!(should_write_gen_metadata(97, true));
        assert!(!should_write_gen_metadata(1000, true), "Bedrock 目标不写元数据文件");
        assert!(!should_write_gen_metadata(34, false), "用户关闭时不写");
        assert!(!should_write_gen_metadata(1000, false));
    }

    /// **`2pyr-gen.json` 端到端契约**（生产入口 `process_zip_timed`）。
    ///
    /// 钉住四件事：
    /// 1. **开**：产物 zip 根目录有 `2pyr-gen.json`，UTF-8、2 空格缩进、可被
    ///    `serde_json` 解析；
    /// 2. **字段与值**：generator / 版本 / BUILD / 源与目标格式 / 目标标签 /
    ///    七个开关 / UTC RFC3339 秒级时间，全部符合与 Lead 对齐的契约；
    /// 3. **不含个人信息**：文本里没有本机临时路径、没有用户名（这个文件会随包
    ///    二次分发，任何本机信息都是泄漏）；
    /// 4. **关**：产物里没有这个文件，且**除它之外的条目集合完全一致**——开关只
    ///    控制这一个文件，不该改变任何其它产物。
    #[test]
    fn gen_metadata_file_is_written_only_when_enabled() {
        use std::io::{Read as _, Write as _};

        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());
        let src = zip_path.to_str().expect("path").to_string();

        let convert = |tag: &str, write_gen_metadata: bool| -> PathBuf {
            let out_dir = dir.path().join(format!("out_{tag}"));
            fs::create_dir_all(&out_dir).expect("mkdir out");
            let (path, _timing) = process_zip_timed(
                &src,
                34,
                None,
                1.0,
                None,
                Some(out_dir.to_str().expect("out path")),
                false, // fix_alpha_layers
                true,  // adapt_shaders
                true,  // run_gui_surgeon
                false, // delete_shaders
                true,  // convert_item_definitions
                false, // convert_cit：A1 之后默认关
                false, // delete_cit
                true,  // generate_content：默认开
                write_gen_metadata,
                false, // folder_output：本用例验证 zip 输出
            )
            .expect("conversion should succeed");
            PathBuf::from(path)
        };
        let read_entry = |p: &Path, name: &str| -> Option<Vec<u8>> {
            let f = fs::File::open(p).expect("open zip");
            let mut ar = zip::ZipArchive::new(f).expect("read zip");
            let mut e = ar.by_name(name).ok()?;
            let mut buf = Vec::new();
            e.read_to_end(&mut buf).expect("read entry");
            Some(buf)
        };
        let entry_names = |p: &Path| -> Vec<String> {
            let f = fs::File::open(p).expect("open zip");
            let mut ar = zip::ZipArchive::new(f).expect("read zip");
            let mut names: Vec<String> = (0..ar.len())
                .filter_map(|i| ar.by_index(i).ok().map(|e| e.name().to_string()))
                .collect();
            names.sort();
            names
        };

        // ── 开：文件存在、格式与字段符合契约 ─────────────────────────────
        let on_zip = convert("on", true);
        let raw = read_entry(&on_zip, "2pyr-gen.json")
            .expect("开启时产物根必须含 2pyr-gen.json");
        let text = String::from_utf8(raw).expect("2pyr-gen.json 必须是 UTF-8");
        // 契约：给人读的 JSON，缩进 2（`serde_json::to_vec_pretty` 的默认缩进）
        assert!(
            text.contains("\n  \"generator\""),
            "必须是 2 空格缩进的 JSON：{text}"
        );
        let v: serde_json::Value = serde_json::from_str(&text).expect("2pyr-gen.json 必须可解析");

        // 顶层字段集合必须**恰好**是契约里那几个（多一个都可能是泄漏面）
        let mut keys: Vec<&str> = v
            .as_object()
            .expect("顶层必须是对象")
            .keys()
            .map(|k| k.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "generated_at",
                "generator",
                "generator_build",
                "generator_version",
                "notice",
                "options",
                "source_pack_format",
                "target_label",
                "target_pack_format",
            ],
            "字段集合与契约不一致：{keys:?}"
        );
        assert_eq!(v["generator"], "2-Pyramid");
        assert_eq!(v["generator_version"], crate::gen_metadata::generator_version());
        assert_eq!(v["generator_build"], crate::gen_metadata::generator_build());
        assert_eq!(v["source_pack_format"], 15, "源格式必须来自读到的 pack.mcmeta");
        assert_eq!(v["target_pack_format"], 34);
        assert_eq!(v["target_label"], "Java 1.21-1.21.1");
        assert!(
            v["notice"].as_str().map(|s| !s.is_empty()).unwrap_or(false),
            "notice 必须是非空说明行：{:?}",
            v["notice"]
        );
        let opts = &v["options"];
        assert_eq!(opts["fix_alpha_layers"], false);
        assert_eq!(opts["adapt_shaders"], true);
        assert_eq!(opts["delete_shaders"], false);
        assert_eq!(opts["convert_item_definitions"], true);
        assert_eq!(opts["convert_cit"], false);
        assert_eq!(opts["delete_cit"], false);
        assert_eq!(opts["generate_content"], true);

        // 时间：UTC、RFC3339、秒级
        let ts = v["generated_at"].as_str().expect("generated_at 必须是字符串");
        let parsed =
            chrono::DateTime::parse_from_rfc3339(ts).expect("generated_at 必须是 RFC3339");
        assert_eq!(parsed.offset().local_minus_utc(), 0, "必须是 UTC：{ts}");
        assert_eq!(parsed.timestamp_subsec_nanos(), 0, "必须是秒级：{ts}");

        // 无个人信息：不含本机临时路径 / Windows 用户名
        assert!(
            !text.contains(dir.path().to_str().expect("utf8")),
            "产物里不得出现本机路径：{text}"
        );
        if let Ok(user) = std::env::var("USERNAME") {
            if !user.is_empty() {
                assert!(!text.contains(&user), "产物里不得出现用户名：{text}");
            }
        }

        // ── 关：没有这个文件，其余条目集合完全一致 ─────────────────────
        let off_zip = convert("off", false);
        assert!(
            read_entry(&off_zip, "2pyr-gen.json").is_none(),
            "关闭后产物里不得有 2pyr-gen.json"
        );
        let on_names = entry_names(&on_zip);
        let off_names = entry_names(&off_zip);
        assert_eq!(
            on_names.len(),
            off_names.len() + 1,
            "开启只应多一个文件：on={on_names:?} off={off_names:?}"
        );
        let on_rest: Vec<&String> = on_names
            .iter()
            .filter(|n| n.as_str() != "2pyr-gen.json")
            .collect();
        assert_eq!(
            on_rest,
            off_names.iter().collect::<Vec<_>>(),
            "除 2pyr-gen.json 外条目集合必须完全一致"
        );
    }

    /// End-to-end smoke test: copy the Pika 5K 16x resource pack's container
    /// folder into a tempdir, run the full conversion pipeline targeting
    /// pack_format 34 (1.21), and verify the result has the expected
    /// structure (sprite atlas files exist, pack.mcmeta updated, container
    /// files modified).
    #[test]
    fn test_full_pipeline_pika5k_to_121() {
        let rp_root = r"D:\GameTime\.minecraft\versions\1.20.1-OptiFine_I6\resourcepacks\!   §1§b§lPika 5K - 16x";
        if !std::path::Path::new(rp_root).exists() {
            eprintln!("SKIP: Pika 5K not found at {}", rp_root);
            return;
        }

        let temp = tempdir().expect("tempdir");
        let src_container = std::path::Path::new(rp_root)
            .join("assets/minecraft/textures/gui/container");
        let dst_container = temp.path().join("assets/minecraft/textures/gui/container");
        fs::create_dir_all(&dst_container).expect("mkdir container");
        for entry in fs::read_dir(&src_container).expect("read src") {
            let entry = entry.expect("entry");
            let ft = entry.file_type().expect("ft");
            if ft.is_file()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".png")
            {
                fs::copy(entry.path(), dst_container.join(entry.file_name()))
                    .expect("copy");
            }
        }

        // Drop a pack.mcmeta declaring pack_format=6 (1.16-1.20 era)
        let mcmeta = temp.path().join("pack.mcmeta");
        fs::write(
            &mcmeta,
            r#"{"pack":{"pack_format":6,"description":"Pika 5K - 16x (test fixture)"}}"#,
        )
        .expect("write mcmeta");

        let src_zip = std::path::Path::new(rp_root).join("pack.mcmeta");
        if let Err(e) = process_extracted_dir_only(&src_zip, temp.path(), 34) {
            panic!("process_extracted_dir_only failed: {}", e);
        }

        // 1. pack.mcmeta updated
        let new_mcmeta = fs::read_to_string(&mcmeta).expect("read mcmeta");
        assert!(
            new_mcmeta.contains("pack_format") && new_mcmeta.contains(": 34"),
            "pack.mcmeta should be updated to pack_format 34: {}",
            new_mcmeta
        );
        assert!(
            new_mcmeta.contains("Pika 5K"),
            "original description should be preserved: {}",
            new_mcmeta
        );

        // 2. Sprite atlas populated by cut_gui / GuiSurgeon. The
        //    container-level smithing.png / cartography_table.png were
        //    generated by fix_smithing2_villager2_ui / fix_machinery_ui
        //    EARLIER in the pipeline, then consumed by cut_gui to make
        //    sprites, then DELETED by the deferred cleanup step (1.21
        //    sprite mode doesn't keep the legacy atlas PNGs). The fact
        //    that they were deleted is itself a sign the pipeline ran end
        //    to end. Verify the resulting sprites instead.
        let sprites = temp
            .path()
            .join("assets/minecraft/textures/gui/sprites/container");
        assert!(
            sprites.join("smithing/template_slot.png").exists(),
            "smithing/template_slot.png must be produced by cut_gui from fix_smithing2_villager2_ui's smithing.png"
        );
        assert!(
            sprites.join("smithing/error.png").exists(),
            "smithing/error.png must be produced by cut_gui"
        );
        assert!(
            sprites.join("cartography_table/duplicated_map.png").exists(),
            "cartography_table/duplicated_map.png must be produced by cut_gui from fix_machinery_ui's cartography_table.png"
        );
        assert!(
            sprites.join("grindstone/input_slot.png").exists(),
            "grindstone/input_slot.png must be produced by cut_gui from fix_machinery_ui's grindstone.png"
        );

        // 3. Confirm the deferred cleanup actually removed legacy atlas PNGs.
        //    If cut_gui deferred them but cleanup didn't run, the legacy
        //    PNGs would still be present.
        assert!(
            !dst_container.join("smithing.png").exists(),
            "smithing.png should have been cleaned up after cut_gui"
        );
        assert!(
            !dst_container.join("anvil.png").exists(),
            "anvil.png should have been cleaned up after cut_gui"
        );
    }

    /// 防呆：pack.mcmeta.txt（多扩展名）含合法 format 数值 → 提升为根目录 pack.mcmeta
    #[test]
    fn test_normalize_promotes_pack_mcmeta_txt() {
        let temp = tempdir().expect("tempdir");
        let nested = temp.path().join("sub/pack.mcmeta.txt");
        fs::create_dir_all(nested.parent().unwrap()).expect("mkdir");
        fs::write(
            &nested,
            r#"{"pack":{"pack_format":15,"description":"txt 后缀的材质包"}}"#,
        )
        .expect("write");

        let found = normalize_pack_structure(temp.path()).expect("should find candidate");
        assert_eq!(found, temp.path().join("pack.mcmeta"));
        assert!(
            temp.path().join("pack.mcmeta").is_file(),
            "pack.mcmeta should be promoted to root"
        );
        assert!(
            !nested.exists(),
            "original pack.mcmeta.txt should be removed after promotion"
        );
    }

    /// 防呆：pack.mcmeta.txt 但内容不是 mcmeta（无 format 数值）→ 不采纳
    #[test]
    fn test_normalize_rejects_fake_pack_mcmeta_txt() {
        let temp = tempdir().expect("tempdir");
        let fake = temp.path().join("pack.mcmeta.txt");
        fs::write(&fake, "这不是 mcmeta 文件").expect("write");

        assert!(
            normalize_pack_structure(temp.path()).is_none(),
            "fake pack.mcmeta.txt must not be promoted"
        );
        assert!(fake.exists());
        assert!(!temp.path().join("pack.mcmeta").exists());
    }

    /// 前缀替换：标签在开头/末尾/中间都应被剥掉，且空白被压缩
    #[test]
    fn test_strip_version_prefix_anywhere() {
        assert_eq!(strip_version_prefix("[Java 1.20-1.20.1]我的包"), "我的包");
        assert_eq!(strip_version_prefix("我的包 [Java 1.20-1.20.1]"), "我的包");
        assert_eq!(strip_version_prefix("我的包[Java 1.20-1.20.1]"), "我的包");
        assert_eq!(
            strip_version_prefix("[Java 1.16.2-1.16.5] [Java 1.20-1.20.1] 我的 包"),
            "我的 包"
        );
        // 无标签的名称原样保留
        assert_eq!(strip_version_prefix("我的包"), "我的包");
    }

    /// 26.x（target ≥ 69）改写 pack.mcmeta 时不得丢掉顶层字段。
    #[test]
    fn test_write_pack_format_keeps_top_level_overlays() {
        let temp = tempfile::tempdir().expect("tempdir");
        let meta = temp.path().join("pack.mcmeta");
        fs::write(
            &meta,
            r#"{
  "pack": { "pack_format": 34, "description": "我的整合包" },
  "overlays": {
    "entries": [
      { "formats": [34], "directory": "overlay_34" }
    ]
  }
}"#,
        )
        .expect("write");

        // 目标 97 = 26.3（major/minor 形式）
        write_pack_format(&meta, 97).expect("write_pack_format");

        let out: Value =
            serde_json::from_str(&fs::read_to_string(&meta).expect("read")).expect("parse");

        // 顶层 overlays 必须保留
        assert!(
            out.get("overlays").is_some(),
            "顶层 overlays 被丢弃：{:?}",
            out
        );
        assert_eq!(
            out["overlays"]["entries"][0]["directory"], "overlay_34",
            "overlays 内容被改写"
        );
        // pack 内的写法切换为 min/max_format
        assert!(out["pack"].get("min_format").is_some(), "缺少 min_format");
        assert!(out["pack"].get("max_format").is_some(), "缺少 max_format");
        assert!(
            out["pack"].get("pack_format").is_none(),
            "26.x 不应再写 pack_format"
        );
        // description 保留原值（经归一化）
        assert_eq!(out["pack"]["description"], "我的整合包");
    }

    /// **26.4 / 26.4.1 的 pack.mcmeta**：官方 jar 自报 `104.0`，因此 min/max 都写
    /// `[104,0]`；写出去后必须能被读取函数读回 104（否则管线会按错误版本重跑）。
    #[test]
    fn target_26_4_pack_mcmeta_is_104_0_and_reads_back() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("pack.mcmeta");
        fs::write(&path, r#"{"pack":{"pack_format":97,"description":"x"}}"#).expect("write");
        write_pack_format(&path, 104).expect("write_pack_format 104");
        let text = fs::read_to_string(&path).expect("read");
        let v: Value = serde_json::from_str(&text).expect("parse");
        assert_eq!(v["pack"]["min_format"], json!([104, 0]), "{text}");
        assert_eq!(v["pack"]["max_format"], json!([104, 0]), "{text}");
        assert!(v["pack"].get("pack_format").is_none(), "26.x 不写 pack_format");
        assert_eq!(read_pack_format(&path).expect("read_pack_format"), 104);
    }

    /// 非 26.x 分支：只改 pack 字段，其他顶层内容原样保留
    #[test]
    fn test_write_pack_format_legacy_keeps_other_keys() {
        let temp = tempfile::tempdir().expect("tempdir");
        let meta = temp.path().join("pack.mcmeta");
        fs::write(
            &meta,
            r#"{"pack": {"pack_format": 34, "description": "包"}, "filter": {"block": []}}"#,
        )
        .expect("write");

        write_pack_format(&meta, 15).expect("write_pack_format");
        let out: Value =
            serde_json::from_str(&fs::read_to_string(&meta).expect("read")).expect("parse");

        assert_eq!(out["pack"]["pack_format"], 15);
        assert!(out.get("filter").is_some(), "顶层 filter 被丢弃");
    }

    /// `min_format` / `max_format`（数组 `[主, 次]`）。`read_pack_format` 曾经只认前者、
    /// 其余一律回落成 `1`——于是 b2j 刚把树转成 format 97，紧接着的复核就读成 1
    /// 管线因此按 "1 → 97" 多跑一次升级转换。
    #[test]
    fn test_read_pack_format_understands_min_max_format() {
        let temp = tempfile::tempdir().expect("tempdir");

        // ① 现代写法：只有 min/max_format（= `bedrock_convert::write_pack_mcmeta` 的产物形状）
        let modern = temp.path().join("modern.json");
        fs::write(
            &modern,
            r#"{"pack":{"description":"x","min_format":[97,0],"max_format":[97,1]}}"#,
        )
        .expect("write");
        assert_eq!(
            read_pack_format(&modern).expect("read modern"),
            97,
            "min_format 的主版本必须被读到（此前回落成 1）"
        );

        // ② 经典写法优先：同时存在时以 pack_format 为准
        let both = temp.path().join("both.json");
        fs::write(
            &both,
            r#"{"pack":{"pack_format":34,"min_format":[97,0],"max_format":[97,1]}}"#,
        )
        .expect("write");
        assert_eq!(
            read_pack_format(&both).expect("read both"),
            34,
            "pack_format 存在时必须优先用它"
        );

        // ③ 只有 max_format 时退而求其次
        let only_max = temp.path().join("max.json");
        fs::write(&only_max, r#"{"pack":{"max_format":[46,0]}}"#).expect("write");
        assert_eq!(read_pack_format(&only_max).expect("read max"), 46);

        // ④ 真什么都没有时才回落 1（保持原兜底语义）
        let none = temp.path().join("none.json");
        fs::write(&none, r#"{"pack":{"description":"x"}}"#).expect("write");
        assert_eq!(read_pack_format(&none).expect("read none"), 1);

        // ⑤ 与 write_pack_format 往返：97 写出去、读回来仍是 97
        let rt = temp.path().join("rt.json");
        fs::write(&rt, r#"{"pack":{"pack_format":34,"description":"x"}}"#).expect("write");
        write_pack_format(&rt, 97).expect("write_pack_format");
        assert_eq!(
            read_pack_format(&rt).expect("read rt"),
            97,
            "write_pack_format(97) 的产物必须能被读回 97"
        );
    }

    // ─────────────────────────────────────────────────────────────────────
    // folder 输出（--folder / outputFormat=folder）
    // ─────────────────────────────────────────────────────────────────────

    /// 跑一次转换的测试助手：固定开关、可变 folder 输出。
    ///
    /// `out_dir_override` 传一个**独立的空目录**；folder 输出会在其下建目标目录。
    fn run_convert(
        src: &str,
        out_dir: &Path,
        folder_output: bool,
        target: u32,
        write_gen_metadata: bool,
    ) -> Result<(String, ConversionTiming), String> {
        process_zip_timed(
            src,
            target,
            None,
            1.0,
            None,
            Some(out_dir.to_str().expect("out path")),
            false, // fix_alpha_layers
            true,  // adapt_shaders
            true,  // run_gui_surgeon
            false, // delete_shaders
            true,  // convert_item_definitions
            false, // convert_cit
            false, // delete_cit
            true,  // generate_content
            write_gen_metadata,
            folder_output,
        )
    }

    /// **契约 ①**：folder 与 zip 两种输出的条目集合/内容等价（忽略顺序），
    /// 且 folder 产物根有 `pack.mcmeta` 与 `2pyr-gen.json`。
    #[test]
    fn folder_output_matches_zip_entries_and_contains_gen_metadata() {
        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());
        let src = zip_path.to_str().expect("path").to_string();

        let zip_root = dir.path().join("out_zip");
        let folder_root = dir.path().join("out_folder");
        fs::create_dir_all(&zip_root).expect("mkdir zip out");
        fs::create_dir_all(&folder_root).expect("mkdir folder out");

        let (zip_out, _) =
            run_convert(&src, &zip_root, false, 34, true).expect("zip conversion");
        let (folder_out, _) =
            run_convert(&src, &folder_root, true, 34, true).expect("folder conversion");

        // folder 产物是一个目录，不是 zip
        let folder_path = PathBuf::from(&folder_out);
        assert!(
            folder_path.is_dir(),
            "folder 输出必须是目录：{}",
            folder_path.display()
        );
        assert!(!folder_path.extension().is_some_and(|e| e == "zip"));
        assert!(folder_path.join("pack.mcmeta").is_file(), "缺少 pack.mcmeta");
        let gen_path = folder_path.join("2pyr-gen.json");
        assert!(gen_path.is_file(), "folder 产物缺少 2pyr-gen.json");

        // 2pyr-gen 内容：目标格式正确（tail 对 Dir 路径同样生效）
        let gen: Value =
            serde_json::from_slice(&fs::read(&gen_path).expect("read gen")).expect("parse gen");
        assert_eq!(gen["target_pack_format"], 34);
        assert_eq!(gen["source_pack_format"], 15);

        // 条目集合 + 内容等价（除 2pyr-gen.json 外逐字节比较：它含 generated_at 时间戳，
        // 两次独立转换必然可能不同——这是 2pyr-gen 契约自己声明的"运行时刻"）。
        let zip_entries = zip_file_entries(Path::new(&zip_out));
        let dir_files = list_dir_files(&folder_path);
        let zip_names: Vec<String> = zip_entries.iter().map(|(n, _)| n.clone()).collect();
        assert_eq!(
            dir_files, zip_names,
            "folder 与 zip 的文件条目集合必须一致（folder={dir_files:?} zip={zip_names:?}）"
        );
        assert!(
            dir_files.iter().any(|n| n == "2pyr-gen.json"),
            "条目集合里必须有 2pyr-gen.json：{dir_files:?}"
        );
        for (name, zip_bytes) in &zip_entries {
            if name == "2pyr-gen.json" {
                continue;
            }
            let dir_bytes = fs::read(folder_path.join(name))
                .unwrap_or_else(|e| panic!("读 folder 条目 {name} 失败：{e}"));
            assert_eq!(
                &dir_bytes, zip_bytes,
                "条目 {name} 在 folder 与 zip 产物里内容不一致"
            );
        }
        // pack.mcmeta 必须被 tail 改成目标版本（两条路径同一条 tail）
        let mcmeta = fs::read_to_string(folder_path.join("pack.mcmeta")).expect("read mcmeta");
        assert!(
            mcmeta.contains("\"pack_format\": 34") || mcmeta.contains("\"pack_format\":34"),
            "folder 产物 pack.mcmeta 未写入目标版本：{mcmeta}"
        );
        // folder 产物里不应再套一个 zip
        assert!(
            dir_files.iter().all(|n| !n.ends_with(".zip")),
            "folder 产物里出现了 zip 文件：{dir_files:?}"
        );
    }

    /// **契约 ②**：folder 输出的路径安全门（不覆盖输入、不在输入内部、不覆盖已有目录）。
    #[test]
    fn folder_output_path_safety_guards() {
        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());
        let src = zip_path.to_str().expect("path").to_string();

        // (a) 目标目录已存在 → 明确报错、不覆盖（`Output::Dir` 会先清空目标，
        //     若静默继续，用户已有目录会被删掉）。
        let out_root = dir.path().join("existing");
        fs::create_dir_all(&out_root).expect("mkdir");
        let target = build_folder_output_path(
            Path::new(&src),
            34,
            None,
            Some(out_root.to_str().expect("out")),
        )
        .expect("build folder path");
        fs::create_dir_all(&target).expect("mkdir target");
        let err = run_convert(&src, &out_root, true, 34, true)
            .expect_err("已存在的目标目录必须报错");
        assert!(
            err.contains("输出目录已存在"),
            "错误信息必须说清为什么（含“输出目录已存在”）：{err}"
        );
        assert!(
            target.is_dir(),
            "报错路径不得删除或改动已有目标目录：{}",
            target.display()
        );

        // (b) 输出 == 输入（直接调用安全门；生产里 build_folder_output_path 不会
        //     生成一个恰好等于输入 zip 的目录，但门必须挡住这个形状）。
        let err = prepare_folder_output(Path::new(&src), Path::new(&src))
            .expect_err("输出==输入必须报错");
        assert!(err.contains("相同或位于其内部"), "{err}");

        // (c) 输出在输入内部（输入是目录时）：产物写进输入树会把源当产物。
        let dir_input = dir.path().join("input_dir");
        fs::create_dir_all(&dir_input).expect("mkdir input dir");
        let nested = dir_input.join("nested_out");
        let err = prepare_folder_output(&dir_input, &nested)
            .expect_err("输出在输入内部必须报错");
        assert!(err.contains("相同或位于其内部"), "{err}");

        // (d) 输入在输出内部：物化会先清空输出目录 ⇒ 输入包会被删除。
        let err = prepare_folder_output(Path::new(&src), dir.path())
            .expect_err("输出包含输入必须报错");
        assert!(err.contains("包含输入"), "{err}");

        // (e) 正常路径（输出与输入互不包含、目标不存在）→ 通过
        let ok_out = dir.path().join("fresh_out");
        fs::create_dir_all(&ok_out).expect("mkdir");
        let ok_target = build_folder_output_path(
            Path::new(&src),
            34,
            None,
            Some(ok_out.to_str().expect("out")),
        )
        .expect("build");
        prepare_folder_output(Path::new(&src), &ok_target).expect("正常路径必须通过");
    }

    /// **契约 ③**：Bedrock 目标（1000）+ folder → 明确报错，且**不能**静默改 zip。
    #[test]
    fn folder_output_rejects_bedrock_target() {
        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());
        let src = zip_path.to_str().expect("path").to_string();
        let out_root = dir.path().join("out");
        fs::create_dir_all(&out_root).expect("mkdir");

        let err = run_convert(&src, &out_root, true, 1000, true)
            .expect_err("Bedrock + folder 必须报错");
        assert!(
            err.contains("Bedrock 目标不支持文件夹输出"),
            "错误信息必须明说：{err}"
        );
        // 关键：没有静默产出任何东西（既不是目录也不是 mcpack/zip）
        let produced: Vec<_> = fs::read_dir(&out_root)
            .expect("read out")
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            produced.is_empty(),
            "报错后不应产生任何产物：{produced:?}"
        );
    }

    /// **契约 ④**：`--versions` 的数据源与渲染格式（TARGET_LABELS + label 映射）。
    #[test]
    fn versions_list_covers_all_target_labels() {
        let versions = supported_target_versions();
        assert_eq!(
            versions.len(),
            TARGET_LABELS.len() + 1,
            "27 个 Java 区间 + Bedrock"
        );
        assert_eq!(versions.last(), Some(&("Bedrock Latest", 1000)));
        // 每个 spec 都必须能被 resolve_target_format 解析回同一个 format
        // （`--versions` 列出的 spec 就是 `--to` 接受的写法）
        for (spec, format) in &versions {
            assert_eq!(
                resolve_target_format(spec).expect("spec 必须可解析"),
                *format,
                "spec={spec}"
            );
        }

        let text = render_target_versions();
        let data_lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(data_lines.len(), versions.len(), "每个目标一行数据");
        assert!(text.contains("1.6-1.8\t1\tJava 1.6-1.8"), "{text}");
        assert!(text.contains("1.21.4\t46\tJava 1.21.4"), "{text}");
        assert!(text.contains("26.3\t97\tJava 26.3"), "{text}");
        assert!(
            text.contains("Bedrock Latest\t1000\tBedrock Latest"),
            "{text}"
        );
        assert!(!text.contains("Unknown"), "不得出现未知标签占位：{text}");
    }

    /// folder 目录名 == zip 名去 `.zip`（两条路径共用同一套命名模板）。
    #[test]
    fn folder_output_name_equals_zip_name_without_extension() {
        let dir = tempdir().expect("tempdir");
        let zip_path = tiny_pack_zip(dir.path());
        let out_root = dir.path().join("out");
        fs::create_dir_all(&out_root).expect("mkdir");
        let out = out_root.to_str().expect("out");

        // 两次调用各自取一次当前时间（[Time] 模板时可能跨秒），重试几次取稳定的那一对。
        for _ in 0..5 {
            let zip_out = build_output_path(&zip_path, 34, None, Some(out)).expect("zip path");
            let folder_out =
                build_folder_output_path(&zip_path, 34, None, Some(out)).expect("folder path");
            let zip_stem = zip_out
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .expect("zip stem");
            let folder_name = folder_out
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .expect("folder name");
            if zip_stem == folder_name {
                assert_eq!(zip_out.parent(), folder_out.parent());
                return;
            }
        }
        panic!("folder 目录名必须等于同名 zip 的文件名主干（多次取样均不相等）");
    }
}
