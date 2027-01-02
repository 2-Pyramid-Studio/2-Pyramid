# 2.210.0-beta.2

> 取代 beta.1 的规范验证版。首次真实 Release 核验发现的两处基础设施问题已经修复；版本/BUILD、新下载与发布协议的细节见 [beta.1 说明](news-2.210.0-beta.1.md)。

## 本版修复

- **官方构建溯源不再误报 dirty**：installer-app 依赖改为受版本守门的 `package-lock.json` + `npm ci`，工作流在构建前确认源码树干净；`build-info.json` 的 `gitDirty` 改为记录构建开始前状态。beta.1 因 `npm install` 生成未跟踪 lock 而如实显示 `gitDirty=true`，beta.2 为干净官方构建。
- **Worker 放行 `build-info.json`**：`dl.2pyr.win` 现在可缓存下载四类 Release 资产：安装包、`.sha256`、`update-policy.json`、`build-info.json`。

## 版本与 BUILD

- 规范版本 `2.210.0-beta.2`，tag 仍直接使用裸 SemVer，不加 `v`。
- 官方 Direct / GitHub Actions BUILD：**`2210002011`（`22100.02.01.1`）**。Beta Stage 随测试序号递增，正式版仍将是 `22100.99.01.1`。
- 版本锁覆盖 19 处，新增根与 installer-app 的 npm lock 根版本。

## 验证与升级

- 本地：规范单测 5/5、Rust 库测试 70/70、前端构建通过；远端将再次核验 EXE / SHA / policy / build-info 的 GitHub digest、Worker 边缘缓存、`/beta` 跳转与 Artifact Attestation。
- 已在 beta.1 的用户：这是更高的 prerelease，更新器会选择 beta.2；beta.1 将保留为历史测试 Release。策略仍为 `optional`；稳定用户不会默认收到 prerelease。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
