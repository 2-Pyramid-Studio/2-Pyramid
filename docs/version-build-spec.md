# 2-Pyramid 版本号与构建号规范

> 状态：2.210 治理版本实施基线（v1.1）  
> 日期：2027-01-02  
> 范围：2-Pyramid 桌面端、安装器、Microsoft Store 包，以及关联的更新器与发布流水线

## 1. 目标

本规范把当前混在一起的四件事拆开：

| 概念 | 回答的问题 | 唯一载体 |
|---|---|---|
| 产品版本 | 这是哪个发布版本？新旧关系如何？ | 规范 SemVer |
| 构建号 BUILD | 哪个核心版本的哪个阶段、哪类产物、由什么来源构建？ | 结构化十进制编码 |
| 构建溯源 | 具体由什么工具链、从哪个提交、在哪次运行中构建？ | `build-info.json` + 构建证明 |
| 发布优先级 | 是否强制更新、是否预发布？ | SemVer prerelease + GitHub prerelease + `Safe-` 标记 |

核心原则：

1. **版本号本身必须说明它是 Beta 还是正式版**，不能只靠 tag 前缀或文件名。
2. **BUILD 必须唯一标识一类官方产物**，不再手工维护独立序号。
3. **BUILD 表达稳定的变体与来源；精确工具链版本进入构建溯源。**
4. **SemVer 是更新顺序的唯一真源**；BUILD 只用于展示、追溯和排序辅助。
5. **来源码不是安全边界**：可信度必须由代码签名与 GitHub Artifact Attestation 提供。

## 2. 规范产品版本

产品版本采用 SemVer 2.0.0：

```text
MAJOR.MINOR.PATCH[-PRERELEASE]
```

- 正式版：`2.210.0`
- 测试版：`2.210.0-beta.1`
- 后续测试版：`2.210.0-beta.2`
- 该测试线正式发布：`2.210.0`

约束：

- `beta` 后必须是正整数序号，不允许 `-beta`、`-beta.0`、`-beta.latest`。
- 同一核心版本最多 98 个 Beta 序号。
- 正式版高于同核心的任何 Beta：`2.210.0-beta.2 < 2.210.0`。
- Beta 序号按数值比较：`beta.2 < beta.10`。
- 版本一旦发布不可重写、不可移动 tag、不可用同一规范版本重发不同二进制。

## 3. Tag 与 GitHub Release

### 3.1 新 tag 规则

| 类型 | 规范版本 | Tag | GitHub Release |
|---|---|---|---|
| 正式版 | `2.210.0` | `2.210.0` | 非 prerelease，Latest |
| 测试版 | `2.210.0-beta.1` | `2.210.0-beta.1` | prerelease |
| 紧急强制更新 | `2.210.0` | `Safe-2.210.0` | 正式版，强制提醒 |

- `Safe-` 只表示「强制更新优先级」，不是渠道，也不改变版本号。
- 正式版直接使用规范 SemVer 作为 tag，不加 `v` 前缀；同一正式版只能在 `2.210.0` 与 `Safe-2.210.0` 中二选一，不得同时发布两个 Release。
- `Stable-*`、`Beta-*`、`UnStable-*` 停止签发新版本。
- 更新器永久保留读取旧前缀 Release 的兼容逻辑。
- Release 工作流改由数字开头的 SemVer tag（`[0-9]*`）与 `Safe-*` 触发；新工作流根据规范版本是否含 prerelease 自行判断，不能再有独立的「是否 Beta 构建」人工开关。历史 `v*` Release 仍由更新器兼容读取。

### 3.2 产物命名

不再把 `beta` 与 BUILD 重复拼进文件名：

```text
Direct 正式版：
  2-Pyramid-Installer-2.210.0.exe
  2-Pyramid-Installer-2.210.0.exe.sha256

Direct 测试版：
  2-Pyramid-Installer-2.210.0-beta.1.exe
  2-Pyramid-Installer-2.210.0-beta.1.exe.sha256

Store 正式版：
  2-Pyramid-2.210.0.0.msix
  2-Pyramid-2.210.0.0.msix.sha256
```

发布标题可以携带便于人阅读的分组 BUILD：

```text
2-Pyramid 2.210.0-beta.1 (BUILD 22100.01.01.1)
```

## 4. BUILD 编码

### 4.1 最终形态

```text
BUILD = [BASE 5位][STAGE 2位][VARIANT 2位][ORIGIN 1位]
```

共十位十进制整数：

```text
BUILD = BASE × 100000 + STAGE × 1000 + VARIANT × 10 + ORIGIN
```

展示时按 `BASE.STAGE.VARIANT.ORIGIN` 分组；文件与程序内部保存不带分隔符的整数。

### 4.2 BASE：版本底座

```text
BASE = 20000 + minor × 10 + patch
```

对应原来的五位规则：

```text
2.200.0 → 22000
2.206.0 → 22060
2.209.0 → 22090
2.210.0 → 22100
2.211.0 → 22110
2.219.0 → 22190
```

### 4.3 STAGE：版本阶段

```text
01–98 = beta.1 … beta.98
99    = 正式版
00    = 保留，不用于发布
```

STAGE 从规范 SemVer 的 prerelease 自动推导，不接受手工覆盖。

### 4.4 VARIANT：产物形态

| 编码 | 变体 | 说明 |
|---|---|---|
| `01` | Direct | 独立安装包；Windows x64；MSVC；release；默认 features |
| `02` | Store | Microsoft Store MSIX；Windows x64；MSVC；release；`store` feature |
| `03` | Direct ARM64 | 预留 |
| `04` | Store ARM64 | 预留 |
| `90–98` | Local experimental | 本地试验变体；永不作为官方产物发布 |
| `00`、`99` | — | 保留 |

VARIANT 表示稳定的产物类别，不表示编译器的小版本。

### 4.5 ORIGIN：构建来源

| 编码 | 来源 | 规则 |
|---|---|---|
| `1` | GitHub Actions | 仅仓库官方 Release 工作流可写入；官方 Direct 发布只接受此来源 |
| `2` | 非 Actions 本机构建 | 维护者本机或普通个人构建；必须明确标记为非 Actions 来源 |
| `9` | 未知 / 历史 | 仅用于无法追溯的旧版本；不再分配给新发布 |
| `0`、`3–8` | — | 保留 |

#### 官方与本地矩阵

| 产物 | VARIANT | ORIGIN | 允许进入 GitHub Release / 自动更新 | 允许提交 Store |
|---|---|---|---|---|
| Actions Direct 安装包 | `01` | `1` | 是 | 否 |
| 本机 Direct 安装包 | `01` 或 `90–98` | `2` | 否；界面标记「本地构建 · 非官方」，默认不检查更新 | 否 |
| 本机 Store MSIX | `02` | `2` | 否 | 是，由 Partner Center / Store 重新签名并分发 |
| 将来 Actions Store MSIX | `02` | `1` | 否 | 是 |
| 历史构建 | 旧编码 | `9` | 按历史 Release 处理，不补造来源 | 仅历史 |

### 4.6 示例

| 版本 | 变体 / 来源 | 分组 BUILD | 整数 BUILD |
|---|---|---|---|
| `2.210.0-beta.1` | Direct / GitHub Actions | `22100.01.01.1` | `2210001011` |
| `2.210.0-beta.2` | Direct / GitHub Actions | `22100.02.01.1` | `2210002011` |
| `2.210.0-beta.10` | Direct / GitHub Actions | `22100.10.01.1` | `2210010011` |
| `2.210.0` | Direct / GitHub Actions | `22100.99.01.1` | `2210099011` |
| `2.210.0` | Store / 维护者本机 | `22100.99.02.2` | `2210099022` |
| `2.210.0` | Direct / 个人本机 | `22100.99.01.2` | `2210099012` |
| `2.210.1-beta.1` | Direct / GitHub Actions | `22101.01.01.1` | `2210101011` |
| `2.210.1` | Direct / GitHub Actions | `22101.99.01.1` | `2210199011` |
| `2.211.0-beta.1` | Direct / GitHub Actions | `22110.01.01.1` | `2211001011` |

### 4.7 历史编号

已发布版本保持原样，不回写、不重算：

```text
2.206.0 → 22060
2.207.0 → 22070
2.208.0 → 22080
2.209.0 → 22090
```

旧五位 BUILD 没有 STAGE、VARIANT、ORIGIN 信息：

- 只能标为 legacy，不能反推由 Actions 还是本机构建。
- `Beta-2.209.0` 已占用 `2.209.0` 且 BUILD 为 `22090`；不得再发布同核心 `Stable-2.209.0`。
- 新编码从 `2.210.0-beta.1` 开始启用。

### 4.8 唯一性与排序

- 四个字段唯一确定一类官方构建；同一 `版本 + STAGE + VARIANT + ORIGIN` 只能生成一次官方产物。
- 官方版本更新顺序仍由 SemVer 决定，BUILD 不是更新比较器。
- 数值上，BASE 增大一定进入更高主次版本；STAGE 越大越接近正式版；同一核心的正式版高于所有 Beta。
- VARIANT 与 ORIGIN 的低位只表示类别，不表示新旧；两个不同来源的同版本产物不构成发布先后关系。
- 个人本机构建不受官方唯一性约束，也永远不是官方构建；其溯源文件必须标 `official: false`。

## 5. 构建溯源

### 5.1 `build-info.json`

每次官方构建生成并内嵌一份构建溯源；Direct 发布可以同时附带 `.build-info.json` 资产。

```json
{
  "schema": 1,
  "version": "2.210.0-beta.1",
  "build": 2210001011,
  "base": 22100,
  "stage": "beta.1",
  "variant": "direct",
  "origin": "github-actions",
  "official": true,
  "channel": "beta",
  "target": "x86_64-pc-windows-msvc",
  "profile": "release",
  "features": [],
  "toolchain": {
    "rustc": "rustc 1.xx.x (...)",
    "cargo": "cargo 1.xx.x (...)",
    "node": "v22.x.x",
    "npm": "10.x.x",
    "tauriCli": "2.x.x"
  },
  "source": {
    "gitCommit": "完整 SHA",
    "gitDirty": false
  },
  "producer": {
    "kind": "github-actions",
    "repository": "2-Pyramid-Studio/2-Pyramid",
    "workflow": "release.yml",
    "runId": 123456789,
    "runnerImage": "windows-2022 / build number"
  },
  "builtAt": "2027-01-02T00:00:00Z"
}
```

本机构建：

- `origin` 为 `local`，`official` 为 `false`。
- 不填写 `workflow`、`runId` 等 Actions 字段。
- 仍记录实际 rustc、Cargo、Node、npm、Tauri CLI 与源码 commit。
- 界面必须明确显示「本地构建 · 非官方」；默认不参与应用内更新。

### 5.2 工具链固定

构建溯源只有工具链相对稳定才有比较意义：

- 新增 `rust-toolchain.toml`，固定 Rust channel / version 与必要 components；禁止发布工作流使用浮动的 `stable`。
- 统一 CI 与 Release 的 Node 版本（当前分别为 22 与 20，必须统一）并在仓库中固定。
- 固定 npm / `packageManager` 与 Tauri CLI 版本；依赖以 lockfile 为准。
- GitHub 托管 runner 明确指定镜像版本；runner 退役或升级视为一次有意的工具链变更。
- `build-info.json` 记录构建时实际二进制输出版本，而不是复制仓库期望值。

### 5.3 来源可信度

BUILD 的 ORIGIN 是自报字段，个人构建可以伪造数字。真正降低供应链风险依赖：

1. **GitHub Artifact Attestation**：官方 Release 工作流对 EXE、MSIX、校验文件生成 SLSA provenance。使用 GitHub OIDC，不在仓库保存长期签名私钥。
2. **代码签名**：Direct EXE 使用 Authenticode 并带时间戳；Store MSIX 由 Microsoft Store 重新签名。
3. **发布入口唯一**：自动更新只读取官方仓库 GitHub Releases，只接受官方工作流生成的 `ORIGIN=1` Direct 资产；本机 MSIX 只通过 Partner Center 分发。
4. **验证流程**：发布前后可用 `gh attestation verify` 按仓库、工作流与 commit 验证产物；下载侧继续强制校验 `.sha256`，签名/认证作为更强一层。
5. **诚实说明**：`.sha256` 只证明文件与同一 Release 中的摘要一致；它能防传输损坏，不能独立证明发布者身份。Attestation 证明来源工作流，代码签名证明最终发布者，两者不能互相替代。

## 6. 更新器语义

现有 `src-tauri/src/updater.rs` 只比较 `major.minor.patch`，并明确把 prerelease 视为与同核心正式版相等。启用规范 SemVer 前必须修改：

1. 解析完整 SemVer 2.0.0，包括 prerelease 与 build metadata；优先使用成熟 `semver` 实现。
2. 比较严格遵循 SemVer precedence：数字标识符按数值比较，字母标识符按字典序，prerelease 低于无 prerelease，build metadata 不参与比较。
3. `has_update` 改为「候选版本完整优先级严格高于当前版本」，不能只看核心版本 bump。
4. `bump_kind` 增加预发布阶段变化语义（例如 Beta.1 → Beta.2、Beta → 正式版）；同核心预发布到正式版是可选升级，不强推。保留现有 major / `Safe-` 的强制更新策略。
5. 通道过滤：
   - 稳定通道：仅非 prerelease；
   - 测试通道：仅 prerelease；
   - 全部通道：两者都接受，按完整 SemVer 取最高。
6. `UpdatePage.vue` 的 Beta 标签由 `isPrerelease` 或 SemVer suffix 判断，不能继续只认 `Beta-` / `UnStable-` 前缀。
7. 旧客户端兼容：现有客户端已通过 GitHub `prerelease` 标志识别测试版本。新的 `2.210.0-beta.1` 核心版本 `2.210.0` 高于当前 `2.209.0`，仍可收到升级；旧 tag 前缀继续按兼容逻辑读取。

## 7. 单一真源与自动派生

新增根目录 `version.json`（或等价版本真源），只声明：

```json
{
  "product": "2.210.0-beta.1"
}
```

不再手工维护 BUILD 或让 `set_version.py` 批量手改所有清单。发布工具从规范版本派生：

- npm / Tauri / Cargo / 安装器：`2.210.0-beta.1`。
- Python（PEP 440）：`2.210.0b1`。
- MSIX Identity：仅正式版映射为 `2.210.0.0`；Beta 不提交 Store。
- BUILD：由 SemVer + VARIANT + ORIGIN 自动计算。
- README / 网站 / 发版说明：统一显示规范版本和按需展示分组 BUILD。
- `docs/news-<规范版本>.md`、CHANGELOG 标题、Git tag、包内版本必须来自同一字符串。
- `build_release.py` 自动从版本是否含 prerelease 决定渠道与安装器标识，不再存在 CI 漏传 `--beta` 的独立开关。
- Cargo.lock 等生成物由标准工具或生成器更新，避免行尾与重复副本造成假 diff。

## 8. 迁移步骤

1. **冻结当前状态**：保留 `Beta-2.209.0` 与历史 tag；视 `2.209.0` 已被 Beta 消耗，不发布同核心正式版。
2. **先落更新器**：实现完整 SemVer 比较与测试，确保新客户端能正确处理 beta.N 与同核心正式版。
3. **落版本真源、BUILD 派生、渠道自动推导、工具链固定与 Release 工作流改造**。
4. **发布首个新规范版本**：`2.210.0-beta.1`，GitHub Actions Direct，BUILD `22100.01.01.1` / `2210001011`。
5. **发布该测试线正式版**：`2.210.0`，BUILD `22100.99.01.1` / `2210099011`。新更新器在「全部」通道判定正式版高于 Beta；保持测试通道的用户按设计继续只收测试版。
6. **Store MSIX**：`2.210.0` 对应 `2-Pyramid-2.210.0.0.msix`，构建溯源为 Store / local（或将来 Actions Store），不进入应用内更新循环。
7. **第二阶段（可选）**：拆分 core / CLI / FFI / Python 各自 SemVer 与 C ABI 版本，不再与桌面产品版本强制同步。

## 9. 待确认边界

以下边界建议在实施前定稿：

1. `2.20X.Y` 补丁版是否也按同式映射（例如 `2.209.1 → BASE 22091`）？建议接受。
2. patch 只允许 `0–9`；`patch ≥ 10` 会与下一 minor 的 BASE 冲突，建议版本工具直接拒绝并提示升 minor。
3. minor ≥ `220` 是否继续用同一线性公式（`2.220.0 → BASE 22200`）？公式可自然延伸，但超出最初明确的 `2.20X` / `2.21X` 范围，需要确认。major ≠ 2 的编码未定义。
4. STAGE 支持 `beta.1–beta.98`；超过 98 建议拒绝，或另立扩展位规范。当前没有 alpha / rc，若未来引入需分配新阶段码。
5. ORIGIN 是否只保留「Actions / 本机」两种新来源；其他 CI 系统若要成为官方来源，必须单独分配码并接入同等强度的 attestation。
6. Store MSIX 是否继续由维护者本机打包；若可以迁到受控 Actions job，可进一步统一官方来源并免去本机签名材料。

## 10. 实施检查清单

- [ ] `version.json` 单一真源与生成器。
- [ ] BUILD 派生库与边界校验；替换 `bump_build.py` 的人工维持。
- [ ] `build_release.py` 从 SemVer 自动推导渠道、STAGE、VARIANT；本机构建写 ORIGIN=2。
- [ ] `src-tauri/build.rs` 与安装器构建脚本嵌入 BUILD、`build-info.json`、官方/本机标识。
- [ ] `updater.rs` 完整 SemVer 比较、通道过滤、强制更新策略与单元测试。
- [ ] 经典与玻璃更新页的来源、Beta 标签显示。
- [ ] `release.yml`：`[0-9]*` / `Safe-*` 触发、版本一致门禁、Direct 官方 ORIGIN=1、Attestation、资产命名。
- [ ] `rust-toolchain.toml`、Node / npm / runner 固定；CI 与 Release 环境一致。
- [ ] Authenticode 签名接入与验证说明；Store MSIX 提交流程保持独立。
- [ ] README、`docs/release.md`、CHANGELOG、商店与网站版本显示同步更新。
- [ ] 更新器测试覆盖第 6 节全部比较与通道场景。
- [ ] 发布 `2.210.0-beta.1` 与 `2.210.0` 的端到端演练：版本、BUILD、资产名、更新器、Attestation、Store 包身份全部核验。
