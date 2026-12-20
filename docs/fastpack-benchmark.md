# 2-Pyramid CLI vs Fast-Pack CLI 黑盒基准

> 状态：脚本已入库；本文记录方法、约束与结果位置。结果必须用**双方 release CLI** 在相同输入上运行后再填写，不能从开发构建推断。

## 原则

- Fast-Pack 只作为黑盒二进制执行；**不复制**其源码、内置数据、资产或界面。
- 两边使用同一输入包、同一目标版本、相同机器、相同磁盘与相同是否冷缓存；每次使用全新的输出目录。
- 报告同时给出 wall-clock、输出是否存在、输出体积；2-Pyramid 另保存 `--report` JSON（含阶段耗时 / 任务画像）。
- 不把“任务集不同”伪装成“同等能力更快”：Fast-Pack 的 Java 兼容表更深，2-Pyramid 有 Java ↔ Bedrock、GUI 切图与不同任务集；结果只代表本次输入与目标。
- 建议重复 5 次，记录中位数 / 最小 / 最大；至少包含一个小包、一个 64x 中包、一个 256x / 多文件大包，以及一次降级。

## 脚本

`tools/benchmark/fastpack_compare.py`

```powershell
python tools\benchmark\fastpack_compare.py `
  --pack path\to\pack.zip `
  --target 1.21.4 `
  --two-pyramid-cli src-tauri\target\release\2-pyramid-cli.exe `
  --fast-pack-cli path\to\fast-pack-cli.exe `
  --runs 5 `
  --out tools\benchmark\fastpack-result.json
```

两边命令：

- 2-Pyramid：`--convert <pack> --to <target> --out <fresh-dir> --report <json>`
- Fast-Pack：`<pack> <fresh-zip> --to <target> --quiet --report-json <json>`

输出 JSON 记录每轮 `elapsed_s` / `output_exists` / `output_bytes` / 报告路径，以及 5 轮摘要。

## 结果记录

运行后建议在 `docs/` 记录：

- 日期、机器（CPU / 内存 / 磁盘）、系统、Rust 版本；
- 输入包来源与文件数 / 体积（不要提交可能带版权的测试包到仓库）；
- 双方二进制版本 / commit；
- 目标版本、输出形态；
- 每轮结果与中位数；
- 是否通过 `--pack-diff`（仅 2-Pyramid）或人工结构检查；
- 已知差异与不能对比的能力。

### 2026-12-20 合成冒烟结果（不是最终结论）

环境：Ryzen 9 7845HX / 24 线程 / 31.2 GB / Windows 11 / rustc 1.92.0；双方 release CLI。

输入：仓库外合成的 602 文件资源包（154,984 字节，源 `pack_format=15`，目标 Java 1.21.4 / 46；500 张 block + 100 张 item 随机 16×16 PNG）。

| 工具 | 3 轮中位数 | 最小 / 最大 | 成功 | 输出体积 |
|---|---:|---:|---:|---:|
| 2-Pyramid CLI（2.206.0） | 0.314 s | 0.309 / 0.331 s | 3/3 | 158,657 B |
| Fast-Pack CLI（1.3.26） | 0.168 s | 0.165 / 0.171 s | 3/3 | 514,452 B |

2-Pyramid 单轮报告（代表性）：`pureS=0.048s`，`totalS=0.206s`，其中 `extractS=0.157s`、`pipelineS=0.046s`；抽任务画像 7 项，`cut_gui` / `adapt_java_shaders` 等任务在列。

**重要限制**：这不是同能力比较。Fast-Pack 报告称本轮额外生成 269 个协议物品资源，Fast-Pack 的输出也更大（514 KB vs 158 KB）；两边的 Java 兼容任务集并不相同。此数据只证明“同一输入两边都能跑”的冒烟流程和脚本可用，不能据此下“谁更快”的最终结论。完整的 64x / 256x / 降级 / 多文件矩阵仍需在自有测试素材上补齐。

本仓库不在 CI 中自动下载或构建 Fast-Pack；基准是手动、可复现的维护者流程。
