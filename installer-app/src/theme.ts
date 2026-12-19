/**
 * 安装器的深色模式：跟随系统，没有设置界面（主程序有「浅色/深色/跟随系统」
 * 三档设置，安装器只有一屏安装向导，多一个开关只会多一个要维护的状态）。
 *
 * ── 先回答「Tauri 侧能不能拿到系统主题」──────────────────────────────
 *
 * 能。三条都在本机核对过（tauri 2.11.5 的源码 + @tauri-apps/api 的类型文档）：
 *   1. 窗口由 tauri.conf.json 的 app.windows[0] 创建（main.rs 的 main() 里只有
 *      tauri::Builder::default().run(generate_context!())，没有 WebviewWindowBuilder），
 *      而那个窗口配置里**没有 theme 字段** —— 按 @tauri-apps/api 的 WindowOptions
 *      文档，初始窗口主题「Defaults to the system theme」，也就是没被钉死。
 */
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";

/** 系统是否偏好深色。老 WebView 没有 matchMedia 时按浅色。 */
function systemDark(): boolean {
  return typeof window.matchMedia === "function"
    && window.matchMedia("(prefers-color-scheme: dark)").matches;
}

/** Tauri 窗口主题的答复：true 深色 / false 浅色 / null 还没拿到。 */
let windowDark: boolean | null = null;

/** 并集判据，见文件头。 */
function resolveDark(): boolean {
  return systemDark() || windowDark === true;
}

/** 把主题写到 <html data-theme>。没有这个属性就是浅色（与主程序同一约定）。 */
function applyTheme(dark: boolean) {
  const root = document.documentElement;
  if (dark) root.setAttribute("data-theme", "dark");
  else root.removeAttribute("data-theme");
  // 原生控件（滚动条、复选框）也跟着走，否则深色下 .content 与 .eula-box
  // 两个可滚动区域会拖出一条白滚动条。tokens.css 里也有一份（样式表侧兜底），
  // 内联样式优先级更高，两者同时存在不冲突。
  root.style.colorScheme = dark ? "dark" : "light";
}

/**
 * 初始化主题，并订阅「系统切换时跟着变」。返回值用于取消订阅。
 *
 * 必须在 index.html 的内联脚本之后调用：那个脚本已经在首帧前用 matchMedia
 * 定过一次色，这里只补 IPC 侧那一路判据，以及系统切换时的实时跟随。
 */
export async function initTheme(): Promise<() => void> {
  // 内联脚本万一没跑（HTML 被外部工具改写、脚本被拦），在这里补齐，
  // 免得停在「无属性 = 浅色」上。
  if (!document.documentElement.hasAttribute("data-theme")) applyTheme(resolveDark());

  const media = typeof window.matchMedia === "function"
    ? window.matchMedia("(prefers-color-scheme: dark)")
    : null;
  const onMediaChange = () => applyTheme(resolveDark());
  media?.addEventListener("change", onMediaChange);

  let unlistenWindowTheme: UnlistenFn | null = null;
  try {
    const win = getCurrentWindow();
    const theme = await win.theme();
    if (theme === "dark" || theme === "light") {
      windowDark = theme === "dark";
      applyTheme(resolveDark());
    }
    // 系统主题变化时 tao 会发 tauri://theme-changed。它和 matchMedia 的
    // change 事件在正常机器上是同一件事的两次通知，重复调用 applyTheme 无害
    // （写的是同一个值），但少任何一路都不会漏 —— 不赌某一侧一定可靠。
    unlistenWindowTheme = await win.onThemeChanged(({ payload }) => {
      windowDark = payload === "dark";
      applyTheme(resolveDark());
    });
  } catch (e) {
    // 直接用浏览器打开 vite dev（没有 __TAURI_INTERNALS__）时 getCurrentWindow()
    // 就会抛；权限被收时 theme() 会抛。都不该打断安装向导的启动。
    console.warn("[installer] window theme unavailable, fallback to prefers-color-scheme:", e);
  }

  return () => {
    media?.removeEventListener("change", onMediaChange);
    if (unlistenWindowTheme) unlistenWindowTheme();
  };
}
