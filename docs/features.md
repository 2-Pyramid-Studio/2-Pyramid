# 2-Pyramid 完整功能矩阵

> 依据：桌面端 2.208.0 之后的当前主分支（已移除 Foray）/ Android 2.9.0；只列已实现能力。桌面下一版发布时如行为有变化，以对应 Release Notes 为准。
> 状态：**稳定** = 已验证并默认可用；**可选** = 用户开关或命令显式启用；**实验性** = 功能未完成，不保证结果；**移除** = 不再提供。
> 官网页面：<https://2pyr.win/features>。首页只做能力摘要，本页是完整清单与边界。

## 1. 版本范围与转换方向

| 能力 | 状态 | 说明 |
|---|---|---|
| Java 版本互转 | 稳定 | 27 个 Java 目标区间，覆盖 1.6–26.4.1；任意两个区间之间按版本图选择路径，支持升版与降版 |
| 最新目标 26.4–26.4.1 | 稳定 | 合并目标 `26.4-26.4.1`，`pack_format` 104；目标 ≥69 按 `min_format` / `max_format` 写入，保留 `overlays` / `filter` |
| Java → Bedrock（j2b） | 实验性 | 先转到 Java 26.4–26.4.1（format 104），结构重组后输出 `.mcpack` |
| Bedrock → Java（b2j） | 实验性 | 读取 `.mcpack` / 基岩 zip，先落到 format 104 树，再转到目标 Java 区间，输出 `.zip` |
| 总目标数量 | 稳定 | 27 个 Java 目标区间 + Bedrock（1000）= 28 个 |
| 批量转换 | 稳定 | 一次选择或拖入多个资源包，按性能档位并行处理 |
| ZIP / 文件夹输入 | 稳定 | 支持 `.zip`、`.mcpack` 与资源包目录；目录可递归查找包 |
| ZIP / 文件夹输出 | 稳定 | ZIP 使用最高 DEFLATE 级别；文件夹输出仅 Java 目标，同名目录已存在时报错、不覆盖 |
| 输出命名模板 | 稳定 | `[Ver]` / `[Name]` / `[Time]` / `[Date]` 占位符自由组合；再转换时替换旧版本前缀 |
| 目录规整防呆 | 稳定 | 嵌套 `pack.mcmeta` 提升到根目录；内容合法的 `pack.mcmeta.txt` 等恢复为标准文件名 |

## 2. Java 转换内容

| 类别 | 已实现能力 |
|---|---|
| 方块与物品 | 方块 / 物品重命名与路径映射；旧版本目录结构清理；旧版物品 / 方块资源让位 |
| 模型与方块状态 | 1.9–1.12 未修改的旧原版 `models/**`、`blockstates/**` 按规范化 JSON 指纹识别并停用；作者修改的、目标没有原生替代的保留并记日志 |
| 盔甲模型 | 按目标版本适配盔甲模型与贴图层级 |
| 物品定义（1.21.4+） | 旧 `models/item/*.json` 的 `overrides` + `CustomModelData` 迁为 `assets/<ns>/items/<name>.json` |
| OptiFine CIT | `optifine/cit/**`、`mcpatcher/cit/**` 迁移为物品定义分支；支持 CMD、附魔名 + 等级、`hand=` 双手上下文、弓 / 弩多状态贴图、`damage=` 绝对值 / 区间条件；无法表达的条件跳过并记录 |
| 动态贴图 | 老版 `{"animation": {}}` 的 `.png.mcmeta` 按贴图尺寸推导帧数，改写为高版本 `frametime` + `interpolate` |
| 纹理自检 | JPEG 内容但命名为 `.png` 的贴图解码重编码为真 PNG；1.6–1.8 旧包升级时清理大面积、触边、alpha=1–2 的假透明背景 |
| 图层修复 | 可选：恢复历史 9 条像素规则，处理透明层导致的边缘异常；默认关，开启才改写 PNG 像素 |
| GUI / HUD | 箱子与容器界面、创造 / 生存背包、马匹界面、酿造台、锻造台 / 村民界面、机械 / 工作台 UI、标签页、滑块、副手槽、`cut_gui` 图集切分、`overlay_icons` 等按版本边适配 |
| 物品细节 | 时钟 / 指南针状态、附魔光效、粒子、告示牌及告示牌实体、字体目录与旧结构清理等 |
| 字体与旧结构 | 字体目录、旧马匹目录、旧附魔光效等按版本规则清理 |
| 反向转换 | 绝大多数任务有 reverse 配对，支持降级；例外见「6. 边界」 |
| Java 着色器 | **不做版本适配**：`shaders/`、`post_effect/` 原样保留，不删除、不改写 |

## 3. 内容生成（Architect）

升级时可按包内已有贴图**近似生成**目标版本新增内容；默认开启，转换页可关闭，CLI 用 `--no-content-gen`。

| 类别 | 已实现能力 |
|---|---|
| 生成器范围 | 船、熔炉、鱼桶、弩、药箭、雪桶、铜 / 下界合金（块、锭、工具、盔甲模型）、红木 / 樱花 / 竹 / 苍白橡木 / 杨木板、滞留药水、潜影盒界面、锻造台界面、风弹状态效果图标等 |
| 作者文件保护 | 生成器逐目标检查：已有作者贴图及 `.mcmeta` 跳过并计入 `skipped`；缺失目标继续生成；船生成额外保护已有船变体与 `spruce_boat.png` |
| 风弹贴图 | 1.21 风弹（`wind_charge`）贴图不再自动生成；反向任务不再删除它们 |
| 生成物性质 | 近似贴图，不是原版资源；需要 1:1 原版观感时请用目标版本原版资源替换或关闭内容生成 |
| 停止生成 | 关闭「内容生成」后只做版本与结构转换，缺少的新内容贴图由目标版本原版补齐 |

## 4. 转换选项

桌面转换页提供 6 个开关；`2pyr-gen.json` 记录其中 5 个转换选项（不含「写入转换参数文件」本身）。

| 开关 | 默认 | 作用 | CLI |
|---|---|---|---|
| 图层修复（`fix_alpha_layers`） | 关 | 开启才执行透明层像素修复 | 无独立 CLI 参数 |
| 内容生成（`generate_content`） | 开 | 关闭后跳过近似内容生成器 | `--no-content-gen` |
| 物品定义升级（`convert_item_definitions`） | 开 | 生成 1.21.4+ 物品定义；仅影响目标 ≥46 | `--no-item-definitions` |
| OptiFine CIT 转换（`convert_cit`） | 关 | 迁移 CIT 条件；待实机验证，默认不生成 | `--cit` |
| 彻底删除 CIT（`delete_cit`） | 关 | 删除 CIT 源目录，破坏性，优先于转换 | `--delete-cit` |
| 写入转换参数文件（`write_gen_metadata`） | 开 | Java 目标根目录写 `2pyr-gen.json`；Bedrock 目标不写 | `--no-gen-metadata` |

`2pyr-gen.json` 记录：源 / 目标 `pack_format`、程序版本与 BUILD、5 个转换选项、UTC 时间；不含路径 / 用户名；Minecraft 客户端不读取。默认开启，可在转换页关闭。

## 5. 覆盖包制作（Overlay）

| 能力 | 说明 |
|---|---|
| 母包叠加 | 选择任意资源包作为母包，在不修改原包的前提下叠加自定义覆盖包 |
| 项目管理 | 新建、打开、删除覆盖包项目；最近修改排序；项目列表 |
| 分享码 | 导出 / 导入 `2PYR-` 分享码（兼容旧 `HRCN` 分享码）；配置在本地生成与导入 |
| 物品名称 | 读取语言文件，自定义物品显示名称，支持 Minecraft 样式代码预览 |
| 物品大小 | 调节手持与地面显示比例，支持放大 / 缩小 |
| 视觉与渲染 | 背包无阴影、实体描边、自定义附魔闪光等增强 |
| 模板资源 | 附带大物品模型、轮廓 / 渐变 / 彩虹描边、附魔光效、背包 / 名称标签等 Overlay 模板与语言文件 |
| 打包 | 将项目打包为可加载的资源包 ZIP |

Overlay 的渲染增强可以包含自带 shader 模板；它与转换期的「着色器适配」是两件事。

## 6. 桌面端工作流与体验

| 类别 | 已实现能力 |
|---|---|
| 首次使用 | OOBE 分步引导；中 / 英双语界面；法律全文查看 |
| 外观 | 浅色 / 深色 / 跟随系统；主题色；自定义背景（自动提取主题色）；玻璃 / 磨砂控件样式 |
| 动效 | 页面切换交叉淡入淡出 + 模糊；可设开启 / 跟随系统 / 关闭；动画速率慢 / 标准 / 快 |
| 转换流程 | 四步工作台（选择源 → 目标与选项 → 转换 → 结果）；拖拽 / 文件选择 / 文件夹选择；批量队列；进度与取消；结果报告与耗时 |
| 输出与源包 | 固定目录或跟随源包；输出格式 ZIP / 文件夹；转换后打开输出目录；原包处理：询问 / 保留 / 删除 |
| 历史与记录 | 转换历史；通知（系统通知 / 应用内提醒 / 两者）；通知位置与时长 |
| 性能 | 平衡 / 性能两档；实时显示核数、线程预算、并发包数 |
| 文件选择 | 系统对话框，或可选的实验性应用内文件浏览器 |
| 配置与恢复 | 设置持久化、配置备份与恢复、清除配置 / 深入清理、工厂重置回 OOBE |
| 开发者工具 | 开发者模式、动作记录、日志导出（脱敏 Windows 用户名 / 机器名 / IP / 邮箱 / API Key 等）、日志级别 |
| 安装与更新 | 自研 HKCU 免管理员安装器；可选桌面 / 开始菜单快捷方式；覆盖更新保留用户数据；独立更新页（下载进度、重试、校验）；Safe / Stable / Beta 渠道；Beta 可并存；MSIX / Microsoft Store 包 |
| 安装包校验 | 默认强制 SHA-256；仅在校验文件缺失 / 不可达时可由用户显式跳过当次校验；哈希不匹配永不提供跳过 |
| 网络边界 | 完全本地转换；仅更新检查与下载访问 GitHub 官方源；无账号、无遥测 |

## 7. 自动化、库与诊断

| 类别 | 已实现能力 |
|---|---|
| 主程序无界面模式 | `--convert <包\|目录>`、`--versions`、`--analyze <包\|目录>`、`--pack-diff <A> <B> [--strict]` |
| 转换报告 | `--report` 输出结构化 JSON：结构分析、纯转换 / 总时间、逐任务耗时、体积变化 |
| 转换 CLI 参数 | `--to`、`--out`、`--folder`、`--fast`、`--no-item-definitions`、`--cit`、`--delete-cit`、`--no-content-gen`、`--no-gen-metadata` |
| 独立 CLI | `two-pyramid-cli` 只依赖 `two-pyramid-core`，不启动 Tauri / WebView；`--versions` / `--analyze` / `--convert` / `--pack-diff` |
| 辅助脚本 | `tools/convert-report.bat`（拖放转换 + 报告）、`tools/benchmark/index.html` 性能基准页 |
| Rust 库 | 纯 Rust crate `two-pyramid-core`；`Engine` 支持 `probe` / `analyze` / `plan` / `convert` / `convert_with` / `convert_batch`；`PlanInfo.edges`、输出命名、日志开关、进度事件、协作式取消 `CancelToken` |
| C ABI | `two-pyramid-ffi`：JSON 协议、C 头文件、进度回调、取消令牌、批量；`tp_api_version() == 1` |
| Python 绑定 | `bindings/python` 的 ctypes 封装：`Engine`、`CancelToken`、`TwoPyramidError` |
| 资源策略 | `embed-assets` 内嵌 80 个 UImage 文件；FFI / CLI 默认自带，应用优先使用安装目录资源；生成器版本 / BUILD 可宿主注入 |
| 测试与质量 | 核心单测、`--pack-diff` 像素 / JSON / 字节级对比、GitHub Actions CI（Windows：前端构建 + workspace 测试 + 二进制检查） |

## 8. Android 端

Android 是独立应用（当前 2.9.0 / BUILD 29000），引擎同步桌面 **2.207.0**，不是桌面版的全部功能移植。

| 类别 | 已实现能力 |
|---|---|
| 转换 | 28 个目标（27 Java + Bedrock）；6 个转换开关；Java 着色器原样保留；无着色器适配 / 删除 |
| 内容与质量 | 与桌面 2.207.0 同源的 A-ROM 内核、旧原版模型停用、纹理自检、作者贴图保护、内容生成、物品定义与 CIT（默认关）、CIT 伤害 / 弩多状态 |
| 输出 | 只输出 ZIP 到固定的 SAF 输出目录；无文件夹输出、无 CLI / C ABI / 分析页；arm64-v8a |
| 构建 | Pure（无 INTERNET 权限、无 updater 代码）与 Net（可选、仅手动的更新组件）两个 APK；同一包名 `com.two.pyramid.converter`；Android 12+ |
| 体验 | 5 步 OOBE；App 内 6 份法律全文（中 / 英）；Editorial Paper / Stage 排版；全页面动效与界面动画三档；主题 / 强调色 |
| 更新 | Net 构建从 `2-Pyramid-For-Android` GitHub Releases 检查更新（仅 Stable / Safe） |
| 未移植 | Overlay 制作、独立 core 库 / CLI / C ABI、桌面文件浏览器 / 通知 / 性能档位 UI / 日志脱敏等桌面专属能力；无 Foray |

## 9. 已移除 / 不支持

| 项目 | 状态 | 说明 |
|---|---|---|
| Foray 工作台 / AI 分析 / Editor Mode | 移除 | 页面、命令、AI 配置、API Key 存储与相关文档已清理；不再读取或写入 Foray AI 配置。旧 `~/.2pyr/foray-ai.json` 不会被自动删除，如曾存过 Key 请手动清理 |
| 转换期着色器适配 / 删除 shaders | 移除 | Java 转换原样保留 `shaders/` / `post_effect/`，不做版本改写；Bedrock 转换仍剥离 Java-only 目录 |
| 从零重绘美术资源 | 不支持 | 只按版本规则做结构 / 尺寸 / 布局 / 调色等转换，不替代美术创作 |
| 1:1 原版新增内容 | 不支持 | 升级时新增内容是近似生成；需要原版观感请用原版资源或关闭内容生成 |
| 四项正向 UI 操作的反向还原 | 不支持 | `cut_gui`、`fix_horse_ui`、`overlay_icons`、`fix_ui_sub_hand` 降级时不还原（无法从产物反推原状） |
| 物品定义 / CIT 的反向删除 | 不支持 | 降级不删除已生成的 `items/*.json`、`models/cit/`、`textures/cit/`，也不生成旧版 overrides |
| Bedrock 稳定性 | 实验性 | j2b / b2j 未完成且存在严重问题，仅用于测试；平台独有内容按方向剥离，不做 Java model ↔ Bedrock geometry |
| 文件夹输出覆盖 | 不支持 | 同名输出目录已存在时报错，不覆盖用户数据；Bedrock 目标不支持文件夹输出 |
| ZIP 字节级稳定指纹 | 不支持 | 相同内容在不同版本的 ZIP 压缩字节可能不同；`--pack-diff --strict` 会报告压缩差异 |
| 默认记录完整 Info 日志 | 不支持 | 发行版默认只写 Warn / Error；需要完整日志时在开发者模式中开启 |
| 后台 / 自动联网 | 部分支持 | 转换全程离线；仅 GitHub 更新检查与下载联网，自动检查可关闭 |
