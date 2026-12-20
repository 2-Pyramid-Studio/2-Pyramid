//! 2-Pyramid 独立 CLI：只依赖 `two-pyramid-core`，不启动 GUI。
//!
//! 与主程序的 `--pack-diff` / `--versions` / `--convert` / `--analyze` 使用同一套
//! 实现；主程序以库方式调用本 crate，独立二进制用于脚本与 CI。

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    two_pyramid_core::gen_metadata::set_generator_info(
        env!("CARGO_PKG_VERSION"),
        option_env!("BUILD_NUMBER").unwrap_or("dev"),
    );

    if let Some(idx) = args.iter().position(|a| a == "--pack-diff") {
        std::process::exit(two_pyramid_cli::run_pack_diff(&args, idx));
    }

    if args.iter().any(|a| a == "--versions") {
        let code = two_pyramid_cli::run_versions();
        two_pyramid_core::flush_logs();
        std::process::exit(code);
    }

    if let Some(idx) = args.iter().position(|a| a == "--convert") {
        let code = two_pyramid_cli::run_convert(&args, idx);
        two_pyramid_cli::finish_pending_cleanups();
        two_pyramid_core::flush_logs();
        std::process::exit(code);
    }

    if let Some(idx) = args.iter().position(|a| a == "--analyze") {
        let target = args.get(idx + 1).cloned().unwrap_or_default();
        if target.is_empty() {
            eprintln!("用法: 2-pyramid-cli --analyze <zip 或目录>");
            std::process::exit(2);
        }
        let code = two_pyramid_cli::run_analyze(&target);
        two_pyramid_core::flush_logs();
        std::process::exit(code);
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "2-Pyramid CLI\n\
             \n  --versions                         列出全部目标版本\n\
             \n  --analyze <zip|目录>               只读结构分析\n\
             \n  --convert <zip|目录> [--to <版本>] [--out <目录>] [--report <file>] [--folder]\n\
             \n  --pack-diff <A> <B> [--strict] [--json <out>]\n"
        );
        return;
    }

    eprintln!(
        "用法: 2-pyramid-cli --versions | --analyze <zip|目录> | --convert <zip|目录> [--to <版本>] [--out <目录>] [--report <file>] [--folder] | --pack-diff <A> <B>"
    );
    std::process::exit(2);
}
