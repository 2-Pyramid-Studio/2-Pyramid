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
      左上：品牌三行 —— 标识 + 名称 / 标语 / 版本号。
      原先版本信息是独立绝对定位的，和品牌块没有关系；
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
      </span>
    </header>

    <!--
      右上角：主题切换 + 使用者与时钟。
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

    <!--
      ══ 三个功能 ══
      左：标题块（短横线 + 大标题 + 一句提示），垂直居中。
      右：三张卡竖排成列，撑满舞台高度；悬停哪张，哪张长高、另外两张让位。
      卡片本身就是入口：点哪张进哪张，不再「先选中、再点进入」。
    -->
    <main class="modules hm-block" :aria-label="t('home.indexLabel')" ref="modulesEl">
      <header class="modules-head">
        <span class="modules-rule" aria-hidden="true"></span>
        <h2 class="modules-title">{{ t('home.pickTitle') }}</h2>
        <!-- 滚动介绍：一条一条往上滚，文案在 locales 的 home.intro1~3 -->
        <p class="modules-intro">
          <Transition name="intro-roll" mode="out-in">
            <span :key="introIndex" class="modules-intro-line">{{ introLines[introIndex] }}</span>
          </Transition>
        </p>
        <p class="modules-hint">{{ t('home.pickHint') }}</p>
      </header>

      <div class="mod-grid">
        <button
          v-for="(m, i) in modules"
          :key="m.page"
          type="button"
          class="mod-card"
          :style="{ '--i': i }"
          @click="enter(m.page)"
        >
          <span class="mod-no" aria-hidden="true">{{ pad(i + 1) }}</span>
          <span class="mod-icon"><i :class="m.icon" aria-hidden="true"></i></span>
          <span class="mod-body">
            <span class="mod-title">{{ t(m.label) }}</span>
            <span class="mod-desc">{{ t(m.desc) }}</span>
          </span>
          <span class="mod-go" aria-hidden="true"><i class="ri-arrow-right-line"></i></span>
        </button>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import logo from '../assets/logo-512.png';
import { useAppInfo } from '../composables/useAppInfo';
import { useTheme } from '../composables/useTheme';
import SplitText from './SplitText.vue';
import StageBackdrop from './shell/StageBackdrop.glass.vue';

const { t } = useI18n();
const { isDark, toggleTheme } = useTheme();
const props = withDefaults(
  defineProps<{
    userName?: string;
    /** 0 隐藏 / 1 背景显现、标识在飞 / 2 落地并逐项入场。默认直接就是就绪态 */
    bootPhase?: number;
  }>(),
  { bootPhase: 2 },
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
const pad = (n: number) => String(n).padStart(2, '0');

const modules = [
  { page: 'conversion', label: 'home.navConvert',  desc: 'conversion.subtitle', icon: 'ri-arrow-left-right-line' },
  { page: 'overlay',    label: 'home.navOverlay',   desc: 'overlay.subtitle',    icon: 'ri-stack-line' },
  { page: 'settings',   label: 'home.navSettings',  desc: 'settings.subtitle',   icon: 'ri-settings-3-line' },
] as const;

const modulesEl = ref<HTMLElement | null>(null);

/**
 * 左侧的滚动介绍：一条一条往上滚，每条停 3.6 秒。
 * 文案在 locales 的 home.intro1~3 —— 换文案不用动组件。
 */
const introLines = computed(() => [t('home.intro1'), t('home.intro2'), t('home.intro3')]);
const introIndex = ref(0);
let introTimer: number | undefined;

/** 卡片就是入口：点哪张进哪张 */
const enter = (page: string) => emit('switch-page', page);

/**
 * 左右方向键在三张卡之间挪焦点。
 * 回车不用自己处理 —— 焦点在按钮上时浏览器本来就会触发点击。
 */
const onKey = (e: KeyboardEvent) => {
  if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
  const cards = Array.from(modulesEl.value?.querySelectorAll<HTMLElement>('.mod-card') ?? []);
  if (!cards.length) return;
  const at = cards.indexOf(document.activeElement as HTMLElement);
  const next = e.key === 'ArrowLeft' ? at - 1 : at + 1;
  cards[(next + cards.length) % cards.length]?.focus();
};

onMounted(() => {
  window.addEventListener('keydown', onKey);
  tickClock();
  clockTimer = window.setInterval(tickClock, 1000);

  // 「减少动效」下不轮播，停在第一条
  const reduceMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  if (!reduceMotion && introLines.value.length > 1) {
    introTimer = window.setInterval(() => {
      introIndex.value = (introIndex.value + 1) % introLines.value.length;
    }, 3600);
  }
});
onUnmounted(() => {
  window.removeEventListener('keydown', onKey);
  // 不清会留下一个每秒跑一次、却指向已卸载组件闭包的定时器
  if (clockTimer !== undefined) window.clearInterval(clockTimer);
  if (introTimer !== undefined) window.clearInterval(introTimer);
});
</script>

<style scoped>
/*
 * ══ 首页 ═══════════════════════════════════════════════════════════════
 *
 * 旧版式的四条约束（都是之前踩过的）：
 *  ① 右上角永远留空 —— 窗口控制按钮在那儿
 *  ② 不用任何居中元素 —— 居中的潜台词就是「看这里」
 *  ③ 不制造重点 —— 默认安静，只有用户选中的那一项才亮起来
 *  ④ 信息分散在四角，不让任何一角承载过多
 *
 * ① 仍然成立。②③④ 都不再成立：这一版首页的正文就是「选一个功能」，
 * 三个功能必须一眼看全、一样重 —— 中间那 80% 的空地就是留给它们的。
 * 之前把它们压成底部浮板里的三行小字，等于把首页做成了一个只有导航的空房间。
 *
 * 背景不含任何可辨认的物件：只有三团跟随强调色的柔光。
 */

.home {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  color: var(--ink);
  background: var(--bg);
  font-family: var(--font-ui);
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
 * 然后四角依次入场，最后才是每块内部的文字逐字显性。
 */
.home[data-boot="0"] .brand,
.home[data-boot="0"] .who,
.home[data-boot="0"] .modules { opacity: 0; }

.home[data-boot="1"] .brand,
.home[data-boot="1"] .who,
.home[data-boot="1"] .modules { opacity: 0; }

/* 标识在飞 —— 首页这一份先藏着，落地那一帧才亮出来 */
.home[data-boot="0"] .brand-mark,
.home[data-boot="1"] .brand-mark { visibility: hidden; }

/* 落地帧：标识直接出现在飞行终点，不播动画（飞行的本体在加载页那一层） */
.home[data-boot="2"] .brand-mark { visibility: visible; animation: none; }

/* 背景的淡入由 StageBackdrop 的 revealed 属性接管，这里不再重复控制 */

/* 两个角依次入场。--rd 是各自的延迟，错开一拍 */
.home[data-boot="2"] .brand,
.home[data-boot="2"] .who {
  /* backwards 而不是 both：both 会永久保留 translate: 0 0，元素成为包含块，
     内部任何 position: fixed 都会相对它定位而不是视口。 */
  animation: boot-block 700ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)) backwards;
  animation-delay: var(--rd, 0ms);
}
.home .brand { --rd: 0ms; }
.home .who { --rd: 140ms; }

@keyframes boot-block {
  from { opacity: 0; translate: 0 12px; }
  to   { opacity: 1; translate: 0 0; }
}

/*
 * 三张卡自己错开落位：慢 + 弹性 stagger —— 步距 30ms、单张 500ms，
 * 三张合计约 560ms，正好接在两个角后面。
 */
.home[data-boot="2"] .mod-card {
  animation: boot-card 500ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)) backwards;
  animation-delay: calc(240ms + var(--i, 0) * 30ms);
}

@keyframes boot-card {
  from { opacity: 0; translate: 0 16px; }
  to   { opacity: 1; translate: 0 0; }
}

/* ══════════ 左上：品牌 ══════════ */
/*
 * 首页上唯一放大的一块。其余三个角都刻意压得很小 ——
 * 品牌标识承担识别，不需要靠其他元素一起大声说话。
 *
 * 新版品牌 mark（`brand/2-pyramid-mark.svg`，Precision Geometry）的墨迹在 512
 * （45%×50%）的留白小得多：44px 盒子就能给出约 31.5px 可见墨迹，画面占比与
 * 原 64px 旧素材（约 29×32px）基本一致，只是线宽按新设计更粗。负 margin 仍然
 * 只负责吃掉画布留白，不改变视觉落点。
 */
.brand {
  position: absolute;
  /* 4 而不是 3：正文层 .modules 也是 absolute + inset:0 + z-index:3，
     和它同层但写在后面，会整块盖住两个角 —— 主题切换按钮就点不到了。
     两个角必须压在正文层上面（正文层的 padding 已经给它们让出了位置）。 */
  z-index: 4;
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
.brand-name {
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 600;
  letter-spacing: -0.02em;
  line-height: 1.1;
}
/*
 * 标语与版本：直接作为 .brand 的子元素，左缘 = 块的左缘（40px）。
 * logo 墨迹左缘 = 盒子 left(-5.5) + 512 画布左留白 13.7% × 44 ≈ 40.5px，
 * 所以这三行在视觉上落在同一条左侧线上 —— 这就是「对齐边框」。
 *
 * 版本号是读数，走等宽；标语是文案，留给 UI 字体。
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
  font-family: var(--font-meta);
  font-size: 10.5px;
  font-weight: 400;
  letter-spacing: var(--track-label);
  color: var(--ink-3);
}
/*
 * 墨迹（512 画布）L13.7% T13.7% R14.8% B14.8%，44px 盒内可见约 31.5×31.5px。
 * 上边距取 −1.5 而不是按留白算出的 −6：
 * 「2-Pyramid」里的 y 有下伸部，它的**墨迹**中心比盒子中心低；拿盒子对盒子
 * 会让 logo 看着偏高。现在墨迹顶边落在行顶 +4.5px（与原 64px 旧素材一致），
 * 行高 44 − 1.5 − 6.5 = 36px 也与旧版相同，下面两行不会跳位。
 */

/* ══════════ 右上角：使用者与时钟 ══════════ */
/*
 * 窗口控制按钮占据 y 10–54，所以从 64 起排 —— 与按钮区不重叠。
 * 与下方的装饰组同处一列（right: 40），竖直叠放。
 */
.who {
  position: absolute;
  /* 同 .brand：压在正文层之上，否则主题切换按钮会被 .modules 盖住点不到 */
  z-index: 4;
  right: 40px;
  top: 64px;
  display: inline-flex;
  align-items: center;
  gap: 9px;
  font-family: var(--font-meta);
  font-size: 10.5px;
  font-weight: 400;
  letter-spacing: var(--track-label);
  color: var(--ink-3);
}

/*
 * 主题切换。两个图标都在 DOM 里，靠 transform + opacity 交叉：
 * 换图标靠 class 切，但过渡有个连续的载体 —— 太阳转出去、月亮转进来，
 * 是同一个旋转的两个相位，而不是两张图硬切。
 *
 * 新语言里它是一枚圆形玻璃键：无描边，悬停一层灰底，按下轻微缩放。
 */
.theme-toggle {
  position: relative;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  margin-right: 2px;
  padding: 0;
  border: none;
  background: transparent;
  border-radius: 999px;
  cursor: pointer;
  color: var(--ink-3);
  transition: background 0.16s ease, color 0.16s ease, scale 0.12s ease;
}
.theme-toggle:hover {
  background: rgba(var(--ink-rgb), 0.08);
  color: var(--ink);
}
.theme-toggle:active { scale: 0.94; }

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
    transform 420ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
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
 * 分隔符。**必须是 `>`** —— 写成 `.who i` 会连主题按钮里的两个图标一起匹配，
 * 把 17px 的字形压成一个点。两者特异度相同（0,1,1），`.who i` 在后面，
 * 所以它会赢，图标就成了一团认不出的墨点。
 * 新语言里分隔符是一根发丝短竖线，不是圆点。
 */
.who > i { width: 1px; height: 10px; border-radius: 1px; background: var(--line-3); }
/* 时钟用等宽数字，秒位跳动时整行不会左右晃 */
.who-time { font-variant-numeric: tabular-nums; color: var(--ink); }

/* ══════════ 正文：左标题 + 右三卡 ══════════ */
/*
 * 版式：左 5 / 右 7 两列，标题块在左列垂直居中，卡片列在右列撑满高度。
 * 标题块是这一页的「头」，卡片列是正文 —— 上一版把标题横在卡片上方，
 * 卡片就成了一排没有主次的白板。
 */
.modules {
  position: absolute;
  inset: 0;
  z-index: 3;
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  align-items: center;
  gap: var(--s-7);
  /* 上面让开品牌块与右上角状态行，下面留一口气 */
  padding: 128px var(--gutter) 72px;
  overflow-y: auto;
}

.modules-head {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--s-4);
  max-width: 420px;
}
.modules-rule {
  width: 32px;
  height: 3px;
  border-radius: 999px;
  background: var(--accent);
}
/* 大标题用 --t-display（首页大标题档），比卡片标题高一档 */
.modules-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: var(--t-display);
  font-weight: 600;
  line-height: 1.1;
  letter-spacing: -0.025em;
  color: var(--ink);
}
/*
 * 滚动介绍：一条一条往上滚。高度锁成一行，切换时不会把下面的提示顶下去。
 * 慢 + 弹性：单项 420ms、每条停 3.6s —— 它是这一页的呼吸，不是跑马灯。
 */
.modules-intro {
  margin: 0;
  height: 1.6em;
  overflow: hidden;
  font-size: var(--t-lead);
  line-height: 1.6;
  color: var(--ink-3);
}
.modules-intro-line { display: block; }
.intro-roll-enter-active,
.intro-roll-leave-active {
  transition:
    opacity 420ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
    transform 420ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
}
.intro-roll-enter-from { opacity: 0; transform: translateY(70%); }
.intro-roll-leave-to { opacity: 0; transform: translateY(-70%); }

/* 提示比介绍再小一档：介绍是内容，提示只是补一句 */
.modules-hint {
  margin: 0;
  font-size: var(--t-small);
  line-height: 1.6;
  color: var(--ink-4);
}

/*
 * 卡片列：竖排、撑满高度。悬停的那张长高，另外两张让位 ——
 * 这就是这一页的交互：三张卡一直在比谁被指着。
 */
.mod-grid {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
  /* 撑满但不无限撑：三张卡各 223px 高时内容只有 60px，卡内空得发慌。
     收到 540px 以内，卡片列与左边的标题块一起在舞台里居中。 */
  height: min(100%, 540px);
  min-height: 0;
}

/*
 * 卡片：序号 / 图标 / 标题说明 / 箭头，一行排开，垂直居中。
 * 序号在最左，是这张卡的入口标识；箭头在最右，是「点了会走」的暗示。
 */
.mod-card {
  position: relative;
  flex: 1 1 0;
  min-height: 132px;
  display: grid;
  grid-template-columns: auto auto minmax(0, 1fr) auto;
  align-items: center;
  gap: var(--s-5);
  padding: 24px 28px;
  text-align: left;
  font-family: inherit;
  color: var(--ink);
  background: var(--glass);
  -webkit-backdrop-filter: var(--blur);
  backdrop-filter: var(--blur);
  border: 1px solid var(--line);
  border-radius: var(--r-5);
  box-shadow: var(--shadow-2), inset 0 1px 0 var(--glass-edge);
  cursor: pointer;
  transition:
    flex-grow 520ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
    background 0.22s ease,
    border-color 0.22s ease,
    box-shadow 0.22s ease,
    scale 0.14s ease;
}
.mod-card:hover {
  flex-grow: 1.5;
  background: var(--glass-thick);
  border-color: color-mix(in srgb, var(--accent) 34%, transparent);
  box-shadow: var(--shadow-3), inset 0 1px 0 var(--glass-edge);
}
.mod-card:active { scale: 0.985; }
.mod-card:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}

/* 大号序号：默认极淡墨色，悬停转强调色 */
.mod-no {
  font-family: var(--font-display);
  font-size: 52px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: -0.04em;
  color: color-mix(in srgb, var(--ink) 10%, transparent);
  transition: color 0.22s ease;
}
.mod-card:hover .mod-no { color: color-mix(in srgb, var(--accent) 36%, transparent); }

/* 图标：圆形徽标，默认淡强调色底；悬停整块换成强调色 */
.mod-icon {
  width: 52px;
  height: 52px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 24px;
  transition: background 0.22s ease, color 0.22s ease;
}
.mod-card:hover .mod-icon {
  background: var(--accent);
  color: var(--accent-ink);
}

.mod-body { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
.mod-title {
  font-family: var(--font-display);
  font-size: 24px;
  font-weight: 600;
  letter-spacing: -0.02em;
  line-height: 1.2;
  color: var(--ink);
}
.mod-desc {
  font-size: var(--t-lead);
  line-height: 1.6;
  color: var(--ink-3);
}

/* 箭头：默认是一枚灰底圆键，悬停填成强调色并往右挪一点 */
.mod-go {
  width: 44px;
  height: 44px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: rgba(var(--ink-rgb), 0.06);
  color: var(--ink-3);
  font-size: 18px;
  transition: background 0.22s ease, color 0.22s ease, transform 0.22s ease;
}
.mod-card:hover .mod-go {
  background: var(--accent);
  color: var(--accent-ink);
  transform: translateX(4px);
}

/* ── 尊重「减少动效」 ── */
@media (prefers-reduced-motion: reduce) {
  .mod-card, .mod-icon, .mod-go, .mod-no { transition: none; }
  .home[data-boot="2"] .mod-card { animation: none; }
  .intro-roll-enter-active, .intro-roll-leave-active { transition: none; }
}

/* ── 窄窗口：标题在上、卡片在下，单列 ── */
@media (max-width: 900px) {
  .brand { left: 20px; }
  .who { right: 20px; }
  .modules {
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    /* 不加这条，grid 默认的 align-content: stretch 会把两行撑满舞台，
       标题和卡片之间凭空多出一大段空 */
    align-content: start;
    gap: var(--s-5);
    padding: 140px 20px 32px;
  }
  .mod-grid { height: auto; }
  /* 窄窗没有手风琴：高度本来就由内容决定 */
  .mod-card { flex: 0 0 auto; gap: var(--s-4); padding: 20px; }
  .mod-card:hover { flex-grow: 0; }
  .mod-no { font-size: 32px; }
  .mod-icon { width: 44px; height: 44px; font-size: 20px; }
  .mod-go { width: 36px; height: 36px; font-size: 16px; }
  .mod-title { font-size: 20px; }
}
</style>
