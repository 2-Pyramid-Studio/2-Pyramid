<template>
  <div class="home" :data-boot="bootPhase">
    <!--
      ══ 背景 ══
      全应用共用的一块地面（StageBackdrop）。固定不动，不参与交互。
      抽出来是为了让设置页、转换页踩在同一块底上 —— 切页面时背景不动，只有内容在换。
      revealed 由加载页过渡的 bootPhase 驱动：阶段 1 起随飞行一起淡入。
    -->
    <StageBackdrop :revealed="bootPhase >= 1" />

    <!--
      左上：品牌三行 —— 标识 + 名称 / 标语 / 版本与引擎状态。
      原先「版本 · 引擎就绪」是独立绝对定位的，和品牌块没有关系；
      并进来之后左上就是一个完整的身份块，位置也不用两处各调一次。
      hm-block：本组件自己的 bootPhase 编排入场，
      必须在 App.vue 的全局 stagger 里排除掉，否则会被那条 (0,6,0) 的规则盖掉。
      .brand-mark 是加载页 logo 的落点：App.vue 量它的坐标做 FLIP，
      所以它在 bootPhase 0/1 时必须保持占位（用 visibility，不能用 display:none）。
    -->
    <header class="brand hm-block">
      <div class="brand-top">
        <img class="brand-mark" :src="logo" alt="" aria-hidden="true" />
        <span class="brand-name"><SplitText :text="'2-Pyramid'" :stagger="30" :delay="120" :active="bootPhase >= 2" /></span>
      </div>
      <span class="brand-tag">{{ t('oobe.asideTagline') }}</span>
      <span class="brand-meta">
        v{{ appVersion }}<template v-if="appIsBeta"> Beta</template>
        <i aria-hidden="true"></i>
        {{ t('home.offlineReady') }}
      </span>
    </header>

    <!--
      右上角：主题切换 + 使用者与时钟 + 一组纯装饰。
      窗口控制按钮占据 y 10–54，所以这一列从 y 64 起排 —— 不与之重叠。
      时钟走的是本地时间，每秒一次；组件卸载时清掉定时器。
    -->
    <div class="who hm-block">
      <!--
        主题切换。放在状态行最左 —— 它是个控件，但这一行本来就是右上角的
        「chrome」，比塞进右下角的导航组里更合适（那里是翻页，不是设置）。
        图标两个都在 DOM 里，靠 class 交叉淡入淡出：换图标比换 SVG 更省事，
        也让旋转过渡有个连续的载体。
      -->
      <button
        class="theme-toggle"
        :class="{ dark: isDark }"
        :aria-label="isDark ? t('home.themeToLight') : t('home.themeToDark')"
        :title="isDark ? t('home.themeToLight') : t('home.themeToDark')"
        @click="toggleTheme"
      >
        <i class="ri-sun-line tt-sun" aria-hidden="true"></i>
        <i class="ri-moon-line tt-moon" aria-hidden="true"></i>
      </button>
      <span class="who-name">{{ userName || '—' }}</span>
      <i aria-hidden="true"></i>
      <span class="who-time">{{ clock }}</span>
    </div>

    <!-- 纯装饰：阶梯标记 + 十字准星 + 刻度尺。没有文字，也不可交互 -->
    <div class="deco hm-block" aria-hidden="true">
      <span class="deco-steps"><i></i><i></i><i></i><i></i><i></i></span>
      <span class="deco-cross"></span>
      <span class="deco-scale"><i v-for="n in 20" :key="n"></i></span>
    </div>

    <!-- 工作台：三个工作区同时可见、直接进入。转换是默认推荐，不是唯一入口。 -->
    <h1 class="visually-hidden">{{ t('home.workbenchTitle') }}</h1>
    <nav class="workbench hm-block" :aria-label="t('home.workbenchTitle')">
      <button class="workspace primary" type="button" @click="startConvert">
        <span class="ws-index">01</span>
        <span class="ws-title">{{ t('home.navConvert') }}</span>
        <span class="ws-desc">{{ t('home.convertLead') }}</span>
        <span class="ws-action">
          {{ t('home.startConvert') }}
          <i class="ri-arrow-right-line" aria-hidden="true"></i>
        </span>
      </button>

      <button class="workspace" type="button" @click="emit('switch-page', 'overlay')">
        <span class="ws-index">02</span>
        <span class="ws-title">{{ t('home.navOverlay') }}</span>
        <span class="ws-desc">{{ t('home.overlayLead') }}</span>
        <span class="ws-action">
          {{ t('home.openOverlay') }}
          <i class="ri-arrow-right-line" aria-hidden="true"></i>
        </span>
      </button>

      <button class="workspace" type="button" @click="emit('switch-page', 'settings')">
        <span class="ws-index">03</span>
        <span class="ws-title">{{ t('home.navSettings') }}</span>
        <span class="ws-desc">{{ t('home.settingsLead') }}</span>
        <span class="ws-action">
          {{ t('home.openSettings') }}
          <i class="ri-arrow-right-line" aria-hidden="true"></i>
        </span>
      </button>
    </nav>

    <!-- 拖入文件时显示。只做提示，不拦截指针事件，避免 drop 事件落空。 -->
    <Transition name="drop">
      <div v-if="isDragging" class="drop-overlay" aria-live="polite">
        <div class="drop-panel">
          <i class="ri-download-2-line" aria-hidden="true"></i>
          <strong>{{ props.editorMode ? t('home.dropToEdit') : t('home.dropToConvert') }}</strong>
          <span>{{ props.editorMode ? t('home.dropToEditHint') : t('home.dropToConvertHint') }}</span>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { getCurrentWindow } from '@tauri-apps/api/window';
import logo from '../assets/logo-512.png';
import { useAppInfo } from '../composables/useAppInfo';
import { useTheme } from '../composables/useTheme';
import SplitText from './SplitText.vue';
import StageBackdrop from './shell/StageBackdrop.vue';

const { t } = useI18n();
const { isDark, toggleTheme } = useTheme();
const props = withDefaults(
  defineProps<{
    userName?: string;
    editorMode?: boolean;
    /** 0 隐藏 / 1 背景显现、标识在飞 / 2 落地并逐项入场。默认直接就是就绪态 */
    bootPhase?: number;
  }>(),
  { bootPhase: 2, editorMode: false },
);
const bootPhase = computed(() => props.bootPhase);
const emit = defineEmits(['switch-page']);

const { version: appVersion, isBeta: appIsBeta } = useAppInfo();

/**
 * 本地时钟。
 * 每秒对一次系统时间 —— 用 setInterval(1000) 累加会在标签页挂起后走偏。
 * 这里每次直接读 Date，间隔只决定刷新频率，不参与计时。
 */
const clock = ref('');
let clockTimer: number | undefined;
const tickClock = () => {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, '0');
  clock.value = `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
};
const isDragging = ref(false);
let dragUnlisten: (() => void) | null = null;

/** 开始转换：进入转换页，由用户选择文件或拖入。 */
const startConvert = () => emit('switch-page', 'conversion');

/**
 * 主页拖入交接。
 *
 * 与转换页共用同一套 localStorage 约定：`conversion.pendingPaths` 给转换页，
 * `foray.pendingPath` 给编辑模式。转换页已经有对应的消费逻辑，这里只负责
 * 在首页接住 drop，然后切页；不复制文件解析或队列逻辑。
 */
const routeDrop = (paths: string[]) => {
  const accepted = paths.filter((path) => {
    const name = path.split(/[\\/]/).pop() || path;
    const ext = name.includes('.') ? (name.toLowerCase().split('.').pop() || '') : '';
    // 无扩展名按目录处理（与转换页现有 pendingPaths 逻辑一致）。
    return ext === '' || ext === 'zip' || ext === 'mcpack';
  });
  if (accepted.length === 0) return;

  if (props.editorMode) {
    localStorage.setItem('foray.pendingPath', accepted[0]);
    emit('switch-page', 'foray');
    return;
  }

  localStorage.setItem('conversion.pendingPaths', JSON.stringify({ at: Date.now(), paths: accepted }));
  emit('switch-page', 'conversion');
};

const onKey = (e: KeyboardEvent) => {
  const el = document.activeElement;
  const onControl = el instanceof HTMLElement
    && ['BUTTON', 'INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName);
  if (e.key === 'Enter' && !onControl) { e.preventDefault(); startConvert(); }
};

onMounted(async () => {
  window.addEventListener('keydown', onKey);
  tickClock();
  clockTimer = window.setInterval(tickClock, 1000);

  // 整个窗口都是落点。Tauri 窗口级拖拽事件只在桌面端存在；浏览器预览时静默跳过。
  try {
    const win = getCurrentWindow();
    dragUnlisten = await win.onDragDropEvent((event) => {
      if (event.payload.type === 'over') {
        isDragging.value = true;
      } else if (event.payload.type === 'leave') {
        isDragging.value = false;
      } else if (event.payload.type === 'drop') {
        isDragging.value = false;
        routeDrop(event.payload.paths || []);
      }
    });
  } catch (e) {
    console.warn('Drag-drop not available on home:', e);
  }
});
onUnmounted(() => {
  window.removeEventListener('keydown', onKey);
  // 不清会留下一个每秒跑一次、却指向已卸载组件闭包的定时器
  if (clockTimer !== undefined) window.clearInterval(clockTimer);
  if (dragUnlisten) {
    dragUnlisten();
    dragUnlisten = null;
  }
});
</script>

<style scoped>
/*
 * ══ 首页 ═══════════════════════════════════════════════════════════════
 *
 * 三个工作区同时可见、同级，转换是默认推荐。
 *
 *  ① 右上角永远留空 —— 窗口控制按钮在那儿
 *  ② 底部三个工作区同宽同权，不隐藏、不缩成角落小字
 *  ③ 转换用实心主按钮 + 全窗口拖入强调，但覆盖制作 / 偏好设置也有明确入口
 *  ④ 中央留白有功能 —— 整个窗口都是拖拽落点
 *
 * 背景不含任何可辨认的物件：只有光、纸纹和品牌三角的形。没有实体，就没有抢焦点的东西。
 */

.home {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  color: var(--ink);
  background: var(--bg);
  font-family: "Microsoft YaHei UI", "Microsoft YaHei", "PingFang SC", "Hiragino Sans GB", "Noto Sans CJK SC", "Source Han Sans SC", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}

/* ══════════ 加载页 → 首页的入场编排 ══════════
 *
 * bootPhase:
 *   0  全部不可见。**但 .brand-mark 必须保持占位** —— App.vue 要量它的坐标
 *      让加载页的 logo 飞过来，所以这里用 visibility 而不是 display:none / opacity。
 *   1  背景先行显现，标识在飞（此刻首页的 logo 仍然藏着，避免两个影子重叠）。
 *   2  落地。各组件的入场延迟见下方 --rd。
 *
 * 顺序是刻意的：先背景（空间先立起来），再标识（飞行落点），
 * 然后四角依次入场，最后才是底部工作台。
 */
.home[data-boot="0"] .brand,
.home[data-boot="0"] .who,
.home[data-boot="0"] .deco,
.home[data-boot="0"] .workbench { opacity: 0; }

.home[data-boot="1"] .brand,
.home[data-boot="1"] .who,
.home[data-boot="1"] .deco,
.home[data-boot="1"] .workbench { opacity: 0; }

/* 标识在飞 —— 首页这一份先藏着，落地那一帧才亮出来 */
.home[data-boot="0"] .brand-mark,
.home[data-boot="1"] .brand-mark { visibility: hidden; }

/* 落地帧：标识直接出现在飞行终点，不播动画（飞行的本体在加载页那一层） */
.home[data-boot="2"] .brand-mark { visibility: visible; animation: none; }

/* 背景的淡入由 StageBackdrop 的 revealed 属性接管，这里不再重复控制 */

/* 各块依次入场。--rd 是各自的延迟，错开一拍 */
.home[data-boot="2"] .brand,
.home[data-boot="2"] .who,
.home[data-boot="2"] .deco,
.home[data-boot="2"] .workbench {
  /* backwards 而不是 both：both 会永久保留 translate: 0 0，元素成为包含块，
     内部任何 position: fixed 都会相对它定位而不是视口。 */
  animation: boot-block 700ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)) backwards;
  animation-delay: var(--rd, 0ms);
}
.home .brand { --rd: 0ms; }
.home .who { --rd: 140ms; }
.home .deco { --rd: 70ms; }
.home .workbench { --rd: 210ms; }

@keyframes boot-block {
  from { opacity: 0; translate: 0 12px; }
  to   { opacity: 1; translate: 0 0; }
}

/* ══════════ 左上：品牌 ══════════ */
/*
 * 品牌标识承担识别；底部三个工作区用同一套字阶与分隔线，
 * 靠结构而不是字号大小来区分主次。
 *
 * 新版品牌 mark（`brand/2-pyramid-mark.svg`，Precision Geometry）的墨迹在 512
 * （45%×50%）的留白小得多：44px 盒子就能给出约 31.5px 可见墨迹，画面占比与
 * 原 64px 旧素材（约 29×32px）基本一致，只是线宽按新设计更粗。负 margin 仍然
 * 只负责吃掉画布留白，不改变视觉落点。
 */
.brand {
  position: absolute;
  z-index: 3;
  left: 40px;
  top: 22px;
  /* 竖直堆叠：第一行是 logo + 名字，下面两行回到块的左缘。
     之前是整个块横向 flex，于是标语和版本都跟着名字往右缩进了 62px。 */
  display: flex;
  flex-direction: column;
  align-items: flex-start;
}

/* logo 与名字同处一行 */
.brand-top { display: flex; align-items: center; gap: 16px; }

.brand-mark { width: 44px; height: 44px; margin: -1.5px 0 -6.5px -5.5px; object-fit: contain; }
.brand-name { font-size: 30px; font-weight: 700; letter-spacing: -0.025em; line-height: 1.1; }
/*
 * 标语与版本：直接作为 .brand 的子元素，左缘 = 块的左缘（40px）。
 * logo 墨迹左缘 = 盒子 left(-5.5) + 512 画布左留白 13.7% × 44 ≈ 40.5px，
 * 所以这三行在视觉上落在同一条左侧线上 —— 这就是「对齐边框」。
 */
.brand-tag {
  margin-top: 6px;
  font-size: 11.5px;
  font-weight: 400;
  letter-spacing: 0.04em;
  color: var(--ink-3);
}
.brand-meta {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  margin-top: 5px;
  font-size: 10.5px;
  font-weight: 400;
  letter-spacing: 0.12em;
  color: var(--ink-3);
}
/*
 * 墨迹（512 画布）L13.7% T13.7% R14.8% B14.8%，44px 盒内可见约 31.5×31.5px。
 * 上边距取 −1.5 而不是按留白算出的 −6：
 * 「2-Pyramid」里的 y 有下伸部，它的**墨迹**中心比盒子中心低；拿盒子对盒子
 * 会让 logo 看着偏高。现在墨迹顶边落在行顶 +4.5px（与原 64px 旧素材一致），
 * 行高 44 − 1.5 − 6.5 = 36px 也与旧版相同，下面两行不会跳位。
 */
.brand-meta i { width: 3px; height: 3px; border-radius: 50%; background: var(--ink-4); }

/* ══════════ 右上角：使用者与时钟 ══════════ */
/*
 * 窗口控制按钮占据 y 10–54，所以从 64 起排 —— 与按钮区不重叠。
 * 与下方的装饰组同处一列（right: 40），竖直叠放。
 */
.who {
  position: absolute;
  z-index: 3;
  right: 40px;
  top: 64px;
  display: inline-flex;
  align-items: center;
  gap: 9px;
  font-size: 11px;
  font-weight: 400;
  letter-spacing: 0.1em;
  color: var(--ink-3);
}

/*
 * 主题切换。两个图标都在 DOM 里，靠 transform + opacity 交叉：
 * 换图标靠 class 切，但过渡有个连续的载体 —— 太阳转出去、月亮转进来，
 * 是同一个旋转的两个相位，而不是两张图硬切。
 */
.theme-toggle {
  position: relative;
  width: 26px;
  height: 26px;
  flex-shrink: 0;
  margin-right: 2px;
  padding: 0;
  border: none;
  background: transparent;
  border-radius: 6px;
  cursor: pointer;
  color: var(--ink-3);
  transition: background 0.18s ease, color 0.18s ease;
}
.theme-toggle:hover { background: rgba(var(--warm-rgb), 0.09); color: var(--ink); }

.theme-toggle i {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  /* 17px 是这对图标的下限：15px 时太阳读作一团星芒、月牙读作一个撇，
     在「状态行里的小图标」这个尺寸上认不出是什么。 */
  font-size: 17px;
  transition:
    transform 420ms var(--ease-spring, cubic-bezier(0.34, 1.56, 0.64, 1)),
    opacity 220ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
}
/* 浅色：太阳在位，月亮转到下方待命 */
.tt-sun  { transform: rotate(0deg)   scale(1);    opacity: 1; }
.tt-moon { transform: rotate(-90deg) scale(0.4);  opacity: 0; }
/* 深色：对调。弹簧曲线让这一步有一点回弹，不是线性平移 */
.theme-toggle.dark .tt-sun  { transform: rotate(90deg)  scale(0.4); opacity: 0; }
.theme-toggle.dark .tt-moon { transform: rotate(0deg)   scale(1);   opacity: 1; }

@media (prefers-reduced-motion: reduce) {
  .theme-toggle i { transition: opacity 0.12s ease; }
  .tt-sun, .tt-moon,
  .theme-toggle.dark .tt-sun,
  .theme-toggle.dark .tt-moon { transform: none; }
}
/*
 * 分隔圆点。**必须是 `>`** —— 写成 `.who i` 会连主题按钮里的两个图标一起匹配，
 * 把 17px 的字形压成 3×3 的圆点。两者特异度相同（0,1,1），`.who i` 在后面，
 * 所以它会赢，图标就成了一团认不出的墨点。
 */
.who > i { width: 3px; height: 3px; border-radius: 50%; background: var(--ink-4); }
/* 时钟用等宽数字，秒位跳动时整行不会左右晃 */
.who-time { font-variant-numeric: tabular-nums; color: var(--ink); }

/* ══════════ 右上角的修饰元素 ══════════ */
/* 装饰组下移，给上面的使用者/时钟让位 */
.deco {
  position: absolute;
  z-index: 2;
  right: 40px;
  top: 100px;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 14px;
  pointer-events: none;
}

/* 十字准星 */
.deco-cross { position: relative; width: 17px; height: 17px; color: rgba(var(--ink-rgb), 0.28); }
.deco-cross::before,
.deco-cross::after { content: ""; position: absolute; background: currentColor; }
.deco-cross::before { left: 50%; top: 0; width: 1px; height: 100%; transform: translateX(-50%); }
.deco-cross::after { top: 50%; left: 0; height: 1px; width: 100%; transform: translateY(-50%); }

/* 阶梯标记：五级递增的细条，是品牌阶梯锥的缩小记号 */
.deco-steps { display: flex; align-items: flex-end; gap: 3px; height: 16px; }
.deco-steps i { width: 4px; background: rgba(var(--ink-rgb), 0.28); }
.deco-steps i:nth-child(1) { height: 4px; }
.deco-steps i:nth-child(2) { height: 7px; }
.deco-steps i:nth-child(3) { height: 10px; }
.deco-steps i:nth-child(4) { height: 13px; }
.deco-steps i:nth-child(5) { height: 16px; background: rgba(var(--ink-rgb), 0.28); }

/* 刻度尺：每 4 格一根长刻度 */
.deco-scale { display: flex; align-items: flex-end; gap: 4px; height: 15px; }
.deco-scale i { width: 1px; height: 6px; background: rgba(var(--ink-rgb), 0.28); }
.deco-scale i:nth-child(4n + 1) { height: 14px; background: rgba(var(--ink-rgb), 0.45); }

.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

/* ══════════ 底部：三个同级工作区 ══════════ */
.workbench {
  position: absolute;
  z-index: 3;
  left: 40px;
  right: 40px;
  bottom: 36px;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  border-top: 1px solid rgba(var(--ink-rgb), 0.14);
}

.workspace {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  min-width: 0;
  padding: 18px 32px 0 0;
  border: none;
  background: transparent;
  color: var(--ink);
  font-family: inherit;
  text-align: left;
  cursor: pointer;
  transition: background 0.18s ease;
}
.workspace + .workspace {
  padding-left: 32px;
  border-left: 1px solid rgba(var(--ink-rgb), 0.1);
}
.workspace:last-child { padding-right: 0; }
.workspace:hover { background: rgba(var(--warm-rgb), 0.045); }
.workspace:focus-visible {
  outline: 2px solid var(--ink);
  outline-offset: 4px;
}

.ws-index {
  font-size: 10.5px;
  font-weight: 400;
  letter-spacing: 0.16em;
  line-height: 1;
  color: var(--ink-3);
  font-variant-numeric: tabular-nums;
}

.ws-title {
  margin-top: 10px;
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.03em;
  line-height: 1.1;
}

.ws-desc {
  margin-top: 10px;
  max-width: 300px;
  min-height: 2.9em;
  font-size: 12px;
  line-height: 1.45;
  color: var(--ink-2);
}

.ws-action {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  margin-top: 18px;
  padding: 10px 15px;
  border: 1px solid rgba(var(--ink-rgb), 0.28);
  border-radius: 8px;
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.05em;
  transition:
    background 0.18s ease,
    color 0.18s ease,
    border-color 0.18s ease;
}
.ws-action i { font-size: 15px; transition: transform 0.18s ease; }
.workspace:hover .ws-action {
  background: var(--ink);
  border-color: var(--ink);
  color: var(--surface);
}
.workspace:hover .ws-action i { transform: translateX(3px); }

/* 转换是默认推荐：实心主按钮，但和另两个工作区保持同一层级与同样的可见性 */
.workspace.primary .ws-action {
  background: var(--ink);
  border-color: var(--ink);
  color: var(--surface);
}
.workspace.primary:hover .ws-action { background: var(--ink-2); border-color: var(--ink-2); }

/* ══════════ 拖拽提示 ══════════ */
.drop-overlay {
  position: absolute;
  inset: 0;
  z-index: 8;
  display: grid;
  place-items: center;
  padding: 24px;
  background: rgba(var(--warm-rgb), 0.16);
  backdrop-filter: blur(5px);
  -webkit-backdrop-filter: blur(5px);
  pointer-events: none;
}

.drop-panel {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  min-width: 280px;
  padding: 28px 36px;
  border: 1px solid rgba(var(--warm-rgb), 0.28);
  border-radius: 12px;
  background: var(--surface);
  box-shadow: 0 18px 50px rgba(var(--ink-rgb), 0.14);
  text-align: center;
}
.drop-panel i { font-size: 28px; line-height: 1; color: var(--ink); }
.drop-panel strong { font-size: 18px; font-weight: 600; letter-spacing: 0.01em; color: var(--ink); }
.drop-panel span { font-size: 12px; line-height: 1.6; color: var(--ink-3); }

.drop-enter-active,
.drop-leave-active { transition: opacity 0.16s ease; }
.drop-enter-from,
.drop-leave-to { opacity: 0; }

/* ── 尊重「减少动效」 ── */
@media (prefers-reduced-motion: reduce) {
  .workspace, .ws-action, .ws-action i { transition: none; }
  .drop-enter-active, .drop-leave-active { transition: none; }
}

/* ── 窄窗口 ── */
@media (max-width: 900px) {
  .brand { left: 20px; }
  /* .who 靠右，窄窗口下改右边距 */
  .who, .deco { right: 20px; }
  .workbench { left: 20px; right: 20px; bottom: 28px; }
  .workspace { padding: 14px 18px 0 0; }
  .workspace + .workspace { padding-left: 18px; }
  .ws-title { font-size: 26px; }
  .ws-desc { min-height: 0; font-size: 11px; }
  .ws-action { margin-top: 12px; padding: 8px 11px; font-size: 11px; }
}
</style>
