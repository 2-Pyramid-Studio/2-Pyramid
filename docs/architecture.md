# 2-Pyramid 转换核心架构（A-ROM）

转换内核是 `src-tauri/src/arom/` 的 **A-ROM 对象模型**：一次转换自始至终只操作一个受管对象模型，
任务不落临时目录、不逐文件读写磁盘。任务实现全部在 `src-tauri/src/natives/`，任务元数据在
`src-tauri/src/task_registry.rs`，编排与派发在 `src-tauri/src/native_run.rs`，生产入口是
`src-tauri/src/pack/version_converter.rs::process_zip_timed`。

| 文件 | 职责 |
|---|---|
| `arom/source.rs` | L0 来源：`Source` trait 与 `ZipSource` / `DirSource` / `MemSource` |
| `arom/store.rs` | L1a 不可变基座 `BasePack`：arena + 路径驻留 + 索引 |
| `arom/layer.rs` | L1b 变更：`Layer` / `Tx` / `Pack` / `PackView` / `BlobStore` |
| `arom/view.rs` | L2 按需类型化视图（mcmeta / image / text / json）与按包版本失效的缓存 |
| `arom/structure.rs` | L3 只读结构分析（多根 / overlays / 版本折叠目录 / supported_formats） |
| `arom/serialize.rs` | 序列化：`write_zip` / `write_zip_atomic` |
| `arom/task.rs` | 任务契约 `TaskDecl` / `ScopeSet`、阶段 `Tier`、冲突判定 |
| `arom/limits.rs` | `SafeLimits`：条目数 / 深度 / 总量 / 单文件 / 压缩比限额 |
| `arom/pathview.rs` | 对象模型 ↔ 磁盘目录往返（只有目录形态的步骤需要） |
| `arom/engine/` | 计划（`conversion_maps`）与按阶段分桶执行（`scheduler`） |

## 1. 对象模型

### 1.1 `Pack`：一次转换的全部状态

`Pack` = 不可变基座 + 来源 + 字节仓库 + 已提交层 + 版本号 + 视图缓存。

- `base: BasePack`——源包的条目表，构建期**不读任何字节**、不算哈希，只记长度与来源索引。
  条目放在 arena（`EntryId` 即下标），路径字符串由 `PathInterner` 驻留一份，`BTreeMap<PathId, EntryId>` 做唯一路径索引。
  目录是一等条目（空目录保留）；文件隐含的祖先目录会被显式化成条目，因为旧管线解压时会在磁盘上建出它们。
  源容器内同路径重复时索引指向最后一个（后者胜），被遮蔽者标 `shadowed` 留作分析。
- `source: Box<dyn Source>`——`ZipSource` 在包生命周期内持有容器句柄（有句柄池，读取期间不持锁），
  只驻留元数据、字节按需读；索引顺序 == 容器内顺序，是产物确定性的来源。
  `DirSource` 把已解压的目录树当来源（顺序按路径排序、方法视为 `stored`、CRC 按需算）；`MemSource` 供测试。
- `blobs: Mutex<BlobStore>`——任务生成 / 改写后的字节，可带预算，超预算报 `AromError::Budget`。
- `layers: Vec<Layer>` + `version: u64`——每提交一层版本号加一，视图缓存随之整体作废。

### 1.2 `Layer`：一层变更

`Layer` = 前缀改名规则 + 路径覆盖写入表，键是路径字符串。

- 层内顺序固定为**先改名（作用于下一层的结果）再写入**，因此任务写入的永远是最终路径。
- 目录级改名 / 复制是前缀规则（`PrefixRule`，`RenameMode::{Move, Copy}`），不物化子条目。
- `Slot::Present(Body)` 写入，`Body` 为 `Base{src_idx}`（引用源条目）/ `Blob`（新字节）/ `Alias`（指向另一路径，不复制字节）/ `Dir`；
  `Slot::Tombstone` 删除并隐藏整棵子树。
- **不在任何层里出现的路径就是未触碰**，序列化时自然透传，没有 dirty 标记。

### 1.3 `Tx` 与 `PackView`：读写分离

- `Tx` 只持 `&Pack`，写只落到自己的层：`put` / `put_image` / `alias` / `remove` / `mkdir` / `rename_dir` / `copy_dir`。
  读走 `Tx::view()`——它同时能看到已提交层与本事务的在途写入。
  事务自带的图片缓存与条目表缓存按「本事务写入数」失效（已提交层在事务期内不变）。
- 提交必须由 `Pack` 侧发起：`let layer = tx.into_layer(); pack.commit(layer);`；`tx.abort()` 直接丢层即回滚。
  因为只借 `&Pack`，同一批次的多个任务可以各自持事务并发算层。
- `PackView` 是只读视图：基座 + 已提交层（+ 可选在途层）。`resolve` 惰性（逐层表查找 + 字符串前缀运算），
  `entries()` 物化全表（路径有序），`effective_dirs()` 给出显式目录 ∪ 隐含祖先目录。
- `Pack::commit_batch` 与 `ConflictPolicy` 提供并行层的冲突检测（同一路径被两层写入，或一方删掉另一方的子树），默认拒绝。
- 类型化视图（`arom/view.rs`）按需解析并缓存：`mcmeta()` / `mcmeta_at()` / `image()` / `text()` / `json()`；
  解析失败返回 `AromError::View`，不 panic；在途事务的视图不参与包级缓存。

### 1.4 结构与序列化

- `structure.rs` 只吃 `PackView`，给出包根（Java `pack.mcmeta` / Bedrock `manifest.json`）、overlays 及其覆盖计数、
  版本折叠目录、`supported_formats` 与告警列表；解析失败只进 `warnings`，不返回 `Err`。
- `serialize.rs` 把有效条目写回 zip：压缩方法按扩展名白名单（图片 / 音频 / `.bin` 等 `Stored`，其余 `Deflated`，
  Deflated 固定最高级别）；**只有「源方法 == 白名单方法 == `Stored`」才零解压透传原始字节**，其余解压后按白名单重压；
  目录条目 = 显式目录 ∪ 隐含祖先目录；条目顺序由 `OrderPolicy` 决定（默认目录在前、各自按路径排序）；
  `write_zip_atomic` 走临时文件 + 改名。

## 2. 管线阶段

```
预检（version_converter）  解压 → Bedrock 探测 → 目录规整 → 读源格式 → 只读结构分析
计划（Scheduler::plan）    版本图 BFS → 边上的任务名（去重、保序）→ 开关过滤 → 静态条件注入
执行（native_run）         前置批 → 按 tier 切段：并行批算层 → 串行任务 → 提交
收尾                       延迟删除 / 整棵删除开关 → cut_gui 直连步骤 → tail（pack.mcmeta）→ 输出
后处理（仅 Bedrock 目标）  j2b 边任务 → 重打包 .mcpack
```

- **目录规整**：`normalize_pack_structure` 把嵌套或带额外扩展名的 `pack.mcmeta` 提到包根（内容必须能解析出版本号才认）。
- **Eraser**：删除、改名、停用（整棵子树删除、目录改名、旧原版模型指纹停用、假 PNG 重编码）。
- **Architect**：生成目标版本新增的内容（贴图 / UI / 物品定义），多数受「内容生成」开关控制。
- **Surgeon**：原位改写与重排（GUI 图集、盔甲模型路径、着色器体系、OptiFine CIT 转物品定义）。
- 阶段类型 `arom::task::Tier` 是全库唯一的阶段枚举（Eraser → Architect → Surgeon → Closure，Closure 桶当前无任务登记）。

### 反向任务与「无法反推 ⇒ 显式空操作」

- 反向（降版）任务名带 `reverse_` 前缀，挂在 `conversion_maps.rs` 的 `reverse` 表上，语义是删掉新版本内容 / 把路径改回旧名。
- **无法从产物反推原状的转换，反向侧就是显式空操作**：`reverse_trivial` 里的 noop 任务把读写范围都声明为空、
  `run` 直接返回默认 `Outcome`（例如 `reverse_cut_gui`、`reverse_fix_horse_ui`、`reverse_overlay_icons`、`reverse_fix_ui_sub_hand`），
  而不是留一个"看起来会做点什么"的占位实现。
- 需要保留时机的删除走**延迟删除**：任务只在 `Outcome::deferred_removals` 登记路径，由驱动在清理点统一 tombstone，
  否则更晚的任务会看不到源文件。
- 无法等价表达的语义（如 CIT 的附魔条件）如实跳过并写进 `Outcome::notes` / `skipped`，驱动逐条 warn，不静默。

## 3. 调度

### 3.1 版本图 BFS（`arom/engine/scheduler.rs`）

- `calculate_path(source, target)`：`target >= source` 用 `forward` 表，否则用 `reverse` 表；由边的键建邻接表，
  从源版本做 BFS，用 `parent` 回溯出 `(from, to)` 边序列；不可达返回 `EngineError::PathNotFound`。
- `get_tasks_for_path_with_rules`：按边顺序取该边登记的任务名，`seen` 去重并保持首次出现顺序；
  另有一条特例——边 `(9, 12)` 且目标版本 > 15 时不选 `fix_tabs`。
- **目标内容迁移不按边绑定**：`native_run::inject_target_content_tasks` 只读源/目标版本和用户开关，
  静态补上 `generate_item_definitions`（目标 ≥46）和 `generate_cit_item_definitions`（目标 ≥55 且开启 CIT）。
  这样源包即使已经越过挂载边，只要仍带旧 `overrides` / CIT 也会被处理；规划器不扫描包内容，
  是否真的有输入由任务运行时用索引查询自检。
- `Scheduler::plan(source, target)` 是**生产驱动取任务顺序的唯一来源**（只选名字，不执行）。
- `execute_version_conversion` 把选中的任务按 tier 分桶依次执行（Eraser → Architect → Surgeon → Closure）：
  Architect / Surgeon 段内先把 `TaskType::Parallel` 的任务用 rayon 并发跑，再串行跑 `Exclusive` / `Hybrid`；
  Surgeon 段用一把 `RwLock` 保证「先并行、后独占」的先后关系。失败汇总成 `EngineError::Tier`。
  生产里只有 Bedrock 边任务（j2b / b2j）走这条执行路径，Java 转换由驱动自己按 `plan` 派发。
- 逐任务耗时记进同一张全局表（`record_task_time` / `take_task_timings`），引擎与驱动共用，日志据此输出任务画像。

### 3.2 版本边（`arom/engine/conversion_maps.rs`）

- 纯数据：`VersionMap = HashMap<(u32, u32), Vec<String>>`，`ConversionMaps { forward, reverse }`。
  列表内顺序即语义；`HashMap::insert` 是覆盖语义，**同一条边必须写进同一个 `insert`**，否则先写的那条会静默失效。
- 空列表也是有效登记（表示"这一段只改 `pack_format`"）。边与任务数以 `conversion_maps.rs` 为准。
- Bedrock 用伪版本号 **1000**：`forward` 的 `(84|88|97|104) → 1000` 登记 `bedrock_java_to_bedrock`，
  `reverse` 的 `1000 → (84|88|97|104)` 登记 `bedrock_bedrock_to_java`。
  生产不直接跑这些边：Bedrock 目标先在管线里转成 Java 中间态（`java_target`），管线结束后再由
  `run_bedrock_edge_task` 通过 `Scheduler::execute_version_conversion` 跑 j2b；Bedrock 源包则先跑 b2j，
  把转好的树打成临时 zip 作为管线输入。

### 3.3 并发类型与阶段

- `TaskType::{Parallel, Exclusive, Hybrid}` 定义在 `scheduler.rs`，与 `Tier` 一起登记在 `task_registry.rs`。
- 驱动按 `plan` 顺序切出**相邻同 tier 的段**，段内 `Parallel` 进并行批、其余串行（与引擎同一套语义）。

## 4. 任务元数据与派发

- `task_registry.rs`：`REGISTRY`（名字 / 并发类型 / 阶段，顺序即语义）+ `AUXILIARY`（`adapt_java_shaders` 与两个 Bedrock 任务）
  + `lookup` / `tier_of`。任务数以 `task_registry.rs` 为准；查不到阶段的名字会被驱动兜底当成 Eraser，因此登记必须完整。
- `natives/`：每个任务模块提供 `decl() -> TaskDecl` 与 `run(&mut Tx) -> Result<Outcome, AromError>`
  （`PilotFn`），`Outcome` 携带 `changed` / `skipped` / `notes` / `deferred_removals`。
- `native_run.rs::run_native(input, workdir, output, opts, tail)` 是驱动：
  1. 打开 `Pack`（zip 或目录），并在管线开始时就把 `pack.mcmeta` 钉成目标格式（任务读到的目标格式因此恒等于传入值）；
  2. `Scheduler::plan` → `plan_task_enabled` 按用户开关过滤 → `inject_hygiene_tasks` / `inject_legacy_models_task` / `inject_target_content_tasks` 按静态条件注入（不读包内容）；
  3. **前置批**：Eraser 级任务与 `EARLY_NATIVES` 名单里的任务先于计划槽位执行；
  4. 其余任务按 tier 段执行：并行批用 rayon **只并发算层**（`build_layer_for_task` 只读 `&Pack`），
     再由 `apply_parallel_layers` **按计划顺序串行落盘并 `pack.commit`**，因此产物与逐任务串行执行一致；
  5. 清理点统一应用延迟删除，以及 `delete_shaders` / `delete_cit` 两个整棵删除开关；
  6. `cut_gui` 直连步骤 → `tail`（改写 `pack.mcmeta`、可选写 `2pyr-gen.json`）→ 输出；
  7. 输出：`Output::Zip` 由 `write_zip` 直接从视图序列化（不物化 workdir）；`Output::Dir` 才逐层镜像到目录并 `harvest` 差异。
- `native_for(name)` 是「这个名字有没有原生实现」的唯一来源；计划里出现没有实现的名字会**直接报错**，不静默跳过。

## 5. 产物一致性怎么保证

- **作用域契约**：每个任务的 `decl()` 精确声明读写范围；`scope_violations` 检查层里的写入是否越界，
  `MixedRunOptions::strict_scopes`（默认开）越界即失败，否则记进报告。
- **阶段一致性**：原生任务声明的 `tier` 必须与 `task_registry::tier_of` 一致，不一致直接报错（阶段决定相对位置）。
- **确定性提交**：层合并顺序 == 提交顺序 == 计划顺序；并行只发生在算层阶段；序列化顺序由 `OrderPolicy` 固定。
- **不覆盖作者内容**：Architect 生成器在写入每个目标图片（及其 `.mcmeta`）前检查目标是否已存在；
  已存在的目标逐项跳过并计入 `Outcome::skipped`，其余缺失目标仍正常生成。检查走 `Tx::exists`
  的路径索引查询，不预扫描包、不解码目标图片。
- **目录镜像契约**（仅 `Output::Dir`）：`check_layer_materialized` 校验层写出的文件确实已落到 workdir，漏写会自报任务名与路径。
- **闸门**：`2-pyramid.exe --pack-diff <A> <B> [--strict] [--json]`（`pack::diff::diff_containers`）。
  内容级分 `identical` / `encoding-only` / `json-equivalent` / `CONTENT-DIFF` / `only-in-A` / `only-in-B`；
  容器级补上目录条目、压缩方法、压缩字节、权限位、时间戳与顺序：
  目录条目单边存在在两种模式下都失败，方法 / 压缩字节 / 权限位仅 `--strict` 失败，时间戳与条目顺序只报告不判失败。
  退出码 0 = 通过，1 = 有内容差异。真实包与夹具的对照用例在 `native_run.rs` 与各模块末尾，判据以用例为准。
- **序列化保真**：未触碰条目不重压（`Stored` 透传原始字节）；Deflated 统一用最高压缩级别，内容不变、压缩字节只可能更小。

## 6. 加一个新转换任务该改哪里

1. **实现**：在 `natives/` 对应阶段目录下加模块，提供 `decl()`（`Tier` + 读写 `ScopeSet` + 是否 `exclusive`）与 `run(&mut Tx)`；
   只经 `Tx` 读写，需要保留删除时机时用 `Outcome::deferred_removals`，无法等价表达时如实跳过并写 `notes`。
2. **派发**：在 `native_run::native_for` 加一支（标签 + `decl()` + `run`）。不加则计划里出现该名字时会直接报错。
3. **元数据**：在 `task_registry.rs` 登记名字 / 并发类型 / 阶段（追加在表尾，不扰动既有顺序）；否则 `tier_of` 查不到会被兜底成 Eraser。
4. **触发条件**：绑某条版本边就写进 `conversion_maps.rs`（同一条边写进同一个 `insert`）；由开关或版本矩阵触发就在 `run_native`
   的注入点加注入函数（`insert_task_by_tier`），并按需在 `plan_task_enabled` 里加过滤。
5. **验证**：跑该模块的单测与 `native_run` 的端到端用例，用 `--pack-diff` 对照产物。

## 7. 当前未接生产的部分（改动前需要知道）

- `arom::task::plan` / `Wave` / `conflict_reason`（按声明切波次）不在生产路径上：驱动按 tier 段 + `TaskType::Parallel` 分批，
  声明目前只用于作用域契约检查。
- `Pack::commit_batch` / `ConflictPolicy`（并行层冲突检测）目前只有测试在用，驱动逐层 `commit`。
- `arom::structure::PackStructure` 只在测试里与 `pack::analysis` 交叉对照；生产预检仍调 `pack::analysis::analyze_dir`。
- `arom::pathview` 的 `run_legacy` / `decl_prefix` / `decl_scopes` / `decl_any` 只有测试在用；生产只用 `materialize` / `harvest` /
  `baseline_counts_only`（且只在 `Output::Dir` 路径）。
