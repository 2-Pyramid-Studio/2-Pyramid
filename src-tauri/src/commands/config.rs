#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
pub struct AppConfig {
    pub output_mode: Option<String>,
    pub output_path: Option<String>,
    pub palette: Option<serde_json::Value>,
    pub overlay_history: Option<serde_json::Value>,
    pub update_channel: Option<String>,
    pub initialized: Option<bool>,
    pub user_name: Option<String>,
    pub notification_enabled: Option<bool>,
    pub notification_mode: Option<String>,
    /// Post-conversion source-pack handling policy:
    ///   * "ask"    — show an in-app confirmation after each batch
    ///   * "delete" — always delete the original
    ///   * "keep"   — always keep the original
    pub source_handling: Option<String>,
    /// Whether to pop the OS file explorer open on the output folder
    /// after a successful conversion.
    pub open_output_after_convert: Option<bool>,
    /// Desktop toast auto-dismiss time in milliseconds (4000–15000).
    pub toast_duration_ms: Option<u64>,
    /// Desktop toast corner: "top-right" (default) / "top-left" /
    /// "bottom-right" / "bottom-left".
    pub toast_position: Option<String>,
    /// How many resource packs a batch converts in parallel (1–4).
    pub conversion_threads: Option<u32>,
    /// Output file naming template with `[Name]` / `[Ver]` / `[Time]` /
    /// `[Date]` placeholders, e.g. `[Name] [Ver]`.
    pub output_naming: Option<String>,
    /// **输出形态**：`"zip"`（默认，旧行为）或 `"folder"`（输出解压目录）。
    ///
    /// `None` 视为 `"zip"`。与 `output_mode` / `output_path` 同属「输出偏好」，
    /// 写进配置文件而不是只写 localStorage：重装/迁移后输出形态不该悄悄变回 zip。
    ///
    /// 只有 Java 目标支持 folder；Bedrock 目标（`.mcpack`）本身就是 zip 容器，
    /// 转换命令遇到 "folder" 会直接报错，不做静默降级（静默降级会让用户以为
    /// 设置生效了，实际拿到的是另一种产物）。白名单归一化见 `update_config`。
    pub output_format: Option<String>,
    /// Custom background image path (managed via set_background).
    pub background_image: Option<String>,
    /// Background display fit: "cover" / "contain" / "stretch" / "tile".
    pub background_fit: Option<String>,
    /// Background layer opacity (0.1–1.0).
    pub background_opacity: Option<f64>,
    /// UI surface style: "glass" (translucent + blur) or "frosted"
    /// (opaque matte).
    pub ui_style: Option<String>,
    /// 主题："light" / "dark" / "system"（默认 system，跟随操作系统）。
    ///
    /// 存在配置文件里而不只是 localStorage，是因为它是用户偏好 ——
    /// 应当跟着配置一起备份、重置、迁移，重装后不该丢。
    /// 但首帧不能等 IPC，所以前端仍会从 localStorage 读一次做快速启动，
    /// 两边由 useTheme 保持同步，见那里的说明。
    pub theme_mode: Option<String>,
    /// 启动时自动检查更新（默认 true）。
    pub auto_check_update: Option<bool>,
    /// 导出日志时是否脱敏（默认 true；关闭后导出原文）。
    pub log_redaction: Option<bool>,
    /// 性能档位："balanced"（默认）| "performance"。
    pub performance_mode: Option<String>,
    /// **转换时是否把 shaders 整棵删掉**（`None` 视为 false，保持历史行为）。
    ///
    /// 为什么存在配置文件里：和 `performance_mode` / `theme_mode` 同一类——它是
    /// **用户偏好**，应当跟着配置一起备份、重置、迁移，重装后不该丢。转换页上的
    /// 另外两个开关（Alpha 修复 / 着色器适配）目前只写 localStorage，那是历史遗留；
    /// 本项从一开始就两端都写（localStorage 只用于首帧快速恢复），因为它是**破坏性**
    /// 选项：用户重装后如果它还亮着而配置里查不到，下一次转换会悄悄删掉 shaders。
    ///
    /// 注意 `Option<bool>` 在 serde 里天然可选：旧配置文件没有这个键时读出 `None`，
    /// 不会让整份配置解析失败（`read_config_file` 解析失败会**回落到默认值**，
    /// 那会把用户所有设置一次清空——这是必须避免的失败形态）。
    pub delete_shaders: Option<bool>,
    /// **是否把旧包的 `models/item/*.json` `overrides` 升成 1.21.4+ 物品定义**。
    ///
    /// `None` 视为 **true**（保持 8a27615 以来的行为）。这不是破坏性选项：
    /// 关掉只是不写 `assets/minecraft/items/*.json`，包里的旧模型一个字节都不动。
    /// 代价写在 UI 文案里：1.21.4+ 不再读 `overrides`，弓的拉弦、时钟帧动画与
    /// `CustomModelData` 自定义外观会退回原版。
    ///
    /// 为什么它需要跟随配置/备份：它是**产物形态**的选择（新版外观能不能用），
    /// 与 `delete_shaders` 同类；只写 localStorage 会让"重装后忘了自己关过"变成
    /// 一次难以解释的静默差异。
    pub convert_item_definitions: Option<bool>,
    /// **是否把 OptiFine CIT 转成 1.21.4+ 物品定义**。
    ///
    /// `None` 视为 **false**（2.203.0 之后从 true 改为 false，止血）。
    /// 关闭 = 不生成新定义，但 `optifine/cit/**` 与 `mcpatcher/cit/**`
    /// **原样保留**——装了 OptiFine 的客户端仍然会读它们。
    /// 这正是它与 [`AppConfig::delete_cit`] 的区别：一个是"不转换"，一个是"删掉"。
    ///
    /// ## 为什么默认关（2026-10 止血，待实机验证）
    ///
    /// 背景：用户报告 1.20.1 布吉岛包转 1.21.9–1.21.10 后弓与钻石剑是黑紫格
    /// （= 物品定义整份解析失败 ⇒ missing model）。2.203.0 已修掉一个**确定**的
    /// codec 错误（`enchantments` 裸字符串 → 数组：修复前真实客户端 codec 报
    /// `Not a json array`，与黑紫症状吻合），但修复后用户仍报告黑紫。
    ///
    /// 离线 codec 复核（2026-10，真实 1.21.5 / 1.21.10 客户端 jar）：修复后的
    /// `condition(property=minecraft:component, predicate=minecraft:enchantments,
    /// value=[{enchantments:[...]}])` 在补上 `enchantment` 动态注册表
    /// （RegistryOps，42 个从 jar 读出的真实附魔 id）后**解析通过**——形状本身
    /// 不再是可复现的失败点。但本仓库没有实机渲染验证，用户报告的黑紫原因
    /// **尚未复现**，也不能排除修复前的产物/缓存仍在使用。
    ///
    /// 所以这是**产品决策**（用户要求先止血），不是 codec 硬约束：默认不再生成
    /// 这条路径；需要的用户在转换页显式打开，并自行在游戏内验证。关闭时两棵
    /// CIT 源目录原样保留，装 OptiFine 的客户端仍会读取它们。
    pub convert_cit: Option<bool>,
    /// **是否把两棵 CIT 源目录整个删掉**（破坏性，`None` 视为 false）。
    ///
    /// 为 true 时 `native_run` 会在全部任务之后的清理点删除
    /// `assets/minecraft/optifine/cit` 与 `assets/minecraft/mcpatcher/cit`，
    /// 同时 **CIT 转换任务被跳过**——`delete_cit` 优先于 [`AppConfig::convert_cit`]：
    /// 删除就是删除，没有"先转一遍再删"的意义。
    ///
    /// 和 `delete_shaders` 一样两端都写（配置 + localStorage）：破坏性选项
    /// 重装后不该"看起来关着、实际还开着"，也不该反过来。
    pub delete_cit: Option<bool>,
    /// **是否在升级时近似生成目标版本新增内容**（Architect 各生成任务，`None` 视为 **true**）。
    ///
    /// 关闭后只做版本 / 结构转换，`generate_*` 内容生成任务全部不派发；已有的文件与
    /// 物品定义迁移、CIT、着色器适配不受影响（它们各有独立开关）。默认开是为了保持
    /// 历史产物；它是普通偏好，重装/迁移后应当保留用户选择。
    pub generate_content: Option<bool>,
    /// **是否在产物根目录写入 `2pyr-gen.json`**（转换参数记录，`None` 视为 **true**）。
    ///
    /// 记录内容：生成器名与版本/BUILD、源与目标的 pack_format（以及能可靠取到的
    /// 目标版本标签）、本次七个转换开关、UTC 时间戳。**不含**路径、用户名、
    /// 机器标识或任何网络信息——这一点在 [`crate::gen_metadata`] 的字段清单和
    /// `legal/PRIVACY.md` 里是同一份承诺，改动任何一侧都要同步。
    ///
    /// ## 为什么默认开
    ///
    /// 转换产物经常被二次分发、用于排障；没有过程信息时，"这份包是哪一版、
    /// 用什么参数转的"只能靠猜。文件只有几百字节，且 Minecraft 客户端不读包根
    /// 目录里的未知文件（解析后果见 `legal/EULA.md` 的披露条款），因此默认开
    /// 才能真正形成可追溯链。
    ///
    /// 但它终究是**往用户的包里写文件**，所以：① `legal/EULA.md` /
    /// `legal/PRIVACY.md`（中英两份）必须同步披露；② 转换页有开关，关闭后产物
    /// 里不会出现这个文件。配置里存一份（不是只写 localStorage），是为了让
    /// 这个偏好跟着备份/重置/迁移走。
    pub write_gen_metadata: Option<bool>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct ConfigPatch {
    #[serde(alias = "outputMode")]
    pub output_mode: Option<String>,
    #[serde(alias = "outputPath")]
    pub output_path: Option<String>,
    pub palette: Option<serde_json::Value>,
    #[serde(alias = "overlayHistory")]
    pub overlay_history: Option<serde_json::Value>,
    #[serde(alias = "updateChannel")]
    pub update_channel: Option<String>,
    pub initialized: Option<bool>,
    #[serde(alias = "userName")]
    pub user_name: Option<String>,
    #[serde(alias = "notificationEnabled")]
    pub notification_enabled: Option<bool>,
    #[serde(alias = "notificationMode")]
    pub notification_mode: Option<String>,
    #[serde(alias = "sourceHandling")]
    pub source_handling: Option<String>,
    #[serde(alias = "openOutputAfterConvert")]
    pub open_output_after_convert: Option<bool>,
    #[serde(alias = "toastDurationMs")]
    pub toast_duration_ms: Option<u64>,
    #[serde(alias = "toastPosition")]
    pub toast_position: Option<String>,
    #[serde(alias = "conversionThreads")]
    pub conversion_threads: Option<u32>,
    #[serde(alias = "outputNaming")]
    pub output_naming: Option<String>,
    /// 与 [`AppConfig::output_format`] 对应（前端 camelCase 传参）。
    #[serde(alias = "outputFormat")]
    pub output_format: Option<String>,
    #[serde(alias = "uiStyle")]
    pub ui_style: Option<String>,
    #[serde(alias = "themeMode")]
    pub theme_mode: Option<String>,
    #[serde(alias = "autoCheckUpdate")]
    pub auto_check_update: Option<bool>,
    #[serde(alias = "logRedaction")]
    pub log_redaction: Option<bool>,
    #[serde(alias = "performanceMode")]
    pub performance_mode: Option<String>,
    /// 与 [`AppConfig::delete_shaders`] 对应（前端 camelCase 传参）。
    #[serde(alias = "deleteShaders")]
    pub delete_shaders: Option<bool>,
    /// 与 [`AppConfig::convert_item_definitions`] 对应。
    #[serde(alias = "convertItemDefinitions")]
    pub convert_item_definitions: Option<bool>,
    /// 与 [`AppConfig::convert_cit`] 对应。
    #[serde(alias = "convertCit")]
    pub convert_cit: Option<bool>,
    /// 与 [`AppConfig::delete_cit`] 对应。
    #[serde(alias = "deleteCit")]
    pub delete_cit: Option<bool>,
    /// 与 [`AppConfig::generate_content`] 对应。
    #[serde(alias = "generateContent")]
    pub generate_content: Option<bool>,
    /// 与 [`AppConfig::write_gen_metadata`] 对应（前端 camelCase 传参）。
    #[serde(alias = "writeGenMetadata")]
    pub write_gen_metadata: Option<bool>,
}

pub(crate) fn config_path() -> Result<std::path::PathBuf, String> {
    let base = dirs::home_dir().ok_or_else(|| "Failed to get user home directory".to_string())?;
    Ok(base.join(".2pyr").join("configs").join("settings.json"))
}

/// Directory that holds everything user-specific on disk:
///   * `configs/settings.json`  — main config
///   * `backups/`                — auto-created by `factory_reset*` so
///                                  the next launch / OOBE can offer to
///                                  restore
///   * `last_backup.json`        — pointer to the most recent backup
pub(crate) fn app_data_dir() -> Result<std::path::PathBuf, String> {
    let base = dirs::home_dir().ok_or_else(|| "Failed to get user home directory".to_string())?;
    Ok(base.join(".2pyr"))
}

/// Directory containing settings backups created by `factory_reset`.
pub(crate) fn backup_dir() -> Result<std::path::PathBuf, String> {
    Ok(app_data_dir()?.join("backups"))
}

/// Path to the small "last backup pointer" file. Always points at the
/// most recent backup so the OOBE "import previous settings" flow
/// only needs to read one JSON file regardless of how many backups
/// exist on disk.
pub(crate) fn last_backup_pointer_path() -> Result<std::path::PathBuf, String> {
    Ok(app_data_dir()?.join("last_backup.json"))
}

pub fn read_config_file() -> Result<AppConfig, String> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read config: {}", e))?;
    let cfg: AppConfig = serde_json::from_str(&content)
        .unwrap_or_default();
    Ok(cfg)
}

pub fn write_config_file(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }
    let content = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    std::fs::write(&path, content)
        .map_err(|e| format!("Failed to write config: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn get_config() -> Result<serde_json::Value, String> {
    let cfg = read_config_file()?;
    serde_json::to_value(cfg).map_err(|e| format!("Failed to read config: {}", e))
}

/// Dev-only: delete the on-disk `settings.json` so the next read returns
/// the defaults. Guarded by `is_dev_mode()` so this cannot be triggered from
/// the production UI by accident — it exists to make QA reset cycles fast.
#[tauri::command]
pub fn clear_config() -> Result<String, String> {
    use crate::logger::GLOBAL_LOGGER;
    if !GLOBAL_LOGGER.is_dev_mode() {
        return Err("clear_config is only available in dev mode".to_string());
    }
    let path = config_path()?;
    let path_str = path.to_string_lossy().to_string();
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("Failed to remove config: {}", e))?;
    }
    crate::log_info!("dev: config file removed: {}", path_str);
    Ok(path_str)
}

/// User-facing "factory reset": permanently deletes the on-disk
/// `settings.json` so the next launch falls back to defaults and the
/// OOBE flow runs again. Unlike `clear_config`, this one is *not*
/// gated behind dev mode — it's the entry point for the Settings
/// page's "Delete user profile" button, which is an explicit user
/// action.
///
/// Before deleting, we copy the existing config (if any) to
/// `~/.2pyr/backups/settings-YYYYMMDD-HHMMSS.json` and update
/// `~/.2pyr/last_backup.json` so the OOBE flow on the next launch
/// can offer to "import previous settings".
#[tauri::command]
pub fn factory_reset() -> Result<String, String> {
    factory_reset_impl(false)
}

/// User-facing "deep factory reset": same as `factory_reset` but also
/// wipes overlay-history data and the on-disk log directory. We keep
/// the actual overlay-pack projects (the user-built packs) intact —
/// wiping those would feel spooky and the user can do it by hand.
#[tauri::command]
pub fn factory_reset_deep() -> Result<FactoryResetReport, String> {
    let deleted_config = factory_reset_impl(true)?;

    // Wipe log directory (`<local_data>/2-Pyramid/logs/...`).
    let mut logs_deleted = 0u64;
    if let Some(local) = dirs::data_local_dir() {
        let logs_dir = local.join("2-Pyramid").join("logs");
        if logs_dir.exists() {
            match std::fs::remove_dir_all(&logs_dir) {
                Ok(()) => {
                    crate::log_info!("factory_reset_deep: removed logs dir {:?}", logs_dir);
                    logs_deleted = 1;
                }
                Err(e) => crate::log_warn!("factory_reset_deep: failed to remove logs dir: {}", e),
            }
        }
    }

    // overlay_history lives inside settings.json, so it's already gone
    // once `factory_reset_impl` deletes the file. We do nothing extra
    // here — the report field exists for symmetry / future expansion
    // (e.g. if overlay_history ever moves to its own file).

    Ok(FactoryResetReport {
        config_path: deleted_config,
        logs_deleted,
        overlay_history_cleared: true,
    })
}

#[derive(serde::Serialize)]
pub struct FactoryResetReport {
    pub config_path: String,
    /// Number of log directories removed (0 or 1 today — the global
    /// `logs/` dir under `<local_data>/2-Pyramid/`).
    pub logs_deleted: u64,
    /// Always true after a reset since `overlay_history` is part of
    /// `settings.json`.
    pub overlay_history_cleared: bool,
}

/// Shared implementation of the two factory-reset variants. Performs
/// the backup dance + config delete; the `deep` flag is currently a
/// hint for logging but the heavy lifting for the deep path happens
/// in `factory_reset_deep` after this returns.
fn factory_reset_impl(deep: bool) -> Result<String, String> {
    let path = config_path()?;
    let path_str = path.to_string_lossy().to_string();

    // 1) Try to back up the existing config. If it doesn't exist
    //    (first launch), skip silently — nothing to back up.
    if path.exists() {
        if let Err(e) = backup_current_config(&path) {
            crate::log_warn!(
                "factory_reset: backup step failed (continuing with delete): {}",
                e
            );
        }
    } else {
        crate::log_info!(
            "factory_reset: no existing config at {}; skipping backup",
            path_str
        );
    }

    // 2) Delete the live config.
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| {
            crate::log_error!("factory_reset: failed to delete {}: {}", path_str, e);
            format!("Failed to remove config: {}", e)
        })?;
    }
    crate::log_info!(
        "factory_reset(deep={}): config deleted; next launch will show OOBE",
        deep
    );
    Ok(path_str)
}

/// Copy the live settings.json into `backups/settings-YYYYMMDD-HHMMSS.json`
/// and refresh `last_backup.json` so the OOBE import flow can find it.
fn backup_current_config(path: &std::path::Path) -> Result<(), String> {
    let backup_dir = backup_dir()?;
    std::fs::create_dir_all(&backup_dir).map_err(|e| {
        format!("Failed to create backup dir {}: {}", backup_dir.display(), e)
    })?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let backup_file = backup_dir.join(format!("settings-{}.json", stamp));
    std::fs::copy(path, &backup_file).map_err(|e| {
        format!("Failed to copy {} -> {}: {}", path.display(), backup_file.display(), e)
    })?;
    crate::log_info!("factory_reset: backup created at {:?}", backup_file);

    // Update the small pointer file the OOBE flow reads.
    let pointer = last_backup_pointer_path()?;
    let body = serde_json::json!({
        "path": backup_file.to_string_lossy(),
        "created_at": chrono::Local::now().to_rfc3339(),
        "original_path": path.to_string_lossy(),
    });
    std::fs::write(&pointer, serde_json::to_string_pretty(&body).unwrap_or_default())
        .map_err(|e| format!("Failed to write last_backup.json: {}", e))?;
    Ok(())
}

/// Metadata returned to the frontend when OOBE asks "do you want to
/// restore the previous session?". The frontend uses `summary` to
/// render the preview card so the user knows what they're about to
/// restore before committing.
#[derive(serde::Serialize)]
pub struct BackupInfo {
    pub exists: bool,
    pub path: Option<String>,
    pub created_at: Option<String>,
    pub summary: Option<BackupSummary>,
}

#[derive(serde::Serialize)]
pub struct BackupSummary {
    pub user_name: Option<String>,
    pub output_mode: Option<String>,
    pub notification_mode: Option<String>,
    pub source_handling: Option<String>,
    pub open_output_after_convert: Option<bool>,
    pub theme_color: Option<String>,
    pub language: Option<String>,
}

/// Inspect `last_backup.json` (if present) and return a summary the
/// OOBE page can show in the "import previous settings" preview card.
/// We deliberately do NOT include the full settings blob here — only
/// the fields the user can sanity-check at a glance.
#[tauri::command]
pub fn get_last_backup_info() -> Result<BackupInfo, String> {
    let pointer = last_backup_pointer_path()?;
    if !pointer.exists() {
        return Ok(BackupInfo {
            exists: false,
            path: None,
            created_at: None,
            summary: None,
        });
    }
    let raw = std::fs::read_to_string(&pointer)
        .map_err(|e| format!("Failed to read last_backup.json: {}", e))?;
    let v: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse last_backup.json: {}", e))?;
    let path = v.get("path").and_then(|x| x.as_str()).map(String::from);
    let created_at = v.get("created_at").and_then(|x| x.as_str()).map(String::from);

    let summary = path
        .as_deref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .map(|cfg| BackupSummary {
            user_name: cfg.get("user_name").and_then(|x| x.as_str()).map(String::from),
            output_mode: cfg.get("output_mode").and_then(|x| x.as_str()).map(String::from),
            notification_mode: cfg
                .get("notification_mode")
                .and_then(|x| x.as_str())
                .map(String::from),
            source_handling: cfg.get("source_handling").and_then(|x| x.as_str()).map(String::from),
            open_output_after_convert: cfg
                .get("open_output_after_convert")
                .and_then(|x| x.as_bool()),
            theme_color: cfg
                .get("palette")
                .and_then(|p| p.get("theme_color"))
                .and_then(|x| x.as_str())
                .map(String::from),
            language: None, // language lives in localStorage, not the file
        });

    Ok(BackupInfo {
        exists: true,
        path,
        created_at,
        summary,
    })
}

/// Restore the most recent backup as the live settings.json. Used by
/// the OOBE flow when the user picks "import previous settings". We
/// refuse to proceed if no backup pointer exists (caller should have
/// already gated this behind `get_last_backup_info`).
#[tauri::command]
pub fn import_last_backup() -> Result<String, String> {
    let pointer = last_backup_pointer_path()?;
    let raw = std::fs::read_to_string(&pointer)
        .map_err(|e| format!("Failed to read last_backup.json: {}", e))?;
    let v: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse last_backup.json: {}", e))?;
    let backup_path = v
        .get("path")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "last_backup.json missing 'path' field".to_string())?;

    let src = std::path::Path::new(backup_path);
    if !src.exists() {
        return Err(format!(
            "Backup file no longer exists at {}; cannot import",
            src.display()
        ));
    }
    let dest = config_path()?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config dir: {}", e))?;
    }
    std::fs::copy(src, &dest).map_err(|e| {
        format!("Failed to copy backup {} -> {}: {}", src.display(), dest.display(), e)
    })?;
    crate::log_info!("import_last_backup: restored {} -> {}", src.display(), dest.display());

    // The pointer has now served its purpose — delete it so the next
    // OOBE launch doesn't keep offering to re-import the same
    // backup. (The on-disk backup file stays put in `backups/` so the
    // user could still reach it manually.)
    let _ = std::fs::remove_file(&pointer);

    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn update_config(patch: ConfigPatch) -> Result<serde_json::Value, String> {
    // 收敛为一条 OKAY 日志（字段值不值得逐条刷屏；错误路径照常记 Error）
    let changed: Vec<&'static str> = [
        patch.log_redaction.as_ref().map(|_| "log_redaction"),
        patch.performance_mode.as_ref().map(|_| "performance_mode"),
        patch.delete_shaders.as_ref().map(|_| "delete_shaders"),
        patch.convert_item_definitions.as_ref().map(|_| "convert_item_definitions"),
        patch.convert_cit.as_ref().map(|_| "convert_cit"),
        patch.delete_cit.as_ref().map(|_| "delete_cit"),
        patch.generate_content.as_ref().map(|_| "generate_content"),
        patch.write_gen_metadata.as_ref().map(|_| "write_gen_metadata"),
        patch.output_mode.as_ref().map(|_| "output_mode"),
        patch.output_path.as_ref().map(|_| "output_path"),
        patch.palette.as_ref().map(|_| "palette"),
        patch.overlay_history.as_ref().map(|_| "overlay_history"),
        patch.update_channel.as_ref().map(|_| "update_channel"),
        patch.initialized.as_ref().map(|_| "initialized"),
        patch.user_name.as_ref().map(|_| "user_name"),
        patch.notification_enabled.as_ref().map(|_| "notification_enabled"),
        patch.notification_mode.as_ref().map(|_| "notification_mode"),
        patch.source_handling.as_ref().map(|_| "source_handling"),
        patch.open_output_after_convert.as_ref().map(|_| "open_output_after_convert"),
        patch.toast_duration_ms.as_ref().map(|_| "toast_duration_ms"),
        patch.toast_position.as_ref().map(|_| "toast_position"),
        patch.conversion_threads.as_ref().map(|_| "conversion_threads"),
        patch.output_naming.as_ref().map(|_| "output_naming"),
        patch.output_format.as_ref().map(|_| "output_format"),
        patch.ui_style.as_ref().map(|_| "ui_style"),
        patch.theme_mode.as_ref().map(|_| "theme_mode"),
    ]
    .into_iter()
    .flatten()
    .collect();

    let mut cfg = read_config_file()?;
    if let Some(v) = patch.output_mode {
        cfg.output_mode = Some(v);
    }
    if let Some(v) = patch.output_path {
        cfg.output_path = Some(v);
    }
    if let Some(v) = patch.palette {
        cfg.palette = Some(v);
    }
    if let Some(v) = patch.overlay_history {
        cfg.overlay_history = Some(v);
    }
    if let Some(v) = patch.update_channel {
        cfg.update_channel = Some(v);
    }
    if let Some(v) = patch.initialized {
        cfg.initialized = Some(v);
    }
    if let Some(v) = patch.user_name {
        cfg.user_name = Some(v);
    }
    if let Some(v) = patch.notification_enabled {
        cfg.notification_enabled = Some(v);
    }
    if let Some(v) = patch.notification_mode {
        cfg.notification_mode = Some(v);
    }
    if let Some(v) = patch.source_handling {
        cfg.source_handling = Some(v);
    }
    if let Some(v) = patch.open_output_after_convert {
        cfg.open_output_after_convert = Some(v);
    }
    if let Some(v) = patch.toast_duration_ms {
        cfg.toast_duration_ms = Some(v.clamp(4000, 15000));
    }
    if let Some(v) = patch.toast_position {
        cfg.toast_position = Some(v);
    }
    if let Some(v) = patch.conversion_threads {
        cfg.conversion_threads = Some(v.clamp(1, 4));
    }
    if let Some(v) = patch.output_naming {
        // Free-form template with [Name]/[Ver]/[Time]/[Date] placeholders;
        // just cap the length so a runaway paste can't bloat the file.
        let capped: String = v.chars().take(200).collect();
        cfg.output_naming = Some(capped);
    }
    if let Some(v) = patch.output_format {
        // 白名单归一化：只接受 "folder"，其余（含手改出来的怪值）一律落回
        // "zip"——默认行为必须是历史行为，不能让配置里一个拼写错误静默改变
        // 产物形态。
        let normalized = if v == "folder" { "folder" } else { "zip" };
        cfg.output_format = Some(normalized.to_string());
    }
    if let Some(v) = patch.ui_style {
        let normalized = match v.as_str() {
            "frosted" => "frosted".to_string(),
            _ => "glass".to_string(),
        };
        cfg.ui_style = Some(normalized);
    }
    if let Some(v) = patch.theme_mode {
        // 白名单式归一化：非法值一律落回 "system"，而不是存进去等着前端
        // 猜。配置文件是会被手改的，不能假设它总是干净的。
        let normalized = match v.as_str() {
            "light" => "light",
            "dark" => "dark",
            _ => "system",
        };
        cfg.theme_mode = Some(normalized.to_string());
    }
    if let Some(v) = patch.auto_check_update {
        cfg.auto_check_update = Some(v);
    }
    if let Some(v) = patch.log_redaction {
        cfg.log_redaction = Some(v);
    }
    if let Some(v) = patch.performance_mode {
        // 只接受两个已知档位，其余回落 balanced
        let normalized = match v.as_str() {
            "performance" => "performance".to_string(),
            _ => "balanced".to_string(),
        };
        cfg.performance_mode = Some(normalized);
    }
    if let Some(v) = patch.delete_shaders {
        // 不给"归一化"留余地：只有 true/false 两种值，语义就是用户点没点开。
        // 这里**不要**顺手把旧配置迁移成 true —— 默许删除用户数据是不可接受的。
        cfg.delete_shaders = Some(v);
    }
    if let Some(v) = patch.convert_item_definitions {
        cfg.convert_item_definitions = Some(v);
    }
    if let Some(v) = patch.convert_cit {
        cfg.convert_cit = Some(v);
    }
    if let Some(v) = patch.delete_cit {
        // 同上：破坏性选项只接受用户明确点开的值，不做任何"迁移"。
        cfg.delete_cit = Some(v);
    }
    if let Some(v) = patch.generate_content {
        // 普通偏好：只记录用户选择，缺省由调用方按 true 处理。
        cfg.generate_content = Some(v);
    }
    if let Some(v) = patch.write_gen_metadata {
        // 与 delete_* 不同，这里不涉及删除；但同样只记录用户的选择，
        // 缺省（None）由调用方按 true 处理，不在写入时"猜"一个值。
        cfg.write_gen_metadata = Some(v);
    }
    write_config_file(&cfg)?;
    crate::log_info!("OKAY update_config [{}]", changed.join(", "));
    serde_json::to_value(cfg).map_err(|e| format!("Failed to read config: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **旧配置文件里没有这个键时必须读出 `None`，而不是解析失败。**
    ///
    /// 这条不是形式主义：`read_config_file` 对解析失败的处理是
    /// `unwrap_or_default()` —— 一旦 `delete_shaders` 让整份配置解析失败，
    /// 用户会**一次性丢掉所有设置**（主题、输出目录、通知……），而界面上
    /// 只会表现为"设置全没了"。`Option<bool>` 是 serde 里天然可选的字段，
    /// 这个用例把那条性质钉住。
    #[test]
    fn old_config_without_delete_shaders_still_parses() {
        let raw = r#"{"performance_mode":"performance","theme_mode":"dark"}"#;
        let cfg: AppConfig = serde_json::from_str(raw).expect("旧配置必须能解析");
        assert_eq!(cfg.delete_shaders, None);
        // 顺带确认其他字段没有被"顺手"改掉（解析失败回落默认值的反例）
        assert_eq!(cfg.performance_mode.as_deref(), Some("performance"));
        assert_eq!(cfg.theme_mode.as_deref(), Some("dark"));
    }

    /// **前端传 camelCase，Rust 侧是 snake_case**：别名必须两边都收。
    /// 少了 alias 时不会报错，而是**静默不生效**（patch 里的值被忽略，
    /// 用户点了开关、配置却没存下来），所以用断言把两种写法都钉住。
    #[test]
    fn patch_accepts_both_camel_and_snake_case() {
        let camel: ConfigPatch =
            serde_json::from_str(r#"{"deleteShaders":true}"#).expect("camelCase patch");
        assert_eq!(camel.delete_shaders, Some(true));

        let snake: ConfigPatch =
            serde_json::from_str(r#"{"delete_shaders":false}"#).expect("snake_case patch");
        assert_eq!(snake.delete_shaders, Some(false));
    }

    /// 存进文件再读回来是同一个值（配置要能跟着备份/迁移走）。
    #[test]
    fn delete_shaders_survives_a_round_trip() {
        let cfg = AppConfig {
            delete_shaders: Some(true),
            ..AppConfig::default()
        };
        let raw = serde_json::to_string(&cfg).expect("serialize");
        let back: AppConfig = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(back.delete_shaders, Some(true));
    }

    /// **旧配置没有 CIT 三项时：解析不能失败，更不能被"迁移"成删除。**
    ///
    /// 这条比 `delete_shaders` 那条更要紧：三项里有一个是破坏性的。
    /// `read_config_file` 解析失败会回落默认值，而 `delete_cit` 的默认是关；
    /// 但一旦有人把字段写成非 `Option`（或加 `#[serde(default = "true")]`），
    /// 旧配置就会读出 `Some(false)`/`Some(true)` 的**猜测值**——前者悄悄改变产物，
    /// 后者下一次转换直接删掉用户的 CIT。三者都必须是 `None`。
    #[test]
    fn old_config_without_cit_switches_still_parses() {
        let raw = r#"{"performance_mode":"performance","theme_mode":"dark","delete_shaders":true}"#;
        let cfg: AppConfig = serde_json::from_str(raw).expect("旧配置必须能解析");
        assert_eq!(cfg.convert_item_definitions, None, "缺省必须是 None（运行时按 true 处理）");
        assert_eq!(cfg.convert_cit, None, "缺省必须是 None（运行时按 false 处理）");
        assert_eq!(cfg.delete_cit, None, "缺省必须是 None（运行时按 false 处理）");
        assert_eq!(cfg.generate_content, None, "缺省必须是 None（运行时按 true 处理）");
        assert_eq!(cfg.write_gen_metadata, None, "缺省必须是 None（运行时按 true 处理）");
        // 顺带确认别的键没被解析失败连带清空
        assert_eq!(cfg.performance_mode.as_deref(), Some("performance"));
        assert_eq!(cfg.theme_mode.as_deref(), Some("dark"));
        assert_eq!(cfg.delete_shaders, Some(true));
    }

    /// 前端 camelCase / 旧 snake_case 都要能被 patch 接收——少了 alias 不会报错，
    /// 只会**静默不生效**（用户点了开关、配置却没存下来）。
    #[test]
    fn cit_patch_accepts_both_camel_and_snake_case() {
        let camel: ConfigPatch = serde_json::from_str(
            r#"{"convertItemDefinitions":false,"convertCit":false,"deleteCit":true}"#,
        )
        .expect("camelCase patch");
        assert_eq!(camel.convert_item_definitions, Some(false));
        assert_eq!(camel.convert_cit, Some(false));
        assert_eq!(camel.delete_cit, Some(true));

        let snake: ConfigPatch = serde_json::from_str(
            r#"{"convert_item_definitions":true,"convert_cit":true,"delete_cit":false}"#,
        )
        .expect("snake_case patch");
        assert_eq!(snake.convert_item_definitions, Some(true));
        assert_eq!(snake.convert_cit, Some(true));
        assert_eq!(snake.delete_cit, Some(false));
    }

    /// 存进文件再读回来是同一个值（配置要能跟着备份/迁移走）。
    #[test]
    fn cit_switches_survive_a_round_trip() {
        let cfg = AppConfig {
            convert_item_definitions: Some(false),
            convert_cit: Some(false),
            delete_cit: Some(true),
            ..AppConfig::default()
        };
        let raw = serde_json::to_string(&cfg).expect("serialize");
        let back: AppConfig = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(back.convert_item_definitions, Some(false));
        assert_eq!(back.convert_cit, Some(false));
        assert_eq!(back.delete_cit, Some(true));
    }

    /// **`generate_content`：旧配置读出 None（运行时按 true 处理），两种写法都收，能往返。**
    #[test]
    fn generate_content_patch_and_round_trip() {
        let camel: ConfigPatch = serde_json::from_str(r#"{"generateContent":false}"#)
            .expect("camelCase patch");
        assert_eq!(camel.generate_content, Some(false));

        let snake: ConfigPatch = serde_json::from_str(r#"{"generate_content":true}"#)
            .expect("snake_case patch");
        assert_eq!(snake.generate_content, Some(true));

        let old: AppConfig = serde_json::from_str(r#"{"output_mode":"follow"}"#)
            .expect("旧配置必须能解析");
        assert_eq!(old.generate_content, None, "旧配置缺省必须是 None（运行时按 true 处理）");

        let cfg = AppConfig {
            generate_content: Some(false),
            ..AppConfig::default()
        };
        let raw = serde_json::to_string(&cfg).expect("serialize");
        let back: AppConfig = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(back.generate_content, Some(false));
    }

    /// **`write_gen_metadata`：camelCase / snake_case 都收，且能往返。**
    ///
    /// 这条字段的失败形态和 CIT 三项不同：它不删文件，但**静默不生效**同样
    /// 糟糕——用户关掉了「写入转换参数」，下次转换产物里却还有 `2pyr-gen.json`，
    /// 等于承诺没兑现。alias 少了不会报错，只会忽略 patch 里的值，所以钉住。
    #[test]
    fn write_gen_metadata_patch_and_round_trip() {
        let camel: ConfigPatch = serde_json::from_str(r#"{"writeGenMetadata":false}"#)
            .expect("camelCase patch");
        assert_eq!(camel.write_gen_metadata, Some(false));

        let snake: ConfigPatch = serde_json::from_str(r#"{"write_gen_metadata":true}"#)
            .expect("snake_case patch");
        assert_eq!(snake.write_gen_metadata, Some(true));

        let cfg = AppConfig {
            write_gen_metadata: Some(false),
            ..AppConfig::default()
        };
        let raw = serde_json::to_string(&cfg).expect("serialize");
        let back: AppConfig = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(back.write_gen_metadata, Some(false));
    }

    /// **`output_format`：缺省 None、camelCase/snake_case 都收、能往返。**
    ///
    /// 它决定产物形态（zip vs 解压目录）。缺省必须读成 `None`（运行时按 zip 处理），
    /// 这样旧配置文件不会因为新增字段而丢设置；alias 少了则前端切换「文件夹输出」
    /// 时会被静默忽略——用户以为切了、产物却还是 zip，所以也钉住。
    #[test]
    fn output_format_patch_and_round_trip() {
        let camel: ConfigPatch =
            serde_json::from_str(r#"{"outputFormat":"folder"}"#).expect("camelCase patch");
        assert_eq!(camel.output_format.as_deref(), Some("folder"));

        let snake: ConfigPatch =
            serde_json::from_str(r#"{"output_format":"zip"}"#).expect("snake_case patch");
        assert_eq!(snake.output_format.as_deref(), Some("zip"));

        let old: AppConfig = serde_json::from_str(r#"{"output_mode":"follow"}"#)
            .expect("旧配置必须能解析");
        assert_eq!(old.output_format, None, "旧配置缺省必须是 None（运行时按 zip 处理）");

        let cfg = AppConfig {
            output_format: Some("folder".to_string()),
            ..AppConfig::default()
        };
        let raw = serde_json::to_string(&cfg).expect("serialize");
        let back: AppConfig = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(back.output_format.as_deref(), Some("folder"));
    }
}
