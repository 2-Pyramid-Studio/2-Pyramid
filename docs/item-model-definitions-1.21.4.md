# 1.21.4+ 物品模型定义参考

本文记录 Minecraft 1.21.4（pack_format 46）起的**物品模型定义** `assets/<namespace>/items/<name>.json` 的 schema，以及 2-Pyramid 生成它时用的形状。每条结论标注核对来源：官方客户端 jar 的 `assets/minecraft/items/*.json`（权威）、真实材质包（官方数据不覆盖的写法）、客户端 codec 与反编译（官方数据从不使用的 property）。

## 1. 机制边界

- 46（1.21.4）起，`models/item/*.json` 里的 `overrides` + `CustomModelData` 谓词**不再被读取**；物品到模型的选择搬进 `items/<name>.json`。
- 目标格式 < 46：物品定义在那种客户端上不存在，两个任务都**整段空转**（不写文件、不留 note）。
- 写 `items/<name>.json` 等于**接管**原版那张定义（客户端不会把包里的定义与原版合并）：默认分支若写成自指 `minecraft:item/<name>`，弓的拉弦动画会整段消失。
- 46 之后机制本身没有第二次搬家，因此 `generate_item_definitions` 只挂在 `(42,46)` 一条边上；但**个别物品的官方定义结构会变**（见第 3 节的弩），所以参考数据按格式分档。

## 2. 根结构与节点

```json
{ "model": { "type": "minecraft:model", "model": "minecraft:item/stick" } }
```

`model` 是一棵模型节点树。官方 1.21.4 数据里出现的节点类型与字段：

| `type` | 字段 | 作用 |
|---|---|---|
| `minecraft:model` | `model`、可选 `tints` | 叶子：指向一个模型文件 |
| `minecraft:select` | `property`、`cases`（`[{when, model}]`，`when` 可以是字符串或字符串数组）、`fallback`、可选 `index` | 命中第一个匹配的 case，否则 `fallback` |
| `minecraft:range_dispatch` | `property`、`entries`（`[{threshold, model}]`）、`fallback`、`scale`（默认 1）、可选 `index` | 取**最大且 ≤ 值**的阈值，否则 `fallback` |
| `minecraft:condition` | 见下 | 二选一 |
| `minecraft:composite` | `models`（数组） | 叠加多个子模型 |
| `minecraft:special` | `base` + 硬编码渲染器子类型 | 床 / 箱 / 旗帜 / 盾 / 潜影盒 / 潮涌核心等，外观**无法**被定义改写 |
| `minecraft:constant` | — | 数据包侧写法，资源包里不出现 |
| `minecraft:dye` | 用在 `tints` 里 | 染色 |

`condition` 的三种写法（不要混用）：

```json
{ "type": "minecraft:condition", "property": "minecraft:using_item", "on_true": {}, "on_false": {} }
{ "type": "minecraft:condition", "property": "minecraft:has_component", "component": "minecraft:custom_model_data", "on_true": {}, "on_false": {} }
{ "type": "minecraft:condition", "property": "minecraft:component", "predicate": "minecraft:enchantments", "value": [], "on_true": {}, "on_false": {} }
```

1. 布尔 property（46 起）：`using_item`、`broken`、`fishing_rod/cast` 等。
2. `has_component` + `component`（46 起）：只问"组件在不在"。
3. `component` + `predicate` + `value`（**55 / 1.21.5 起**）：读组件并与 predicate 精确比较，是附魔与伤害条件的唯一入口。

官方 1.21.4 数据里出现的 property：`compass`、`context_dimension`、`fishing_rod/cast`、`has_component`、`time`（带 `source: daytime|random`）、`trim_material`、`use_duration`、`using_item`，以及 `charge_type`（弩）、`display_context`（望远镜）、`broken`（鞘翅）、`bundle/has_selected_item`、`block_state_property`。`custom_model_data` 与 `component` 官方自己不用，见第 4、5 节。

真实 1.21.5 / 1.21.10 材质包里还出现 `minecraft:empty`（"不画"）与 `composite` 叠加 HUD 数字，那是新创作，不是旧机制的翻译。

## 3. pack_format 档位与核对版本

2-Pyramid 支持的 1.21.4+ 目标格式（`pack/version_converter.rs`）：46 / 55 / 63 / 64 / 69 / 75 / 84 / 88 / 97 / 104（Bedrock 目标 1000 在管线内按 104 处理）。参考数据 `item-definitions.json` 只收录有官方 jar 的 5 档，其余按"**≤ 目标的最大已收录档**"回落（`profile_for`；`< 46` 无档 ⇒ 任务空转）。

| pack_format | 官方版本 | 数据档 | 收录定义数 | 与本项目相关的结论 |
|---|---|---|---|---|
| 46 | 1.21.4 | 有 | 162 | 物品定义诞生；弩链 `using_item` 在最外层 |
| 55 | 1.21.5 | 无 → 回落 46 | — | `minecraft:component` condition property 引入（附魔 / 伤害门槛） |
| 63 | 1.21.6 | 无 → 回落 46 | — | 弩状态链无官方模板 ⇒ 跳过 |
| 64 | 1.21.7-1.21.8 | 有 | 83 | 弩链反转：`select(charge_type)` 在最外层 |
| 69 | 1.21.9-1.21.10 | 有 | 95 | jar 自报格式号改用 `resource_major` |
| 75 | 1.21.11 | 有 | 102 | — |
| 84 | 26.1-26.1.2 | 无 → 回落 75 | — | — |
| 88 | 26.2 | 有 | 118 | — |
| 97 | 26.3 | 无 → 回落 88 | — | — |
| 104 | 26.4-26.4.1 | 无 → 回落 88 | — | — |

- 回落规则由单测 `profile_lookup_falls_back_monotonically` 钉住（46 / 55 / 63 / 64 / 69 / 75 / 88 / 97 与 `< 46`）。
- "55 / 63 的物品定义与 46 逐字节相同"是代码注释里的**前提**，没有官方 jar 核对；回落本身是确定的。
- 收录规则（`tools/gen-item-definitions.py` 的 `is_interesting`）：剔除 `minecraft:special`、`minecraft:constant`，以及除 `type` / `model` 外没有别的键的纯 `minecraft:model`（自指与方块物品）。数据文件的 `source` 记着每个来源 jar 的 sha256。

## 4. 数字 `custom_model_data` 的唯一正确形状

```json
{ "type": "minecraft:condition",
  "property": "minecraft:has_component",
  "component": "minecraft:custom_model_data",
  "on_true": {
    "type": "minecraft:range_dispatch",
    "property": "minecraft:custom_model_data",
    "index": 0,
    "scale": 1.0,
    "entries": [
      { "threshold": 5,    "model": { "type": "minecraft:model", "model": "mypack:item/ruby_5" } },
      { "threshold": 1000, "model": { "type": "minecraft:model", "model": "mypack:item/ruby_1" } } ],
    "fallback": { "type": "minecraft:model", "model": "minecraft:item/bow" } },
  "on_false": { "type": "minecraft:model", "model": "minecraft:item/bow" } }
```

- **绝不能用 `minecraft:select`**：它的 `custom_model_data` property 读的是**字符串列表**（1.21.4 客户端取值返回 `List<String>`，case 的 `when` 的 codec 是 `Codec.STRING`）。数字 `when` 会让整份 `items/<物品>.json` 解析失败，客户端回落到 missing model（紫黑格）。`range_dispatch` 的同名 property 才读 `floats[index]`、阈值是数字——这才是老式数字 CMD（1.20.5 组件化后由数据升级落到 `floats[0]`）的入口。
- **外层 `condition` 不是装饰**：`range_dispatch` 在组件不存在时取 `0.0`，会把"没有 CMD 的物品"误判成 `CMD=0`；`has_component` 先确认组件在不在。
- **已知近似**：`range_dispatch` 取"最大的 ≤ 值"的阈值，不是精确相等。整数 CMD 且表里每个用到的值都写了阈值时逐值一致；表里有断档（`5` 与 `100`）时 `CMD=7` 会命中 `5`，而旧 `overrides` 不命中。新版没有"浮点精确相等"的 property，两个任务共用同一个函数，保证这条近似只有一处口径。
- `on_false` 与 `fallback` 都是 `base`（官方默认定义，或自指叶子）；`entries[].model` 可以是任意节点（叶子，也可以是整棵状态链，例如 CIT 的弓）。
- 官方 jar 的 `items/*.json` **不含** `custom_model_data`（Mojang 自己不用），所以该形状无法从官方数据核对，依据是客户端反编译与 codec 校验，写在 `custom_model_data_dispatch` 的注释里。

## 5. 条件形状与版本门槛

### 5.1 附魔（需要 ≥ 55）

```json
{ "type": "minecraft:condition", "property": "minecraft:component",
  "predicate": "minecraft:enchantments",
  "value": [ { "enchantments": ["minecraft:sharpness"], "levels": { "min": 5, "max": 5 } } ],
  "on_true": {}, "on_false": {} }
```

- `enchantments` **永远是数组**（长度 1 也一样）：客户端 codec 是 `Codec.listOf(...)`，裸字符串报 `Not a json array`，整份定义作废。
- 数组元素之间是 OR（= OptiFine 的"任一附魔命中"）；`value` 数组的**各项之间是 AND**，所以多个附魔名不能拆成多项。
- `levels`：`N` → `{"min":N,"max":N}`（精确）；`N-` → `{"min":N}`；`A-B` → `{"min":A,"max":B}`；没写 → 整个字段省略（任意等级）。`255` 不是通配符，写 `{"min":255,"max":255}`。
- 断档列表（`1 3 5`）**跳过**，绝不并成 `1-5`；只有等级没有附魔名**跳过**（OptiFine 指所有附魔等级之和，目标侧只能表达单条附魔的等级）；数字附魔 id **跳过**。
- 官方数据从未用过 `property: minecraft:component`（1.21.4 / 1.21.8 / 1.21.9 / 1.21.10 / 1.21.11 / 26.2 的 `items/*.json` 里出现 0 次），该 property 的依据是真实 1.21.5 / 1.21.10 材质包与 wiki，**无法从官方 jar 验证**。

### 5.2 伤害（需要 ≥ 55）

```json
{ "type": "minecraft:condition", "property": "minecraft:component",
  "predicate": "minecraft:damage", "value": { "damage": { "min": 0, "max": 10 } },
  "on_true": {}, "on_false": {} }
```

`damage` 是**当前已损失耐久**，与 OptiFine `damage=` 一一对应；精确值写成整数。百分比（依赖每个物品的最大耐久）、`damageMask=`、断档列表一律跳过。

### 5.3 手（46 起）

`hand=main|off` 只能近似成 `select(display_context)`，`when` 用数组：

- `main` → `["gui", "firstperson_righthand", "thirdperson_righthand"]`（OptiFine：GUI 里算主手）。
- `off` → `["firstperson_lefthand", "thirdperson_lefthand"]`。
- `ground` / `fixed` / `head` 等无手上下文一律落 `fallback`（宁可少给一张贴图，也不放宽条件）。

### 5.4 `using_item` / `charge_type`：弓与弩的多状态链

弓（1.21.4 / 1.21.10 / 26.2 三个 jar 逐字节同构，跨版本安全；`model` 处写成对应叶子）：

```json
{ "type": "minecraft:condition", "property": "minecraft:using_item",
  "on_true": { "type": "minecraft:range_dispatch", "property": "minecraft:use_duration", "scale": 0.05,
               "entries": [ { "threshold": 0.65, "model": "bow_pulling_1" },
                            { "threshold": 0.9,  "model": "bow_pulling_2" } ],
               "fallback": "bow_pulling_0" },
  "on_false": "bow" }
```

弩（`crossbow_chain_supported`：`target == 46 || target >= 64`；55 / 63 无官方 jar ⇒ 跳过）：

| 目标 | 结构 |
|---|---|
| 46 | `condition(using_item)` → `on_true: range_dispatch(crossbow/pull)`（0.58 → `crossbow_pulling_1`、1.0 → `crossbow_pulling_2`、fallback `crossbow_pulling_0`）；`on_false: select(charge_type)`（`arrow` / `rocket`，fallback `crossbow`） |
| 64+ | `select(charge_type)` 在最外层，`fallback` → `condition(using_item)` → `range_dispatch(crossbow/pull)` |

### 5.5 叠加次序

- 同一物品的多条规则按 OptiFine 优先级（`weight` 降序、路径升序）排序后**倒序折**：每折一次把当前树塞进新条件的 `on_false`，最后折的在最外层 = 优先级最高。正序折会让优先级最低的规则挡住最高的。
- 条件链在**外**、CMD 表在**内**：CIT 命中走 CIT，否则整条旧链（含 `generate_item_definitions` 写好的 CMD 表）原样生效。
- 已有 `condition(has_component) → range_dispatch` 守卫时，新 CMD 条目**并进同一张表**并按阈值重排，不再套一层同形守卫（外层 `range_dispatch` 会截胡内层更高的阈值）。

### 5.6 无法精确表达时

- **如实跳过 + note 写清是哪一条拦下的**，绝不把精确条件放宽成近似条件（"有任何附魔就换皮"、断档并成区间、只保留 CMD 而丢掉附魔半边）。
- **跳过必须零副作用**：可行性检查在写任何模型 / 贴图之前，否则产物里会留下没人引用的孤儿文件。
- 目标 < 55 时，依赖 `minecraft:component` 的规则**整条**跳过。
- CIT 一律**替换**、不用 `composite`：OptiFine 的 `texture=` / `model=` 是整张换掉（模型自带 `parent` 与 `layer0`），按叠加处理会与原版贴图重叠穿帮；"只想叠个小标记"的意图无法与替换区分，不做自动判定。

## 6. 本项目实现位置

| 位置 | 内容 |
|---|---|
| `src-tauri/src/natives/mod.rs` | `CMD_COMPONENT` 常量与 `custom_model_data_dispatch`（**两个任务共用的唯一 CMD 形状**）；两个模块的声明与设计说明 |
| `src-tauri/src/natives/architect/item_definitions.rs` | `generate_item_definitions`（Architect / Parallel，版本边 `(42,46)`）：`table()` 懒解析、`profile_for()` 回落、`pack_item_models()`、`custom_model_data_entries()`（同阈值后者胜）、`run()`（`< 46` 空转、已有定义不覆盖、平凡定义不生成、官方模板原样保留在 `fallback` / `on_false`） |
| `src-tauri/src/natives/architect/item-definitions.json` | 按 `pack_format` 索引的官方默认定义（`profiles` + `source` jar sha256） |
| `tools/gen-item-definitions.py` | 从官方客户端 jar 重新提取（读 jar 自报的 `pack_version.resource` / `resource_major`，不写死格式号）；`is_interesting` 过滤 |
| `src-tauri/src/natives/surgeon/cit_item_definitions.rs` | `generate_cit_item_definitions`（Surgeon / Exclusive，版本边 `(46,55)`）：`ROOTS`（`optifine/cit` + `mcpatcher/cit`）、`parse_properties`（首个键优先）、`parse_list`（逗号与空白都是分隔符）、`parse_levels` / `parse_damage`（连续区间合并、断档报错）、`state_chain` / `crossbow_chain_supported`、`wrap_condition` / `apply_conditions`、`merge_into_definition`（CMD 表在内、条件链在外、倒序折、附魔 / 伤害指纹幂等）、`is_cmd_component_guard` / `merge_into_existing_cmd_table`、`build_leaf`（可行性检查前置）、`copy_model` / `rewrite_textures` |
| `src-tauri/src/native_run.rs` | `CIT_ROOTS`（与模块内 `ROOTS` 必须相等，单测钉住）、`plan_task_enabled`（`convert_item_definitions` 默认 true；`convert_cit` 默认 false，`delete_cit` 优先）、管线开始时把 `pack.mcmeta` 写成目标格式（任务读到的目标格式恒等于驱动里的 `target_version`） |
| `src-tauri/src/arom/engine/conversion_maps.rs`、`scheduler.rs` | 两条版本边的登记与位置守卫测试 |

## 7. 明确不做的

- 降版（46+ → 42 及以下）不清理 `assets/minecraft/items/*`：`overrides` 无法从 `select` / `range_dispatch` 树可靠反推，猜着还原会产生错误的 `overrides`。
- 只处理 `assets/minecraft/models/item/*.json` 的**直接子文件**；第三方命名空间没有官方定义可参照，不凭空造。
- 不生成模型几何（`models/item/*` 一律不动）；不收录 `minecraft:special` / `minecraft:constant`。
- CIT 里未列入第 5 节的条件（`stackSize=`、`components.*`、非 `CustomModelData` 的 `nbt.*`、`model.<状态>=`、`type≠item`、无 CMD 也无条件等）一律跳过并记 note。
