# 2.208.0

> 本次主题：**精简界面装饰文字**。首页移除 `MODULE / SELECT` 与英文模块副标题，首页和 OOBE 的版本行去掉「引擎就绪」状态文字，只保留版本号。原有排版、模块轮播、`01 / 03` 计数器、箭头、圆点、`ENTER` 与全部交互保持不变。
> 本版是普通 `Stable-` 更新，**不是强制更新**。

## 主要变化

### 首页

- 删除 `MODULE / SELECT`、英文模块副标题（`MATERIAL CONVERTER` / `OVERLAY WORKSHOP` / `PREFERENCES`）。
- 保留 `01 / 03` 计数器、模块标题、左右箭头、圆点与 `ENTER`，以及原来的右下上下两行动作布局。
- 四角构图、阶梯舞台、品牌、主题切换、用户与时钟、入场 / 切换动效不变。

### 版本行

- 首页与 OOBE 顶部的 `vX.Y.Z · 引擎就绪` 删除「引擎就绪 / Engine ready」与分隔点，只保留版本号。

### 不变

- 转换行为、核心库 / CLI / C ABI、配置与 `2pyr-gen.json` 不变；
- 2.207.0 的着色器适配移除、独立 core / CLI / C ABI 与 CI 合并门禁保持不变；
- 无新增依赖、联网、采集或权限变更；legal 复核无实质变化。

## 验证

- `npm run build` 通过；
- `cargo test --workspace --lib --no-fail-fast`：**96 app passed / 292 core passed / 6 ignored**；
- 手动检查首页轮播、`ENTER`、键盘导航与三个页面切换正常。

---

完整变更记录见 [CHANGELOG.md](../CHANGELOG.md)。
