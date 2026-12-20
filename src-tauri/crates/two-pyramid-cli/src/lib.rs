//! 无界面转换 CLI：
//! `2-pyramid.exe --convert <路径> [--to <版本>] [--out <目录>] [--report <file.json>] [--folder] [--delete-shaders] [--no-item-definitions] [--cit] [--delete-cit] [--no-content-gen] [--no-gen-metadata]`
//!
//! 另有 `2-pyramid.exe --versions`（列出全部目标标签 + pack_format，供脚本枚举）。
//!
//! 供拖放脚本使用：把资源包（或含资源包的文件夹）拖到脚本上 → 跑完整转换 →
//! 输出**结构化 JSON 报告**（结构分析 + 两个耗时口径 + 逐任务画像 + 体积变化）。
//!
//! 与 GUI 完全同一条管线（`process_zip_timed`），因此报告里的数字可直接用于
//! 性能优化前后的对比。
//!
//! `--folder`：产物为**文件夹**而不是 zip（目录名 = 同名 zip 去 `.zip`）。

use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::Serialize;

use two_pyramid_core::arom::engine::scheduler::TaskTiming;
use two_pyramid_core::{
    analyze_zip, pack_format_label_for_output, process_zip_timed, render_target_versions,
    resolve_target_format, ConversionTiming, PackAnalysis,
};

/// 单个任务的画像条目（报告用）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskProfileEntry {
    task: String,
    tier: String,
    seconds: f32,
    parallel: bool,
}

impl From<TaskTiming> for TaskProfileEntry {
    fn from(t: TaskTiming) -> Self {
        Self {
            task: t.task,
            tier: t.tier.to_string(),
            seconds: (t.seconds * 1000.0).round() / 1000.0,
            parallel: t.parallel,
        }
    }
}

/// 单个资源包的转换结果。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackReport {
    input: String,
    output: Option<String>,
    status: String,
    error: Option<String>,
    input_bytes: Option<u64>,
    output_bytes: Option<u64>,
    /// 纯转换 / 总时间（含 IO）与 IO 分解。
    timing: Option<ConversionTiming>,
    /// 转换前的结构分析（分层/区间/折叠目录/多根）。
    structure: Option<PackAnalysis>,
    /// 逐任务耗时（按耗时降序，**完整列表**，便于分析长尾）。
    task_profile: Vec<TaskProfileEntry>,
    /// 任务画像条目数与耗时合计（秒），用于判断"长尾"占比。
    task_count: usize,
    task_sum_s: f32,
}

/// 整份报告。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConvertReport {
    generated_at: String,
    target_format: u32,
    target_label: String,
    out_dir: Option<String>,
    packs: Vec<PackReport>,
    summary: ReportSummary,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportSummary {
    packs: usize,
    success: usize,
    failed: usize,
    pure_sum_s: f32,
    total_sum_s: f32,
    io_sum_s: f32,
    wall_clock_s: f32,
    input_bytes: u64,
    output_bytes: u64,
}

fn collect_inputs(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        return Err(format!("路径不存在：{}", path.display()));
    }
    let mut packs: Vec<PathBuf> = walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .map(|e| e.path().to_path_buf())
        .filter(|p| {
            let ext = p
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            ext == "zip" || ext == "mcpack"
        })
        .collect();
    packs.sort();
    if packs.is_empty() {
        return Err(format!("目录中没有找到 .zip / .mcpack：{}", path.display()));
    }
    Ok(packs)
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// 产物体积（字节）：文件取 `len`；目录（`--folder` 输出）取递归文件大小之和。
///
/// 报告里的 `outputBytes` 是"产物实际占用"，因此在 folder 模式下必须递归求和，
/// 否则 `metadata(dir).len()` 在 Windows 上返回 0，报告会显示 0 MB 输出。
fn path_size_bytes(path: &Path) -> Option<u64> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.is_file() {
        return Some(meta.len());
    }
    let mut total = 0u64;
    for entry in walkdir::WalkDir::new(path).into_iter().filter_map(Result::ok) {
        if let Ok(m) = entry.metadata() {
            if m.is_file() {
                total = total.saturating_add(m.len());
            }
        }
    }
    Some(total)
}

/// `--versions` 入口：打印全部目标标签 + pack_format。
///
/// 数据源在 `version_converter::supported_target_versions`（`TARGET_LABELS` +
/// `pack_format_label_for_output`），CLI **不另抄一份表**——否则两处会漂移。
pub fn run_versions() -> i32 {
    print!("{}", render_target_versions());
    0
}

/// `--convert` 入口。返回进程退出码。
pub fn run_convert(args: &[String], idx: usize) -> i32 {
    // CLI 是短命进程：临时目录清理交给脱离进程的 rmdir 子进程，
    // 既不等待、也不会留下残留。
    two_pyramid_core::set_cleanup_mode(two_pyramid_core::CleanupMode::Detached);

    let input = match args.get(idx + 1).filter(|v| !v.starts_with("--")) {
        Some(v) => v.clone(),
        None => {
            eprintln!(
                "用法: 2-pyramid.exe --convert <资源包.zip | 目录> [--to <版本|pack_format>] [--out <目录>] [--report <报告.json>] [--folder] [--fast] [--delete-shaders] [--no-item-definitions] [--cit] [--delete-cit] [--no-content-gen] [--no-gen-metadata]\n       2-pyramid.exe --versions"
            );
            return 2;
        }
    };

    let target = match arg_value(args, "--to") {
        Some(spec) => match resolve_target_format(&spec) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("目标版本解析失败：{}", e);
                return 2;
            }
        },
        // 未指定时默认最新 Java 26.4-26.4.1（format 104）
        None => 104,
    };

    // （两次 `cut_gui`，各约 1.5s）。代价是丢失 GUI 切图产物（血条/护甲槽等）。
    let fast = args.iter().any(|a| a == "--fast");
    let run_gui_surgeon = !fast;
    // 破坏性开关，**默认关**：不加这个 flag 时产物与改动前逐字节相同。
    // 与 GUI 转换页的开关共用同一条管线参数（`process_zip_timed` 的最后一个 bool）。
    let delete_shaders = args.iter().any(|a| a == "--delete-shaders");
    // 物品定义 / CIT 三项，与 GUI 转换页同义（默认：物品定义转换开、CIT 转换关、删除关）。
    // 反向 flag 而不是 `--convert-cit=false`：CLI 的布尔开关全部是"出现即生效"，
    // 保持同一种读法，脚本里不会出现两种写法。
    let convert_item_definitions = !args.iter().any(|a| a == "--no-item-definitions");
    // **CIT 转换默认关**（2026-10 A1 止血：附魔条件可能让 1.21.9+ 的物品定义整份
    // 失效 ⇒ 黑紫格，理由见 `native_run::MixedRunOptions::convert_cit`）。
    // 这里用**正向** `--cit` 显式打开：改默认之后，原来的 `--no-cit` 就成了恒等参数。
    let convert_cit = args.iter().any(|a| a == "--cit");
    // 历史脚本兼容：旧版 `--no-cit` 仍被接受（出现即忽略），不报"未知参数"。
    // 不删掉是因为它此前是**默认行为**的反向开关，很多拖放脚本里还留着；
    let _legacy_no_cit_ignored = args.iter().any(|a| a == "--no-cit");
    let delete_cit = args.iter().any(|a| a == "--delete-cit");
    // 内容生成默认开（与 GUI 一致）；`--no-content-gen` 关闭 Architect 的近似生成任务。
    let generate_content = !args.iter().any(|a| a == "--no-content-gen");
    // 2pyr-gen 元数据：与 GUI 默认一致（默认写），`--no-gen-metadata` 关闭。
    // 关闭后产物里不会出现 `2pyr-gen.json`；文件内容与披露见 `legal/EULA.md`。
    let write_gen_metadata = !args.iter().any(|a| a == "--no-gen-metadata");
    // **产物形态**：`--folder` 输出目录；缺省仍是 zip。
    // Bedrock 目标 + `--folder` 由管线层直接报错（不静默改 zip）。
    let folder_output = args.iter().any(|a| a == "--folder");
    let out_dir = arg_value(args, "--out").map(PathBuf::from);
    let report_path = arg_value(args, "--report").map(PathBuf::from);

    let inputs = match collect_inputs(Path::new(&input)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}", e);
            return 2;
        }
    };

    // 进程内阶段计时：转换之外的开销（结构分析、报告写入）一目了然
    let process_start = Instant::now();
    let mut analyze_secs = 0.0f32;
    let mut convert_secs = 0.0f32;

    println!("==> 2-Pyramid CLI 转换");
    println!("    输入：{}（{} 个资源包）", input, inputs.len());
    println!(
        "    目标：{}（pack_format {}）",
        pack_format_label_for_output(target),
        target
    );
    if let Some(dir) = &out_dir {
        println!("    输出目录：{}", dir.display());
    }
    // 产物形态写进横幅：产物是目录还是 zip，用户/脚本先看这里就能确认。
    println!(
        "    输出形态：{}",
        if folder_output {
            "文件夹（--folder）"
        } else {
            "ZIP"
        }
    );
    // 元数据开关也打印出来：产物里多/少一个文件时，用户先看这里就能确认原因。
    // Bedrock 目标（1000）由管线层判掉、不写该文件，横幅必须如实显示
    // "不写（Bedrock 目标）"——否则用户会照着横幅去找一个不存在的文件。
    let gen_meta_banner = if !write_gen_metadata {
        "关闭"
    } else if target == 1000 {
        "不写（Bedrock 目标）"
    } else {
        "写入"
    };
    println!(
        "    2pyr-gen 元数据：{}（CIT 转换：{}，内容生成：{}）",
        gen_meta_banner,
        if convert_cit { "开" } else { "关" },
        if generate_content { "开" } else { "关" }
    );
    println!();

    let wall_start = Instant::now();
    let mut packs: Vec<PackReport> = Vec::new();

    for (i, pack) in inputs.iter().enumerate() {
        let name = pack
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        println!("[{}/{}] {}", i + 1, inputs.len(), name);

        let analyze_start = Instant::now();
        let structure = analyze_zip(pack).ok();
        analyze_secs += analyze_start.elapsed().as_secs_f32();
        if let Some(s) = &structure {
            println!("    结构：{}", s.summary());
            for w in &s.warnings {
                println!("      ! {}", w);
            }
        }
        let input_bytes = std::fs::metadata(pack).ok().map(|m| m.len());

        let convert_start = Instant::now();
        match process_zip_timed(
            &pack.to_string_lossy(),
            target,
            None,
            1.0,
            None,
            out_dir.as_ref().map(|d| d.to_string_lossy().to_string()).as_deref(),
            false,
            true,
            run_gui_surgeon,
            delete_shaders,
            convert_item_definitions,
            convert_cit,
            delete_cit,
            generate_content,
            write_gen_metadata,
            // `--folder` → 目录产物（Java 目标；Bedrock 会明确报错）。
            folder_output,
        ) {
            Ok((output, timing)) => {
                convert_secs += convert_start.elapsed().as_secs_f32();
                // 产物体积：zip 取文件大小；folder 输出取递归文件大小之和。
                let output_bytes = path_size_bytes(Path::new(&output));
                let profile: Vec<TaskProfileEntry> = timing
                    .task_profile
                    .iter()
                    .cloned()
                    .map(TaskProfileEntry::from)
                    .collect();
                let task_count = profile.len();
                let task_sum_s: f32 = profile.iter().map(|t| t.seconds).sum();
                println!(
                    "    ✓ 纯转换 {:.2}s / 总时间 {:.2}s（IO {:.2}s）",
                    timing.pure_s,
                    timing.total_s,
                    timing.extract_s + timing.pack_s
                );
                for t in profile.iter().take(5) {
                    println!(
                        "      · {:<28} {:.2}s{}",
                        t.task,
                        t.seconds,
                        if t.parallel { " (parallel)" } else { "" }
                    );
                }
                if let (Some(a), Some(b)) = (input_bytes, output_bytes) {
                    println!(
                        "    ✓ 体积 {:.2} MB → {:.2} MB",
                        a as f64 / 1048576.0,
                        b as f64 / 1048576.0
                    );
                }
                println!("    ✓ 输出：{}", output);
                println!(
                    "    · 任务画像：{} 个任务，合计 {:.2}s（引擎纯转换 {:.2}s）",
                    task_count, task_sum_s, timing.pure_s
                );
                println!(
                    "    · 管线相位：open {:.2}s · materialize {:.2}s · tasks {:.2}s · direct {:.2}s · harvest {:.2}s · tail {:.2}s · output {:.2}s · other {:.2}s",
                    timing.phases.open_s,
                    timing.phases.materialize_s,
                    timing.phases.tasks_s,
                    timing.phases.direct_s,
                    timing.phases.harvest_s,
                    timing.phases.tail_s,
                    timing.phases.output_s,
                    timing.phases.other_s
                );
                packs.push(PackReport {
                    input: pack.to_string_lossy().to_string(),
                    output: Some(output),
                    status: "success".to_string(),
                    error: None,
                    input_bytes,
                    output_bytes,
                    timing: Some(timing),
                    structure,
                    task_profile: profile,
                    task_count,
                    task_sum_s,
                });
            }
            Err(e) => {
                convert_secs += convert_start.elapsed().as_secs_f32();
                let profile: Vec<TaskProfileEntry> = Vec::new();
                println!("    ✗ 失败：{}", e);
                packs.push(PackReport {
                    input: pack.to_string_lossy().to_string(),
                    output: None,
                    status: "error".to_string(),
                    error: Some(e),
                    input_bytes,
                    output_bytes: None,
                    timing: None,
                    structure,
                    task_profile: profile,
                    task_count: 0,
                    task_sum_s: 0.0,
                });
            }
        }
        println!();
    }

    let wall = wall_start.elapsed().as_secs_f32();
    let process_wall = process_start.elapsed().as_secs_f32();
    let success = packs.iter().filter(|p| p.status == "success").count();
    let pure_sum: f32 = packs
        .iter()
        .filter_map(|p| p.timing.as_ref())
        .map(|t| t.pure_s)
        .sum();
    let total_sum: f32 = packs
        .iter()
        .filter_map(|p| p.timing.as_ref())
        .map(|t| t.total_s)
        .sum();
    let io_sum: f32 = packs
        .iter()
        .filter_map(|p| p.timing.as_ref())
        .map(|t| t.extract_s + t.pack_s)
        .sum();
    let input_bytes: u64 = packs.iter().filter_map(|p| p.input_bytes).sum();
    let output_bytes: u64 = packs.iter().filter_map(|p| p.output_bytes).sum();

    let summary = ReportSummary {
        packs: packs.len(),
        success,
        failed: packs.len() - success,
        pure_sum_s: (pure_sum * 100.0).round() / 100.0,
        total_sum_s: (total_sum * 100.0).round() / 100.0,
        io_sum_s: (io_sum * 100.0).round() / 100.0,
        wall_clock_s: (wall * 100.0).round() / 100.0,
        input_bytes,
        output_bytes,
    };

    println!("================ 汇总 ================");
    println!(
        "资源包：{} 个（成功 {}，失败 {}）",
        summary.packs, summary.success, summary.failed
    );
    println!(
        "纯转换时间合计：{:.2}s ｜ 总时间合计（含 IO）：{:.2}s ｜ IO {:.2}s",
        summary.pure_sum_s, summary.total_sum_s, summary.io_sum_s
    );
    println!("墙钟时间：{:.2}s", summary.wall_clock_s);
    // 外部用 PowerShell `Start-Process -Wait` 计时会**每次虚增 2.4–2.7s**
    println!("  （外部计时请用同步方式：Start-Process -Wait 会虚增约 2.5s，以进程内数为准）");
    if summary.input_bytes > 0 {
        println!(
            "体积：{:.2} MB → {:.2} MB",
            summary.input_bytes as f64 / 1048576.0,
            summary.output_bytes as f64 / 1048576.0
        );
    }

    let report = ConvertReport {
        generated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        target_format: target,
        target_label: pack_format_label_for_output(target).to_string(),
        out_dir: out_dir.map(|d| d.to_string_lossy().to_string()),
        packs,
        summary,
    };

    if let Some(path) = report_path {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(&report) {
            Ok(text) => match std::fs::write(&path, text) {
                Ok(()) => println!("\n报告已写入：{}", path.display()),
                Err(e) => eprintln!("报告写入失败：{}", e),
            },
            Err(e) => eprintln!("报告序列化失败：{}", e),
        }
    }

    // 阶段耗时：区分"转换"与"转换之外"（结构分析、报告写入、进程自身开销）。
    // 注意：临时目录清理默认交给脱离进程的 rmdir 子进程，不计入本行，
    // 因此某些外壳（会等待整个进程树）测到的墙钟会比这里更长。
    println!("阶段耗时：结构分析 {:.2}s · 转换 {:.2}s · 其他 {:.2}s = 进程内 {:.2}s",
        analyze_secs,
        convert_secs,
        (process_wall - analyze_secs - convert_secs).max(0.0),
        process_wall
    );

    if report.summary.failed > 0 { 1 } else { 0 }
}

/// CLI 退出前不做任何等待：清理已交给**脱离本进程**的 `rmdir` 子进程，
/// 进程立刻返回，删除在后台继续完成（因此也不会有临时目录残留）。
pub fn finish_pending_cleanups() {
    // 若仍有后台线程模式的清理在跑（例如模式被环境变量改过），最多等 3 秒
    if two_pyramid_core::pending_cleanups() == 0 {
        return;
    }
    let _ = two_pyramid_core::wait_for_cleanups(std::time::Duration::from_secs(3));
}

// ── 只读 CLI（从主程序迁入，供 2-pyramid 与 2-pyramid-cli 共用）────────────

pub fn run_analyze(path: &str) -> i32 {
    use two_pyramid_core::{analyze_dir, analyze_zip};

    let target = std::path::Path::new(path);
    if !target.exists() {
        eprintln!("路径不存在: {}", path);
        return 1;
    }

    if target.is_file() {
        return match analyze_zip(target) {
            Ok(report) => {
                println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
                eprintln!("[analysis] {}", report.summary());
                0
            }
            Err(e) => {
                eprintln!("分析失败: {}", e);
                1
            }
        };
    }

    // 目录：收集所有压缩包（含子目录）
    let mut packs: Vec<std::path::PathBuf> = Vec::new();
    for entry in walkdir::WalkDir::new(target).into_iter().filter_map(Result::ok) {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "zip" || ext == "mcpack" {
            packs.push(p.to_path_buf());
        }
    }
    packs.sort();

    if packs.is_empty() {
        // 目录本身可能就是一个解压后的包
        return match analyze_dir(target) {
            Ok(report) => {
                println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
                0
            }
            Err(e) => {
                eprintln!("分析失败: {}", e);
                1
            }
        };
    }

    let mut failures = 0usize;
    let mut reports = Vec::new();
    for p in &packs {
        match analyze_zip(p) {
            Ok(report) => {
                eprintln!("[analysis] {} -> {}", p.display(), report.summary());
                reports.push(report);
            }
            Err(e) => {
                failures += 1;
                eprintln!("[analysis] {} -> 失败: {}", p.display(), e);
            }
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&reports).unwrap_or_default()
    );
    eprintln!(
        "[analysis] 共 {} 个包，成功 {}，失败 {}",
        packs.len(),
        packs.len() - failures,
        failures
    );
    if failures > 0 { 1 } else { 0 }
}

/// 输出对比 CLI：`2-pyramid.exe --pack-diff <A> <B> [--strict] [--json <out>]`
///
/// 质量闸门：比较两个转换产物是否内容等价。默认判定「PNG 像素相同但编码不同」
/// 为可接受；`--strict` 要求字节级完全一致。退出码 0 = 通过，1 = 有内容差异。
pub fn run_pack_diff(args: &[String], idx: usize) -> i32 {
    use two_pyramid_core::pack_diff::{diff_containers, render_report};

    let a = match args.get(idx + 1) {
        Some(v) => v.clone(),
        None => {
            eprintln!("用法: 2-pyramid.exe --pack-diff <A.zip|目录> <B.zip|目录> [--strict] [--json <out>]");
            return 2;
        }
    };
    let b = match args.get(idx + 2).filter(|v| !v.starts_with("--")) {
        Some(v) => v.clone(),
        None => {
            eprintln!("缺少第二个产物路径");
            return 2;
        }
    };
    let strict = args.iter().any(|a| a == "--strict");
    let json_out = args
        .iter()
        .position(|a| a == "--json")
        .and_then(|i| args.get(i + 1))
        .cloned();

    match diff_containers(std::path::Path::new(&a), std::path::Path::new(&b)) {
        Ok(report) => {
            if let Some(path) = json_out {
                if let Ok(text) = serde_json::to_string_pretty(&report) {
                    let _ = std::fs::write(&path, text);
                    eprintln!("[diff] JSON 报告已写入 {}", path);
                }
            }
            println!("{}", render_report(&report, strict));
            if report.passed(strict) { 0 } else { 1 }
        }
        Err(e) => {
            eprintln!("对比失败: {}", e);
            1
        }
    }
}
