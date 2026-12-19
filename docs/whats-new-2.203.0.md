# 2.203.0 — 此版本的新增功能（Partner Center 粘贴用）

> **重要：Microsoft Store 上一版是 2.200.0**，用户是从 2.200.0 直接跳到 2.203.0。
> 因此这份文案必须覆盖 **2.201.0 + 2.202.0 + 2.203.0** 三个版本的改动，
> 而不是只写 2.203.0 —— GitHub 用户可以逐版升级，商店用户不能；
> 只写最后一版等于让商店用户以为这两个版本之间什么都没变。
>
> 纯文本字段，**不支持 Markdown / HTML / 图片 / 链接**。以下两段可整段复制。
> 上限 **1500 字符（含换行与空格）**，实测见文末。

---

## zh-CN

这一版更新包含三个版本的改动，主题是界面重做、深色模式，以及新版游戏格式的支持。

深色模式：新增浅色 / 深色 / 跟随系统三档，覆盖所有界面、对话框与通知窗口。配色体系重新整理，深浅两套各取同一色相的一套色阶。

界面重做：首页、转换页、覆盖页面、设置页统一到同一套版式与字阶；中文排版修正——此前中英混排会落到两套字体上，字重与重心不一致；首次启动向导重新排版。设置页的动画选项新增实时预览，改档位立刻能看到区别。

新版游戏格式：从 1.21.4 起游戏改用新的物品模型定义，旧包转过去后自定义外观会静默消失。现在这些外观能正确迁移；OptiFine 的 CIT 自定义物品贴图也会一并转换。

更新界面重做：更新不再是弹窗，而是独立页面。能看到下载速度与剩余时间，失败可直接重试，出错会说明是网络、超时、服务器还是磁盘的问题。当发布页缺少校验文件、或校验文件下载不下来时，可以阅读说明后选择跳过校验继续安装；哈希值确实对不上的情况不提供这个选项。

转换修复：旧包转到 1.21.4 以上时，按钮的立体描边会被抹平成纯色粗边，现已恢复原有观感。

---

## en-US

This update spans three releases: a rebuilt interface, dark mode, and newer game formats.

Dark mode: light, dark, or follow the system, across every screen, dialog and notification. Colours were consolidated onto one token set, with matching ladders built from one hue.

Rebuilt interface: home, conversion, overlay and settings now share one layout and type scale; Chinese typesetting was corrected -- mixed Chinese and English previously rendered in two different fonts with mismatched weight and centring; the first-run wizard was re-laid out. The animation option in settings now previews changes live.

Newer game formats: from 1.21.4 the game uses item model definitions, and packs converted to it silently lost their custom appearances. Those now carry over correctly, and OptiFine CIT custom item textures are converted along with them.

Rebuilt update screen: updating is now its own page rather than a dialog, with download speed and time remaining, direct retry on failure, and a message saying whether the problem was the network, a timeout, the server or the disk. When a release has no checksum file, or the checksum cannot be downloaded, you can read an explanation and choose to install without verification; this is not offered when the hash actually mismatches.

Conversion fix: packs converted to 1.21.4 and later had the raised borders on buttons flattened into plain thick edges. They now keep their original appearance.

---

## 字数实测（含换行与空格）

测法：该段第一个非空行到最后一个非空行（不含末尾分隔线），Python `len(text)`，`\n` 计 1。
**实测值由脚本写入下表，不手填。**

| 语言 | 字符数 | 上限 | 余量 |
|---|---|---|---|
| zh-CN | **477** | 1500 | 1023 |
| en-US | **1442** | 1500 | 58 |

✓ 两份都在上限内，可提交。

---

## 自查

- [x] **覆盖 2.200.0 → 2.203.0 全部三个版本**，不是只写 2.203.0
- [x] 纯文本，无 Markdown 标记（本文件分隔线仅供阅读，**粘贴时不要带上**）
- [x] 中英两份都写，内容对等
- [x] 不用内部术语（无模块名、任务名、版本边、闸门）
- [x] 面向用户，不写实现细节
- [x] 无「文件绝不上传」这类绝对表述
- [x] 性能不给倍数（本区间无同口径可比数字）
- [x] 不承诺比产品更强：未声称能还原包里原本没有的内容
