<script setup lang="ts">
/**
 * OOBE 第 0 阶段 —— 斜切双设计选择。
 *
 * 整屏被一条从中间穿过的斜线切开：左边是经典纸墨，右边是雾面玻璃。
 * 没有「下一步」也没有确认按钮 —— 点哪一边，哪一边就选中并接管整个屏幕。
 *
 * 两套视觉在这一屏**同时出现**，所以这里不引用全局的 --ink / --surface
 * （它们只代表当前启用的一套），而是用两套局部令牌各自画好。选中时立即
 * setUiDesign，App 在幕布下把真正的 StartupPage 换成所选设计；接管动效结束后
 * 本组件卸载，露出已经就位的第 01 步。
 */
import { computed, onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useDesign, type UiDesign } from '../composables/useDesign'
import { useTheme } from '../composables/useTheme'

const emit = defineEmits<{ done: [] }>()
const { t, locale } = useI18n()
const { setUiDesign } = useDesign()
const { isDark } = useTheme()

const isEnglish = computed(() => locale.value.toLowerCase().startsWith('en'))
const classicName = computed(() => t('settings.uiDesign.classic'))
const glassName = computed(() => t('settings.uiDesign.glass'))
const classicAlt = computed(() => (isEnglish.value ? '经典纸墨' : 'Paper & Ink'))
const glassAlt = computed(() => (isEnglish.value ? '雾面玻璃' : 'Frosted Glass'))
const sealText = computed(() => (isEnglish.value ? 'INK' : '墨'))

const prefersReduced = () =>
  typeof window !== 'undefined' &&
  (document.body.classList.contains('motion-reduced') ||
    window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)

const hovered = ref<UiDesign | null>(null)
const selected = ref<UiDesign | null>(null)
const reduceMotion = ref(prefersReduced())
const spark = ref({ x: '50%', y: '50%' })
let finishTimer: ReturnType<typeof setTimeout> | null = null

function setHover(next: UiDesign | null) {
  if (selected.value) return
  hovered.value = next
}

function choose(side: UiDesign, e?: MouseEvent) {
  if (selected.value) return
  const reduced = prefersReduced()
  reduceMotion.value = reduced
  hovered.value = null
  selected.value = side

  // 键盘触发的 click 没有真实坐标：墨迹 / 光晕从所选一侧的中心绽开。
  const keyboard = !e || e.detail === 0 || (e.clientX === 0 && e.clientY === 0)
  spark.value = keyboard
    ? {
        x: `${Math.round(window.innerWidth * (side === 'classic' ? 0.25 : 0.75))}px`,
        y: `${Math.round(window.innerHeight * 0.5)}px`,
      }
    : { x: `${e!.clientX}px`, y: `${e!.clientY}px` }

  // 真源与缓存立即写入；真正的 OOBE 页面在接管动效下面完成切换。
  setUiDesign(side)

  finishTimer = setTimeout(() => {
    finishTimer = null
    emit('done')
  }, reduced ? 180 : 1280)
}

onBeforeUnmount(() => {
  if (finishTimer) clearTimeout(finishTimer)
})
</script>

<template>
  <div
    class="gate"
    :class="[
      {
        'gate--dark': isDark,
        'gate--en': isEnglish,
        'gate--reduce': reduceMotion,
        'gate--hover-classic': hovered === 'classic',
        'gate--hover-glass': hovered === 'glass',
        'gate--picked': selected !== null,
      },
    ]"
    :style="{ '--spark-x': spark.x, '--spark-y': spark.y }"
    role="group"
    :aria-label="t('oobe.designGate.groupLabel')"
  >
    <!-- ═══ 左：经典纸墨 ═══ -->
    <button
      type="button"
      class="slice slice--classic"
      :class="{ 'is-picked': selected === 'classic' }"
      :disabled="selected !== null"
      :aria-label="t('oobe.designGate.selectClassic')"
      @pointerenter="setHover('classic')"
      @pointerleave="setHover(null)"
      @focus="setHover('classic')"
      @blur="setHover(null)"
      @click="choose('classic', $event)"
    >
      <span class="paper-field" aria-hidden="true"></span>
      <span class="paper-index" aria-hidden="true">00</span>

      <span class="slice-inner classic-inner">
        <span class="classic-copy">
          <span class="slice-eyebrow slice-eyebrow--classic">
            <i class="eyebrow-rule"></i>
            <span>Paper &amp; Ink</span>
            <span class="eyebrow-sep">/</span>
            <span class="eyebrow-step">Classic</span>
          </span>
          <span class="classic-title">
            <span class="title-primary">{{ classicName }}</span>
            <span class="title-secondary">{{ classicAlt }}</span>
          </span>
          <span class="classic-desc">{{ t('oobe.designGate.classicDesc') }}</span>
          <span class="classic-cta">
            <span>{{ t('oobe.designGate.classicCta') }}</span>
            <svg class="cta-arrow" viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <path d="M5 12h14M13 6l6 6-6 6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </span>
        </span>

        <span class="classic-preview" aria-hidden="true">
          <span class="classic-card">
            <span class="classic-card-top">
              <span class="classic-brand">
                <svg viewBox="40 40 430 430" fill="none">
                  <g stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M140 430 L76 286 L430 76 Z" stroke-width="20" />
                    <path d="M140 430 L282 198" stroke-width="16" />
                  </g>
                </svg>
                <span class="classic-brand-name">2-Pyramid</span>
              </span>
              <span class="classic-step"><b>01</b><i>/ 05</i></span>
            </span>
            <span class="classic-card-title">{{ t('oobe.step1.title') }}</span>
            <span class="classic-card-desc">{{ t('oobe.step1.desc') }}</span>
            <span class="classic-options">
              <span class="classic-option is-active">
                <span class="classic-lang-mark">中</span>
                <span class="classic-option-label">{{ t('oobe.step1.zh') }}</span>
                <svg class="mini-check" viewBox="0 0 24 24" fill="none">
                  <path d="M5 12.5l4.2 4.2L19 7" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
              <span class="classic-option">
                <span class="classic-lang-mark">En</span>
                <span class="classic-option-label">{{ t('oobe.step1.en') }}</span>
              </span>
            </span>
            <span class="classic-card-foot">
              <span class="classic-pips"><i class="is-on"></i><i></i><i></i><i></i><i></i></span>
              <span class="classic-next">
                {{ t('oobe.next') }}
                <svg viewBox="0 0 24 24" fill="none">
                  <path d="M5 12h14M13 6l6 6-6 6" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
            </span>
          </span>
          <span class="paper-stamp">{{ sealText }}</span>
        </span>
      </span>

      <span v-if="selected === 'classic'" class="ink-spill" aria-hidden="true"></span>
      <span v-if="selected === 'classic'" class="ink-ring" aria-hidden="true"></span>
      <span v-if="selected === 'classic'" class="verdict verdict--classic">
        <span class="verdict-badge">
          <svg viewBox="0 0 24 24" fill="none">
            <path d="M5 12.5l4.2 4.2L19 7" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </span>
        <span class="verdict-info">
          <span class="verdict-kicker">{{ t('oobe.designGate.selected') }}</span>
          <span class="verdict-name">{{ classicName }}</span>
        </span>
      </span>
    </button>

    <!-- ═══ 右：雾面玻璃 ═══ -->
    <button
      type="button"
      class="slice slice--glass"
      :class="{ 'is-picked': selected === 'glass' }"
      :disabled="selected !== null"
      :aria-label="t('oobe.designGate.selectGlass')"
      @pointerenter="setHover('glass')"
      @pointerleave="setHover(null)"
      @focus="setHover('glass')"
      @blur="setHover(null)"
      @click="choose('glass', $event)"
    >
      <span class="glass-field" aria-hidden="true">
        <i class="glass-orb glass-orb--a"></i>
        <i class="glass-orb glass-orb--b"></i>
        <i class="glass-orb glass-orb--c"></i>
        <i class="glass-orb glass-orb--d"></i>
      </span>

      <span class="slice-inner glass-inner">
        <span class="glass-copy">
          <span class="slice-eyebrow slice-eyebrow--glass">
            <i class="eyebrow-dot"></i>
            <span>Frosted Glass</span>
            <span class="eyebrow-sep">/</span>
            <span class="eyebrow-step">Fluid Light</span>
          </span>
          <span class="glass-title">
            <span class="title-primary">{{ glassName }}</span>
            <span class="title-secondary">{{ glassAlt }}</span>
          </span>
          <span class="glass-desc">{{ t('oobe.designGate.glassDesc') }}</span>
          <span class="glass-cta">
            <span>{{ t('oobe.designGate.glassCta') }}</span>
            <svg class="cta-arrow" viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <path d="M5 12h14M13 6l6 6-6 6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </span>
        </span>

        <span class="glass-preview" aria-hidden="true">
          <span class="glass-card">
            <span class="glass-card-top">
              <span class="glass-brand">
                <span class="glass-brand-mark">
                  <svg viewBox="40 40 430 430" fill="none">
                    <g stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
                      <path d="M140 430 L76 286 L430 76 Z" stroke-width="28" />
                      <path d="M140 430 L282 198" stroke-width="22" />
                    </g>
                  </svg>
                </span>
                <span class="glass-brand-name">2-Pyramid</span>
              </span>
              <span class="glass-step"><b>01</b><i>/ 05</i></span>
            </span>
            <span class="glass-card-title">{{ t('oobe.step1.title') }}</span>
            <span class="glass-card-desc">{{ t('oobe.step1.desc') }}</span>
            <span class="glass-options">
              <span class="glass-option is-active">
                <span class="glass-lang-mark">中</span>
                <span class="glass-option-label">{{ t('oobe.step1.zh') }}</span>
                <span class="glass-radio">
                  <svg viewBox="0 0 24 24" fill="none">
                    <path d="M5 12.5l4.2 4.2L19 7" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                </span>
              </span>
              <span class="glass-option">
                <span class="glass-lang-mark">En</span>
                <span class="glass-option-label">{{ t('oobe.step1.en') }}</span>
                <span class="glass-radio"></span>
              </span>
            </span>
            <span class="glass-card-foot">
              <span class="glass-pips"><i class="is-on"></i><i></i><i></i><i></i><i></i></span>
              <span class="glass-next">
                {{ t('oobe.next') }}
                <svg viewBox="0 0 24 24" fill="none">
                  <path d="M5 12h14M13 6l6 6-6 6" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
            </span>
          </span>
          <span class="glass-badge glass-badge--dot"></span>
          <span class="glass-badge glass-badge--spark">
            <svg viewBox="0 0 24 24" fill="none">
              <path d="M12 2.8l2.2 6.4 6.5 2.3-6.5 2.3L12 20.2l-2.2-6.4L3.3 11.5l6.5-2.3L12 2.8z" fill="currentColor" />
            </svg>
          </span>
        </span>
      </span>

      <span v-if="selected === 'glass'" class="glass-halo" aria-hidden="true"></span>
      <span v-if="selected === 'glass'" class="glass-flash" aria-hidden="true"></span>
      <span v-if="selected === 'glass'" class="verdict verdict--glass">
        <span class="verdict-badge">
          <svg viewBox="0 0 24 24" fill="none">
            <path d="M5 12.5l4.2 4.2L19 7" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </span>
        <span class="verdict-info">
          <span class="verdict-kicker">{{ t('oobe.designGate.selected') }}</span>
          <span class="verdict-name">{{ glassName }}</span>
        </span>
      </span>
    </button>

    <!-- 斜切缝：从顶部 57% 穿过中心，落到底部 43% -->
    <svg class="gate-seam" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id="gate-seam-gradient" gradientUnits="userSpaceOnUse" x1="57" y1="0" x2="43" y2="100">
          <stop offset="0" stop-color="#c67852" />
          <stop offset="0.32" stop-color="#4b3930" />
          <stop offset="0.54" stop-color="#315a90" />
          <stop offset="0.8" stop-color="#1685e8" />
          <stop offset="1" stop-color="#40b8ff" />
        </linearGradient>
      </defs>
      <line class="seam-glow" x1="57" y1="0" x2="43" y2="100" vector-effect="non-scaling-stroke" />
      <line class="seam-line" x1="57" y1="0" x2="43" y2="100" vector-effect="non-scaling-stroke" />
    </svg>

    <div class="gate-head" aria-hidden="true">
      <span class="gate-head__step">00</span>
      <span class="gate-head__meta">
        <span class="gate-head__kicker">{{ t('oobe.designGate.kicker') }}</span>
        <span class="gate-head__title">{{ t('oobe.designGate.title') }}</span>
      </span>
    </div>

    <div class="gate-foot" aria-hidden="true">
      <svg viewBox="0 0 24 24" fill="none">
        <path d="M5.5 3.8v15.1l4.1-3.6 2.8 6 2.7-1.2-2.8-5.9 5.5-.3L5.5 3.8z" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" />
      </svg>
      <span>{{ t('oobe.designGate.hint') }}</span>
    </div>

    <span class="gate-announcer" role="status" aria-live="assertive">{{ selected ? t('oobe.designGate.selectedAnnounce', { name: selected === 'classic' ? classicName : glassName }) : '' }}</span>
  </div>
</template>

<style scoped>
/* ════════════════════════════════════════════════════════════════════
   壳：整屏 / 双向斜切 / 被选中的一侧用 clip-path 扩张接管全屏
   ════════════════════════════════════════════════════════════════════ */
.gate {
  --cut-top: 57%;
  --cut-bottom: 43%;
  position: fixed;
  inset: 0;
  z-index: 10001;
  overflow: hidden;
  isolation: isolate;
  color: #14171a;
  background: #f1ecdf;
  font-family: "Microsoft YaHei UI", "Microsoft YaHei", "PingFang SC", "Hiragino Sans GB", "Noto Sans CJK SC", "Source Han Sans SC", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  -webkit-font-smoothing: antialiased;
  user-select: none;
}
.gate *,
.gate *::before,
.gate *::after {
  box-sizing: border-box;
}
.gate button {
  font: inherit;
  color: inherit;
}

.slice {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  margin: 0;
  padding: 0;
  border: 0;
  outline: 0;
  appearance: none;
  overflow: hidden;
  text-align: left;
  cursor: pointer;
  -webkit-tap-highlight-color: transparent;
  transition: clip-path 0.78s cubic-bezier(0.76, 0, 0.24, 1), opacity 0.3s ease;
  will-change: clip-path;
}
.slice:disabled {
  cursor: default;
  opacity: 1;
}
.slice--classic {
  color: var(--c-ink);
  background: var(--c-paper);
  clip-path: polygon(0 0, var(--cut-top) 0, var(--cut-bottom) 100%, 0 100%);
  /* 经典纸墨局部令牌：暖白纸、墨、朱砂 */
  --c-paper: #f1ecdf;
  --c-paper-light: #fbf8f0;
  --c-paper-deep: #dfd5c2;
  --c-card: #fffdf8;
  --c-card-edge: rgba(255, 255, 255, 0.9);
  --c-ink: #14171a;
  --c-ink-2: #5d564c;
  --c-ink-3: #756d61;
  --c-line: rgba(20, 23, 26, 0.14);
  --c-line-soft: rgba(20, 23, 26, 0.085);
  --c-line-strong: rgba(20, 23, 26, 0.24);
  --c-chip: rgba(20, 23, 26, 0.065);
  --c-accent: #b8492f;
  --c-on-accent: #fff8ef;
  --c-on-ink: #fdf9f0;
  --c-stamp-bg: rgba(255, 253, 248, 0.72);
  --c-shadow: rgba(82, 61, 32, 0.24);
  --c-spill-rgb: 20, 23, 26;
  --c-seal-shadow: #14171a;
}
.slice--glass {
  color: var(--g-ink);
  background: var(--g-base);
  clip-path: polygon(var(--cut-top) 0, 100% 0, 100% 100%, var(--cut-bottom) 100%);
  /* 雾面玻璃局部令牌：透光、冷白、Apple 蓝 */
  --g-base: #f4f8ff;
  --g-ink: #0b1730;
  --g-ink-2: #344863;
  --g-ink-3: #466080;
  --g-accent: #007aff;
  --g-on-accent: #ffffff;
  --g-kicker: #0069dc;
  --g-card: rgba(255, 255, 255, 0.48);
  --g-card-sheen: rgba(255, 255, 255, 0.52);
  --g-card-edge: rgba(255, 255, 255, 0.82);
  --g-highlight: rgba(255, 255, 255, 0.9);
  --g-inset: rgba(255, 255, 255, 0.18);
  --g-row: rgba(255, 255, 255, 0.32);
  --g-row-edge: rgba(255, 255, 255, 0.44);
  --g-row-active: rgba(255, 255, 255, 0.72);
  --g-row-active-edge: rgba(255, 255, 255, 0.95);
  --g-mark: rgba(255, 255, 255, 0.5);
  --g-line: rgba(31, 71, 128, 0.24);
  --g-shadow: rgba(38, 84, 154, 0.3);
  --g-shadow-strong: rgba(28, 78, 156, 0.42);
  --g-cta-bg: rgba(255, 255, 255, 0.46);
  --g-cta-border: rgba(255, 255, 255, 0.82);
  --g-verdict-bg: rgba(255, 255, 255, 0.6);
  --g-verdict-edge: rgba(255, 255, 255, 0.86);
  --g-badge-bg: rgba(255, 255, 255, 0.46);
  --g-badge-edge: rgba(255, 255, 255, 0.8);
  --g-badge-shadow: rgba(42, 93, 170, 0.22);
  --g-title-grad: linear-gradient(180deg, #091a35 0%, #1c4c91 100%);
  --g-orb-opacity: 0.62;
}
.slice--classic.is-picked,
.slice--glass.is-picked {
  z-index: 8;
  clip-path: polygon(0 0, 100% 0, 100% 100%, 0 100%);
}

/* ════════════════════════════════════════════════════════════════════
   暗色：两套预览各自变暗，仍然保持各自的语言
   ════════════════════════════════════════════════════════════════════ */
.gate--dark {
  background: #151413;
}
.gate--dark .slice--classic {
  --c-paper: #161514;
  --c-paper-light: #26231f;
  --c-paper-deep: #0a0908;
  --c-card: #22201c;
  --c-card-edge: rgba(255, 255, 255, 0.06);
  --c-ink: #f2ecdf;
  --c-ink-2: #c4bbab;
  --c-ink-3: #9c9384;
  --c-line: rgba(242, 236, 223, 0.14);
  --c-line-soft: rgba(242, 236, 223, 0.08);
  --c-line-strong: rgba(242, 236, 223, 0.25);
  --c-chip: rgba(242, 236, 223, 0.075);
  --c-accent: #e7906c;
  --c-on-accent: #21130e;
  --c-on-ink: #171513;
  --c-stamp-bg: rgba(34, 32, 28, 0.78);
  --c-shadow: rgba(0, 0, 0, 0.55);
  --c-spill-rgb: 255, 240, 218;
  --c-seal-shadow: rgba(0, 0, 0, 0.6);
}
.gate--dark .paper-field {
  background:
    radial-gradient(120% 95% at 15% 12%, var(--c-paper-light) 0%, rgba(255, 255, 255, 0) 58%),
    radial-gradient(85% 80% at 24% 100%, var(--c-paper-deep) 0%, rgba(255, 255, 255, 0) 65%),
    repeating-linear-gradient(0deg, rgba(255, 240, 218, 0.022) 0 1px, transparent 1px 4px),
    var(--c-paper);
}
.gate--dark .slice--glass {
  --g-base: #071120;
  --g-ink: #f4f8ff;
  --g-ink-2: #c6d4ea;
  --g-ink-3: #91a6c6;
  --g-accent: #0a84ff;
  --g-on-accent: #ffffff;
  --g-kicker: #7fc5ff;
  --g-card: rgba(22, 33, 54, 0.46);
  --g-card-sheen: rgba(255, 255, 255, 0.11);
  --g-card-edge: rgba(255, 255, 255, 0.22);
  --g-highlight: rgba(255, 255, 255, 0.24);
  --g-inset: rgba(255, 255, 255, 0.05);
  --g-row: rgba(255, 255, 255, 0.065);
  --g-row-edge: rgba(255, 255, 255, 0.1);
  --g-row-active: rgba(255, 255, 255, 0.15);
  --g-row-active-edge: rgba(255, 255, 255, 0.24);
  --g-mark: rgba(255, 255, 255, 0.12);
  --g-line: rgba(255, 255, 255, 0.24);
  --g-shadow: rgba(0, 0, 0, 0.42);
  --g-shadow-strong: rgba(0, 0, 0, 0.56);
  --g-cta-bg: rgba(32, 47, 73, 0.52);
  --g-cta-border: rgba(255, 255, 255, 0.24);
  --g-verdict-bg: rgba(17, 29, 49, 0.68);
  --g-verdict-edge: rgba(255, 255, 255, 0.24);
  --g-badge-bg: rgba(30, 45, 70, 0.42);
  --g-badge-edge: rgba(255, 255, 255, 0.22);
  --g-badge-shadow: rgba(0, 0, 0, 0.38);
  --g-title-grad: linear-gradient(180deg, #ffffff 0%, #9bcfff 100%);
  --g-orb-opacity: 0.56;
}

/* ════════════════════════════════════════════════════════════════════
   内容骨架
   ════════════════════════════════════════════════════════════════════ */
.slice-inner {
  position: absolute;
  inset: 0;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  justify-content: center;
  gap: clamp(18px, 2.8vh, 30px);
  padding-top: clamp(82px, 11.5vh, 112px);
  padding-bottom: clamp(64px, 9.5vh, 94px);
  animation: gate-rise 0.68s cubic-bezier(0.22, 1, 0.36, 1) backwards;
  transition: opacity 0.24s ease, transform 0.46s cubic-bezier(0.22, 1, 0.36, 1), filter 0.24s ease;
}
.classic-inner {
  left: clamp(28px, 5.4vw, 96px);
  right: auto;
  width: min(38.5vw, 580px);
  padding-left: 0;
  padding-right: 0;
  animation-delay: 0.04s;
}
.glass-inner {
  left: 54.85vw;
  right: 0;
  padding-left: 0;
  padding-right: clamp(28px, 5vw, 84px);
  animation-delay: 0.12s;
}
.slice.is-picked .slice-inner {
  opacity: 0;
  transform: scale(1.04);
  filter: blur(2px);
  animation: none;
}
.classic-copy,
.glass-copy {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: clamp(10px, 1.4vh, 15px);
  max-width: 100%;
}
.slice-eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
  font-size: clamp(10px, 0.78vw, 11.5px);
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.15em;
  text-transform: uppercase;
}
.slice-eyebrow--classic { color: var(--c-ink-2); }
.slice-eyebrow--glass { color: var(--g-ink-2); }
.eyebrow-rule {
  display: inline-block;
  width: 22px;
  height: 1.5px;
  background: var(--c-accent);
}
.eyebrow-dot {
  display: inline-block;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--g-accent);
  box-shadow: 0 0 0 4px rgba(0, 122, 255, 0.16);
}
.eyebrow-sep { opacity: 0.35; }
.eyebrow-step { font-weight: 500; letter-spacing: 0.12em; opacity: 0.62; }

.classic-title,
.glass-title {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px 16px;
  max-width: 100%;
}
.classic-title { color: var(--c-ink); }
.glass-title { color: var(--g-ink); }
.title-primary {
  font-size: clamp(42px, 4.4vw, 72px);
  font-weight: 700;
  line-height: 1.08;
  letter-spacing: -0.055em;
  white-space: nowrap;
}
.glass-title .title-primary {
  background: var(--g-title-grad);
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
}
.title-secondary {
  font-size: clamp(16px, 1.7vw, 27px);
  line-height: 1.2;
  white-space: nowrap;
}
.classic-title .title-secondary {
  color: var(--c-ink-2);
  font-family: Georgia, "Times New Roman", "Songti SC", "SimSun", serif;
  font-style: italic;
  letter-spacing: -0.02em;
}
.glass-title .title-secondary {
  color: var(--g-ink-3);
  font-weight: 500;
  letter-spacing: 0.01em;
}
.gate--en .glass-title .title-secondary { letter-spacing: 0.05em; }
.classic-desc,
.glass-desc {
  max-width: 32em;
  margin: 0;
  font-size: clamp(13px, 1.05vw, 15.5px);
  line-height: 1.8;
  letter-spacing: 0.01em;
}
.classic-desc { color: var(--c-ink-2); }
.glass-desc { max-width: 36em; color: var(--g-ink-2); }

.cta-arrow {
  width: 32px;
  height: 32px;
  padding: 7px;
  border-radius: 50%;
  flex-shrink: 0;
  transition: background 0.32s ease, color 0.32s ease, transform 0.32s ease;
}
.classic-cta,
.glass-cta {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  height: 46px;
  margin-top: clamp(3px, 0.8vh, 9px);
  padding: 0 7px 0 20px;
  border-radius: 999px;
  font-size: 14px;
  font-weight: 600;
  line-height: 1;
  letter-spacing: 0.015em;
  white-space: nowrap;
  transition: background 0.35s ease, color 0.35s ease, border-color 0.35s ease, transform 0.35s cubic-bezier(0.22, 1, 0.36, 1), box-shadow 0.35s ease;
}
.classic-cta {
  color: var(--c-ink);
  background: transparent;
  border: 1.5px solid var(--c-ink);
}
.classic-cta .cta-arrow {
  color: var(--c-on-ink);
  background: var(--c-ink);
}
.glass-cta {
  color: var(--g-ink);
  background: var(--g-cta-bg);
  border: 1px solid var(--g-cta-border);
  box-shadow: 0 12px 28px -14px var(--g-shadow), inset 0 1px 0 var(--g-highlight);
  -webkit-backdrop-filter: blur(18px) saturate(170%);
  backdrop-filter: blur(18px) saturate(170%);
}
.glass-cta .cta-arrow {
  color: var(--g-on-accent);
  background: var(--g-accent);
}
.slice:focus-visible { outline: none; }
.slice:focus-visible .classic-cta { outline: 2px solid var(--c-accent); outline-offset: 4px; }
.slice:focus-visible .glass-cta { outline: 2px solid var(--g-accent); outline-offset: 4px; }

/* ════════════════════════════════════════════════════════════════════
   左：纸面、墨色大字、卡片预览
   ════════════════════════════════════════════════════════════════════ */
.paper-field {
  position: absolute;
  inset: 0;
  z-index: 0;
  background:
    radial-gradient(120% 95% at 15% 12%, var(--c-paper-light) 0%, rgba(255, 255, 255, 0) 58%),
    radial-gradient(85% 80% at 24% 100%, var(--c-paper-deep) 0%, rgba(255, 255, 255, 0) 65%),
    repeating-linear-gradient(0deg, rgba(105, 85, 58, 0.022) 0 1px, transparent 1px 4px),
    repeating-linear-gradient(90deg, rgba(255, 255, 255, 0.16) 0 1px, transparent 1px 5px),
    var(--c-paper);
  transition: filter 0.5s ease;
}
.paper-field::after {
  content: '';
  position: absolute;
  inset: 0;
  background: radial-gradient(80% 75% at 32% 52%, rgba(255, 255, 255, 0) 40%, rgba(88, 64, 36, 0.1) 100%);
  pointer-events: none;
}
.gate--dark .paper-field::after {
  background: radial-gradient(80% 75% at 32% 52%, rgba(255, 255, 255, 0) 30%, rgba(0, 0, 0, 0.42) 100%);
}
.paper-index {
  position: absolute;
  left: clamp(10px, 1.8vw, 32px);
  bottom: clamp(-72px, -5vh, -36px);
  z-index: 1;
  color: var(--c-ink);
  opacity: 0.05;
  font-family: Georgia, "Times New Roman", serif;
  font-size: clamp(200px, 24vw, 340px);
  font-weight: 700;
  line-height: 1;
  letter-spacing: -0.09em;
  pointer-events: none;
}
.gate--hover-classic .paper-field { filter: brightness(1.03); }
.gate--hover-classic .classic-cta {
  color: var(--c-on-ink);
  background: var(--c-ink);
  transform: translateY(-2px);
}
.gate--hover-classic .classic-cta .cta-arrow {
  color: var(--c-ink);
  background: var(--c-on-ink);
  transform: translateX(3px);
}
.classic-preview {
  position: relative;
  z-index: 1;
  width: min(100%, 458px);
  margin-left: clamp(0px, 1vw, 16px);
  padding: 8px 10px 10px;
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1), opacity 0.3s ease;
}
.classic-card {
  position: relative;
  display: flex;
  flex-direction: column;
  width: 100%;
  padding: clamp(15px, 1.4vw, 21px) clamp(17px, 1.6vw, 24px) clamp(12px, 1.1vw, 17px);
  background: var(--c-card);
  border: 1px solid var(--c-line);
  border-radius: 12px;
  box-shadow:
    10px 12px 0 -2px var(--c-paper-deep),
    0 26px 48px -20px var(--c-shadow),
    inset 0 1px 0 var(--c-card-edge);
  transform: rotate(-1.6deg);
  transform-origin: 40% 40%;
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1), box-shadow 0.55s ease, background 0.3s ease;
}
.gate--hover-classic .classic-card {
  transform: translateY(-7px) rotate(0deg) scale(1.012);
  box-shadow:
    14px 18px 0 -2px var(--c-paper-deep),
    0 34px 58px -20px var(--c-shadow),
    inset 0 1px 0 var(--c-card-edge);
}
.classic-card-top,
.glass-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: clamp(8px, 1.05vh, 12px);
}
.classic-brand {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--c-ink);
}
.classic-brand svg { width: 16px; height: 16px; flex-shrink: 0; }
.classic-brand-name { font-size: 12px; font-weight: 700; letter-spacing: -0.02em; }
.classic-step,
.glass-step {
  font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
  font-size: 10.5px;
  letter-spacing: 0.08em;
  white-space: nowrap;
}
.classic-step { color: var(--c-ink-3); }
.classic-step b,
.glass-step b { font-weight: 700; color: var(--c-ink); }
.glass-step b { color: var(--g-ink); }
.classic-step i,
.glass-step i { font-style: normal; opacity: 0.6; }
.classic-card-title,
.glass-card-title {
  font-size: clamp(18px, 1.55vw, 22px);
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: -0.025em;
}
.classic-card-title { color: var(--c-ink); }
.glass-card-title { color: var(--g-ink); letter-spacing: -0.03em; }
.classic-card-desc,
.glass-card-desc {
  margin-top: 4px;
  font-size: clamp(10.5px, 0.85vw, 12px);
  line-height: 1.5;
}
.classic-card-desc { color: var(--c-ink-2); }
.glass-card-desc { color: var(--g-ink-2); }
.classic-options,
.glass-options {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: clamp(9px, 1.2vh, 13px);
}
.classic-option,
.glass-option {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: clamp(32px, 3.9vh, 38px);
  padding: 0 11px;
  font-size: clamp(11px, 0.9vw, 12.5px);
  font-weight: 500;
}
.classic-option {
  color: var(--c-ink-2);
  background: transparent;
  border: 1px solid var(--c-line-soft);
  border-radius: 8px;
  transition: background 0.3s ease, border-color 0.3s ease, color 0.3s ease;
}
.classic-option.is-active {
  color: var(--c-ink);
  background: var(--c-paper);
  border-color: var(--c-line-strong);
  box-shadow: inset 3px 0 0 var(--c-accent);
}
.classic-lang-mark {
  display: inline-grid;
  place-items: center;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  border-radius: 50%;
  color: var(--c-ink-2);
  background: var(--c-chip);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.02em;
}
.classic-option.is-active .classic-lang-mark {
  color: var(--c-on-accent);
  background: var(--c-accent);
}
.classic-option-label { flex: 1; }
.mini-check { width: 17px; height: 17px; flex-shrink: 0; color: var(--c-accent); }
.classic-card-foot,
.glass-card-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: clamp(10px, 1.35vh, 14px);
  padding-top: 2px;
}
.classic-pips,
.glass-pips { display: inline-flex; align-items: center; gap: 5px; }
.classic-pips i {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--c-line-strong);
}
.classic-pips i.is-on { width: 18px; border-radius: 99px; background: var(--c-accent); }
.classic-next,
.glass-next {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 7px 12px;
  font-size: clamp(10.5px, 0.82vw, 12px);
  font-weight: 600;
  white-space: nowrap;
}
.classic-next { color: var(--c-on-ink); background: var(--c-ink); border-radius: 7px; }
.classic-next svg,
.glass-next svg { width: 13px; height: 13px; }
.paper-stamp {
  position: absolute;
  top: -32px;
  right: 4px;
  z-index: 3;
  display: grid;
  place-items: center;
  width: 46px;
  height: 46px;
  color: var(--c-accent);
  background: var(--c-stamp-bg);
  border: 2px solid var(--c-accent);
  border-radius: 8px;
  box-shadow: inset 0 0 0 2px var(--c-stamp-bg), inset 0 0 0 3px rgba(184, 73, 47, 0.38);
  font-size: 19px;
  font-weight: 700;
  line-height: 1;
  transform: rotate(6deg);
  transition: transform 0.5s cubic-bezier(0.22, 1, 0.36, 1);
}
.gate--en .paper-stamp { font-size: 13px; letter-spacing: 0.05em; }
.gate--hover-classic .paper-stamp { transform: rotate(0deg) scale(1.06); }

/* ════════════════════════════════════════════════════════════════════
   右：流动色彩、雾面玻璃卡片、悬浮徽章
   ════════════════════════════════════════════════════════════════════ */
.glass-field {
  position: absolute;
  inset: 0;
  z-index: 0;
  overflow: hidden;
  background:
    radial-gradient(80% 70% at 82% 6%, rgba(255, 255, 255, 0.62) 0%, rgba(255, 255, 255, 0) 58%),
    linear-gradient(135deg, #e9f2ff 0%, #f7f9ff 44%, #eaf7ff 100%);
  transition: filter 0.6s ease;
}
.gate--dark .glass-field {
  background:
    radial-gradient(80% 70% at 82% 6%, rgba(94, 156, 255, 0.16) 0%, rgba(255, 255, 255, 0) 58%),
    linear-gradient(135deg, #081324 0%, #0a1830 48%, #071426 100%);
}
.glass-orb {
  position: absolute;
  display: block;
  border-radius: 50%;
  opacity: var(--g-orb-opacity);
  filter: blur(58px) saturate(140%);
  will-change: transform;
}
.glass-orb--a {
  width: 44vw;
  height: 44vw;
  left: 49vw;
  top: -16vw;
  background: radial-gradient(circle at 38% 38%, #6ac5ff 0%, #2e90ff 48%, rgba(74, 151, 255, 0) 72%);
  animation: gate-orb-a 16s ease-in-out infinite alternate;
}
.glass-orb--b {
  width: 34vw;
  height: 34vw;
  left: 77vw;
  top: 32vh;
  background: radial-gradient(circle at 42% 42%, #ffb2d2 0%, #d9a1ff 48%, rgba(201, 160, 255, 0) 72%);
  animation: gate-orb-b 19s ease-in-out infinite alternate;
}
.glass-orb--c {
  width: 40vw;
  height: 40vw;
  left: 48vw;
  top: 54vh;
  background: radial-gradient(circle at 42% 42%, #a7f2ff 0%, #6bd0ff 44%, rgba(107, 208, 255, 0) 72%);
  animation: gate-orb-c 18s ease-in-out infinite alternate;
}
.glass-orb--d {
  width: 38vw;
  height: 38vw;
  left: 2vw;
  top: 50vh;
  background: radial-gradient(circle at 42% 42%, #c5b8ff 0%, #7cc8ff 48%, rgba(124, 200, 255, 0) 72%);
  animation: gate-orb-d 20s ease-in-out infinite alternate;
}
.gate--dark .glass-orb {
  filter: blur(62px) saturate(150%) brightness(0.92);
}
.gate--dark .glass-orb--a { background: radial-gradient(circle at 38% 38%, #1d8dff 0%, #0a5cff 46%, rgba(10, 92, 255, 0) 72%); }
.gate--dark .glass-orb--b { background: radial-gradient(circle at 42% 42%, #e055b2 0%, #6e4dff 48%, rgba(110, 77, 255, 0) 72%); }
.gate--dark .glass-orb--c { background: radial-gradient(circle at 42% 42%, #16c1ef 0%, #0a7de8 44%, rgba(10, 125, 232, 0) 72%); }
.gate--dark .glass-orb--d { background: radial-gradient(circle at 42% 42%, #725dff 0%, #1590d8 48%, rgba(21, 144, 216, 0) 72%); }
.gate--hover-glass .glass-field { filter: saturate(1.1) brightness(1.03); }
.gate--dark.gate--hover-glass .glass-field { filter: saturate(1.12) brightness(1.08); }
.gate--hover-glass .glass-cta {
  color: var(--g-on-accent);
  background: var(--g-accent);
  border-color: transparent;
  box-shadow: 0 16px 34px -12px rgba(0, 122, 255, 0.6);
  transform: translateY(-2px);
}
.gate--hover-glass .glass-cta .cta-arrow {
  color: var(--g-accent);
  background: #ffffff;
  transform: translateX(3px);
}
.glass-preview {
  position: relative;
  z-index: 1;
  width: min(100%, 468px);
  padding: 8px 10px 12px;
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1), opacity 0.3s ease;
}
.glass-card {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  width: 100%;
  padding: clamp(15px, 1.4vw, 21px) clamp(17px, 1.6vw, 24px) clamp(12px, 1.1vw, 17px);
  background:
    linear-gradient(135deg, var(--g-card-sheen) 0%, rgba(255, 255, 255, 0) 32%, rgba(255, 255, 255, 0) 70%, rgba(255, 255, 255, 0.14) 100%),
    var(--g-card);
  border: 1px solid var(--g-card-edge);
  border-radius: 26px;
  box-shadow:
    0 26px 56px -18px var(--g-shadow),
    0 2px 6px rgba(0, 0, 0, 0.05),
    inset 0 1px 0 var(--g-highlight),
    inset 0 -1px 0 var(--g-inset);
  -webkit-backdrop-filter: blur(30px) saturate(180%);
  backdrop-filter: blur(30px) saturate(180%);
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1), box-shadow 0.55s ease, background 0.3s ease;
}
.gate--hover-glass .glass-card {
  transform: translateY(-7px) scale(1.016);
  box-shadow:
    0 36px 70px -20px var(--g-shadow-strong),
    0 2px 6px rgba(0, 0, 0, 0.05),
    inset 0 1px 0 var(--g-highlight),
    inset 0 -1px 0 var(--g-inset);
}
.glass-brand {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--g-ink);
}
.glass-brand-mark {
  display: inline-grid;
  place-items: center;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  color: #ffffff;
  background: linear-gradient(145deg, #47b9ff 0%, #007aff 60%, #5a7dff 100%);
  border-radius: 7px;
  box-shadow: 0 4px 10px -2px rgba(0, 122, 255, 0.5), inset 0 1px 0 rgba(255, 255, 255, 0.5);
}
.glass-brand-mark svg { width: 14px; height: 14px; }
.glass-brand-name { font-size: 12px; font-weight: 650; letter-spacing: -0.02em; }
.glass-option {
  color: var(--g-ink-2);
  background: var(--g-row);
  border: 1px solid var(--g-row-edge);
  border-radius: 14px;
  transition: background 0.3s ease, border-color 0.3s ease, color 0.3s ease;
}
.glass-option.is-active {
  color: var(--g-ink);
  background: var(--g-row-active);
  border-color: var(--g-row-active-edge);
  box-shadow: 0 4px 14px rgba(55, 100, 180, 0.08), inset 0 1px 0 rgba(255, 255, 255, 0.45);
}
.glass-lang-mark {
  display: inline-grid;
  place-items: center;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  border-radius: 50%;
  color: var(--g-ink-2);
  background: var(--g-mark);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.02em;
}
.glass-option.is-active .glass-lang-mark {
  color: var(--g-on-accent);
  background: var(--g-accent);
}
.glass-option-label { flex: 1; }
.glass-radio {
  display: inline-grid;
  place-items: center;
  width: 17px;
  height: 17px;
  flex-shrink: 0;
  margin-left: auto;
  color: #ffffff;
  border: 1.5px solid var(--g-line);
  border-radius: 50%;
}
.glass-option.is-active .glass-radio {
  background: var(--g-accent);
  border-color: var(--g-accent);
  box-shadow: 0 4px 12px -2px rgba(0, 122, 255, 0.55);
}
.glass-radio svg { width: 10px; height: 10px; }
.glass-pips i {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--g-line);
}
.glass-pips i.is-on { width: 18px; border-radius: 99px; background: var(--g-accent); }
.glass-next {
  color: var(--g-on-accent);
  background: var(--g-accent);
  border-radius: 12px;
  box-shadow: 0 8px 18px -6px rgba(0, 122, 255, 0.55), inset 0 1px 0 rgba(255, 255, 255, 0.25);
}
.glass-badge {
  position: absolute;
  z-index: 3;
  display: grid;
  place-items: center;
  border: 1px solid var(--g-badge-edge);
  border-radius: 50%;
  background: var(--g-badge-bg);
  box-shadow: 0 14px 34px -8px var(--g-badge-shadow), inset 0 1px 0 rgba(255, 255, 255, 0.65);
  -webkit-backdrop-filter: blur(22px) saturate(170%);
  backdrop-filter: blur(22px) saturate(170%);
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1);
}
.glass-badge--dot {
  left: -40px;
  bottom: -12px;
  width: 62px;
  height: 62px;
  background:
    radial-gradient(circle at 32% 27%, rgba(255, 255, 255, 0.95) 0%, rgba(255, 255, 255, 0.28) 14%, rgba(255, 255, 255, 0) 32%),
    radial-gradient(circle at 62% 68%, rgba(126, 143, 255, 0.6) 0%, rgba(103, 218, 255, 0.42) 55%, rgba(255, 255, 255, 0.25) 100%);
}
.glass-badge--spark {
  top: -28px;
  right: -8px;
  width: 46px;
  height: 46px;
  color: var(--g-accent);
  border-radius: 15px;
  transform: rotate(7deg);
}
.glass-badge--spark svg { width: 21px; height: 21px; }
.gate--hover-glass .glass-badge--spark { transform: rotate(0deg) scale(1.08); }
.gate--hover-glass .glass-badge--dot { transform: translate(-3px, -3px) scale(1.05); }

/* ════════════════════════════════════════════════════════════════════
   选中：整屏接管 + 各自的设计语言动效
   ════════════════════════════════════════════════════════════════════ */
.ink-spill {
  position: absolute;
  inset: 0;
  z-index: 4;
  pointer-events: none;
  background: radial-gradient(
    circle at var(--spark-x) var(--spark-y),
    rgba(var(--c-spill-rgb), 0.3) 0%,
    rgba(var(--c-spill-rgb), 0.17) 16%,
    rgba(var(--c-spill-rgb), 0.07) 34%,
    rgba(var(--c-spill-rgb), 0) 56%
  );
  transform-origin: var(--spark-x) var(--spark-y);
  animation: gate-ink-spread 0.86s cubic-bezier(0.22, 0.8, 0.3, 1) both;
}
.ink-ring {
  position: absolute;
  inset: 0;
  z-index: 5;
  pointer-events: none;
  background: radial-gradient(
    circle at var(--spark-x) var(--spark-y),
    rgba(var(--c-spill-rgb), 0) 0%,
    rgba(var(--c-spill-rgb), 0) 7%,
    rgba(var(--c-spill-rgb), 0.42) 7.2%,
    rgba(var(--c-spill-rgb), 0.12) 8.2%,
    rgba(var(--c-spill-rgb), 0) 10.2%
  );
  transform-origin: var(--spark-x) var(--spark-y);
  animation: gate-ring-spread 0.9s cubic-bezier(0.16, 0.84, 0.32, 1) both;
}
.glass-halo {
  position: absolute;
  inset: 0;
  z-index: 5;
  pointer-events: none;
  background: radial-gradient(
    circle at var(--spark-x) var(--spark-y),
    rgba(255, 255, 255, 0) 0%,
    rgba(255, 255, 255, 0) 5%,
    rgba(255, 255, 255, 0.86) 5.2%,
    rgba(133, 217, 255, 0.5) 6.1%,
    rgba(126, 167, 255, 0) 8.2%
  );
  filter: drop-shadow(0 0 14px rgba(0, 140, 255, 0.45));
  transform-origin: var(--spark-x) var(--spark-y);
  animation: gate-halo-spread 0.95s cubic-bezier(0.16, 0.84, 0.32, 1) both;
}
.glass-flash {
  position: absolute;
  inset: -20%;
  z-index: 6;
  pointer-events: none;
  background: linear-gradient(
    112deg,
    rgba(255, 255, 255, 0) 30%,
    rgba(255, 255, 255, 0.1) 38%,
    rgba(255, 255, 255, 0.7) 47%,
    rgba(190, 232, 255, 0.52) 53%,
    rgba(255, 255, 255, 0.08) 61%,
    rgba(255, 255, 255, 0) 70%
  );
  mix-blend-mode: screen;
  animation: gate-sheen 0.95s cubic-bezier(0.3, 0.1, 0.2, 1) 0.04s both;
}
.verdict {
  position: absolute;
  left: 50%;
  top: 50%;
  z-index: 12;
  display: flex;
  align-items: center;
  gap: clamp(16px, 2vw, 26px);
  pointer-events: none;
  animation: gate-verdict-in 0.5s cubic-bezier(0.22, 1, 0.36, 1) 0.28s backwards;
}
.verdict-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.verdict-badge {
  display: grid;
  place-items: center;
  flex-shrink: 0;
}
.verdict-kicker {
  font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
  font-size: 11px;
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: 0.2em;
  text-transform: uppercase;
}
.verdict-name {
  display: inline-block;
  font-size: clamp(32px, 3.6vw, 56px);
  font-weight: 700;
  line-height: 1.1;
  letter-spacing: -0.05em;
  white-space: nowrap;
}
.verdict--classic {
  color: var(--c-ink);
  transform: translate(-50%, -50%);
}
.verdict--classic .verdict-badge {
  width: clamp(64px, 6vw, 86px);
  height: clamp(64px, 6vw, 86px);
  color: var(--c-on-accent);
  background: var(--c-accent);
  border-radius: 18px;
  box-shadow:
    6px 6px 0 var(--c-seal-shadow),
    inset 0 0 0 3px rgba(255, 255, 255, 0.22);
  transform: rotate(-6deg);
  animation: gate-seal-stamp 0.52s cubic-bezier(0.2, 1.6, 0.4, 1) 0.34s backwards;
}
.verdict--classic .verdict-badge svg { width: 54%; height: 54%; }
.verdict--classic .verdict-kicker { color: var(--c-accent); }
.verdict--classic .verdict-name { position: relative; color: var(--c-ink); }
.verdict--classic .verdict-name::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: -7px;
  height: 4px;
  background: var(--c-accent);
  transform-origin: left center;
  animation: gate-ink-underline 0.42s cubic-bezier(0.22, 1, 0.36, 1) 0.58s backwards;
}
.verdict--glass {
  padding: 15px 28px 15px 17px;
  color: var(--g-ink);
  background: var(--g-verdict-bg);
  border: 1px solid var(--g-verdict-edge);
  border-radius: 999px;
  box-shadow:
    0 28px 70px -20px rgba(0, 72, 170, 0.48),
    0 2px 6px rgba(0, 40, 110, 0.12),
    inset 0 1px 0 var(--g-highlight);
  -webkit-backdrop-filter: blur(36px) saturate(190%);
  backdrop-filter: blur(36px) saturate(190%);
  transform: translate(-50%, -50%);
  animation:
    gate-verdict-in 0.5s cubic-bezier(0.22, 1, 0.36, 1) 0.28s backwards,
    gate-verdict-float 3.2s ease-in-out 0.9s infinite alternate;
}
.verdict--glass .verdict-badge {
  width: clamp(56px, 5.2vw, 74px);
  height: clamp(56px, 5.2vw, 74px);
  color: #ffffff;
  background: linear-gradient(145deg, #45b7ff 0%, #007aff 55%, #5a7dff 100%);
  border-radius: 50%;
  box-shadow:
    0 12px 28px -6px rgba(0, 122, 255, 0.55),
    inset 0 1px 0 rgba(255, 255, 255, 0.5),
    0 0 0 6px rgba(255, 255, 255, 0.24);
  animation: gate-glass-pop 0.58s cubic-bezier(0.22, 1.4, 0.36, 1) 0.34s backwards;
}
.verdict--glass .verdict-badge svg { width: 55%; height: 55%; }
.verdict--glass .verdict-kicker { color: var(--g-kicker); }
.verdict--glass .verdict-name {
  color: var(--g-ink);
  background: var(--g-title-grad);
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
}

/* ════════════════════════════════════════════════════════════════════
   顶栏（第 00 步）与底部提示 —— 中性玻璃胶囊，跨在斜缝上
   ════════════════════════════════════════════════════════════════════ */
.gate-head {
  position: absolute;
  top: clamp(19px, 2.7vh, 28px);
  left: 50%;
  z-index: 30;
  display: inline-flex;
  align-items: center;
  gap: 11px;
  padding: 6px 18px 6px 7px;
  color: #14171a;
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.88);
  border-radius: 999px;
  box-shadow: 0 10px 32px rgba(31, 42, 68, 0.12), inset 0 1px 0 rgba(255, 255, 255, 0.8);
  -webkit-backdrop-filter: blur(24px) saturate(160%);
  backdrop-filter: blur(24px) saturate(160%);
  white-space: nowrap;
  pointer-events: none;
  transform: translateX(-50%);
  animation: gate-head-in 0.55s cubic-bezier(0.22, 1, 0.36, 1) 0.12s backwards;
  transition: opacity 0.26s ease, transform 0.28s ease;
}
.gate-head__step {
  display: inline-grid;
  place-items: center;
  height: 27px;
  min-width: 38px;
  padding: 0 8px;
  color: #fbf8f0;
  background: #14171a;
  border-radius: 999px;
  font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
}
.gate-head__meta {
  display: flex;
  align-items: baseline;
  gap: 8px;
}
.gate-head__kicker {
  color: #606b7a;
  font-family: ui-monospace, "Cascadia Code", "SF Mono", Consolas, monospace;
  font-size: 9.5px;
  font-weight: 600;
  letter-spacing: 0.12em;
}
.gate-head__title {
  color: #14171a;
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: 0.01em;
}
.gate-foot {
  position: absolute;
  bottom: clamp(18px, 2.8vh, 28px);
  left: 50%;
  z-index: 30;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 8px 17px;
  color: #2c3a4e;
  background: rgba(255, 255, 255, 0.58);
  border: 1px solid rgba(255, 255, 255, 0.78);
  border-radius: 999px;
  box-shadow: 0 10px 30px rgba(31, 42, 68, 0.1), inset 0 1px 0 rgba(255, 255, 255, 0.75);
  -webkit-backdrop-filter: blur(22px) saturate(160%);
  backdrop-filter: blur(22px) saturate(160%);
  font-size: 12px;
  font-weight: 500;
  line-height: 1.4;
  letter-spacing: 0.01em;
  white-space: nowrap;
  pointer-events: none;
  transform: translateX(-50%);
  animation: gate-foot-in 0.55s cubic-bezier(0.22, 1, 0.36, 1) 0.24s backwards;
  transition: opacity 0.22s ease, transform 0.28s ease;
}
.gate-foot svg { width: 14px; height: 14px; flex-shrink: 0; opacity: 0.72; }
.gate--dark .gate-head {
  color: #eef5ff;
  background: rgba(13, 21, 34, 0.7);
  border-color: rgba(255, 255, 255, 0.16);
  box-shadow: 0 12px 36px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 255, 255, 0.12);
}
.gate--dark .gate-head__step { color: #0c1420; background: #eef5ff; }
.gate--dark .gate-head__kicker { color: #9caec6; }
.gate--dark .gate-head__title { color: #f2f7ff; }
.gate--dark .gate-foot {
  color: #d4e0f2;
  background: rgba(16, 26, 42, 0.64);
  border-color: rgba(255, 255, 255, 0.14);
  box-shadow: 0 12px 34px rgba(0, 0, 0, 0.34), inset 0 1px 0 rgba(255, 255, 255, 0.1);
}
.gate--picked .gate-head {
  opacity: 0;
  transform: translate(-50%, -12px);
}
.gate--picked .gate-foot {
  opacity: 0;
  transform: translate(-50%, 10px);
}

/* ════════════════════════════════════════════════════════════════════
   斜切缝
   ════════════════════════════════════════════════════════════════════ */
.gate-seam {
  position: absolute;
  inset: 0;
  z-index: 20;
  width: 100%;
  height: 100%;
  overflow: visible;
  pointer-events: none;
  transition: opacity 0.4s ease 0.06s;
}
.seam-glow {
  stroke: #ffffff;
  stroke-width: 7;
  opacity: 0.32;
  filter: blur(4px);
}
.seam-line {
  stroke: url(#gate-seam-gradient);
  stroke-width: 2;
}
.gate--picked .gate-seam { opacity: 0; }

.gate-announcer {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

/* ════════════════════════════════════════════════════════════════════
   动效
   ════════════════════════════════════════════════════════════════════ */
@keyframes gate-rise {
  from { opacity: 0; transform: translateY(18px); }
  to { opacity: 1; transform: translateY(0); }
}
@keyframes gate-head-in {
  from { opacity: 0; transform: translate(-50%, -10px); }
  to { opacity: 1; transform: translate(-50%, 0); }
}
@keyframes gate-foot-in {
  from { opacity: 0; transform: translate(-50%, 10px); }
  to { opacity: 1; transform: translate(-50%, 0); }
}
@keyframes gate-orb-a {
  from { transform: translate3d(0, 0, 0) scale(1); }
  to { transform: translate3d(-4vw, 5vh, 0) scale(1.12); }
}
@keyframes gate-orb-b {
  from { transform: translate3d(0, 0, 0) scale(1.04); }
  to { transform: translate3d(-6vw, -5vh, 0) scale(0.92); }
}
@keyframes gate-orb-c {
  from { transform: translate3d(0, 0, 0) scale(0.96); }
  to { transform: translate3d(-3vw, -6vh, 0) scale(1.1); }
}
@keyframes gate-orb-d {
  from { transform: translate3d(0, 0, 0) scale(1); }
  to { transform: translate3d(5vw, -4vh, 0) scale(1.08); }
}
@keyframes gate-ink-spread {
  0% { opacity: 0.95; transform: scale(0.06); }
  55% { opacity: 0.6; }
  100% { opacity: 0; transform: scale(1); }
}
@keyframes gate-ring-spread {
  0% { opacity: 0.9; transform: scale(0.04); }
  100% { opacity: 0; transform: scale(1.12); }
}
@keyframes gate-halo-spread {
  0% { opacity: 1; transform: scale(0.03); }
  100% { opacity: 0; transform: scale(1.18); }
}
@keyframes gate-sheen {
  0% { opacity: 0; transform: translateX(-92%) skewX(-12deg); }
  18% { opacity: 1; }
  100% { opacity: 0; transform: translateX(92%) skewX(-12deg); }
}
@keyframes gate-verdict-in {
  from { opacity: 0; scale: 0.86; }
  to { opacity: 1; scale: 1; }
}
@keyframes gate-verdict-float {
  from { translate: 0 0; }
  to { translate: 0 -5px; }
}
@keyframes gate-seal-stamp {
  0% { opacity: 0; transform: rotate(-16deg) scale(1.65); }
  100% { opacity: 1; transform: rotate(-6deg) scale(1); }
}
@keyframes gate-ink-underline {
  from { transform: scaleX(0); }
  to { transform: scaleX(1); }
}
@keyframes gate-glass-pop {
  0% { opacity: 0; transform: scale(0.45); }
  100% { opacity: 1; transform: scale(1); }
}

/* ════════════════════════════════════════════════════════════════════
   紧凑窗口 / 减少动效
   ════════════════════════════════════════════════════════════════════ */
@media (max-height: 760px) {
  .slice-inner {
    gap: 16px;
    padding-top: 68px;
    padding-bottom: 56px;
  }
  .classic-copy,
  .glass-copy { gap: 8px; }
  .classic-cta,
  .glass-cta { height: 40px; font-size: 13px; }
  .classic-cta .cta-arrow,
  .glass-cta .cta-arrow { width: 28px; height: 28px; padding: 6px; }
  .classic-card,
  .glass-card { padding-top: 13px; padding-bottom: 11px; }
  .classic-card-top,
  .glass-card-top { margin-bottom: 6px; }
  .classic-options,
  .glass-options { gap: 5px; margin-top: 8px; }
  .classic-option,
  .glass-option { min-height: 29px; }
  .classic-card-foot,
  .glass-card-foot { margin-top: 8px; }
  .classic-next,
  .glass-next { padding: 5px 10px; }
}
@media (max-width: 860px) {
  .classic-preview,
  .glass-preview,
  .paper-index { display: none; }
  .slice-inner { padding-top: 94px; padding-bottom: 78px; }
  .classic-inner { left: 4.2vw; width: 39vw; }
  .glass-inner { left: 55vw; padding-right: 4.2vw; }
  .gate-head__kicker { display: none; }
  .title-primary { font-size: clamp(34px, 5vw, 48px); }
  .title-secondary { font-size: clamp(14px, 2vw, 20px); }
  .classic-cta,
  .glass-cta { height: 40px; padding-left: 15px; font-size: 12.5px; }
}
@media (max-width: 640px) {
  .gate-foot { max-width: calc(100vw - 24px); white-space: normal; text-align: center; font-size: 11px; }
  .classic-cta,
  .glass-cta { height: auto; min-height: 38px; padding: 8px 10px 8px 14px; white-space: normal; line-height: 1.35; }
  .classic-cta .cta-arrow,
  .glass-cta .cta-arrow { display: none; }
}

/* 选中后的接管动效在减弱动效模式下全部省略：直接显示所选整屏与确认标记 */
.gate--reduce .slice { transition: none; }
.gate--reduce .slice-inner,
.gate--reduce .classic-card,
.gate--reduce .glass-card,
.gate--reduce .glass-orb,
.gate--reduce .gate-head,
.gate--reduce .gate-foot,
.gate--reduce .verdict,
.gate--reduce .verdict-badge,
.gate--reduce .verdict-name::after {
  animation: none !important;
}
.gate--reduce .slice-inner,
.gate--reduce .classic-card,
.gate--reduce .glass-card,
.gate--reduce .glass-badge { transition: none !important; }
.gate--reduce .ink-spill,
.gate--reduce .ink-ring,
.gate--reduce .glass-halo,
.gate--reduce .glass-flash { display: none; }
.gate--reduce .gate-head,
.gate--reduce .gate-foot,
.gate--reduce .gate-seam { transition: none; }
</style>
