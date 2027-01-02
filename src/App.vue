<script setup lang="ts"> 
 import { ref, onMounted, onUnmounted, computed, watch } from "vue";
 import { invoke } from "@tauri-apps/api/core";
 import { getCurrentWindow } from "@tauri-apps/api/window";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
 import { isTauri as tauriIsAvailable } from "@tauri-apps/api/core";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { resolveImageUrl } from "./utils/assetUrl";
 import { useI18n } from "vue-i18n";
 import HomePage from "./components/HomePage.vue";
 import HomePageGlass from "./components/HomePage.glass.vue";
 import ConversionPage from "./components/ConversionPage.vue";
 import ConversionPageGlass from "./components/ConversionPage.glass.vue";
 import OverlayPage from "./components/OverlayPage.vue";
 import OverlayPageGlass from "./components/OverlayPage.glass.vue";
 import SettingsPage from "./components/SettingsPage.vue";
 import SettingsPageGlass from "./components/SettingsPage.glass.vue";
 import StartupPage from "./components/StartupPage.vue";
 import StartupPageGlass from "./components/StartupPage.glass.vue";
 import UpdatePage from "./components/UpdatePage.vue";
 import UpdatePageGlass from "./components/UpdatePage.glass.vue";
 import NotificationToast from "./components/NotificationToast.vue";
 import NotificationToastGlass from "./components/NotificationToast.glass.vue";
 // 应用内文件浏览器：单例挂载在这里，十个调用点通过 useFilePicker() 触发，
 // 各自不必再引一份组件。
 import FileBrowser from "./components/fs/FileBrowser.vue";
 import FileBrowserGlass from "./components/fs/FileBrowser.glass.vue";
 import OobeDesignGate from "./components/OobeDesignGate.vue";
 import { useUpdater, type UpdateCheckResult } from "./composables/useUpdater";
 import { useNotification } from "./composables/useNotification";
 import { apply as applyTheme, syncThemeFromConfig } from "./composables/useTheme";
 import { getUiDesign, syncDesignFromConfig, useDesign } from "./composables/useDesign";

 const { t } = useI18n();
 const { design } = useDesign();
 const currentPage = ref<string>("home");
 const { setCurrentPage, setNotificationEnabled, setNotificationMode, setToastDuration } = useNotification();

 // 运行中切到雾面玻璃时，同样把旧默认橙视为「未自定义」，让 Apple 蓝生效。
 watch(design, (next) => {
   if (next !== 'glass') return;
   const saved = localStorage.getItem('themeColor');
   if (saved && saved.toLowerCase() === '#ff5a1f') {
     localStorage.removeItem('themeColor');
     document.documentElement.style.removeProperty('--theme-color');
     document.documentElement.style.removeProperty('--accent-ink');
   }
 });

const showConversionGuard = ref(false);
 const sourceHandling = ref<'ask' | 'delete' | 'keep'>('ask');
 const openOutputAfterConvert = ref<boolean>(true);
 const showOOBE = ref(false);
 // OOBE 第 0 阶段：斜切双设计选择。盖在真正的 StartupPage 之上，选择后接管全屏再揭开。
 const showDesignGate = ref(false);
 watch(showOOBE, (visible) => {
   if (visible) showDesignGate.value = true;
 }, { flush: "sync" });

 // ── 自定义背景 ────────────────────────────────────────────────
 // 背景图层放在 app-container 之下（fixed 全屏），CSS
 // background-size 随窗口尺寸自适应；有背景时 app-container 切换为
 // 半透明白 + 模糊（玻璃透色），卡片原有的半透明玻璃样式自然透出。
 const backgroundImage = ref('');
 const backgroundFit = ref<'cover' | 'contain' | 'stretch' | 'tile'>('cover');
 const backgroundOpacity = ref(1);

 function applyBackground(path: string | null, fit: string, opacity: number) {
   if (path) {
     backgroundFit.value = (['cover', 'contain', 'stretch', 'tile'].includes(fit)
       ? fit : 'cover') as typeof backgroundFit.value;
     backgroundOpacity.value = Math.min(1, Math.max(0.1, opacity));
     // 异步解析（asset 协议失败时回退 Blob URL）
     resolveImageUrl(path)
       .then((url) => { backgroundImage.value = url; })
       .catch((e) => console.error('[background] resolve failed:', e));
   } else {
     backgroundImage.value = '';
   }
 }

 function onBackgroundChanged(payload: { path: string | null; fit: string; opacity: number; themeColor?: string | null }) {
   applyBackground(payload.path, payload.fit, payload.opacity);
   if (payload.themeColor) applyThemeColor(payload.themeColor);
 }

 // ── 控件表面样式：玻璃（透光+模糊，默认）/ 磨砂（不透光实底）──
 const uiStyle = ref<'glass' | 'frosted'>('glass');

 function applyUiStyle(style: string) {
   const s = style === 'frosted' ? 'frosted' : 'glass';
   uiStyle.value = s;
   document.body.classList.toggle('ui-frosted', s === 'frosted');
 }
  
 // 两套视觉是两份完整实现：classic（纸墨）与 *.glass.vue（雾面玻璃）。
 // 切换界面风格时只换这里的组件引用，不在一份模板里掺条件样式。
 const pageComponent = computed(() => {
   const glass = design.value === "glass";
   if (currentPage.value === "conversion") return glass ? ConversionPageGlass : ConversionPage;
   if (currentPage.value === "settings") return glass ? SettingsPageGlass : SettingsPage;
   if (currentPage.value === "overlay") return glass ? OverlayPageGlass : OverlayPage;
   if (currentPage.value === "update") return glass ? UpdatePageGlass : UpdatePage;
   return glass ? HomePageGlass : HomePage;
 });

 const startupPageComponent = computed(() => design.value === "glass" ? StartupPageGlass : StartupPage);
 const notificationToastComponent = computed(() => design.value === "glass" ? NotificationToastGlass : NotificationToast);
 const fileBrowserComponent = computed(() => design.value === "glass" ? FileBrowserGlass : FileBrowser);

 // ── 加载页 → 首页的编排 ──────────────────────────────────────────────
 //
 // 让两屏读成「一个整体」的关键是**同一个元素连续移动**：
 // 加载页中央的 logo 直接飞到首页 header 里 logo 的位置（FLIP），
 // 而不是一个淡出、另一个淡入 —— 中间没有任何东西凭空出现或消失。
 //
 // bootPhase 由首页消费：
 //   0 全部不可见（logo 用 visibility 保占位，好让这里量得到目标坐标）
 //   1 背景先行显现，logo 在飞
 //   2 落地 —— 首页接管，各组件依次入场
 const bootPhase = ref(0);
 const BOOT_FLY = 820;    // 飞行时长
 const BOOT_HOLD = 260;   // 加载页文字与轨道先退场所需的时间

 function bootOut(splash: HTMLElement) {
   const mark = splash.querySelector<HTMLElement>('.boot-mark');
   const target = document.querySelector<HTMLElement>('.brand-mark');
   const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

   if (reduced || !mark || !target) {
     // 减少动效 / 拿不到落点：不飞，直接让首页接手
     splash.classList.add('boot-leaving');
     window.setTimeout(() => { bootPhase.value = 2; splash.classList.add('boot-gone'); }, 220);
     window.setTimeout(() => splash.remove(), 520);
     return;
   }

   const a = mark.getBoundingClientRect();
   const b = target.getBoundingClientRect();
   const scale = b.width / a.width;
   const dx = (b.left + b.width / 2) - (a.left + a.width / 2);
   const dy = (b.top + b.height / 2) - (a.top + a.height / 2);

   mark.style.transformOrigin = '50% 50%';
   mark.style.transition = `transform ${BOOT_FLY}ms cubic-bezier(0.22, 1, 0.36, 1)`;

   window.setTimeout(() => {
     // 背景显现与 logo 起飞共用一个起点，所以读起来是同一件事
     bootPhase.value = 1;
     splash.classList.add('boot-leaving');
     mark.style.transform = `translate(${dx}px, ${dy}px) scale(${scale})`;
   }, BOOT_HOLD);

   window.setTimeout(() => {
     // 落地那一帧撤掉整层：首页的 logo 已在完全相同的位置接管，看不出切换
     bootPhase.value = 2;
     splash.classList.add('boot-gone');
   }, BOOT_HOLD + BOOT_FLY);
   window.setTimeout(() => splash.remove(), BOOT_HOLD + BOOT_FLY + 200);
 }

 const pageProps = computed(() => {
   if (currentPage.value === "conversion") {
     return {
       sourceHandling: sourceHandling.value,
       openOutputAfterConvert: openOutputAfterConvert.value,
     };
   }
   if (currentPage.value === "settings") {
    return { devMode: devMode.value, userName: userName.value };
   }
   if (currentPage.value === "home") {
    return { userName: userName.value, bootPhase: bootPhase.value };
   }
   // 更新页：调用方（启动检查 / 设置页 / 提示条）可能已经拿了检查结果，
   // 有就直接进结果态，省一次网络往返；没有就由页面自己查。
   if (currentPage.value === "update") {
    return { updateResult: updateResult.value };
   }
   return {};
 }); 
  
 
type AnimationSpeed = "slow" | "normal" | "fast";
type AnimationEnabled = "on" | "off" | "system";
const animationSpeed = ref<AnimationSpeed>("normal");
const animationEnabled = ref<AnimationEnabled>("system");
const systemReducedMotion = ref(false);
const devMode = ref<boolean>(false);
const userName = ref<string>("");


 const updateAnimationSpeed = (value: AnimationSpeed) => {
   animationSpeed.value = value;
   localStorage.setItem("animationSpeed", value);
 };

 const updateAnimationEnabled = (value: AnimationEnabled) => {
   animationEnabled.value = value;
   localStorage.setItem("animationEnabled", value);
   applyMotionPreference();
 };

 /** 用户选「关」或「跟随系统且系统要求减少动效」时关闭界面动画。 */
 const applyMotionPreference = () => {
   const reduced =
     animationEnabled.value === "off" ||
     (animationEnabled.value === "system" && systemReducedMotion.value);
   document.body.classList.toggle("motion-reduced", reduced);
   // 过渡伪元素挂在根元素上，只在 body 上挂类时根级选择器匹配不到。
   document.documentElement.classList.toggle("motion-reduced", reduced);
 };
  
 /** sRGB 相对亮度（WCAG 定义）。用来决定压在 --accent 色块上用什么颜色的字。 */
 const relLuminance = (hex: string) => {
   const m = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex.trim());
   // 认不出的写法（rgba / 颜色关键字）：按亮色处理，用墨字
   if (!m) return 1;
   let h = m[1];
   if (h.length === 3) h = h.split('').map((c) => c + c).join('');
   const [r, g, b] = [0, 2, 4]
     .map((i) => parseInt(h.slice(i, i + 2), 16) / 255)
     .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
   return 0.2126 * r + 0.7152 * g + 0.0722 * b;
 };
 /**
  * 压在强调色上的文字：默认白字。只有用户挑了很亮的颜色（黄、薄荷、浅粉）
  * 才翻成墨字，阈值 0.4 —— 「能读」和「读得舒服」不是一回事。
  */
 const inkOn = (color: string) => (relLuminance(color) > 0.4 ? '#0b0e13' : '#ffffff');

 const applyThemeColor = (value: string) => { 
   if (!value) return; 
   // 只写原始值。当前主题下可用的版本由 --accent 派生（见 shared.css）——
   // 这里不再计算 RGB 三元组：那个值没法跟着主题走，留着就是第二个坑。
   document.documentElement.style.setProperty("--theme-color", value); 
   // 压在强调色块上的文字色跟着走（雾面玻璃的主按钮读法）。
   document.documentElement.style.setProperty("--accent-ink", inkOn(value));
   localStorage.setItem("themeColor", value); 
 }; 
  
/**
 * 导航深度。只用来说明「这一步是往里走还是往回退」，
 * 由它决定内容入场的方向（见 <style> 里 .page-shell[data-nav-dir] 的说明）。
 */
const NAV_DEPTH: Record<string, number> = {
  home: 0,
  conversion: 1,
  overlay: 1,
  settings: 1,
  // 更新页与设置页同层：它从设置、提示条、启动检查三处进入，
  // 深度写 1 意味着「从首页往前一步」，与设置页一致。
  update: 1,
};
/** 本次切换的方向：forward 内容自下而上顶入，back 自上而下落回。 */
const navDir = ref<'forward' | 'back'>('forward');

const switchPage = (page: string) => {
  const from = NAV_DEPTH[currentPage.value] ?? 0;
  const to = NAV_DEPTH[page] ?? 0;
  // 同层（如转换 ↔ 设置）算前进：横向切换没有明确前后，给一致的默认
  navDir.value = to >= from ? "forward" : "back";
  currentPage.value = page;
  setCurrentPage(page);
};

const updateDevMode = async (value: boolean) => {
  devMode.value = value;
  try {
    await invoke("set_dev_mode", { enabled: value });
  } catch (error) {
    console.error("Failed to update dev mode:", error);
  }
};

// ── Auto updater ──────────────────────────────────────
const { checkStartupUpdate, checkUpdateMarker } = useUpdater();

/**
 * 最近一次检查结果。更新页从三处进入，都可能已有一份新鲜结果：
 * 启动检查、设置页、更新提示条。有就带过去，页面不必再查一次。
 */
const updateResult = ref<UpdateCheckResult | null>(null);

const toastVisible = ref(false);
const toastPriority = ref<"safe" | "optional" | "success">("optional");
const toastVersion = ref("");
let toastTimer: ReturnType<typeof setTimeout> | null = null;

function showToast(priority: "safe" | "optional" | "success", version: string) {
  toastPriority.value = priority;
  toastVersion.value = version;
  toastVisible.value = true;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toastVisible.value = false;
  }, 8000);
}

function dismissToast() {
  toastVisible.value = false;
  if (toastTimer) clearTimeout(toastTimer);
}

/**
 * 打开更新页。
 *
 * 传 `null` 表示「没有现成结果」——页面挂载后自己查，检查中/检查失败
 * 这两个状态因此只写在页面里一处。传结果则直接进结果态（启动检查时
 * 刚查过的数据，再查一次只会让用户多看一次转圈）。
 */
function openUpdatePage(result: UpdateCheckResult | null = null) {
  dismissToast();
  updateResult.value = result;
  switchPage("update");
}

async function doStartupCheck() {
  if (!tauriIsAvailable()) return;
  try {
    const cfg = await invoke<{ auto_check_update?: boolean }>("get_config");
    // 未显式关闭时默认开启自动检查
    if (cfg && cfg.auto_check_update === false) return;
  } catch { /* config 读失败则继续检查 */ }
  try {
    const r = await checkStartupUpdate();
    if (!r.hasUpdate || !r.result) return;
    updateResult.value = r.result;
    // Safe 与重要更新启动时直接进更新页：前者不可跳过，后者可以稍后但下次启动继续提醒。
    // 普通更新只轻提示，点提示条才进页面 —— 启动就被拽走一屏太粗暴。
    if (r.priority === "safe" || r.priority === "important") {
      openUpdatePage(r.result);
    } else {
      showToast("optional", r.result.latest?.version ?? "");
    }
  } catch { /* ignore startup check failures */ }
}

async function doMarkerCheck() {
  if (!tauriIsAvailable()) return;
  try {
    const newVer = await checkUpdateMarker();
    if (newVer) {
      showToast("success", newVer);
    }
  } catch { /* ignore */ }
}

 // Don't cache the Window instance across operations: in Tauri 2.x the
 // WebviewWindow handle can become stale and any cached reference
 // starts throwing “window not found” or “invalid handle” on the next
 // call. Fetch a fresh handle on every operation instead.
 type WindowHandle = {
   minimize: () => Promise<void>;
   maximize: () => Promise<void>;
   unmaximize: () => Promise<void>;
   isMaximized: () => Promise<boolean>;
   close: () => Promise<void>;
   hide: () => Promise<void>;
   show: () => Promise<void>;
   setFocus: () => Promise<void>;
 };

 function getWindow(): WindowHandle | null {
   if (!tauriIsAvailable()) return null;
   try {
     // Re-import lazily so a transient `getCurrentWindow` failure
     // (rare, e.g. before the runtime is ready) doesn’t poison the
     // module-level cache. `getCurrentWindow` is a cheap proxy.
     return getCurrentWindow() as unknown as WindowHandle;
   } catch (e) {
     console.warn('[window] getCurrentWindow failed:', e);
     return null;
   }
 }

 // Diagnostic state for window-control failures. When the user
 // reports “the X button stopped working”, we can read these counters
 // from DevTools to figure out which call actually failed without
 // re-running the whole flow.
 const windowDiag = {
   getCalls: 0,
   getOk: 0,
   getFail: 0,
   lastOp: '' as '' | 'min' | 'max' | 'close',
   lastError: '',
 };

 // ── Action monitor（开发者诊断 / Action Mon3tr）───────────────
 // 启用后捕获阶段监听交互事件，写入后端环形缓冲 + 日志。
 const actionMonitor = ref(false);
 let actionMonitorUnlisten: (() => void) | null = null;

 function describeClickTarget(el: HTMLElement): string {
   const id = el.id ? `#${el.id}` : '';
   const cls = typeof el.className === 'string' && el.className
     ? `.${el.className.trim().split(/\s+/).slice(0, 2).join('.')}`
     : '';
   const text = (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 40);
   const aria = el.getAttribute?.('aria-label');
   const ariaPart = aria ? `[aria=${aria.slice(0, 24)}]` : '';
   const parent = el.parentElement;
   const parentHint = parent
     ? ` <${parent.tagName.toLowerCase()}${parent.className ? '.' + String(parent.className).trim().split(/\s+/)[0] : ''}>`
     : '';
   return `${el.tagName.toLowerCase()}${id}${cls}${ariaPart}${text ? ` "${text}"` : ''}${parentHint}`;
 }

 function reportViewport() {
   invoke('set_action_viewport', {
     width: window.innerWidth,
     height: window.innerHeight,
   }).catch(() => {});
 }

 function logAction(
   kind: string,
   el: HTMLElement | null,
   x: number,
   y: number,
   detail?: string,
 ) {
   invoke('log_action', {
     element: el ? describeClickTarget(el) : '(none)',
     x,
     y,
     page: currentPage.value,
     kind,
     detail: detail ?? null,
   }).catch(() => {});
 }

 function installActionMonitor() {
   if (actionMonitorUnlisten) return;
   reportViewport();

   const onClick = (e: MouseEvent) => {
     logAction('click', e.target as HTMLElement, e.clientX, e.clientY);
   };
   const onInput = (e: Event) => {
     const el = e.target as HTMLInputElement | HTMLTextAreaElement | null;
     if (!el) return;
     const value = (el.value ?? '').slice(0, 80);
     logAction('input', el, 0, 0, `len=${(el.value ?? '').length} "${value}"`);
   };
   const onChange = (e: Event) => {
     const el = e.target as HTMLInputElement | HTMLSelectElement | null;
     if (!el) return;
     const val = 'checked' in el && typeof el.checked === 'boolean'
       ? String(el.checked)
       : String((el as HTMLInputElement).value ?? '').slice(0, 40);
     logAction('change', el, 0, 0, val);
   };
   const onKeyDown = (e: KeyboardEvent) => {
     if (!['Enter', 'Escape', ' ', 'Tab', 'Backspace', 'Delete'].includes(e.key)) return;
     logAction('keydown', e.target as HTMLElement, 0, 0, e.key);
   };
   const onResize = () => reportViewport();

   document.addEventListener('click', onClick, true);
   document.addEventListener('input', onInput, true);
   document.addEventListener('change', onChange, true);
   document.addEventListener('keydown', onKeyDown, true);
   window.addEventListener('resize', onResize);

   actionMonitorUnlisten = () => {
     document.removeEventListener('click', onClick, true);
     document.removeEventListener('input', onInput, true);
     document.removeEventListener('change', onChange, true);
     document.removeEventListener('keydown', onKeyDown, true);
     window.removeEventListener('resize', onResize);
   };
 }

 function uninstallActionMonitor() {
   if (actionMonitorUnlisten) {
     actionMonitorUnlisten();
     actionMonitorUnlisten = null;
   }
 }

 watch(actionMonitor, (enabled) => {
   if (enabled) installActionMonitor();
   else uninstallActionMonitor();
 });

 const minimizeWindow = async () => {
   windowDiag.lastOp = 'min';
   windowDiag.getCalls++;
   const w = getWindow();
   if (!w) { windowDiag.getFail++; return; }
   windowDiag.getOk++;
   try {
     await w.minimize();
   } catch (error) {
     windowDiag.lastError = String(error);
     console.error("[minimize] failed:", error, "diag=", windowDiag);
   }
 };

 const maximizeWindow = async () => {
   windowDiag.lastOp = 'max';
   windowDiag.getCalls++;
   const w = getWindow();
   if (!w) { windowDiag.getFail++; return; }
   windowDiag.getOk++;
   try {
     const isMaximized = await w.isMaximized();
     if (isMaximized) {
       await w.unmaximize();
     } else {
       await w.maximize();
     }
   } catch (error) {
     windowDiag.lastError = String(error);
     console.error("[maximize] failed:", error, "diag=", windowDiag);
   }
 };
  
const closeWindow = async () => {
    console.log('[closeWindow] checking for running conversion...');
    // Closing the window now always exits the app (the old
    // minimize-to-tray behavior is gone). The only guard we keep:
    // when a conversion is still running, warn the user that quitting
    // will interrupt it. The Rust side tracks the running state so it
    // survives page switches and component unmounts.
    let running = false;
    if (tauriIsAvailable()) {
      try {
        running = await invoke<boolean>('is_conversion_running');
      } catch (e) {
        console.warn('[closeWindow] is_conversion_running failed:', e);
      }
    }

    if (running) {
      showConversionGuard.value = true;
      return;
    }

    const wv = tauriIsAvailable() ? getCurrentWebviewWindow() : null;
    if (wv) {
      wv.close().catch((err) => {
        console.error('[closeWindow] close() request failed:', err);
      });
    }
  };

  /// User confirmed "quit anyway" on the conversion-in-progress guard.
  /// Closes the window for real; the running conversion dies with the
  /// process.
  const confirmCloseDuringConversion = () => {
    showConversionGuard.value = false;
    const wv = tauriIsAvailable() ? getCurrentWebviewWindow() : null;
    if (wv) {
      wv.close().catch((err) => {
        console.error('[confirmCloseDuringConversion] close() failed:', err);
      });
    }
  };
  
 let focusUnlisten: UnlistenFn | null = null;
 let reduceMotionMq: MediaQueryList | null = null;
 let reduceMotionHandler: ((e: MediaQueryListEvent) => void) | null = null;

onMounted(async () => {
  // (no per-mount window caching — see getWindow() above; we resolve
  //  a fresh handle on every operation.)

  // Subscribe to Tauri’s window focus event. When focus returns to the
  // window (e.g. after it was minimized), re-issue a setFocus so the
  // WebView re-evaluates its input target before the next user click
  // — without this the first click after a restore can be consumed by
  // the OS focusing the window instead of reaching the button.
  if (tauriIsAvailable()) {
    try {
      const w = getCurrentWindow();
      focusUnlisten = await w.onFocusChanged(async ({ payload: focused }) => {
        if (focused) {
          try { await w.setFocus(); } catch { /* ignore */ }
        }
      });
    } catch (e) {
      console.warn('[window] failed to subscribe to onFocusChanged:', e);
    }
  }
     /**
      * 旧版本的默认强调色（橙）。雾面玻璃把默认换成 Apple 蓝：存着这个值的
      * 用户等于「从没改过」，在玻璃风格下丢掉它，让新默认生效；用户自己挑过
      * 的颜色、以及经典纸墨下的选择一律不动。
      */
     const LEGACY_DEFAULT_THEME_COLOR = '#ff5a1f';
     const savedThemeColor = localStorage.getItem("themeColor"); 
     if (getUiDesign() === 'glass' && savedThemeColor && savedThemeColor.toLowerCase() === LEGACY_DEFAULT_THEME_COLOR) {
       localStorage.removeItem("themeColor");
     } else if (savedThemeColor) {
       applyThemeColor(savedThemeColor); 
     }

     const savedAnimationSpeed = localStorage.getItem("animationSpeed");
     if (savedAnimationSpeed === "slow" || savedAnimationSpeed === "normal" || savedAnimationSpeed === "fast") {
       animationSpeed.value = savedAnimationSpeed;
     }

     const savedAnimationEnabled = localStorage.getItem("animationEnabled");
     if (savedAnimationEnabled === "on" || savedAnimationEnabled === "off" || savedAnimationEnabled === "system") {
       animationEnabled.value = savedAnimationEnabled;
     }
     try {
       reduceMotionMq = window.matchMedia("(prefers-reduced-motion: reduce)");
       systemReducedMotion.value = reduceMotionMq.matches;
       reduceMotionHandler = (e: MediaQueryListEvent) => {
         systemReducedMotion.value = e.matches;
         applyMotionPreference();
       };
       reduceMotionMq.addEventListener("change", reduceMotionHandler);
     } catch { /* 老 WebView 无 matchMedia 时忽略 */ }
     applyMotionPreference();

     // 主题：先按 localStorage 缓存应用（index.html 的内联脚本其实已经做过
     // 一次，这里是兜底），再从配置文件拉真源。配置赢。
     applyTheme();
     void syncThemeFromConfig();
     // 界面风格（classic / glass）：以配置为准，缺省 classic。缓存只在首帧先用。
     void syncDesignFromConfig();
     
     // One-time cleanup: the close-action setting (ask / close /
     // minimize-to-tray) was removed from the app — purge any stale
     // localStorage value left over from older builds.
     localStorage.removeItem("closeAction");

     const savedSourceHandling = localStorage.getItem('sourceHandling');
     if (savedSourceHandling === 'delete' || savedSourceHandling === 'keep' || savedSourceHandling === 'ask') {
       sourceHandling.value = savedSourceHandling;
     }
     const savedOpenOutput = localStorage.getItem('openOutputAfterConvert');
     if (savedOpenOutput === 'true' || savedOpenOutput === 'false') {
       openOutputAfterConvert.value = savedOpenOutput === 'true';
     }
     
     try {
       const [cfg, dev] = await Promise.all([
         invoke<any>("get_config"),
         invoke<boolean>("get_dev_mode").catch(() => false),
       ]);       if (cfg?.palette?.theme_color) {
         applyThemeColor(cfg.palette.theme_color);
       }
       if (typeof cfg?.notification_enabled === 'boolean') {
         setNotificationEnabled(cfg.notification_enabled);
       }
       if (cfg?.notification_mode === 'system' || cfg?.notification_mode === 'app' || cfg?.notification_mode === 'both') {
         setNotificationMode(cfg.notification_mode);
       }
       if (typeof cfg?.toast_duration_ms === 'number') {
         setToastDuration(cfg.toast_duration_ms);
       }
       if (typeof cfg?.background_image === 'string' && cfg.background_image.length > 0) {
         applyBackground(
           cfg.background_image,
           cfg.background_fit ?? 'cover',
           typeof cfg.background_opacity === 'number' ? cfg.background_opacity : 1,
         );
       }
       if (typeof cfg?.ui_style === 'string') {
         applyUiStyle(cfg.ui_style);
       }
       if (cfg?.user_name) {         userName.value = cfg.user_name;
       }
       if (!cfg?.initialized) {
         showOOBE.value = true;
       }
       devMode.value = dev;
     } catch {
       showOOBE.value = true;
     }

   // 动作监视：启动参数 --action-monitor 或设置页开关启用
   invoke<boolean>('is_action_monitor')
     .then((v) => { if (v) actionMonitor.value = true; })
     .catch(() => {});
  
   document.addEventListener("contextmenu", (e) => {
     e.preventDefault();
   });

   // ── 柔光玻璃：鼠标跟随光斑 ────────────────────────────────
   // 全局 mousemove（rAF 节流）把光标位置写入 CSS 变量，控件的高光
   // 层（radial-gradient at var(--glare-x) var(--glare-y)）随之流动，
   // 模拟澎湃 OS 柔光玻璃"感知交互、灵动回应"的光影。
   let glareRaf = 0;
   const onGlareMove = (e: MouseEvent) => {
     if (glareRaf) return;
     glareRaf = requestAnimationFrame(() => {
       glareRaf = 0;
       document.documentElement.style.setProperty('--glare-x', `${e.clientX}px`);
       document.documentElement.style.setProperty('--glare-y', `${e.clientY}px`);
     });
   };
   document.addEventListener('mousemove', onGlareMove);

   // Ctrl+Shift+Q — guaranteed hard exit. Bypasses the window close
   // flow entirely (including the conversion guard) via app.exit(0).
   document.addEventListener("keydown", (e) => {
     if (e.ctrlKey && e.shiftKey && (e.key === 'Q' || e.key === 'q')) {
       e.preventDefault();
       if (tauriIsAvailable()) {
         invoke('force_quit').catch((err) => {
           console.error('[force_quit] invoke failed:', err);
         });
       } else {
         // Pure browser fallback (dev mode without Tauri) — shouldn't
         // normally be reachable but keeps the shortcut harmless.
         console.warn('[force_quit] Tauri not available, ignoring');
       }
     }
   });

  // Dismiss splash screen (minimum 1.2s display) — skip if OOBE is showing.
  const splash = document.getElementById('boot-screen');
  if (splash && !showOOBE.value) {
    const elapsed = Date.now() - Number((splash as HTMLElement).dataset.start || 0);
    setTimeout(() => bootOut(splash as HTMLElement), Math.max(0, 1200 - elapsed));
  } else if (showOOBE.value) {
    // OOBE 期间没有加载页，首页直接就是就绪态
    bootPhase.value = 2;
  }

  // Startup update check & post-update marker (deferred)
  setTimeout(() => doMarkerCheck(), 1800);
  setTimeout(() => doStartupCheck(), 2000);

  // Native (non-Vue) click listeners on the three window-control
  // buttons. If a click reaches the WebView but Vue's handler never
  // fires, the Vue app is stuck — this distinguishes "click never
  // arrives at the WebView" from "Vue event system broken".
  ['minimize', 'maximize', 'close'].forEach((id) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('click', () => {
      console.log(`[native-click] #${id} received`);
    });
  });

  // Catch-all: any unhandled JS error would explain a “dead” UI.
  window.addEventListener('error', (ev) => {
    console.error('[global-error]', ev.message, ev.error);
  });
 });

 onUnmounted(() => {
  if (focusUnlisten) {
    try { focusUnlisten(); } catch { /* ignore */ }
    focusUnlisten = null;
  }
  if (reduceMotionMq && reduceMotionHandler) {
    try {
      reduceMotionMq.removeEventListener("change", reduceMotionHandler);
    } catch { /* ignore */ }
  }
  reduceMotionMq = null;
  reduceMotionHandler = null;
  uninstallActionMonitor();
 });

 /// User clicked “Delete user profile” in Settings. The Rust side has
 /// already deleted settings.json; we just show the OOBE overlay so
 /// the reset is visible immediately (no app exit / reload needed).
 function onFactoryResetToOobe() {
   showOOBE.value = true;
 }

 async function onOOBEComplete() {
   showOOBE.value = false;
   showDesignGate.value = false;
   // Reload config to pick up values saved during startup
   try {
     const cfg = await invoke<any>("get_config");
     if (cfg?.user_name) userName.value = cfg.user_name;
     if (cfg?.palette?.theme_color) applyThemeColor(cfg.palette.theme_color);
     if (cfg?.source_handling === 'ask' || cfg?.source_handling === 'delete' || cfg?.source_handling === 'keep') {
       sourceHandling.value = cfg.source_handling;
     }
     if (typeof cfg?.open_output_after_convert === 'boolean') {
       openOutputAfterConvert.value = cfg.open_output_after_convert;
     }
     if (typeof cfg?.toast_duration_ms === 'number') {
       setToastDuration(cfg.toast_duration_ms);
     }
   } catch { /* ignore */ }
   // Dismiss splash after OOBE finishes
   const splash = document.getElementById('boot-screen');
   if (splash) {
     bootOut(splash as HTMLElement);
   } else {
     bootPhase.value = 2;
   }
 }
 </script> 

 <template>
   <OobeDesignGate v-if="showOOBE && showDesignGate" @done="showDesignGate = false" />
   <Transition name="oobe-fade">
     <component :is="startupPageComponent" v-if="showOOBE" @complete="onOOBEComplete" />
   </Transition>
   <div v-if="backgroundImage" class="app-background" :style="{
     backgroundImage: `url(${backgroundImage})`,
     backgroundSize: backgroundFit === 'stretch' ? '100% 100%' : backgroundFit,
     backgroundRepeat: backgroundFit === 'tile' ? 'repeat' : 'no-repeat',
     backgroundPosition: 'center',
     opacity: backgroundOpacity,
   }"></div>
   <div class="app-container" :class="{ 'has-background': !!backgroundImage }">
     <div class="drag-region" data-tauri-drag-region="true"></div> 
 
     <div class="floating-window-controls"> 
       <button class="window-button" id="minimize" @click="minimizeWindow" data-tauri-drag-region="false"> 
         <svg width="14" height="14" viewBox="0 0 14 14" fill="none"> 
           <line x1="3" y1="7" x2="11" y2="7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/> 
         </svg> 
       </button> 
       <button class="window-button" id="maximize" @click="maximizeWindow" data-tauri-drag-region="false"> 
         <svg width="14" height="14" viewBox="0 0 14 14" fill="none"> 
           <path d="M4 3V4H3V11H4V12H11V11H12V4H11V3H4Z" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/> 
         </svg> 
       </button> 
       <button class="window-button close-button" id="close" @click="closeWindow" data-tauri-drag-region="false"> 
         <svg width="14" height="14" viewBox="0 0 14 14" fill="none"> 
           <path d="M3 3L11 11" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/> 
           <path d="M11 3L3 11" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/> 
         </svg> 
       </button> 
     </div> 
 
     <main class="main-content"> 
       <div class="page-content"> 
         <Transition name="fade-scale"> 
           <div class="page-shell" :key="currentPage" :data-anim-speed="animationSpeed" :data-nav-dir="navDir"> 
             <component
               :is="pageComponent"
               v-bind="pageProps"
               @switch-page="switchPage"
               @update:animation-speed="updateAnimationSpeed"
               @update:animation-enabled="updateAnimationEnabled"
               @update:dev-mode="updateDevMode"
               @update:user-name="(v: string) => userName = v"
               @update:source-handling="(v: 'ask' | 'delete' | 'keep') => sourceHandling = v"
               @update:open-output-after-convert="(v: boolean) => openOutputAfterConvert = v"
               @update:action-monitor="(v: boolean) => actionMonitor = v"
               @update:background="onBackgroundChanged"
               @update:ui-style="(v: string) => applyUiStyle(v)"
               @open-update-page="() => openUpdatePage()"
               @reset-to-oobe="onFactoryResetToOobe"
             />
           </div> 
         </Transition> 
       </div> 
     </main>

    <!-- 更新提示条。点击进入更新页（不再是弹窗）；success 那条只是通报，不跳转 -->
    <Transition name="toast-slide">
      <div v-if="toastVisible" class="toast-container">
        <div class="toast-card" :class="'toast-' + toastPriority" @click="toastPriority !== 'success' && openUpdatePage(updateResult)">
          <div class="toast-icon">
            <i v-if="toastPriority === 'safe'" class="ri-shield-check-line"></i>
            <i v-else-if="toastPriority === 'success'" class="ri-check-double-line"></i>
            <i v-else class="ri-information-line"></i>
          </div>
          <div class="toast-text">
            <div class="toast-title">
              <template v-if="toastPriority === 'safe'">{{ t('update.toast.safeUpdate') }}</template>
              <template v-else-if="toastPriority === 'success'">{{ t('update.toast.updateComplete') }}</template>
              <template v-else>{{ t('update.toast.newVersion') }}</template>
            </div>
            <div class="toast-desc">
              <template v-if="toastPriority === 'success'">{{ t('update.toast.updatedTo', { version: toastVersion }) }}</template>
              <template v-else>{{ t('update.toast.versionAvailable', { version: toastVersion }) }}</template>
            </div>
          </div>
          <button class="toast-close" @click.stop="dismissToast">
            <i class="ri-close-line"></i>
          </button>
        </div>
      </div>
    </Transition>

     <!-- Notification toast -->
     <component :is="notificationToastComponent" />

     <!-- 应用内文件浏览器。挂在页面容器之外：它是模态的，和当前在哪一页无关。 -->
     <component :is="fileBrowserComponent" />

     <!-- Conversion-in-progress guard -->
     <Transition name="dialog-pop">
       <div v-if="showConversionGuard" class="conv-guard-overlay" @click="showConversionGuard = false">
         <div class="conv-guard dialog-content" @click.stop>
           <div class="conv-guard-header">
             <h3>{{ t('dialog.convRunningTitle') }}</h3>
           </div>
           <div class="conv-guard-body">
             <p>{{ t('dialog.convRunningBody') }}</p>
           </div>
           <div class="conv-guard-footer">
             <button class="conv-guard-btn secondary" @click="showConversionGuard = false">
               <i class="ri-loader-4-line"></i>
               {{ t('dialog.convRunningCancel') }}
             </button>
             <button class="conv-guard-btn primary" @click="confirmCloseDuringConversion">
               <i class="ri-close-line"></i>
               {{ t('dialog.convRunningConfirm') }}
             </button>
           </div>
         </div>
       </div>
     </Transition>
   </div>
 </template>
