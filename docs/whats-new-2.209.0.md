# 2.209.0 — 此版本的新增功能（Partner Center 粘贴用）

> **覆盖范围：2.204.0–2.209.0。** 仓库上一份商店文案归档为 2.203.0；如果 Partner Center 当前版本更高，请按实际版本删减较早条目。
>
> 纯文本字段，**不支持 Markdown / HTML / 图片 / 链接**。以下两段可整段复制（不含本说明与文末字数表）。
> 上限 **1500 字符（含换行与空格）**，实测见文末。

---

## zh-CN

这一版本带来两套完整界面：经典纸墨仍是默认，雾面玻璃现在可以一键切换。首次启动时，从斜切屏幕的左右两半直接点选你的风格；之后可以在设置的外观中随时更换。启动页与向导也会跟随所选设计。

转换与兼容：新增 Java 26.4 / 26.4.1 目标；新增“内容生成（可选）”开关，可按需关闭自动生成内容；内容生成不再覆盖作者已有文件，只补齐缺失项；Java 转换不再改写或删除包内的着色器与后处理配置。旧包升级时会停用未改动的旧原版模型与方块状态，让目标版本加载自己的原生外观。

输出与修复：支持直接输出文件夹（Java 目标）；ZIP 改用最高压缩级别，文本较多的包会更小；转换期自动检查纹理，修正伪装成 PNG 的 JPEG、清理假透明背景；打开“图层修复”后会真正修复透明图层；包分析器支持新版格式字段；OptiFine CIT 转换默认关闭，可在转换页按需开启。

界面更新：启用全新的品牌标识与图标，精简首页装饰标签，移除尚未完成的 Foray 工作台与实验性 AI 设置。

转换仍在本地完成；应用仅在检查更新与下载时连接 GitHub 官方服务器。

---

## en-US

This release brings two complete looks: Paper & Ink remains the default, and Frosted Glass is now one click away. On first launch, pick your style by clicking the left or right half of a diagonally split screen; change it anytime in Settings > Appearance. The startup screen and welcome wizard follow your choice.

Conversion and compatibility: added Java 26.4 / 26.4.1 targets. A new optional Content generation switch lets you turn off automatic content; generation now fills only missing files instead of overwriting your existing ones. Java conversion now preserves shaders and post-processing configuration unchanged. When upgrading older packs, unmodified legacy models and blockstates are disabled so the target version uses its own native appearance.

Output and fixes: Java targets can now output directly to a folder. ZIP output uses maximum compression, so text-heavy packs get smaller. Automatic texture checks repair JPEG files mislabeled as PNG and clean up fake transparency; enabling Layer repair now actually fixes transparent layers. Pack analysis understands newer format fields. OptiFine CIT conversion is now off by default and can be enabled on the Convert page.

Interface updates: a new brand mark and icons, less decorative clutter on Home, and removal of the unfinished Foray workbench and experimental AI settings.

Conversion stays local; the app contacts only GitHub for update checks and downloads.

---

## 字数实测（含换行与空格）

测法：该段第一个非空行到最后一个非空行（不含末尾分隔线），Python `len(text)`，`\n` 计 1。
**实测值由脚本写入下表，不手填。**

| 语言 | 字符数 | 上限 | 余量 |
|---|---|---|---|
| zh-CN | **481** | 1500 | 1019 |
| en-US | **1428** | 1500 | 72 |

✓ 两份都在上限内，可提交。

---

## 覆盖清单与自查

- [x] 覆盖仓库上一份归档 `2.203.0` 之后的全部用户可见版本：`2.204.0`–`2.209.0`（Partner Center 若已高于 `2.203.0`，请按实际提交版本删减）
- [x] 覆盖双视觉与 OOBE 第 00 步、26.4 / 26.4.1 目标、内容生成开关、旧包升级质量、纹理自检、文件夹输出、ZIP 压缩、作者文件保护、着色器保留、图层修复、包分析器、CIT 默认关闭、品牌与界面清理
- [x] 纯文本，无 Markdown / HTML / 图片 / 链接（本文件的标题与说明仅供阅读，粘贴时只取 zh-CN / en-US 两段正文）
- [x] 中英两份均写，内容对等
- [x] 面向用户，不写内部任务名、模块名或实现细节
- [x] 隐私口径与 `legal/PRIVACY.md` 一致：转换本地完成，仅在检查更新与下载时连接 GitHub 官方服务器
- [x] 无性能倍数、未承诺能还原包里原本没有的内容
