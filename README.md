<!-- markdownlint-disable MD033 MD036 -->

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./src/assets/logo-256-white.png">
    <img src="./src/assets/logo-256.png" width="160" alt="2-Pyramid logo">
  </picture>
</p>

<h1 align="center">2-Pyramid</h1>

<p align="center">
  <strong>跨任意版本转换 Minecraft 资源包 · Modern Universal Multi-Version Resource Pack Converter</strong>
</p>

<p align="center">
  <img alt="Version" src="https://img.shields.io/badge/version-2.210.0-007bff?style=flat-square">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows-0078D4?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-22c55e?style=flat-square">
  <img alt="Tauri" src="https://img.shields.io/badge/built%20with-Tauri%202-FFC131?style=flat-square">
  <img alt="Vue" src="https://img.shields.io/badge/Vue-3.5-4FC08D?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square">
  <a href="https://github.com/2-Pyramid-Studio/2-Pyramid/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/2-Pyramid-Studio/2-Pyramid/actions/workflows/ci.yml/badge.svg?branch=master"></a>
</p>

---

## 中文

**2-Pyramid** 是一款 Windows 桌面端的 Minecraft 资源包版本转换器，覆盖从 1.6 到最新 26.4-26.4.1 的 Java 目标版本区间，支持任意两个版本之间相互转换，并支持 **Java ↔ Bedrock（基岩）** 结构互转（实验性）。

> **「相互转换」的边界**：绝大部分资源是双向的，但有四项**只做正向、降级时不还原** —— GUI 图集切分（`cut_gui`）、马匹界面（`fix_horse_ui`）、叠加图标（`overlay_icons`）、副手槽（`fix_ui_sub_hand`）。它们的反向任务在代码里是显式空操作（`natives/reverse/reverse_trivial.rs` 的 `noop_pilot!`），因为**无法从产物反推原状**。跨 1.20.2 边界降级的包，这几处会保留新版形态。
>
> 另外，1.21.4+ 的物品定义生成与 OptiFine CIT 迁移也没有反向任务：降级时不会删除已生成的 `assets/<ns>/items/*.json`、`models/cit/` 与 `textures/cit/`（旧客户端会忽略这些目录），也不会为它们生成反向的 `models/item` `overrides`。

### ✨ 特性

- **广覆盖** — 27 个 Java 目标版本区间，六个时代（Classic / Modern / Caves & Cliffs / Trails & Tales / Tricky Trials / Bundles of Bravery）
- **Java ↔ Bedrock（实验性）**
  - **j2b**：任意 Java 包 → 先转到最新 **Java 26.4-26.4.1（pack_format 104）** → 结构重组 → `.mcpack`
  - **b2j**：检测 `.mcpack` / 基岩 zip → 先落到 Java 26.4-26.4.1 树 → 再转到所选 Java 目标 → `.zip`
  - 贴图别名对齐 vanilla Bedrock（药水瓶、床、桶、木板/原木、盔甲层等）
  - 生成 `gui/icons.png` HUD 图集、`textures_list.json`、容器界面扁平化与 POT 适配
  - 平台独有内容按方向剥离（不互转 Java model ↔ Bedrock geometry）
- **完全本地** — 无云端、无账号、无遥测，**转换全程不联网**（仅更新检查与下载会联网，详见「已知限制」）
- **批量处理** — 一次拖入多个资源包；**性能档位**（设置里二选一）：**平衡**用一半核心（下限 2、上限 8）并同时转换 2 个包，机器可继续正常使用；**性能**吃满核心（上限 32）并同时最多 6 个包（可用内存低于 1500 MB 时自动降为 1 个包）。设置项下方实时显示本机解析结果（核数 · 线程预算 · 并发包数）
- **目录规整防呆** — 自动把嵌套的 `pack.mcmeta` 提升到压缩包根目录；`pack.mcmeta.txt` 之类多扩展名文件只要内容是合法 mcmeta（能解析出 format 数值）也会统一改名为 `pack.mcmeta`
- **动态贴图转换** — 老版 `{"animation": {}}` 的 `.png.mcmeta` 自动按贴图尺寸推导帧数，改写为高版本 `frametime` + `interpolate` 格式
- **纹理自检** — 转换时自动修复两类常见坏图：**内容是 JPEG 却命名为 `.png`** 的贴图会被解码并重编码为真 PNG（正常 PNG 逐字节不动）；1.6–1.8 旧包升 1.9+ 时清理**大面积、触边、alpha=1–2 的假透明背景**，避免物品侧面沿假矩形生成。转换页「图层修复」开关也获得真实实现（恢复历史 9 条像素规则；默认关，开启才改写像素）。
- **旧原版模型自动让位** — 1.9–1.12（`pack_format` 2/3）旧包升级到 1.13+ 时，包里**未经修改的旧原版** `models/**`、`blockstates/**` 会被识别并停用，让目标版本加载自己的模型与方块状态，系统性消除「旧包升级后紫黑方块、几何错乱、手持大小异常」的根因。作者改过的文件、以及目标版本没有原生替代的路径会保留并在日志中说明。指纹由 `tools/gen-mc-reference.py` 从官方客户端 jar 生成（仓库只提交路径与规范化 JSON 的 SHA-256，不含任何官方资源）。
- **内容生成可选** — 升级时默认按包里已有贴图**近似生成**目标版本新增内容（物品 / 方块 / 界面贴图，例如新木种、铜灯泡）；转换页可关闭（CLI `--no-content-gen`），关闭后只做版本与结构转换，缺少的新内容贴图由目标版本原版资源补齐。生成的贴图是非原版近似资源；1.21 风弹（wind charge）贴图不再自动生成。
- **输出形态可选** — 转换产物可保存为 **ZIP 压缩包**或**解压文件夹**（设置 → 输出形态；CLI `--folder`）。目录名沿用输出命名模板（= 同名 zip 去 `.zip`），`pack.mcmeta` 与 `2pyr-gen.json` 一并保留；**同名目录已存在时直接报错、不覆盖**；Bedrock 目标不支持文件夹输出。ZIP 输出使用最高 DEFLATE 级别（文本类产物体积更小）。
- **1.21.4+ 物品定义与 OptiFine CIT** — 旧包 `models/item/*.json` 里的 `overrides` + `CustomModelData` 会迁成 `assets/<ns>/items/<name>.json` 的原生物品定义；OptiFine CIT（`optifine/cit/**`、`mcpatcher/cit/**`）一并迁移，支持 CMD、附魔名 + 等级（目标 ≥ 1.21.5）、`hand=` 双手上下文与弓的多状态贴图；无法精确表达的条件如实跳过并记录。**CIT 转换默认关闭**：用户实机报告过弓 / 钻石剑紫黑格，离线 codec 复核显示修复后的附魔条件形状在补齐注册表后可以通过、但实机渲染未验证、该报告原因尚未复现，所以先默认不生成；需要的用户在转换页手动打开并先在游戏内验证。
- **产物可追溯（2pyr-gen）** — **Java 版**资源包转换产物根目录会写入一份 `2pyr-gen.json`（Bedrock 目标不写）：记录源 / 目标 `pack_format`、程序版本与 BUILD、本次转换开关与 UTC 时间；**不含**路径、用户名等个人信息，Minecraft 客户端不读取该文件。默认开启，转换页可关闭（设置随配置保存）；EULA 与隐私声明已同步披露。
- **输出命名模板** — `[Ver]` / `[Name]` / `[Time]` / `[Date]` 占位符自由组合，再转换时自动替换名称中的旧版本前缀
- **Overlay 母包叠加** — 在不修改原包的前提下，把自定义覆盖包叠加到任意母包上
- **界面动画** — 页面切换交叉淡入淡出 + 模糊衔接；设置可选开启 / 跟随系统 / 关闭；速率三档作用于完整页切换
- **深度定制 UI** — 自定义背景（自动提取主题色）、玻璃 / 磨砂控件皮肤、浅色 / 深色 / 跟随系统三档主题、中英双语
- **自研安装器** — 无需管理员权限的 HKCU 安装，OOBE 分步向导，可选桌面 / 开始菜单快捷方式；应用内更新时进入覆盖更新流（锁定原目录、保留用户数据）；重装时安装目录自动对齐现有位置
- **智能更新** — 独立更新页（下载速度 / 剩余时间、失败可直接重试）；按完整 SemVer 2.0.0 比较（含 `beta.N` 预发布与同核心转正）；默认可选，`update-policy.json` 可设 `important`（强烈建议、启动直接提醒、稍后仍会在下次启动继续）或 `safe`（不可跳过），旧 `Safe-*` tag 继续强制；major 不再自动升级为强制
- **日志脱敏** — 导出日志（会话日志或磁盘日志）默认自动隐藏 Windows 用户名、机器名、IP、邮箱、API Key/token，并把包路径目录压成 `<path>\文件名`；仅导出文件脱敏，可在开发者选项中关闭
- **Beta 双渠道** — 正式版与 Beta 版可并存安装（独立注册表、独立目录、Beta 标识），`betabuild` 一键构建

### ⚠️ 已知限制（请先读）

2-Pyramid 是**结构转换器**，不是原版素材库。以下几点是设计取舍，不是待修 bug：

- **目标版本的新增内容为「近似生成」**：升级时若目标版本引入了原包不存在的新方块 / 新物品（例如 netherite、copper、pale / poplar 木板、部分树叶；1.21 风弹贴图已不再自动生成），程序会从**最接近的现有贴图**按**手工标定的色相/饱和度/明度参数**派生一张近似贴图（部分树叶额外钉住色相以避免漂色）。**这些贴图不是原版资源，与原版视觉存在差异** —— 想要 1:1 原版观感，请在转换后自行替换这些文件。该功能可在转换页关闭（CLI `--no-content-gen`），关闭后不生成这些近似贴图，新内容交由目标版本原版资源。
- **结构转换优先，不做像素重绘**：物品 / 方块贴图分辨率、GUI 布局、模型与动画按版本规则改写（含九宫格等厚、sprite 切割、图集生成等），但不会重画美术资源。
- **Java 着色器不做版本适配**：转换器不再改写或删除包里的着色器；文件原样保留，目标版本兼容性由着色器自身决定。
- **Bedrock 双向转换为实验性**：j2b / b2j 未完成且存在严重问题，仅用于测试；选中该目标会弹出警示（`.mcpack` 可直接作为 b2j 的输入）。
- **OptiFine CIT 转换默认关闭（待实机验证）**：用户实机报告过 1.20.1 → 1.21.9–1.21.10 转换后弓 / 钻石剑紫黑；离线 codec 复核显示修复后的附魔条件形状在补齐附魔注册表后可以通过，但本工具没有实机渲染验证、该报告原因尚未复现，故先默认不生成。开启前请自行在游戏内验证；关闭时 CIT 源文件原样保留，OptiFine 客户端仍会读取。
- **Java 目标的产物根目录会多出一个 `2pyr-gen.json`**：它是转换参数记录（可追溯 / 排障用），不是原包内容；Minecraft 客户端不会读取它，可在转换页关闭写入（Bedrock 目标不写）。
- **纹理自检是默认自动行为**：假透明背景清理只在源包**自称** `pack_format` 为 1（1.6–1.8）且目标 ≥2 时触发，阈值保守（触边 + 面积 ≥max(64px, 5%) + 含 alpha 1/2）；若你的包只是把 `pack_format` 填错（内容其实是新版），转换前请先把版本号改对，否则少量 alpha 1–2 边缘可能被清成透明。
- **旧原版模型停用只覆盖 1.9–1.12 → 1.13+**：源 `pack_format` 1（1.6–1.8）仍沿用既有处理；识别数据覆盖当前 23 个 Java 目标档位，新增目标格式需重新运行 `tools/gen-mc-reference.py`。被停用的文件仍在你的源包里（源包不被修改），需要时可直接从源包取回。
- **文件夹输出不覆盖已有目录**：同名目录已存在时直接报错（不删除用户数据）；重复转换请先改名或换输出目录。Bedrock 目标（`.mcpack`）不支持文件夹输出。
- **ZIP 压缩字节不是稳定指纹**：输出改用最高 DEFLATE 级别后，同一内容在不同版本产物里的 zip 压缩字节可能不同（条目内容逐条一致）；`--pack-diff --strict` 会按字节级报压缩差异，属预期行为。
- **发行版默认只记录 Warn / Error 日志**：release 构建下 Info 级日志（含转换进度与 OKAY 明细）默认不写入日志文件；若需完整日志用于排查，请在**设置 → 开发者模式**中开启后再复现问题。
- **更新检查会访问网络**：仅访问 GitHub 官方源（此前的第三方镜像已停止维护、已移除）；转换过程本身全程离线。

### 🚀 快速开始

#### 用户（直接使用）

1. 前往 [Releases](https://github.com/2-Pyramid-Studio/2-Pyramid/releases) 下载 `2-Pyramid-Installer-{版本}.exe`（Beta 版为 `2-Pyramid-Installer-{版本}-beta.{BUILD}.exe`）
2. 或从 **Microsoft Store** 安装（`2-Pyramid-{版本}.msix`，与应用内更新互不影响）
3. 安装后启动，首次运行跟随 OOBE 引导配置即可

#### 开发者（本地运行）

```bash
git clone git@github.com:2-Pyramid-Studio/2-Pyramid.git
cd 2-Pyramid

npm install        # 前端依赖
npm run 2pyr       # Tauri dev 模式（Rust 后端 + Vite 前端）
```

常用脚本：

| 命令 | 作用 |
|---|---|
| `npm run dev` | 仅启动 Vite 前端（无 Rust 后端） |
| `npm run 2pyr` | Tauri dev 模式 |
| `npm run build` | 仅构建前端 |
| `npm run buildrelease` | 正式版完整构建（前端 + 主程序 + 自研安装器 → `release/`） |
| `npm run betabuild` | Beta 渠道构建（输出 `-beta.{BUILD}.exe`，与正式版可并存） |
| `npm run buildrelease:nobump` / `npm run betabuild:nobump` | 历史别名，与不带 `:nobump` 的命令相同（构建不再递增 BUILD） |
| `npm run test` / `npm run test:offline` | 运行 Rust 单测（`test:offline` 强制离线） |
| `npm run buildrelease:noinstaller` | 跳过自研安装器 EXE；**但默认仍会为 MSIX 再编译一次**（`--features store`）并打包，所以想真正只构建主程序需同时跳过 MSIX：`python tools/build_release.py --skip-installer --skip-msix` |
| `python tools/build_release.py --skip-msix` / `--sign-msix` | 跳过 MSIX / 签名 MSIX（sideload 测试） |
| `npm run bump:build:show` / `bump:build:set` | 查看 / 手动设置 BUILD 构建号 |

> 构建号说明（2.210 规范）：`version.json` 是规范 SemVer 单一真源；`BUILD` 由 `tools/versioning.py` 自动派生为 `BASE.STAGE.VARIANT.ORIGIN`（Direct / Store × GitHub Actions / Local），不再手工递增或由 Cargo 构建脚本改写。`python tools/set_version.py <版本> --write` 会同步 manifests、Python PEP 440、MSIX 数值身份与官方 BUILD，`--check` 校验全部 19 处（含两份 npm lock）。

### 🔄 更新机制

应用内的「检查更新」读取本仓库的 Releases（仅 GitHub 官方 API）。Release tag 约定：

| Tag 前缀 | 含义 | 可见通道 |
|---|---|---|
| `{规范 SemVer}` | 正式版（无 prerelease）或测试版（`-beta.N`），tag 不加 `v` | 由版本 prerelease 与 GitHub prerelease 决定 |
| `Safe-{正式版}` | 紧急强制安全更新（不是普通渠道） | 全部 |
| `Stable-` / `UnStable-` / `Beta-` | 历史旧前缀，只读兼容 | 不再签发新版本 |

更新通道为三态：**稳定版**（仅稳定发布）/ **测试版**（仅测试发布）/ **全部**（同时接受两个通道的更新内容，取最高版本）。
更新下载源只使用**本项目的官方线路**：`dl.2pyr.win`（项目自建 Cloudflare Workers 加速节点）与 GitHub 官方 Release。默认「自动」优先加速节点，失败或长时间无数据时回退 GitHub 直连并从头重新校验；也可在设置中固定「自动 / 加速节点 / GitHub 直连」。第三方镜像 `cdn.5eggpack.top` 已于 2026-10 **彻底移除**（镜像作者停止维护）；这一版不做自动测速。

自 2.209.1 起，更新器还读取 Release 附带的 `update-policy.json` 作为**更新优先级策略**：

| level | 含义 | 界面行为 |
|---|---|---|
| `optional` | 普通可选更新（缺省） | 启动时轻提示，可稍后 |
| `important` | 重要更新：更新协议、兼容性迁移等强烈建议升级的情况 | 启动时直接进入更新页并展示维护者说明；可稍后，但下次启动继续提醒，不能永久跳过 |
| `safe` | 强制更新（严重安全事件） | 不可跳过；旧 `Safe-*` tag 仍保持最高优先级 |

`update-policy.json` 是独立 Release 资产，**旧客户端会忽略它**，继续按旧 tag 前缀与旧规则识别本次更新；新客户端在策略缺失、损坏、超出版本范围或下载失败时也回退旧解析。优先级只能由策略升级、不能被降级；`major` 只在显式策略/tag 要求时强制。`release.yml` 会校验该文件并随 EXE、`.sha256` 一起上传。

> 2.210 起发布工作流由数字开头的 SemVer tag 与 `Safe-*` 触发；版本号、BUILD、渠道、Beta 注册表标识全部自动派生。旧前缀 Release 由更新器保留读取。

发版要求：
1. Release 附带 `.exe` 安装包（自研安装器）、**同名 `.sha256` 校验文件**（`build_release.py` 自动生成）、`update-policy.json` 与 `build-info.json`（实际工具链 / 变体 / 来源）；新更新器默认自动优先从 `https://dl.2pyr.win` 下载，连接失败、HTTP 错误或长时间无数据时回退 GitHub 官方直连并从头重新校验；设置中也可固定选择「自动 / 加速节点 / GitHub 直连」。构建由 GitHub Artifact Attestation 证明。**哈希不匹配一律拒绝**；`.sha256` 缺失或拉取失败时默认同样拒绝，用户可在界面上**显式选择跳过校验**继续安装（仅当次有效、不记忆、记入日志，且安装包文件名不符版本号时不允许跳过）；
2. 应用内更新时，更新器以 `--from-app` 拉起安装器的**覆盖更新向导**（保留用户数据、锁定原安装目录），而不是全新安装流程；
3. 走 Microsoft Store 时另附 `release/2-Pyramid-{版本}.msix`（`build_release.py` 默认产出，可用 `--skip-msix` 跳过）。

### 🏗️ 架构

2-Pyramid 的核心是自研的 **DTD Pipeline** 与 **BFS Scheduler**：

```
        ┌───────────────────────────────────────────────────────┐
        │          Resource Pack (zip / folder)                │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼  目录规整（最先执行、优先级最高）
        ┌───────────────────────────────────────────────────────┐
        │     定位 / 提升 pack.mcmeta 到压缩包根目录            │
        │     （含 pack.mcmeta.txt 多扩展名防呆）               │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼
        ┌───────────────────────────────────────────────────────┐
        │              DTD Pipeline (Scheduler)                │
        │      ┌──────────┐   ┌──────────┐   ┌──────────┐      │
        │      │  Eraser  │ → │ Architect│ → │ Surgeon  │      │
        │      │ 拆解包,  │   │ BFS 规划 │   │ 应用模块 │      │
        │      │ 提取纹理 │   │ 转换路径 │   │ 改写输出 │      │
        │      └──────────┘   └──────────┘   └──────────┘      │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼
        ┌───────────────────────────────────────────────────────┐
        │            Target Version (1.6 → 26.4.1)              │
        └───────────────────────────────────────────────────────┘
```

- **目录规整** — 最先执行：定位真正的 `pack.mcmeta`（含多扩展名防呆）并提升到根目录
- **Eraser** — 拆解源资源包，统一中间表示
- **Architect** — 在“目标版本图”上 BFS 规划最短转换路径
- **Surgeon** — 按序执行每个 converter（各含 reverse 配对），输出目标资源包

对象模型、调度与任务派发的细节见 [`docs/architecture.md`](./docs/architecture.md)。界面视觉与动效规则见 [`docs/design-style.md`](./docs/design-style.md)（经典纸墨，默认）、[`docs/design-style-glass.md`](./docs/design-style-glass.md)（雾面玻璃，可在设置中切换）与 [`docs/motion-design.md`](./docs/motion-design.md)。

**Bedrock 路径（实验性）** 在同一 Scheduler 上以版本边挂载：

- `src-tauri/crates/two-pyramid-core/src/bedrock_convert/` 模块：`mapping` / `textures` / `ui` / `potions` / `metadata` / `skybox` / `j2b` / `b2j`
- 任务 `bedrock_java_to_bedrock` / `bedrock_bedrock_to_java`（`Exclusive` + `Surgeon`）
- 边：j2b `(84|88|97|104 → 1000)`、b2j `(1000 → 104|97|88|84)`，均在 `arom/engine/conversion_maps.rs` 声明；Java 中间态统一 **format 104（26.4-26.4.1）**

### 🧪 命令行工具（排查 / 压测 / 质量闸门）

主程序支持四个无界面模式，全部**只读或独立运行**、不启动 GUI：

| 命令 | 作用 |
|---|---|
| `2-pyramid.exe --convert <包\|目录> [--to 26.4.1] [--out <目录>] [--report <报告.json>] [--folder] [--fast] [--cit] [--no-content-gen] [--no-gen-metadata]` | 跑**完整转换管线**并输出结构化报告：结构分析 + 纯转换/总时间（含 IO 分解）+ 逐任务耗时 + 体积变化。目录会递归处理其中所有 `.zip`/`.mcpack`。`--fast` 关闭 GUI sprite 手术（`run_gui_surgeon`），用于隔离"手术"那部分的耗时。`--folder` 输出解压目录（仅 Java 目标；同名目录已存在会报错）。CIT 转换默认关（`--cit` 打开）；内容生成默认开（`--no-content-gen` 关闭）；产物元数据 `2pyr-gen.json` 默认写（`--no-gen-metadata` 关闭）。 |
| `2-pyramid.exe --versions` | 列出全部目标版本标签与 `pack_format`（TAB 分隔，格式 `spec<TAB>format<TAB>label`，前 2 行是 `#` 注释头；`spec` 可直接作为 `--to` 的值交给脚本）。 |
| `2-pyramid.exe --analyze <包\|目录>` | 只读**结构分析**：官方分层（overlays）、`supported_formats` 区间、非标准版本折叠目录、一包多根，含每层文件数与覆盖计数。 |
| `2-pyramid.exe --pack-diff <A> <B> [--strict] [--json <报告>]` | **质量闸门**：PNG 像素级、JSON 语义级、其余字节级比对；默认允许"像素相同仅编码不同"，`--strict` 要求字节一致。退出码 0/1，可用于提速改动的回归验证。 |

> **拖放即转换**：把资源包（或含包的文件夹）拖到 **`tools/convert-report.bat`** 上——脚本会找到支持 `--convert` 的程序（仓库构建优先，其次已安装版本）、让你选目标版本、跑转换、打印两个耗时口径与慢任务，并把 JSON 报告存到资源包旁边同时打开所在文件夹。
>
> 也可脚本化调用（`.bat` 只是纯 ASCII 启动器，逻辑在 `convert-report.ps1` 里）：
> ```powershell
> .\tools\convert-report.bat "D:\packs\my.zip" -Target 1.21.4      # 指定版本
> .\tools\convert-report.bat "D:\packs"        -MenuChoice 7 -Yes  # 菜单序号 7 = 1.21.4，跳过确认
> ```
> 参数：`-Target`（版本或 pack_format）、`-MenuChoice`（菜单 1–16）、`-Yes`（跳过确认与结尾等待）、`-NoOpen`（不自动打开文件夹）。
>
> **性能基准页**：`tools/benchmark/index.html`（单文件、零依赖）——横向对比各优化节点的耗时构成，含双计时口径切换与质量校验结论；数据更新方式见 [`docs/benchmark.md`](./docs/benchmark.md)。
>
> 维护者文档：发布清单 [`docs/release.md`](./docs/release.md)；商店提交文案 [`docs/store.md`](./docs/store.md)。全部文档索引见 [`docs/README.md`](./docs/README.md)。

### 🧰 技术栈

| 层 | 技术 |
|---|---|
| 桌面壳 | Tauri 2（仅 Windows，自绘无边框窗口） |
| 前端 | Vue 3.5 + TypeScript 5 + Vite + vue-i18n 10 |
| 后端 | Rust + image + zip + winreg + reqwest（更新检查） |
| 安装器 | `installer-app/`（Tauri 2 + Vue 3，内嵌 payload.zip 的 HKCU 免管理员安装器） |
| 发布流水线 | `tools/build_release.py`（无第三方打包工具） |
| 资源 | `src-tauri/UImage/`（模板贴图）+ `src-tauri/overlay/`（Overlay 模板） |

### 📁 项目结构

```
2-Pyramid/
├── src/                       Vue 3 前端
│   ├── components/            页面组件（Home / Conversion / Settings / Overlay …）
│   ├── composables/           useAppInfo / useUpdater / useI18n …
│   └── locales/               zh-CN.json / en-US.json
├── src-tauri/                 Rust 后端（主程序）
│   ├── src/
│   │   ├── arom/              A-ROM 对象模型 + 执行引擎（engine/：版本映射与按阶段调度）
│   │   ├── natives/           原生任务实现（eraser / architect / surgeon / reverse 分组）
│   │   ├── pack/              资源包 I/O 与分析工具（io / diff / analysis / version_converter）
│   │   ├── bedrock_convert/   基岩 ↔ Java 结构转换（j2b / b2j）
│   │   ├── commands/          Tauri 命令（config / background / overlay / misc …）
│   │   ├── overlay/           Overlay 模板生成
│   │   └── lib.rs             入口：窗口创建 / 单实例 / 退出策略
│   ├── UImage/                内置贴图模板
│   ├── overlay/               Overlay 模板（模型 / shader / lang）
│   └── tauri.conf.json
├── installer-app/             自研安装器项目（内嵌 payload.zip，HKCU 注册表）
├── brand/                     品牌源 SVG（Precision Geometry）+ 提案原文 PDF
├── docs/                      项目文档（全部扁平，索引见 docs/README.md）
├── tools/                     构建与发布工具（见下）
│   ├── build_release.py       发布流水线（版本校验 / 安装器 / MSIX / .sha256）
│   ├── set_version.py         版本号 10 处统一设置与 --check 守门
│   ├── generate-logos.mjs     品牌 PNG 生成（brand/ SVG → src/assets + public/）
│   ├── generate-icons.mjs     OS 图标生成（ICO / MSIX / 安装器图标）
│   ├── gen-mc-reference.py    官方客户端 jar → 旧原版模型指纹 / 目标路径参考数据
│   ├── convert-report.bat/.ps1 拖放即转换的启动器与逻辑
│   ├── benchmark/             性能基准页（单文件 HTML，零依赖）
│   ├── msi/  msix/            MSI 与 MSIX 打包资源与包身份
│   ├── gen-task-registry.ps1  旧校验脚本（REGISTRY 现为 94 项，改由 `registry_shape_is_pinned` 用例钉住）
│   └── arom-baseline.txt      2.201.0 时期的内容基线快照（4018 行，仅作参考，不再断言）
├── BUILD                      构建号（提交里的固定值，构建只读）
├── CHANGELOG.md               更新日志
├── legal/                     EULA / 隐私 / 免责 / 第三方声明 / 安全 / 贡献（中英双语）
└── release/                   构建产物（已 gitignore）
```

### 🤝 贡献

欢迎 PR —— 见 [legal/CONTRIBUTING.md](./legal/CONTRIBUTING.md) 与 [docs/ci.md](./docs/ci.md)。`master` 要求 `test` CI 检查通过，推送前请先跑与 CI 相同的命令：

```bash
npm ci
npm run build
cargo test --workspace --lib --no-fail-fast --manifest-path src-tauri/Cargo.toml
cargo check --workspace --bins --manifest-path src-tauri/Cargo.toml
```

### ⚖️ 法律

| 文件 | 用途 |
|------|------|
| [LICENSE](./LICENSE) | MIT —— 源代码 |
| [legal/EULA.md](./legal/EULA.md) | 最终用户须知；**不**限制 MIT 权利 |
| [legal/DISCLAIMER.md](./legal/DISCLAIMER.md) | 免责声明；非 Mojang / Microsoft 官方工具 |
| [legal/PRIVACY.md](./legal/PRIVACY.md) | 本地优先隐私；无遥测 |
| [legal/THIRD-PARTY-NOTICES.md](./legal/THIRD-PARTY-NOTICES.md) | 开源依赖声明 |
| [legal/SECURITY.md](./legal/SECURITY.md) | 漏洞报告 |
| [legal/CONTRIBUTING.md](./legal/CONTRIBUTING.md) | 贡献指南 |

**致谢：** 2-Pyramid 是独立项目。Minecraft 资源包转换领域的早期原型与社区工具为部分设计提供了参考，我们感谢那些作者的工作。此类引用不代表共同著作权、雇佣关系或背书。应用内致谢见 **设置 → 版本信息**。法律文本随包内置于 `legal/`，可在 **设置 → 法律声明** 中阅读（界面语言为英文时优先读取 `legal/en/`，缺失自动回落中文）。

---

## English

**2-Pyramid** is a Windows desktop Minecraft resource-pack version converter. It covers 27 Java target version ranges from 1.6 to the latest 26.4-26.4.1, with conversion between any two versions, plus experimental **Java ↔ Bedrock** structural conversion.

> **What "between any two versions" excludes**: almost everything converts in both directions, but four operations run forward only and are **not restored when downgrading** — GUI atlas cutting (`cut_gui`), the horse UI (`fix_horse_ui`), overlay icons (`overlay_icons`) and the off-hand slot (`fix_ui_sub_hand`). Their reverse tasks are explicit no-ops (`noop_pilot!` in `natives/reverse/reverse_trivial.rs`) because the original state cannot be reconstructed from the output. A pack downgraded across the 1.20.2 boundary keeps the newer layout in those four places.
>
> Separately, 1.21.4+ item-definition generation and OptiFine CIT migration have no reverse task: downgrading neither deletes the generated `assets/<ns>/items/*.json`, `models/cit/` and `textures/cit/` (older clients ignore those directories) nor generates reverse `overrides` under `models/item`.

### ✨ Features

- **Wide coverage** — 27 Java target ranges across six eras
- **Java ↔ Bedrock (experimental)**
  - **j2b**: any Java pack → latest **Java 26.4-26.4.1 (pack_format 104)** → restructure → `.mcpack`
  - **b2j**: detects `.mcpack` / Bedrock zip → Java 26.4-26.4.1 tree → chosen Java target → `.zip`
  - Vanilla-aligned texture aliases (potions, beds, buckets, planks/logs, armor layers)
  - Builds `gui/icons.png` HUD atlas, `textures_list.json`; flattens container UI and pads to power-of-two
  - Platform-exclusive assets are dropped per direction (no Java model ↔ Bedrock geometry conversion)
- **Fully local** — No cloud, no account, no telemetry; **conversion never touches the network** (only update checks and downloads do — see Known Limitations)
- **Batch processing** — Multiple packs at once, with a **performance tier** (choose one in Settings): **Balanced** uses half the cores (min 2, max 8) and converts 2 packs at a time so the machine stays usable; **Performance** uses all cores (cap 32) and up to 6 packs at once (auto-reduced to 1 when available memory drops below 1500 MB). Settings show the resolved numbers for your machine (cores · thread budget · concurrent packs) below the option
- **Directory normalization** — Nested `pack.mcmeta` is promoted to the zip root; `pack.mcmeta.txt`-style files are renamed to `pack.mcmeta` when they contain a valid `format` value
- **Animated texture conversion** — Legacy `{"animation": {}}` mcmeta files are upgraded to explicit `frametime` + `interpolate` (frame count derived from texture dimensions)
- **Texture self-healing** — Two common kinds of broken textures are fixed during conversion: a file whose **content is JPEG but whose name is `.png`** is decoded and re-encoded as a real PNG (genuine PNGs stay byte-identical); legacy 1.6–1.8 packs converted to 1.9+ get **large border-touching alpha 1–2 fake-transparency backgrounds** cleared so item sides are no longer generated along a fake rectangle. The conversion page's "Layer fix" switch also got its real implementation back (the historical 9 pixel rules; off by default, pixels only change when enabled).
- **Legacy vanilla models step aside** — when a 1.9-1.12 pack (`pack_format` 2/3) is upgraded to 1.13+, **unmodified legacy vanilla** `models/**` / `blockstates/**` files are recognised and disabled so the target version loads its own models and block states. This removes the root cause of "purple/black blocks, broken geometry and wrong held-item scale" after upgrading old packs. Files edited by the author, and paths the target version has no native replacement for, are kept and reported. Fingerprints are generated by `tools/gen-mc-reference.py` from official client jars; the repository only commits paths and SHA-256 digests of canonical JSON, never official assets.
- **Optional content generation** — upgrades by default **approximate** content added by the target version (items / blocks / GUI textures, e.g. new wood types or copper bulbs) from textures already in the pack; this can be switched off on the conversion page (CLI `--no-content-gen`), in which case only version and structure conversion runs and missing new-content textures fall back to the target's vanilla resources. Generated textures are approximations, not vanilla assets; the 1.21 wind charge textures are no longer generated.
- **Selectable output format** — Converted output can be saved as a **ZIP archive** or an **extracted folder** (Settings → Output Format; CLI `--folder`). The folder name follows the output naming template (= the zip name without `.zip`) and keeps `pack.mcmeta` plus `2pyr-gen.json`; **an existing same-name directory is rejected, never overwritten**; Bedrock targets do not support folder output. ZIP output uses the highest DEFLATE level (smaller text-heavy artifacts).
- **1.21.4+ item definitions and OptiFine CIT** — old `overrides` + `CustomModelData` in `models/item/*.json` become native item definitions under `assets/<ns>/items/<name>.json`; OptiFine CIT (`optifine/cit/**`, `mcpatcher/cit/**`) migrates too, covering CMD, enchantment names + levels (target ≥ 1.21.5), `hand=` display contexts and bow state textures; conditions that cannot be expressed exactly are skipped and reported. **CIT conversion is off by default**: a user measured purple-black bow / diamond-sword models; offline codec review shows the fixed enchantment-condition shape parses once the enchantment registry is supplied, but in-game rendering is unverified and that report is not reproduced yet, so the path is not generated by default. Enable it in the conversion page only after verifying in-game.
- **Traceable output (2pyr-gen)** — **Java Edition** conversion output gets a `2pyr-gen.json` at the pack root (not written for Bedrock targets): source / target `pack_format`, app version and BUILD, the conversion switches, and a UTC timestamp. It contains **no** paths, user names or other personal data, and Minecraft clients do not read it. On by default; it can be turned off in the conversion page (the setting is persisted with the config), and the EULA and privacy notice disclose it.
- **Output naming template** — `[Ver]` / `[Name]` / `[Time]` / `[Date]` placeholders; old version prefixes are replaced on re-conversion
- **Overlay parent packs** — Layer custom content on top of any base pack without modifying it
- **Interface motion** — Crossfade page swaps with soft blur; settings for on / follow system / off; speed tiers scale the full page transition
- **Deep UI customization** — Custom background with auto theme color, glass / frosted control skins, light / dark / follow-system themes, zh / en
- **Self-owned installer** — No-admin HKCU install, OOBE wizard, optional desktop / start-menu shortcuts; in-app updates enter an overwrite-update flow (locks the original dir, keeps user data); install dir auto-aligns to the existing location on reinstall
- **Smart updates** — A dedicated update page (download speed / ETA, one-click retry on failure); full SemVer 2.0.0 precedence (including `beta.N` prereleases and graduation to the matching stable release). Updates are optional by default; `update-policy.json` may set `important` (strongly recommended, opens the update page at startup, returns on next launch if postponed) or `safe` (non-dismissable). Legacy `Safe-*` tags stay mandatory; major bumps no longer escalate to mandatory automatically
- **Redacted log export** — exporting logs (session or on-disk) hides the Windows user name, machine name, IPs, e-mails and API keys/tokens, and collapses pack paths to `<path>\file.ext`; only the exported file is redacted, and it can be turned off in developer options
- **Beta channel** — Stable and Beta installs coexist (separate registry, directory and badges); built with `betabuild`

### ⚠️ Known Limitations (read first)

2-Pyramid is a **structure converter**, not a vanilla asset library. The following are design trade-offs, not bugs to be fixed:

- **New content in newer target versions is approximated**: when upgrading, blocks/items introduced by the target version but absent from your pack (e.g. netherite, copper, pale / poplar planks, some leaves; the 1.21 wind charge textures are no longer generated) are derived from the **closest existing texture** using **hand-calibrated hue/saturation/value parameters** (some leaves additionally pin hue to avoid drifting). **These are not vanilla assets and will differ visually** — replace them manually if you need a 1:1 vanilla look. The feature can be switched off on the conversion page (CLI `--no-content-gen`); when off, these approximated textures are not generated and new content falls back to the target version's vanilla resources.
- **Structure first, no pixel repainting**: item/block resolutions, GUI layout, models and animations are rewritten per version rules (nine-slice equalization, sprite slicing, atlas generation, …), but art is never redrawn.
- **Java shaders are not version-adapted**: the converter no longer rewrites or deletes shaders in the pack; files are preserved as-is and target-version compatibility is up to the shader itself.
- **Bedrock conversion is experimental**: j2b / b2j are incomplete and known to be broken — testing only; selecting that target shows a warning (`.mcpack` is accepted directly as b2j input).
- **OptiFine CIT conversion is off by default (pending in-game verification)**: a user measured purple-black bow / diamond-sword models after a 1.20.1 → 1.21.9–1.21.10 conversion; offline codec review shows the fixed enchantment-condition shape parses once the enchantment registry is supplied, but this tool has no in-game rendering verification and the cause of that report is not reproduced yet, so the path is not generated by default. Verify in-game before enabling; when off, the CIT source files stay as they are and OptiFine clients still read them.
- **Java-target output pack roots gain a `2pyr-gen.json`**: a conversion-parameter record for traceability / support, not original pack content; Minecraft clients do not read it, and writing it can be turned off in the conversion page (Bedrock targets do not get the file).
- **Texture self-healing runs automatically**: fake-background clearing only triggers when the source pack **claims** `pack_format` 1 (1.6–1.8) and the target is ≥2, with conservative thresholds (touches the border + area ≥max(64px, 5%) + contains alpha 1/2). If your pack only has a wrong `pack_format` (its content is actually modern), fix the version number before converting — otherwise a few alpha 1–2 edges may be cleared.
- **Legacy vanilla model disabling only covers 1.9–1.12 → 1.13+**: format-1 (1.6–1.8) sources keep their existing handling; the fingerprint data covers the current 23 Java target formats, so a newly added target format needs `tools/gen-mc-reference.py` to be re-run. Disabled files still exist in your source pack (the source is never modified), so they can be copied back if needed.
- **Folder output never overwrites an existing directory**: a same-name directory is rejected instead of deleted; rename it or pick another output directory before re-converting. Bedrock targets (`.mcpack`) do not support folder output.
- **ZIP bytes are not a stable fingerprint**: with the highest DEFLATE level the compressed bytes may differ between versions even though every entry's content is identical; `--pack-diff --strict` will report this as a byte-level difference — expected behaviour.
- **Release builds log Warn / Error only**: Info-level logs (conversion progress and OKAY details) are not written in release builds; enable **Settings → Developer Mode** first if you need full logs for a bug report.
- **Update checks reach the network**: GitHub Releases API for version metadata, and official update assets from the project's Cloudflare Workers accelerator or GitHub Releases. The former third-party mirror is retired and removed. Conversion itself is fully offline.

### 🚀 Quick Start

#### Users

1. Download `2-Pyramid-Installer-{version}.exe` (or `...-beta.{BUILD}.exe` for Beta) from [Releases](https://github.com/2-Pyramid-Studio/2-Pyramid/releases)
2. Or install from the **Microsoft Store** (`2-Pyramid-{version}.msix`; independent of in-app updates)
3. Install, launch, and follow the OOBE setup on first run

#### Developers

```bash
git clone git@github.com:2-Pyramid-Studio/2-Pyramid.git
cd 2-Pyramid

npm install        # frontend deps
npm run 2pyr       # Tauri dev mode (Rust backend + Vite frontend)
```

Common scripts:

| Script | Purpose |
|---|---|
| `npm run dev` | Vite-only (no Rust backend) |
| `npm run 2pyr` | Tauri dev mode |
| `npm run build` | Build frontend only |
| `npm run buildrelease` | Full stable release build (frontend + app + self-owned installer → `release/`) |
| `npm run betabuild` | Beta channel build (`-beta.{BUILD}.exe`, coexists with stable) |
| `npm run buildrelease:nobump` / `npm run betabuild:nobump` | Historical aliases; identical to the commands without `:nobump` (builds no longer bump `BUILD`) |
| `npm run test` / `npm run test:offline` | Run the Rust unit tests (`test:offline` forces offline) |
| `npm run buildrelease:noinstaller` | Skips the self-owned installer EXE, but still compiles a second time for MSIX (`--features store`) and packs it. To build only the app, skip both: `python tools/build_release.py --skip-installer --skip-msix` |
| `python tools/build_release.py --skip-msix` / `--sign-msix` | Skip MSIX / sign MSIX (sideload testing) |
| `npm run bump:build:show` / `bump:build:set` | Show / manually set the `BUILD` number |

> `BUILD` is a committed value that builds read but never write, so the CI-built EXE and the locally-built MSIX carry the same number -- they are two halves of one release. Advance it with `tools/bump_build.py`, as an explicit act.

### 🔄 Updates

In-app update checks read this repository's Releases (official GitHub API only). Tag conventions:

| Tag prefix | Meaning | Visible to |
|---|---|---|
| `{canonical SemVer}` | Stable (no prerelease) or Beta (`-beta.N`); no `v` prefix | Routed by SemVer prerelease + GitHub prerelease |
| `Safe-{stable version}` | Emergency forced security update (not a normal channel) | All |
| `Stable-` / `UnStable-` / `Beta-` | Legacy prefixes, read-only compatibility | No new releases issued with these |

The update channel has three states: **Stable** (stable releases only) / **Pre-Release** (test releases only) / **Both** (accepts updates from both channels at once, highest version wins).
Update downloads use only **the project's official routes**: `dl.2pyr.win` (our Cloudflare Workers accelerator) and GitHub Releases. The default Auto mode prefers the accelerator, falls back to direct GitHub on failure or a stalled body, and restarts verification from zero; Settings also offer fixed Auto / Accelerator / GitHub routes. The third-party mirror `cdn.5eggpack.top` was **fully removed in 2026-10** (its maintainer stopped maintaining it). This version does not include automatic speed testing.

Since 2.209.1 the updater also reads the Release asset `update-policy.json` as an **update priority policy**:

| level | Meaning | UI behaviour |
|---|---|---|
| `optional` | Ordinary optional update (default) | Light startup toast; may be postponed |
| `important` | Important update: protocol or compatibility migration that is strongly recommended | Opens the update page at startup with the maintainer's note; may be postponed, but returns on the next launch and cannot be permanently ignored |
| `safe` | Mandatory update (critical security) | Cannot be skipped; legacy `Safe-*` tags keep highest priority |

`update-policy.json` is a separate Release asset. **Older clients ignore it** and keep reading the old tag prefixes and rules. New clients also fall back to legacy parsing if the policy is missing, malformed, out of its `appliesBelow` range, or fails to download. Policy can only escalate priority, never downgrade it; a major bump is mandatory only when an explicit policy or tag says so. `release.yml` validates the file and uploads it with the EXE and `.sha256`.

> Since 2.210 the release workflow is triggered by numeric SemVer tags and `Safe-*`; version, BUILD, channel and Beta installer identity are derived automatically. Legacy prefix releases stay readable by the updater.

Release requirements:
1. Attach the `.exe` installer, a **matching `.sha256` file** (`build_release.py` writes it), `update-policy.json` and `build-info.json` (actual toolchain / variant / origin). New updaters default to automatic: try `https://dl.2pyr.win` first, fall back to direct GitHub on connection/HTTP failure or a stalled body, and restart verification from byte zero. Settings also offer fixed Auto / Accelerator / GitHub routes. Builds are covered by GitHub Artifact Attestation. **A hash mismatch is always refused**; a missing or unfetchable checksum is refused by default, but the user may **explicitly opt to skip verification** for that one download (not remembered, logged, and not permitted when the installer filename does not match the release version);
2. For in-app updates the updater launches the installer with `--from-app`, which opens the **overwrite-update wizard** (keeps user data, locks the existing install dir) instead of the fresh-install flow;
3. For Microsoft Store, attach `release/2-Pyramid-{version}.msix` as well (produced by default; skip with `--skip-msix`).

### 🏗️ Architecture

The core is a hand-rolled **DTD Pipeline** driven by a **BFS Scheduler**, built on the in-house **A-ROM** object model (`Pack` / `Tx` / `Layer` / `PackView`):

```
        ┌───────────────────────────────────────────────────────┐
        │          Resource Pack (zip / folder)                │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼  directory normalization (runs first, highest priority)
        ┌───────────────────────────────────────────────────────┐
        │     locate / promote pack.mcmeta to the zip root      │
        │     (multi-extension foolproofing)                    │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼
        ┌───────────────────────────────────────────────────────┐
        │              DTD Pipeline (Scheduler)                │
        │      ┌──────────┐   ┌──────────┐   ┌──────────┐      │
        │      │  Eraser  │ → │ Architect│ → │ Surgeon  │      │
        │      │ tear the │   │ BFS the  │   │ run the  │      │
        │      │ pack down│   │ path     │   │ rewrites │      │
        │      └──────────┘   └──────────┘   └──────────┘      │
        └─────────────────────────┬─────────────────────────────┘
                                  │
                                  ▼
        ┌───────────────────────────────────────────────────────┐
        │            Target Version (1.6 → 26.4.1)              │
        └───────────────────────────────────────────────────────┘
```

- **Directory normalization** — runs first: locate the real `pack.mcmeta` (multi-extension foolproofing) and promote it to the root
- **Eraser** — tear down the source pack into one intermediate representation
- **Architect** — BFS the shortest conversion path over the target-version graph
- **Surgeon** — run each converter in order (each with its reverse pair) and emit the target pack

Object model, scheduling and task dispatch are described in [`docs/architecture.md`](./docs/architecture.md). Visual style and motion rules are in [`docs/design-style.md`](./docs/design-style.md) (Paper & Ink, default), [`docs/design-style-glass.md`](./docs/design-style-glass.md) (optional Frosted Glass, switchable in Settings) and [`docs/motion-design.md`](./docs/motion-design.md).

**Bedrock path (experimental)** mounts on the same scheduler as version edges:

- Module: `src-tauri/crates/two-pyramid-core/src/bedrock_convert/` (`mapping` / `textures` / `ui` / `potions` / `metadata` / `skybox` / `j2b` / `b2j`)
- Tasks `bedrock_java_to_bedrock` / `bedrock_bedrock_to_java` (`Exclusive` + `Surgeon`)
- Edges: j2b `(84|88|97|104 → 1000)`, b2j `(1000 → 104|97|88|84)`, both declared in `arom/engine/conversion_maps.rs`; the Java intermediate is always **format 104 (26.4-26.4.1)**

### 🧪 Command-line tools (diagnostics / benchmarking / quality gate)

The binary has four headless modes; all are **read-only or self-contained** and never start the GUI:

| Command | Purpose |
|---|---|
| `2-pyramid.exe --convert <pack\|dir> [--to 26.4.1] [--out <dir>] [--report <report.json>] [--folder] [--fast] [--cit] [--no-content-gen] [--no-gen-metadata]` | Runs the **full conversion pipeline** and writes a structured report: structure analysis + pure/total timings (with the IO split) + per-task profile + size delta. A directory is walked recursively for every `.zip` / `.mcpack`. `--fast` turns off the GUI sprite surgery (`run_gui_surgeon`) to isolate its cost. `--folder` writes an extracted directory (Java targets only; an existing same-name directory is an error). CIT conversion is off by default (`--cit` enables it); content generation is on by default (`--no-content-gen` disables it); the `2pyr-gen.json` output metadata is written by default (`--no-gen-metadata` disables it). |
| `2-pyramid.exe --versions` | Lists every target version label with its `pack_format` (tab-separated: `spec<TAB>format<TAB>label`; the first 2 lines are `#` comment headers; `spec` is accepted directly by `--to`, so scripts can enumerate targets). |
| `2-pyramid.exe --analyze <pack\|dir>` | Read-only **structure analysis**: official overlays, `supported_formats` range, non-standard version-folded directories, multi-root packs, with per-layer file counts and override counts. |
| `2-pyramid.exe --pack-diff <A> <B> [--strict] [--json <report>]` | **Quality gate**: PNG compared per pixel, JSON semantically, everything else byte-wise; by default "same pixels, different encoding" is allowed, `--strict` demands identical bytes. Exit code 0/1, usable as a regression check for speed work. |

> **Drag-and-drop conversion**: drop a pack (or a folder of packs) onto **`tools/convert-report.bat`** — the script finds a binary that supports `--convert` (repo build first, then an installed release), asks for the target version, converts, prints both timing figures and the slowest tasks, and saves the JSON report next to the pack while opening its folder.
>
> It can also be scripted (the `.bat` is a pure-ASCII launcher; the logic lives in `convert-report.ps1`):
> ```powershell
> .\tools\convert-report.bat "D:\packs\my.zip" -Target 1.21.4      # explicit version
> .\tools\convert-report.bat "D:\packs"        -MenuChoice 7 -Yes  # menu 7 = 1.21.4, skip confirmation
> ```
> Arguments: `-Target` (version or pack_format), `-MenuChoice` (menu 1–16), `-Yes` (skip confirmation and the final pause), `-NoOpen` (do not open the folder).
>
> **Performance baseline page**: `tools/benchmark/index.html` (single file, zero dependencies) compares the timing breakdown across optimisation steps, with a switch between the two timing methods and the quality-check verdict; how to update the data is in [`docs/benchmark.md`](./docs/benchmark.md).
>
> Maintainer docs: release checklist [`docs/release.md`](./docs/release.md); Store listing copy [`docs/store.md`](./docs/store.md). Full documentation index: [`docs/README.md`](./docs/README.md).

### 🧰 Tech Stack

| Layer | Tech |
|---|---|
| Shell | Tauri 2 (Windows-only, custom frameless window) |
| Frontend | Vue 3.5 + TypeScript 5 + Vite + vue-i18n 10 |
| Backend | Rust + image + zip + winreg + reqwest (update checks) |
| Installer | `installer-app/` (Tauri 2 + Vue 3, embeds `payload.zip`, no-admin HKCU) |
| Release pipeline | `tools/build_release.py` (no third-party packagers) |
| Resources | `src-tauri/UImage/` + `src-tauri/overlay/` |

### 📁 Project Layout

```
2-Pyramid/
├── src/                       Vue 3 frontend
│   ├── components/            Pages & dialogs
│   ├── composables/           useAppInfo / useUpdater / useI18n …
│   └── locales/               zh-CN.json / en-US.json
├── src-tauri/                 Rust backend (main app)
│   ├── src/
│   │   ├── arom/              A-ROM object model plus the execution engine (engine/: version maps and tier bucketing)
│   │   ├── natives/           Native task implementations (eraser / architect / surgeon / reverse)
│   │   ├── pack/              Pack I/O and analysis tools (io / diff / analysis / version_converter)
│   │   ├── bedrock_convert/   Bedrock <-> Java structure conversion (j2b / b2j)
│   │   ├── commands/          Tauri commands
│   │   ├── overlay/           Overlay template generation
│   │   └── lib.rs             Entry: window / single-instance / exit policy
│   ├── UImage/                Built-in texture templates
│   ├── overlay/               Overlay templates
│   └── tauri.conf.json
├── installer-app/             Self-owned installer (embeds payload.zip)
├── brand/                     Brand source SVGs (Precision Geometry), proposal PDF
├── docs/                      Project documentation (flat; index: docs/README.md)
├── tools/                     Build & release tooling (see below)
│   ├── build_release.py       Release pipeline (version check / installer / MSIX / .sha256)
│   ├── set_version.py         Sets all 10 version sites; `--check` gate
│   ├── generate-logos.mjs     Brand PNG generation (brand/ SVG → src/assets + public/)
│   ├── generate-icons.mjs     OS icon generation (ICO / MSIX / installer icons)
│   ├── gen-mc-reference.py    Official client jars -> legacy model fingerprints / target path data
│   ├── convert-report.bat/.ps1 Drag-and-drop convert launcher and its logic
│   ├── benchmark/             Perf baseline page (single-file HTML, zero deps)
│   ├── msi/  msix/            MSI & MSIX packaging resources and package identity
│   ├── gen-task-registry.ps1  Legacy checker (REGISTRY is now 94 entries; `registry_shape_is_pinned` pins it)
│   └── arom-baseline.txt      2.201.0-era content-baseline snapshot (4018 lines; reference only, no longer asserted)
├── BUILD                      Build number (committed; builds only read it)
├── CHANGELOG.md               Changelog
├── legal/                     EULA / Privacy / Disclaimer / Notices / Security / Contributing
└── release/                   Build artifacts (gitignored)
```

### 🤝 Contributing

PRs welcome — see [legal/CONTRIBUTING.md](./legal/CONTRIBUTING.md) and [docs/ci.md](./docs/ci.md). `master` requires the `test` CI check to pass; before pushing, please run the same commands as CI:

```bash
npm ci
npm run build
cargo test --workspace --lib --no-fail-fast --manifest-path src-tauri/Cargo.toml
cargo check --workspace --bins --manifest-path src-tauri/Cargo.toml
```

### ⚖️ Legal

| File | Purpose |
|------|---------|
| [LICENSE](./LICENSE) | MIT — source code |
| [legal/EULA.md](./legal/EULA.md) | End-user notice; does **not** restrict MIT rights |
| [legal/DISCLAIMER.md](./legal/DISCLAIMER.md) | Warranty disclaimer; unofficial Mojang/Microsoft tool |
| [legal/PRIVACY.md](./legal/PRIVACY.md) | Local-first privacy; no telemetry |
| [legal/THIRD-PARTY-NOTICES.md](./legal/THIRD-PARTY-NOTICES.md) | Open-source dependency notices |
| [legal/SECURITY.md](./legal/SECURITY.md) | Vulnerability reporting |
| [legal/CONTRIBUTING.md](./legal/CONTRIBUTING.md) | Contribution guide |

**Credits:** 2-Pyramid is an independent project. Early prototypes and community tools in the Minecraft pack-conversion space informed parts of the design; we thank those authors for their work. Such references do not imply joint copyright, employment, or endorsement. In-app credits live in **Settings → Version Info**. Legal texts are bundled under `legal/` and readable in **Settings → Legal Notices** (when the UI language is English the `legal/en/` copy is preferred, falling back to the Chinese original).

---

## License / 许可

[MIT](./LICENSE) © 2025–2027 2-Pyramid Studio

使用可执行程序时另见 [EULA](./legal/EULA.md) 与 [DISCLAIMER](./legal/DISCLAIMER.md)。请同时遵守 Minecraft EULA 与资源包原作者授权。

## 其它 / Misc

- **静默安装**：`2-Pyramid-Installer.exe --silent [--dir <路径>] [--relaunch] [--shortcuts]`。
- **发行形式**：版本化 EXE → GitHub Releases；MSIX → Microsoft Store。**不再产出 MSI。**
- **可复现性能验证**：测量方法与已证伪的方向保留为本地过程文档，不入库。

**Misc** — the same points in English:

- **Silent install**: `2-Pyramid-Installer.exe --silent [--dir <path>] [--relaunch] [--shortcuts]`.
- **Distribution**: versioned EXE → GitHub Releases; MSIX → Microsoft Store. **No MSI is produced any more.**
- **Reproducible performance verification**: the measurement method and the directions already disproved are kept as local process notes, not tracked.
