# two-pyramid-cli

只依赖 `two-pyramid-core` 的独立无界面 CLI；不启动 Tauri / WebView。

主程序 `2-pyramid` 仍复用本 crate 的库函数来支持 `--convert` / `--analyze` / `--pack-diff` / `--versions`；独立二进制用于脚本、CI 和不带 GUI 的环境。

## 构建 / 运行

```bash
cd src-tauri
cargo build -p two-pyramid-cli
cargo run -p two-pyramid-cli -- --versions
```

产物：`2-pyramid-cli`（Windows 为 `2-pyramid-cli.exe`）。

## 子命令

```text
--versions                                          列出全部目标版本
--analyze <zip|目录>                                只读结构分析
--convert <zip|目录> [--to <版本>] [--out <目录>] [--report <file>] [--folder]
--pack-diff <A> <B> [--strict] [--json <out>]
```

`--convert` 的开关与主程序一致：`--fast`、`--delete-shaders`、`--no-item-definitions`、`--cit`、`--delete-cit`、`--no-content-gen`、`--no-gen-metadata`。

独立 CLI 的生成器版本是自身 `CARGO_PKG_VERSION`，构建号默认 `dev`；主程序调用时由主程序注入自己的版本 / BUILD。
