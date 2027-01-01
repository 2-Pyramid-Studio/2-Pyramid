<script setup lang="ts">
/**
 * 流程工作台外壳：左侧常驻步骤轨 + 右侧当前步骤工作区。
 *
 * 为什么是「一次一步」而不是「一屏铺开」：
 * 原来转换页把导入模式、目标版本、执行进度、拖放区四张卡铺在一个 2×2 网格里，
 * 结果两张卡长期是空的（导入模式只有一个切换、进度空闲时只有三个灰点），
 * 而真正的主操作「开始转换」被放在最后一张卡的底部，离它依赖的版本设置隔了半个屏幕。
 *
 * 现在：每一步只呈现自己的控件；已完成的步骤收缩成一行摘要，可点回去改；
 * 未到达的步骤显示为锁定态，不占视觉重量。
 *
 */
import { ref, watch, nextTick, onMounted, onBeforeUnmount } from 'vue';

export interface WorkbenchStep {
  id: string;
  /** 步骤名，如「源」「目标版本」 */
  label: string;
  /** 已完成步骤的摘要，如「12 项 · 48.2 MB」。未完成时留空 */
  summary?: string;
  state: 'done' | 'current' | 'todo' | 'locked';
  /**
   * 可选图标。给了就替代序号徽标 —— 用于「分类导航」而不是「流程步骤」的场合：
   * 设置页的分类没有先后顺序，标 1/2/3 会误导成有先后。
   */
  icon?: string;
}

const props = withDefaults(
  defineProps<{
    steps: WorkbenchStep[];
    /** 无障碍标签，如「转换流程」 */
    label: string;
    /**
     * 舞台内容的变化键。变了就把内容重挂载并播一次入场动画。
     * 不传就跟随选中项，所以调用方通常不用管。
     */
    stageKey?: string;
  }>(),
  { stageKey: '' },
);

const emit = defineEmits<{ go: [id: string] }>();

const railEl = ref<HTMLElement | null>(null);
/** 滑块的位置与高度（相对轨道）。null = 当前没有选中项 */
const slider = ref<{ y: number; h: number } | null>(null);

/** 把滑块量到当前选中项上。用 offsetTop/offsetHeight 而不是 getBoundingClientRect，
 *  这样拿到的是相对轨道的坐标，滚动时不会算错。 */
function measure() {
  const rail = railEl.value;
  const active = rail?.querySelector<HTMLElement>('.rail-step.current');
  slider.value = active ? { y: active.offsetTop, h: active.offsetHeight } : null;
}

/** 选中项一变，等 DOM 更新完再量 —— 否则量到的是上一帧的布局 */
watch(
  () => props.steps.map((s) => `${s.id}:${s.state}:${s.label}`).join('|'),
  () => { void nextTick(measure); },
);

let ro: ResizeObserver | null = null;
onMounted(() => {
  void nextTick(measure);
  window.addEventListener('resize', measure);
  // 字体加载完、面板出现滚动条等都会改变项高，用 ResizeObserver 兜住
  if (typeof ResizeObserver !== 'undefined' && railEl.value) {
    ro = new ResizeObserver(() => measure());
    ro.observe(railEl.value);
  }
});
onBeforeUnmount(() => {
  window.removeEventListener('resize', measure);
  ro?.disconnect();
  ro = null;
});

/** 舞台内容键：调用方没给就跟随选中项 */
const stageId = () => props.stageKey || props.steps.find((s) => s.state === 'current')?.id || '';
</script>

<template>
  <div class="workbench">
    <!--
      轨列：上面是可选的轨顶槽（设置页把搜索框放在这儿），下面是分类/步骤轨。
      轨顶必须在轨**外面**：轨要跟着内容滚动，搜索框不能跟着滚走；
      窄窗下轨变成横排，轨顶自然留在它上方。
    -->
    <div class="rail-col">
      <div class="rail-top" v-if="$slots['rail-top']">
        <slot name="rail-top" />
      </div>

      <nav class="step-rail" ref="railEl" :aria-label="label">
        <!--
          滑块：一个独立元素在选项之间弹过去。
          它在按钮**下层**（z-index: 0 对按钮的 1），所以不会挡住点击。
        -->
        <span
          v-if="slider"
          class="rail-slider"
          :style="{ transform: `translateY(${slider.y}px)`, height: `${slider.h}px` }"
          aria-hidden="true"
        ></span>

        <button
          v-for="(step, i) in steps"
          :key="step.id"
          type="button"
          class="rail-step"
          :class="step.state"
          :disabled="step.state === 'locked'"
          :aria-current="step.state === 'current' ? 'step' : undefined"
          @click="emit('go', step.id)"
        >
          <span class="rail-index" aria-hidden="true">
            <i v-if="step.icon" :class="step.icon"></i>
            <!--
              有摘要 = 这一步已经走过。即使因为业务规则不再可点（locked），
              也该显示勾而不是序号 —— 否则「已完成但被锁」看起来像「还没到」。
            -->
            <i v-else-if="step.state === 'done' || step.summary" class="ri-check-line"></i>
            <template v-else>{{ i + 1 }}</template>
          </span>
          <span class="rail-body">
            <span class="rail-label">{{ step.label }}</span>
            <span v-if="step.summary" class="rail-summary">{{ step.summary }}</span>
          </span>
        </button>
      </nav>
    </div>

    <!--
      舞台：:key 一变就整块重挂载，于是入场动画会重播。
      错开的分组动画由调用方在槽内容上写（它才知道自己有几个分组）。
    -->
    <section class="stage">
      <div class="stage-swap" :key="stageId()">
        <slot />
      </div>
    </section>
  </div>
</template>

<style scoped>
.workbench {
  flex: 1;
  min-height: 0;
  display: flex;
  /* 列与页头（.page-head）必须一致：同样的轨宽、同样的 20px 列距。
     页头靠这两条对齐内容左缘，改一处就得改另一处。 */
  gap: 20px;
  padding: var(--s-4) var(--gutter) var(--s-6);
  z-index: 2;
}

/* ── 轨列：轨顶槽 + 步骤轨 ── */
.rail-col {
  flex: 0 0 var(--rail-w);
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: var(--s-3);
}

.rail-top { flex-shrink: 0; }

.step-rail {
  position: relative;          /* 滑块的定位基准 */
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-height: 0;
  overflow-y: auto;
  /* 滑块要能溢出到圆角外时被裁掉，同时不让滚动条压住它 */
  padding: 2px;
  margin: -2px;
}

/*
 * 选中态滑块：一枚薄玻璃。曲线用 --ease-out（不回弹）——
 * 玻璃片在台面上滑到位就够了，回弹是弹簧的读法，不是玻璃的。
 *
 * 选中态现在带一层强调色：分类栏以前只有「序号变色」这一个提示，
 * 整条轨看起来没有主次。滑块 = 薄玻璃 + 一层很淡的强调色底 + 强调色发丝边，
 * 灰阶仍然负责层级，强调色只标「我在这一格」。
 */
.rail-slider {
  position: absolute;
  left: 2px;
  right: 2px;
  top: 2px;
  z-index: 0;
  border-radius: var(--r-3);
  background: color-mix(in srgb, var(--accent) 10%, var(--glass));
  -webkit-backdrop-filter: var(--blur-thin);
  backdrop-filter: var(--blur-thin);
  border: 1px solid color-mix(in srgb, var(--accent) 24%, transparent);
  box-shadow: var(--shadow-1), inset 0 1px 0 var(--glass-edge);
  pointer-events: none;
  transition:
    transform 520ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
    height 380ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
    opacity 200ms ease;
}

.rail-step {
  position: relative;
  z-index: 1;
  display: flex;
  /* 居中对齐：之前是 flex-start，导致文字块比徽标高 2px，看起来没对轴 */
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 11px 14px;
  border: 1px solid transparent;
  border-radius: var(--r-3);
  background: transparent;
  cursor: pointer;
  text-align: left;
  font-family: inherit;
  transition: background-color 0.2s ease;
}

.rail-step:hover:not(:disabled):not(.current) {
  background: var(--hover-color);
}

.rail-step:disabled {
  cursor: default;
  opacity: 0.45;
}

/* 序号 / 完成勾：圆形徽标，序号用界面字体 */
.rail-index {
  flex: 0 0 28px;
  height: 28px;
  border-radius: 999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-family: var(--font-meta);
  font-size: 12px;
  font-weight: 600;
  /* 默认是一层淡灰底 —— 与首页「默认安静、选中才亮」一致 */
  background: rgba(var(--ink-rgb), 0.07);
  color: var(--text-secondary);
  transition:
    background-color 0.24s ease,
    color 0.24s ease;
}

.rail-index i {
  font-size: 15px;
  line-height: 1;
}

.rail-step.done .rail-index {
  background: rgba(var(--ink-rgb), 0.14);
  color: var(--text-color);
}

/* 当前步骤 = 强调色圆点。走过的步骤是深一点的灰，没到的是淡灰 —— 三档一眼分得开 */
.rail-step.current .rail-index {
  background: var(--accent);
  color: var(--accent-ink);
  /* 不 scale —— 放大会把 22px 的盒子撑成 23.8px，
     和旁边的文字块不在同一条中线上，看起来就是「没对轴」 */
}

.rail-body {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.rail-label {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-secondary);
  line-height: 1.3;
  transition: color 0.24s ease, font-weight 0.24s ease;
}

/* 首页的层级靠字号与颜色，不靠加粗 —— 只有选中项用正文色 */
.rail-step.current .rail-label {
  color: var(--text-color);
  font-weight: 600;
}

.rail-summary {
  /* 摘要是读数（「12 项 · 48.2 MB」）：界面字体 + 等宽数字 */
  font-family: var(--font-meta);
  font-variant-numeric: tabular-nums;
  font-size: 11px;
  color: var(--text-secondary);
  line-height: 1.4;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
}

/* ── 舞台 ── */
.stage {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.stage-swap {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  /*
   * fill-mode 必须是 backwards，不能是 both / forwards。
   *
   * both 会让动画结束后**永久保留** to 关键帧里的 `translate: 0 0`，
   * 而 translate 只要不是 none 就会成为包含块 —— 舞台里的对话框
   * （position: fixed）于是不再相对视口定位，灰底只盖住舞台区、盖不住整屏。
   * 这正是 App.vue 页面级 stagger 踩过的同一个坑。
   *
   * backwards 只在延迟期间套用 from，结束后回到自然样式，视觉上完全一样。
   */
  animation: stage-in 460ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)) backwards;
}

@keyframes stage-in {
  from { opacity: 0; translate: 0 10px; }
  to   { opacity: 1; translate: 0 0; }
}

@media (prefers-reduced-motion: reduce) {
  .rail-slider,
  .rail-step,
  .rail-index,
  .rail-label { transition: none; }
  .stage-swap { animation-duration: 1ms; }
}

@media (max-width: 900px) {
  .workbench {
    flex-direction: column;
    gap: var(--s-3);
    padding: var(--s-2) var(--gutter) var(--s-5);
  }
  .rail-col {
    flex: 0 0 auto;
    gap: var(--s-2);
  }
  .step-rail {
    flex-direction: row;
    overflow-x: auto;
    gap: 6px;
  }
  /* 窄屏时轨道横向排列，滑块改为按 X 移动 */
  .rail-slider {
    left: 2px; right: auto; top: 2px; bottom: 2px;
    width: 0;
    transition:
      transform 520ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)),
      width 380ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
  }
  .rail-step {
    width: auto;
    flex: 0 0 auto;
    align-items: center;
  }
  .rail-summary {
    display: none;
  }
}
</style>
