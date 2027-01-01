/**
 * 界面风格（整套视觉语言）：classic = 经典纸墨（默认）/ glass = 雾面玻璃。
 *
 * 真源是配置里的 `ui_design`；localStorage 只是首帧缓存，由 index.html 在
 * 样式生效前套到 `<html data-ui-design>` 上，避免启动时先闪一下另一套设计。
 * App 启动后再从配置拉一次，以配置为准并回写缓存。
 *
 * 注意：这里和 `ui_style`（控件表面：玻璃 / 磨砂）是两回事。`ui_style` 控制
 * 材质透光程度，两套界面风格里都可用；`ui_design` 决定整套布局、字体、
 * 圆角、投影与控件骨架。
 */
import { readonly, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export type UiDesign = 'classic' | 'glass';

const STORAGE_KEY = 'uiDesign';

let stored: string | null = null;
try {
  stored = typeof localStorage !== 'undefined' ? localStorage.getItem(STORAGE_KEY) : null;
} catch {
  // 隐私 / 受限环境下 localStorage 会抛异常：退回默认的经典纸墨
}
const design = ref<UiDesign>(stored === 'glass' ? 'glass' : 'classic');

/** 把当前风格写到 <html data-ui-design>。两套全局样式都挂在这个属性下。 */
export function applyDesign() {
  if (typeof document === 'undefined') return;
  document.documentElement.setAttribute('data-ui-design', design.value);
}

/** 供主题动效等非组件模块读取当前风格。 */
export function getUiDesign(): UiDesign {
  return design.value;
}

/** 首次加载时调用，保证模块状态与 DOM 属性一致（含纯浏览器预览）。 */
applyDesign();

export function setUiDesign(next: UiDesign) {
  if (design.value === next) return;
  design.value = next;
  try {
    localStorage.setItem(STORAGE_KEY, next);
  } catch {
    // 缓存写不进去也不影响本次切换；下次启动再以配置为准
  }
  applyDesign();
  // 真源是配置。写失败不回滚界面状态 —— 下次启动会以配置为准。
  void persist(next);
}

/**
 * 从配置里拉一次界面风格，以它为准。旧配置没有这个字段时按 classic 处理，
 * 并把当前选择补写进配置，保证它跟着备份 / 迁移走。
 */
export async function syncDesignFromConfig() {
  try {
    const cfg = await invoke<{ ui_design?: string; uiDesign?: string }>('get_config');
    const saved = cfg?.ui_design ?? cfg?.uiDesign;
    if (saved === 'classic' || saved === 'glass') {
      design.value = saved;
      localStorage.setItem(STORAGE_KEY, saved);
    } else {
      void persist(design.value);
    }
  } catch {
    // 读不到配置不影响渲染，localStorage 那份已经生效了
  }
  applyDesign();
}

function persist(value: UiDesign) {
  return invoke('update_config', { patch: { uiDesign: value } }).catch(() => {
    // 静默：配置写失败不该弹错。界面已经应用，下次启动回退到缓存值。
  });
}

export function useDesign() {
  return {
    design: readonly(design),
    setUiDesign,
    applyDesign,
  };
}
