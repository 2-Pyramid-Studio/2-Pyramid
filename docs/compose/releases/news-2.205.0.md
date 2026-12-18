# 2.205.0

> 本次主题：**Java 26.4–26.4.1 适配与可选内容生成**。新增合并目标 `26.4-26.4.1`（`pack_format` 104），
> 同步更新 `pack.mcmeta`、26.4 着色器表、Bedrock 中间态与参考数据；转换页新增「内容生成（可选）」开关；
> 1.21 风弹贴图不再自动生成。本版同时包含 2.204.0 之后合入的 CIT 伤害 / 弩状态支持与包分析器修复。
> 本版是普通 `Stable-` 更新，**不是强制更新**。

## 主要变化

### Java 26.4 / 26.4.1

官方 26.4 与 26.4.1 客户端 jar 的 `version.json` 都自报资源格式 **104.0**，本版把两者合并为一个目标区间
`26.4-26.4.1`：

- 版本选择器与 `--versions` 新增 `Java 26.4-26.4.1`（`pack_format` 104）；`--to 26.4`、`--to 26.4.1` 与
  `--to 26.4-26.4.1` 均可解析，CLI 未指定目标时的默认版本也升到 104；
- `pack.mcmeta` 写 `min_format: [104,0]` / `max_format: [104,0]`（26.3 仍保持官方的 `[97,0]`–`[97,1]`）；
- 转换图新增 `97 ↔ 104` 边，正反向都跑 `adapt_java_shaders`；
- Bedrock 中间态从 97 升到 104，并新增 `104 ↔ 1000` 转换边；
- 旧原版模型识别数据重新生成：28 个官方客户端 jar、24 个目标档位，新增
  `target_missing[104]`（799 models / 96 blockstates），`--check` 通过。

### 26.4 着色器适配

26.4 重排 / 替换了部分核心着色器，适配表现按目标格式更新：

- `blit_depth` → `blit_depth_bounds`、`screenquad` → `screentriangle` 成组改名；
- 白名单保留 `blit_clouds`、`sky_occluder` 等新核心程序，并补上 `integrate_depth` /
  `oit_depth_bounds_cull`；
- 26.3 及更旧目标的表保持不变，避免回归。

### 可选内容生成

转换页新增「**内容生成（可选）**」开关（配置 `generate_content`，**默认开启**）：

- 开启时，升级会按包里已有贴图近似生成目标版本新增内容（Architect 阶段各 `generate_*` 生成任务）；
- 关闭后，计划阶段过滤这些生成任务，只做版本与结构转换；缺少的新内容贴图由目标版本原版资源补齐；
- 物品定义迁移（`generate_item_definitions`）与 OptiFine CIT 转换（`generate_cit_item_definitions`）
  各有独立开关，不受本项影响；
- CLI 新增 `--no-content-gen`；开关随配置备份 / 迁移，并作为 `2pyr-gen.json` 的第七个转换开关记录
  （中英 EULA / PRIVACY 已同步披露）。

### 风弹贴图不再生成

`generate_tricky_trials_breeze` 不再生成 `item/wind_charge.png` 与
`entity/projectiles/wind_charge.png`；反向任务也同步不再删除这两个路径，避免降级时误删作者自己的同名贴图。
`wind_charged` 状态效果图标仍按原逻辑生成。

### 其它转换能力与修复

以下是 2.204.0 之后合入、随本版一起发布的内容：

- **CIT 伤害条件**：把 `damage=0` / `damage=0-10` 这类绝对值 / 绝对区间转成 1.21.5+ 的
  `condition(component, predicate=minecraft:damage)`；百分比、`damageMask` 与断档列表仍如实跳过；
- **CIT 弩多状态贴图**：按原版弩链重建 `crossbow_standby` / `pulling_0..2` / `arrow` / `firework`，
  区分 1.21.4 与 1.21.7+ 的结构；55 / 63 两档继续跳过并记录；
- **包分析器**：支持 1.21.9+ 的 `min_format` / `max_format`（数字或 `[major, minor]` 数组），
  基础层格式回落到 `min_format`，不再显示为未知格式。

## 验证

- `cargo test --lib`：**382 passed / 0 failed / 6 ignored**；
- `npm run build`（`vue-tsc -b` + Vite）通过；
- 样例包实转 26.4.1：`pack.mcmeta` 为 `[104,0]`，`2pyr-gen.json` 含 `generate_content: true`；
  `--no-content-gen` 时计划任务数从 39 降到 28，内容生成器被正确跳过；
- `tools/gen-mc-reference.py --check` 通过。

## 已知边界

- 内容生成仍是**近似贴图**（手工标定的色相 / 饱和度 / 明度），不是原版资源；可在转换页关闭；
- 26.4 新增的霜冻系物品 / 方块暂未额外编写近似贴图生成任务，缺少的新内容由目标版本原版资源补齐；
- Bedrock 双向转换仍为实验性；
- 风弹贴图不再生成是有意变更，不从原版补回。

---

完整变更记录见 [CHANGELOG.md](../../CHANGELOG.md)。
