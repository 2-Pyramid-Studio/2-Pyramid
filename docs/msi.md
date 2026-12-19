# WiX MSI（已退役）

`tools/msi/` 是历史 WiX 3 MSI 定义，**已不再参与发布流水线**。

分发路线（见 [`docs/store-checklist.md`](./store-checklist.md)）：

| 通道 | 产物 | 构建 |
|------|------|------|
| GitHub Releases | `2-Pyramid-Installer-*.exe` | `installer-app/` |
| Microsoft Store | `2-Pyramid-*.msix` | `tools/msix/` + `build_release.py` |

请勿再用 `tools/msi/` 产出安装包。如需企业侧 MSI，请自行从 `release/staging/` 再打包。
