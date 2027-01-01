# 2-Pyramid 文档索引

仓库内的项目文档全部直接放在 `docs/` 下（扁平目录）。根目录的 `README.md`、`CHANGELOG.md`、`legal/` 与 `.github/` 保持原位；过程稿、审阅稿与设计草稿放在本地 `_local/vibe/`，不入版本控制。

## 项目与设计

- [architecture.md](./architecture.md) — 转换核心 A-ROM 的对象模型、调度与任务派发
- [fastpack-benchmark.md](./fastpack-benchmark.md) — 2-Pyramid CLI vs Fast-Pack CLI 的黑盒基准方法与记录要求
- [design-style.md](./design-style.md) — 界面与视觉风格 · 经典纸墨（默认）：品牌、颜色、排版、外壳与组件语言
- [design-style-glass.md](./design-style-glass.md) — 界面与视觉风格 · 雾面玻璃（可选）：玻璃材质、Apple 式圆角与灰阶、交叉淡化转场与组件变体
- [motion-design.md](./motion-design.md) — 动效设计：令牌、启动 / 页面 / 主题 / 弹层时序与减少动效
- [dialog-spec.md](./dialog-spec.md) — 内嵌对话框与侧栏的组件级规格（旧版快照）
- [item-model-definitions-1.21.4.md](./item-model-definitions-1.21.4.md) — 1.21.4+ 物品模型定义的格式参考
- [comment-style.md](./comment-style.md) — 代码注释规范

## 外部接口

- [library-api.md](./library-api.md) — 对外转换库 / 底层 API 设计：crate 拆分、稳定门面、C ABI 与 Fast-Pack 对标
- [Python binding](../bindings/python/README.md) — 基于 C ABI 的 Python ctypes 封装
- [two-pyramid-cli](../src-tauri/crates/two-pyramid-cli/README.md) — 独立无界面 CLI
- [two-pyramid-ffi](../src-tauri/crates/two-pyramid-ffi/README.md) — C ABI 动态库与 C 头文件

## 维护者文档

- [ci.md](./ci.md) — CI workflow、`test` required check 与 `master` 合并门禁
- [release.md](./release.md) — 发布流程与检查清单
- [store.md](./store.md) — Microsoft Store 提交材料说明
- [store-checklist.md](./store-checklist.md) — Microsoft Store 提交检查清单
- [store-listing-zh.md](./store-listing-zh.md) / [store-listing-en.md](./store-listing-en.md) — 商店「说明」字段
- [whats-new-2.203.0.md](./whats-new-2.203.0.md) — 商店「此版本的新增功能」归档
- [benchmark.md](./benchmark.md) — 性能基准页的维护方式
- [brand.md](./brand.md) — 品牌资产与使用约定
- [msi.md](./msi.md) — 已退役的 WiX MSI 说明

## 发版说明

以下为各版本发布时的历史记录，仅作归档，不代表当前功能或承诺。

GitHub Release 正文（发布工作流读取）：

- [news-2.208.0.md](./news-2.208.0.md)
- [news-2.207.0.md](./news-2.207.0.md)
- [news-2.206.0.md](./news-2.206.0.md)
- [news-2.205.0.md](./news-2.205.0.md)
- [news-2.204.0.md](./news-2.204.0.md)
- [news-2.203.0.md](./news-2.203.0.md)
- [news-2.202.0.md](./news-2.202.0.md)
- [news-2.201.0.md](./news-2.201.0.md)

历史版本说明：

- [release-2.5.0.md](./release-2.5.0.md) · [release-2.4.1.md](./release-2.4.1.md) · [release-2.4.0.md](./release-2.4.0.md)
- [release-2.3.1.md](./release-2.3.1.md) · [release-2.3.0.md](./release-2.3.0.md) · [release-2.2.0.md](./release-2.2.0.md)
- [release-2.1.4.md](./release-2.1.4.md) · [release-2.1.3.md](./release-2.1.3.md) · [release-2.1.2.md](./release-2.1.2.md) · [release-2.1.1.md](./release-2.1.1.md)
- [release-beta-2.4.2.md](./release-beta-2.4.2.md) · [release-beta-2.1.0.md](./release-beta-2.1.0.md)

## 本地文档（不入库）

以下内容保留在工作区 `_local/`，不纳入版本控制：

- `_local/vibe/`：vibe coding 过程稿、设计/审阅记录，例如动效与 OOBE 设计记录、性能验证记录；
- `_local/download/`：本地发布物与下载页素材（MSI、商店图等）。
