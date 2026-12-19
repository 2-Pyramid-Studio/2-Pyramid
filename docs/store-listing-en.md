# Microsoft Store Listing (English)

> Partner Center → 2-Pyramid → Store listing. Product name: **2-Pyramid**.

---

## Description *

```
2-Pyramid is a fully local Minecraft resource pack converter for Windows.

Whether you are upgrading an old pack to a newer game version or rolling a new pack back to an older one, drop in the zip and convert in one step. It covers a wide range of Java target versions from 1.6 through 26.4-26.4.1, and supports experimental Java ↔ Bedrock structure conversion.

Everything runs on your PC. Conversion is fully local and offline: no account, no cloud upload, no telemetry. Unless you enable the optional AI analysis, your resource pack files never leave your machine.

What you can do:
• Convert between Java version ranges (upgrade or downgrade)
• Convert Java ↔ Bedrock (.mcpack / .zip)
• Batch-process multiple packs with multi-threading
• Auto-adapt animated textures, UI atlases, shaders, and item/block textures
• Customize output name templates (version / name / time)
• Overlay packs on a parent pack without modifying the original
• Chinese / English UI with custom background and animations

Built for texture pack authors, modpack maintainers, server asset managers, and players who reuse packs across Minecraft versions.

Note: this is a structure converter, not a vanilla asset library. Content a target version adds that your pack does not contain (for example netherite, copper, breeze, pale / poplar planks) is approximated from the closest texture already in your pack, using hand-calibrated color parameters. Those files are not official assets and will look different — replace them if you need an exact vanilla look.
```

---

## What's new in this version

> 注意：此字段**随每次提交替换**。本仓库的正本在 `docs/whats-new-<版本>.md`（含实测字数表与取舍说明），
> 上面的 Description 只写产品能力，**不写版本相关的内容**——否则每发一版都要改两处，必然漂移。

当前版本：**2.203.0**。请粘贴 `docs/whats-new-2.203.0.md` 的 en-US 段。

---

## Features (add one by one)

```
Convert Minecraft resource packs between Java version ranges
Java and Bedrock structure conversion
Fully local and offline conversion — your files stay on your PC
Batch conversion with multi-threading
Animated texture and frame auto-adaptation
UI atlas and container screen normalization
Shader/core program cleanup by version whitelist
Smart item, block, and armor texture mapping
Customizable output file name templates
Overlay pack preview without touching the original
Chinese and English user interface
Customizable background and UI motion
Built-in resource pack probes and light editing (Foray)
```

---

## Additional license terms

```
This software is provided under the MIT License (Copyright © 2025–2026 2-Pyramid Studio). You may use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, subject to including the copyright and permission notice in all copies or substantial portions.

Additional notes (they do not reduce or limit the MIT rights above; if anything conflicts, MIT controls):
1. When using, converting, or distributing Minecraft resource packs, you are responsible for complying with the Mojang Studios / Microsoft EULA and terms of use, and with the original pack authors' licenses.
2. This software is not affiliated with, sponsored by, or endorsed by Mojang Studios or Microsoft. Do not use their trademarks to imply official partnership.
3. The Software is provided "AS IS", without warranty of any kind; the authors are not liable for outcomes of use.
4. By default, processing is fully local: no account, no telemetry. The app contacts the network only for update checks (official GitHub; can be disabled) and, if you turn on the optional AI analysis with your own endpoint and key, it sends the pack's folder structure and up to 500 file paths — you can set the data tier to 0 to send nothing. Full texts are in-app under Settings → Legal (EULA / Privacy / Disclaimer / Third-party notices), including the bundled third-party license texts.
```

---

## Developer

```
2-Pyramid Studio
```

---

## Pre-submit checklist

| Item | Status |
|------|--------|
| Product name | 2-Pyramid |
| Description | paste above |
| What's new | paste from `docs/whats-new-<版本>.md` (currently 2.203.0, en-US block) |
| Features | add one by one |
| Additional license terms | paste above |
| Developer | 2-Pyramid Studio |
| Screenshots | **at least 1** (1366×768 or larger); suggest 3–5: Home, Conversion, Foray, Settings |
| Package | `2-Pyramid-2.203.0.0.msix` (Version 2.203.0.0) |
| Restricted capability | request approval for `runFullTrust` |

### Screenshot captions (optional)

1. **Home** — drop packs and start converting  
2. **Conversion** — pick versions and watch progress  
3. **Foray** — inspect resource pack structure  
4. **Settings** — language, theme, update channel  
