# CI 与合并门禁

## 工作流

[`.github/workflows/ci.yml`](../.github/workflows/ci.yml) 在以下场景运行：

- 向 `master` 提交的 Pull Request
- 推送到 `master`
- 手动触发（`workflow_dispatch`）

Runner 使用 `windows-latest`：桌面端当前只官方支持 Windows，且 workspace 包含 Windows 依赖；CI 不替代 `release.yml`。

CI 步骤：

```powershell
npm ci
npm run build
cargo test --workspace --lib --no-fail-fast --manifest-path src-tauri/Cargo.toml
cargo check --workspace --bins --manifest-path src-tauri/Cargo.toml
```

同一 PR/分支的旧运行会被 `concurrency` 取消。

## 合并门禁

仓库的 ruleset `protect-master` 作用于 `refs/heads/master`：

- 要求 GitHub Actions 的 **`test`** 状态检查通过
- 要求分支保持最新（`strict_required_status_checks_policy`）
- 禁止删除 `master`
- 禁止 force push
- Bypass list 为空，没有管理员绕过

正常流程通过 PR 合并，PR 的 check 名称是 `test`。PR 审批不是当前规则的一部分；不要把红色 CI 合并进 `master`。

如果 PR 是在 CI workflow 合并前打开的，可能还没有 `test` 检查；更新/rebase 分支后通常会触发。需要临时处理紧急情况时，owner 可以编辑或暂时停用 ruleset，但恢复后应记录原因。

## 本地复现

本地验证应与 CI 使用同一组命令：

```powershell
npm ci
npm run build
cargo test --workspace --lib --no-fail-fast --manifest-path src-tauri/Cargo.toml
cargo check --workspace --bins --manifest-path src-tauri/Cargo.toml
```

离线环境可以用 `npm run test:offline`，但 CI 使用在线依赖解析。

## 修改 CI

- 修改 `.github/workflows/ci.yml` 时，保留 job 名 `test`；如果改名，同时更新 `protect-master` 的 required status check。
- 不要在 CI 中注入发布密钥；PR workflow 使用只读 `contents` 权限。
- 新增检查步骤应先在普通 PR 上验证，再接入门禁。

**English summary:** CI runs on Windows for PRs and pushes to `master`. The required check is `test` (GitHub Actions); the `protect-master` ruleset also requires up-to-date branches and blocks force pushes/deletions. Keep the job name `test` or update the ruleset if you rename it.
