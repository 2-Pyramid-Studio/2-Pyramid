# 动效设计

2-Pyramid 的动效是**界面结构的一部分**：页面、外壳与背景各自负责不同层级的变化，动效只解释「发生了什么变化」，不制造额外的舞台表演。全局令牌在 `src/App.vue` 的 `:root`，减少动效与动画速率也在同一处统一处理。

> 本文以默认的 **经典纸墨** 为基线。雾面玻璃（`ui_design = "glass"`）的整套动效与视觉规范见 [design-style-glass.md](./design-style-glass.md)：其主题切换与 OOBE 复用 `revealSoft()` 交叉淡化（460ms），其余减少动效与状态反馈规则相同。

## 一、原则

1. **进略长、退略短**：进场 240–460ms，退场 160–260ms；关闭与取消永远比打开更快。
2. **不抢阅读**：普通内容错峰总时长控制在约 0.6s 内，读起来是「一起出现」，不是逐条点亮。
3. **动内容，不动外壳**：页面切换只动内容井；背景（`StageBackdrop`）和常驻外壳保持稳定。
4. **空间变化用「淡出 + 淡入」**：不靠缩放页面制造纵深，避免露出底色或形成包含块。
5. **状态反馈保留**：加载 spinner、进度条与按下反馈属于信息，不随「减少动效」一起消失。
6. **有明确出口**：系统 `prefers-reduced-motion` 与设置里的「界面动画」都能关闭装饰性动效。

## 二、缓动与时长

基础曲线：

| 令牌 | 值 | 用途 |
|---|---|---|
| `--ease-out` | `cubic-bezier(0.22, 1, 0.36, 1)` | 进场、浮层出现 |
| `--ease-in` | `cubic-bezier(0.4, 0, 1, 1)` | 退场、离开 |
| `--ease-in-out` | `cubic-bezier(0.4, 0, 0.2, 1)` | 对称的状态变化 |
| `--ease-spring` | `cubic-bezier(0.34, 1.56, 0.64, 1)` | 需要「落位」感的位移 |
| `--ease-spring-soft` | `cubic-bezier(0.22, 1.28, 0.4, 1)` | 克制的弹性 |

常用时长：

| 令牌 | 默认 | 用途 |
|---|---|---|
| `--motion-micro` | 150ms | 悬停、按下等微反馈 |
| `--motion-page-enter` / `--motion-page-leave` | 240ms / 260ms | 页面进场 / 退场 |
| `--motion-page-blur` / `--motion-page-blur-ms` | 10px / 160ms | 页面退场模糊 |
| `--motion-stagger-dur` / `--motion-stagger-step` / `--motion-stagger-base` | 460ms / 42ms / 40ms | 页面内容错峰落位 |
| `--motion-page-rise` | 22px | 内容落位位移 |
| `--motion-dialog-enter` / `--motion-dialog-leave` | 340ms / 160ms | 弹窗主面板 |
| `--motion-dialog-quick-enter` / `--motion-dialog-quick-leave` | 260ms / 120ms | 小快捷弹窗 |
| `--motion-toast-enter` / `--motion-toast-leave` | 280ms / 180ms | 顶部状态提示 |

设置里的**动画速率**（慢 / 正常 / 快）通过 `.page-shell[data-anim-speed]` 覆盖页面级令牌：

- 慢：错峰 620ms、步进 62ms、起点 30ms、位移 30px、页面 360/340ms、模糊 200ms；
- 正常：使用上表默认值；
- 快：错峰 320ms、步进 26ms、起点 0ms、位移 14px、页面 200/180ms、模糊 100ms。

## 三、关键动效

### 1. 启动：logo FLIP 到首页

- 加载页中央的 logo 直接**飞行并缩放到首页 header 的落点**，不是「旧 logo 淡出、新 logo 淡入」。
- 先停留约 260ms，让加载页文字与轨道退场；logo 飞行约 820ms；落地那一帧才撤掉整个加载层。
- 首页用 `bootPhase` 接收：`0` 不可见但保留占位，`1` 背景与飞行开始，`2` 首页接管局部入场。
- 减少动效或量不到落点时，跳过 FLIP，直接让首页接手。

### 2. 页面切换：交叉淡入淡出

- 旧页与新页**不是 `out-in`**：旧页退场（opacity + blur），新页同时进场，避免中间出现空窗。
- 旧页 260ms 退场并模糊到 10px；新页 240ms 从 4px 模糊收束到清晰。
- 页面内容再按子项错峰上升：spring 460ms，延迟从 40ms 起、每项增加 42ms，位移 22px。
- 首页不使用这套页面级错峰，它有自己的 `bootPhase` 编排；`hm-block` 会被排除。
- 方向通过 `data-nav-dir` 控制上升方向（前进 / 返回）。

### 3. 主题切换：墨水揭示

- 使用 View Transitions：旧画面拍成快照，新主题在下面准备好，再用遮罩把新画面「揭开」。
- 遮罩由四个径向墨点构成，起点沿对角线排布；切入方向上下交替，每个墨点的终点半径有 ±18% 的随机抖动。
- 推进约 **1080–1300ms**，曲线 `cubic-bezier(0.45, 0.05, 0.25, 1)`；不靠 `animation-delay` 制造先后。
- 浏览器不支持 View Transitions 时回落到 320ms 的颜色过渡。
- 减少动效时取消遮罩与动画，直接切换。

### 4. OOBE 与工作台

- OOBE 的步骤切换复用主题的 `revealInk()`，让向导和主题切换共享同一种「墨」的动效语言。
- `Workbench` 的步骤轨滑块使用 spring 位移（560ms），高度/宽度用 ease-out 380ms；「框先到、内容随后」。
- 舞台内容切换时用 460ms 的淡入 + 10px 上移，只替换当前步骤的内容。

### 5. 弹窗与状态提示

- 遮罩只做透明度过渡，面板单独做 `scale + translateY`；不要把整个遮罩一起缩放。
- 主弹窗进场：`scale(0.92) translateY(14px)` → 原尺寸，340ms spring；退场：160ms ease-in，缩到 0.98。
- 快捷弹窗使用更短的 260/120ms，位移更小。
- 顶部状态提示：280ms 进场、180ms 退场，位移 4–10px。
- 共享弹窗外壳在 `shared.classic.css` / `shared.glass.css` 中还有 200ms 遮罩 / 240ms 面板的基础版本，作为不使用 Vue 过渡的组件的兜底。

### 6. 微交互

- 悬停与按下控制在 150–200ms；按钮位移不超过 1–2px。
- 步骤轨的选中态用墨色而不是主题色；选中是「当前所在」，不是「主操作」。
- 首页模块切换时，标题用 `SplitText` 逐字显性（默认步进 34ms，可按场景覆盖），其他信息只做淡入。
- 加载 spinner 保留 1s 线性旋转，减少动效时不停止。

## 四、减少动效

- 设置提供三档：**开启 / 跟随系统 / 关闭**；开启并选择慢/正常/快时应用对应节奏。
- `body.motion-reduced` 会把大多数动画与过渡压到 0.01ms，并移除延迟；加载类 spinner 是例外，保留线性旋转。
- 关键组件的兜底：
  - 启动 logo 不做 FLIP，直接交接；
  - 主题揭示去掉遮罩与 View Transition；
  - `SplitText` 取消位移/模糊，仅瞬时显示；
  - `Workbench` 舞台动画压到 1ms；
  - 背景阶梯与细节层不做淡入。
- 减少动效不等于删除状态：进度、加载、按钮按下反馈仍要保留。

## 五、实现约束

- 动画只使用 `translate` / `transform` / `opacity` / `filter` 等合成属性；不要动画化大面积布局。
- **fill-mode 用 `backwards`**，不要对会结束的入场动画用 `both` / `forwards`：`translate: 0 0` 会让元素成为包含块，内部 `position: fixed` 的弹层会只盖住局部区域。
- 不要给带 fixed 内容的页面根节点加 `transform` / `translate`；需要错峰时动它的直接子元素。
- 页面退场不加 `scale`：缩小会露出 body 底色，看起来像一条收缩的白边。
- 用独立的 `translate` 属性而不是 `transform` 做落位，避免和组件已有的 `transform` 冲突。
- 动画基线里不要写 `opacity: 0`，否则 `backwards` 动画结束后会回落到隐形状态；未激活状态另写显式规则。

## 六、实现对照

| 文件 | 负责 |
|---|---|
| `src/styles/app.classic.css` / `app.glass.css` | 两套设计的全局动效令牌、页面过渡、错峰入场、弹窗 / 提示过渡、减少动效 |
| `src/composables/useTheme.ts` | 主题切换入口（经典纸墨用墨水揭示 `revealInk`，雾面玻璃用 `revealSoft` 交叉淡化）、首帧缓存同步 |
| `src/composables/useReveal.ts` | `revealSoft()`：雾面玻璃主题切换与 OOBE 共用交叉淡化 |
| `index.html` | 启动首帧主题与界面风格、两套加载页动画 |
| `src/components/HomePage.vue` | `bootPhase` 驱动的首页入场与模块切换 |
| `src/components/SplitText.vue` | 逐字显性动画 |
| `src/components/shell/Workbench.vue` | 步骤轨滑块与舞台切换 |
| `src/components/shell/StageBackdrop.vue` | 背景阶梯与细节层的显现 |
| `src/styles/shared.classic.css` / `shared.glass.css` | 主题过渡类、墨水揭示遮罩（仅 classic）/ 交叉淡化（仅 glass）、共享弹窗基础动画 |
