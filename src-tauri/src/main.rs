// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    // 产物元数据里的 generator_version / generator_build 跟随宿主版本，
    // 而不是核心 crate 自己的版本号。
    two_pyramid_lib::gen_metadata::set_generator_info(
        env!("CARGO_PKG_VERSION"),
        env!("BUILD_NUMBER"),
    );

    // （右键菜单静默转换入口已移除 —— 安装器不再注册 .zip 右键菜单）

    // 输出对比（质量闸门）：只读，不启动 GUI
    if let Some(idx) = args.iter().position(|a| a == "--pack-diff") {
        std::process::exit(two_pyramid_cli::run_pack_diff(&args, idx));
    }

    // 目标版本清单（脚本/用户查可用 --to 取值）：只读，不启动 GUI。
    // 放在 `--convert` 之前：`--versions` 经常和 `--convert` 一起被脚本探测，
    // 但两者语义互斥，`--versions` 优先。
    if args.iter().any(|a| a == "--versions") {
        let code = two_pyramid_cli::run_versions();
        two_pyramid_lib::flush_logs();
        std::process::exit(code);
    }

    // 无界面转换（拖放脚本用）：跑完整管线并输出 JSON 报告
    if let Some(idx) = args.iter().position(|a| a == "--convert") {
        let code = two_pyramid_cli::run_convert(&args, idx);
        two_pyramid_cli::finish_pending_cleanups();
        // std::process::exit 不跑析构函数：必须显式 flush，否则日志尾部丢失
        two_pyramid_lib::flush_logs();
        std::process::exit(code);
    }

    // 结构分析 CLI：只读分析，不启动 GUI
    if let Some(idx) = args.iter().position(|a| a == "--analyze") {
        let target = args.get(idx + 1).cloned().unwrap_or_default();
        if target.is_empty() {
            eprintln!("用法: 2-pyramid.exe --analyze <zip 或目录>");
            std::process::exit(2);
        }
        std::process::exit(two_pyramid_cli::run_analyze(&target));
    }

    // 检查是否有 --nogui 参数
    if args.contains(&"--nogui".to_string()) {
        // 启动无头模式
        let ver = env!("CARGO_PKG_VERSION");
        let build = env!("BUILD_NUMBER");
        let stamp = format!("{}+{}", ver, build);
        eprintln!("[2-Pyramid {}]Checking Environment.....", stamp);
        eprintln!("[2-Pyramid {}]Checked Successfully, Starting 2-Pyramid Conversion Engine", stamp);
        eprintln!("[2-Pyramid {}]Processing NGUI Conifg", stamp);
        eprintln!("[2-Pyramid {}]Loaded Setting Module", stamp);
        eprintln!("[2-Pyramid {}]Loaded Minecraft ResourcePack Convert Module", stamp);
        eprintln!("[2-Pyramid {}]All Prepared", stamp);
        eprintln!("[2-Pyramid {}]Launched 2-Pyramid {} NGUI Successfully", stamp, stamp);
        eprintln!("Time:%time_total_start%");
        eprintln!("Help Doc");
        eprintln!("--convert [location] [Version]");
        eprintln!("--setting");
        eprintln!("--exit");
        eprintln!("");
        eprintln!("Welcome To 2-Pyramid！（NGUI Demo）");
        eprintln!("Please type your command");
        eprintln!(">>");

        // 这里可以添加命令行交互逻辑
    } else {
        // 正常启动 GUI 模式
        two_pyramid_lib::run()
    }
}
