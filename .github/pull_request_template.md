<!-- 可英文或中文填写 / English or Chinese is fine. -->

## Summary / 摘要

<!-- 这个 PR 做了什么、为什么需要它。 -->

## Type / 类型

- [ ] Bug fix / 修复
- [ ] Feature / 功能
- [ ] Refactor / 重构
- [ ] Docs / 文档
- [ ] CI / Release / 流程

## Testing / 测试

- [ ] `cargo test --workspace --lib --no-fail-fast --manifest-path src-tauri/Cargo.toml`
- [ ] `npm run build`
- [ ] Real-pack or manual verification / 真实资源包或手工验证

测试结果或未覆盖项 / Results or known coverage gaps:

## Impact / 影响

- [ ] Converter output changes / 转换产物会有变化
- [ ] C ABI / CLI / public API changes / 对外接口有变化
- [ ] User-facing UI or docs changes / 界面或文档有变化
- [ ] None / 无

## Checklist / 检查清单

- [ ] Added or updated tests for the behavior change / 为行为变化补充了测试
- [ ] Updated `CHANGELOG.md` `[Unreleased]` for user-visible changes / 用户可见变化已更新 CHANGELOG
- [ ] Updated docs if needed / 必要时更新了文档
- [ ] Confirmed no private files, tokens, or licensed binaries are included / 未包含私有文件、令牌或受限二进制
- [ ] CI is green / CI 已通过
