# 2.209.1

> 本次主题：**更新协议桥接**。加入 `important` 重要更新优先级、`update-policy.json` 策略解析与完整 SemVer 2.0.0 比较，同时保留全部旧版本解析方式。旧客户端仍能按原规则安装本版；升级后，后续真正需要尽快安装的更新会得到更醒目的提醒。
>
> 本版是普通 `Stable-` 更新，**不是强制更新**。安装包：`2-Pyramid-Installer-2.209.1.exe`（附 `.sha256` 与 `update-policy.json`）。

## 主要变化

### 重要更新 Important

- 更新优先级从两档扩展为三档：`optional`（普通可选）/ `important`（重要更新，强烈建议）/ `safe`（强制更新，不可跳过）。
- 标记为 `important` 时，启动检查会直接进入更新页，并在标签与醒目说明区展示维护者的标题和说明。
- 可以选择「稍后提醒」继续使用当前版本，但不能永久忽略：下次启动会再次提醒。
- 强制更新只由显式 `safe` 或旧 `Safe-*` tag 决定；`major` 升位不再自动强制。
- Release 新增独立策略资产 `update-policy.json`。旧客户端会忽略这个额外文件，不会因新协议而解析失败。

### 更新器新解析

- 版本比较升级为完整 SemVer 2.0.0：`beta.1 < beta.2 < beta.10 < 同核心正式版`，build metadata 不参与排序。
- 支持规范 tag：`v2.210.0` 与 `v2.210.0-beta.1`；新增「预发布阶段更新」标签，测试版升级与转正均可正常提示。
- 测试版标签优先根据 GitHub prerelease 标志与版本 prerelease 判断，不再只依赖 tag 前缀。
- 更新策略缺失、损坏、超过大小上限、超出 `appliesBelow` 或下载失败时，自动回退旧优先级与旧解析，不阻断更新。

### 旧协议完整保留

- 继续识别 `Safe-` / `Stable-` / `UnStable-` / `Beta-` / `v` tag。
- 继续兼容旧安装包命名回退、`master` / `unstable` / `both` 通道值与原有下载校验流程。
- 2.209.1 以旧客户端认识的 `Stable-2.209.1` 发布；旧客户端不会读取重要更新策略，因此本次桥接在旧客户端上显示为普通可选更新。升级到 2.209.1 后，后续发布才会启用新优先级。

### 其他

- 版权年份统一更新为 2025–2027（LICENSE、README、商店文案）。
- 无新增依赖、联网域或权限；更新器仍仅访问官方 GitHub API / Releases。政策策略只决定提示强度，不降低 SHA-256 校验等安全边界。

## 验证

- `cargo test --release --lib`：**69 passed / 0 failed**（更新器 14 项，覆盖完整 SemVer 优先级链、旧 tag / 旧通道兼容、策略解析与降级保护）。
- `npm run build` 通过；经典纸墨与雾面玻璃两套更新页均完成浏览器走查。
- `update-policy.json` 通过 `tools/check_update_policy.py` 校验，发布工作流在构建前再次校验并随 Release 上传。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
