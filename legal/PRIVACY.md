# 隐私说明 / Privacy Policy

**生效日期：** 2027-01-02<br>
**适用产品：** 2-Pyramid（Windows 桌面应用及自研安装器）

2-Pyramid 的设计原则是：**完全本地处理、无账号、无遥测**。下文说明我们实际会与不会收集什么。

---

## 一句话结论

转换资源包时，你的文件**不会离开本机**。我们不上传任何个人身份信息，也不做使用行为追踪。转换产物默认带有一份**不含个人信息**的转换参数记录（`2pyr-gen.json`，见第 2.1 节），可在转换页关闭。

---

## 1. 我们不收集的内容

- 不上传你导入的资源包、贴图、着色器或覆盖包配置
- 不采集崩溃堆栈自动上报、不埋点、不统计 DAU/功能使用率
- 不要求注册账号，不存储密码、邮箱、手机号
- 不读取与功能无关的浏览器历史、通讯录或其它应用数据

你填写的「显示名称 / 用户名」仅保存在本机配置中，用于主页问候语，可随时在设置中修改或清空；**不会上传**。

## 2. 本机存储（多个目录，用途如下）

| 内容 | 实际位置 | 说明 |
|------|----------|------|
| 用户设置、历史、背景图、备份 | 用户主目录下的 `.2pyr`（如 `~/.2pyr` / `%USERPROFILE%\.2pyr`） | `configs/settings.json`、`history.json`、`background/`、`backups/` |
| 覆盖包项目 | 系统「文档」目录下的 `2-Pyramid` | 项目元数据与你编辑的覆盖包工作区 |
| 运行日志 | 系统「本地应用数据」下的 `2-Pyramid\logs` | 日期滚动日志，可经「设置 → 开发者模式 → 导出日志」导出 |
| 更新标记 | 系统「配置」目录下的 `2-Pyramid` | 应用内更新状态 |
| 转换临时文件 | 系统临时目录（`.2pyr-work-*`） | 解压与中间产物；正常结束后由后台线程或独立子进程清理，异常退出残留会在下次转换启动时清除 |

日志可能包含**文件路径**与错误信息，便于排障。**两种导出（会话日志 / 磁盘日志）默认都会脱敏**：导出的文件会自动隐藏 Windows 用户名、机器名、IP、邮箱、API Key/token，并把包路径的目录部分压成 `<path>\文件名`（仅导出文件脱敏，磁盘日志与界面保持原文，便于你自己排查）。可在「设置 → 开发者选项」关闭脱敏；开发者模式下还可导出未脱敏原文（需二次确认，请勿公开分享）。

## 2.1 转换产物中的元数据文件（2pyr-gen）

**Java 版**资源包转换成功后，产物**包根目录**会写入 `2pyr-gen.json`（**默认开启**，可在转换页关闭；关闭后不生成该文件）。它只属于**本地产物**：不会上传，也不会发送给任何人；只有你把转换后的包分享出去时，它才随包一起被分发。

记录内容**仅限转换参数**：

- 生成器名称、版本号与构建号（BUILD）
- 生成时间（UTC，RFC 3339 秒级）
- 源与目标的 `pack_format`、目标版本标签（能可靠取得时）
- 本次转换的五个开关（图层修复、物品定义升级、OptiFine CIT 转换、彻底删除 CIT、内容生成）

**不包含**文件路径、Windows 用户名、机器名、硬件 ID、UUID、IP 地址或网络信息。文件另含一行**中性说明**（告知接收方该文件由 2-Pyramid 生成、Minecraft 不读取、可在转换页关闭），不属于个人信息。用途是让转换产物可追溯、便于排障；Minecraft 客户端**不读取**该文件，它不参与资源包加载。

如果分享产物时不想带上这些转换参数，请在转换页关闭「写入转换参数」，或转换后手动删除该文件（删除不影响资源包使用）。

## 3. 网络访问（在你主动触发时，或「自动检查更新」开启时）

| 场景 | 目的地 | 数据 |
|------|--------|------|
| 检查更新 | GitHub Releases API（`api.github.com`） | 获取 Release 列表与更新策略；不上传资源包或设备指纹 |
| 下载更新（自动，默认） | `dl.2pyr.win`（本项目部署在 Cloudflare Workers 的加速节点）；不可用时回退 `github.com` / `objects.githubusercontent.com` | 下载官方安装包、`.sha256` 与 `update-policy.json`；只代理本项目官方 Release 资产，回退时从头下载并使用同一期望哈希校验 |
| 下载更新（手动选择） | 仅所选的 `dl.2pyr.win` 或 GitHub 官方域 | 「设置 → 版本设置 → 更新下载源」可选择「自动 / 加速节点 / GitHub 直连」，从下一次下载生效 |

> `dl.2pyr.win` 是本项目自建的官方加速节点，不是第三方镜像站。它位于 Cloudflare 的网络边缘，
> 与其他 HTTPS 请求一样，Cloudflare 会为请求处理与网络安全接触连接元数据（如 IP 地址、
> User-Agent）；本应用不会通过更新请求上传你的资源包、本机文件或账号信息。旧第三方镜像
> `cdn.5eggpack.top` 已于 2026-10 彻底移除，应用不再向该域名发出任何请求。

**自动检查更新默认开启**：应用启动时会请求一次 release 列表（即上表第一行）。在「设置 → 版本与更新」关闭「自动检查更新」后，只有你主动点击检查/下载时才会联网。除此之外，应用不会发起上述网络请求。

**本机回环通信（不出网）**：应用启动时会在 `127.0.0.1:24157` 绑定**单实例锁**（第二次启动借此把参数投递给已运行实例），debug 构建另在 `127.0.0.1:24159` 起一个动作流端口。两者都**只监听回环地址**，不监听外部网卡、不接受局域网连接，也不传输任何资源包内容。

## 4. 第三方处理者

除更新检查（GitHub）与更新下载（GitHub 官方域，以及自动或手动选择加速节点时的自建 Cloudflare Workers）外，本软件**不向第三方发送数据**，也不会将你的资源包内容上传到任何服务器。

## 5. 分享码

覆盖包「分享码」（`2PYR-…`）由本机导出、通过你自己的渠道粘贴传输。应用本身**不代传、不托管**分享码。若你使用第三方平台分享，请同时阅读该平台的用户协议与隐私说明。

## 6. 未成年人

本软件不面向 13 岁以下儿童设计，也不会在知情情况下收集儿童个人信息。

## 7. 你的权利

- 可随时删除第 2 节所列各目录中的数据以清除本地记录（主要为 `~/.2pyr`、文档与本地应用数据下的 `2-Pyramid`）
- 可卸载应用；卸载器默认保留用户数据，删除数据需你手动操作
- 对隐私有疑问，请在仓库 Issues 提问

## 8. 变更

政策更新会修改文首日期并在仓库说明。重大变更将通过 Release Notes 提示。

## 8.1 仓库层面的数据流（与应用无关）

本节说明的是 **GitHub 仓库**，不是安装后的应用：

- **Issue / PR / 提交元数据 → 飞书（Lark）**：本仓库的 GitHub Actions 工作流（`.github/workflows/feishu-notify.yml`）会把 **Issue 与 PR 的标题、作者用户名、链接，以及提交元数据**发送到项目维护的第三方飞书（Lark）webhook，用于通知维护者。这些信息在 GitHub 上本就是**公开内容**，不包含你本机的任何数据或资源包内容；若你不希望被转发，请不要提交 Issue / PR，或要求维护者移除该 webhook。
- 应用本身**从不访问飞书**，也不会把资源包内容发往任何地方。

## 9. 安装与卸载（EXE / MSIX / 静默）

静默安装（`--silent`）不会额外上传数据。卸载删除程序文件；`~/.2pyr` 等用户数据默认保留。GitHub Releases 的 exe 安装器与 Microsoft Store 的 MSIX 包写入的是**同样的逻辑路径**，但 MSIX（打包应用）下 Windows 会把 `%APPDATA%` / `%LOCALAPPDATA%` / `%TEMP%` 写入**重定向到包专属的虚拟化位置**，因此实际落盘位置与 exe 版不同（卸载行为由商店条款约束）。

---

**English summary:** 2-Pyramid processes resource packs entirely on your device. No account, no telemetry, no upload of your packs. Network is used only for update checks — **automatic update check is on by default at startup** and can be disabled in Settings — and for downloading official update assets. Download settings offer Auto (prefer our Cloudflare Workers accelerator `dl.2pyr.win`, fall back to direct GitHub), Accelerator only, or GitHub direct. The accelerator only proxies this project's allow-listed Release assets; standard HTTPS connection metadata is handled by Cloudflare. Share codes are exported locally; the app does not host them.

**联系方式：** GitHub Issues — https://github.com/2-Pyramid-Studio/2-Pyramid/issues
