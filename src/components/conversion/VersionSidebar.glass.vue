<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useSidebarSlide } from "../../composables/useSidebarSlide";
import {
  MINECRAFT_VERSIONS,
  groupVersionsByEra,
  type VersionEntry,
} from "../../data/minecraftVersions";

const { t } = useI18n();
const visible = defineModel<boolean>({ required: true });
const props = defineProps<{ selected: string }>();
const emit = defineEmits<{ pick: [entry: VersionEntry] }>();

const {
  onBeforeEnter,
  onEnter,
  onAfterEnter,
  onBeforeLeave,
  onLeave,
  onAfterLeave,
} = useSidebarSlide({ shadow: "-12px 0 36px rgba(var(--ink-rgb), 0.08)" });

const groups = computed(() => groupVersionsByEra(MINECRAFT_VERSIONS));
const selectedEntry = computed(
  () =>
    MINECRAFT_VERSIONS.find((v) => v.label === props.selected) ??
    MINECRAFT_VERSIONS[MINECRAFT_VERSIONS.length - 1],
);

function pick(entry: VersionEntry) {
  emit("pick", entry);
}
</script>

<template>
  <transition name="sidebar-overlay-fade">
    <div
      v-if="visible"
      class="sidebar-overlay"
      @click="visible = false"
      @keydown.esc="visible = false"
    ></div>
  </transition>

  <transition
    :css="false"
    @before-enter="onBeforeEnter"
    @enter="onEnter"
    @after-enter="onAfterEnter"
    @before-leave="onBeforeLeave"
    @leave="onLeave"
    @after-leave="onAfterLeave"
  >
    <aside
      v-if="visible"
      class="sidebar-content version-sidebar"
      @click.stop
      tabindex="-1"
    >
      <div class="sidebar-header">
        <div class="sidebar-header-text">
          <h3>{{ t("conversion.selectVersion") }}</h3>
          <p class="sidebar-hint">
            {{ selectedEntry.label }} ·
            {{ t("conversion.packFormat", { n: selectedEntry.packFormat }) }}
          </p>
        </div>
        <button
          class="sidebar-close"
          @click="visible = false"
          :aria-label="t('common.close')"
        >
          <i class="ri-close-line" aria-hidden="true"></i>
        </button>
      </div>
      <div class="sidebar-body">
        <div v-for="(group, gi) in groups" :key="group.era" class="version-era">
          <div class="version-era-header">
            <span class="version-era-name">{{ t(`conversion.versionEras.${group.era}`) }}</span>
            <span class="version-era-count">{{ group.items.length }}</span>
          </div>
          <div class="version-list">
            <button
              v-for="(v, i) in group.items"
              :key="v.label"
              class="version-row"
              :class="{
                active: v.label === selected,
                'has-status': v.status,
              }"
              :style="{ '--card-delay': `${gi * 40 + i * 16}ms` }"
              @click="pick(v)"
            >
              <div class="version-row-main">
                <span class="version-row-label">{{ v.label }}</span>
                <span class="version-row-meta">{{ t("conversion.packFormat", { n: v.packFormat }) }}</span>
              </div>
              <div class="version-row-tail">
                <span v-if="v.status" class="version-status" :class="`status-${v.status}`">
                  {{ t(`conversion.versionStatus.${v.status}`) }}
                </span>
                <i
                  v-if="v.label === selected"
                  class="ri-check-line version-row-check"
                  aria-hidden="true"
                ></i>
              </div>
            </button>
          </div>
        </div>
      </div>
    </aside>
  </transition>
</template>

<style scoped>
/* .sidebar-overlay 已统一到 shared.css —— 见那里的说明。
   页面级定义会因 scoped 的 data-v 获得更高特异度，留着会盖掉全局那份。 */

/* 几何、底色、边框都来自 shared.css 的 .sidebar-content，这里只留差异 */
.sidebar-content {
  opacity: 1 !important;
  outline: none;
}

.sidebar-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  /* 顶部避开浮动窗口控制按钮（top:10 + ~44px 高）—— 否则关闭键会被那枚胶囊盖住 */
  padding: 56px 22px 14px;
  border-bottom: 1px solid var(--line);
}

.sidebar-header-text h3 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  color: var(--ink);
}

.sidebar-hint {
  margin-top: 4px;
  font-size: 12px;
  color: var(--ink-4);
}

.sidebar-close {
  border: none;
  background: rgba(var(--ink-rgb), 0.06);
  width: 32px;
  height: 32px;
  border-radius: 999px;
  cursor: pointer;
  color: var(--ink-3);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition: background 0.15s ease, color 0.15s ease;
}

.sidebar-close:hover {
  background: rgba(var(--ink-rgb), 0.12);
  color: var(--ink);
}

.sidebar-body {
  flex: 1;
  overflow: auto;
  padding: 12px 14px 20px;
}

.version-era + .version-era {
  margin-top: 14px;
}

.version-era-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 8px 8px;
}

.version-era-name {
  font-size: 12px;
  font-weight: 700;
  color: var(--ink-3);
  letter-spacing: 0.02em;
}

.version-era-count {
  font-size: 11px;
  color: var(--ink-4);
  font-variant-numeric: tabular-nums;
}

.version-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.version-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: var(--r-3);
  /* 侧栏本身是厚玻璃，行用薄玻璃：比侧栏透一点，读作「嵌在侧栏里的玻璃片」 */
  background: var(--glass-thin);
  box-shadow: inset 0 1px 0 var(--glass-edge);
  cursor: pointer;
  text-align: left;
  font-family: inherit;
  transition: border-color 0.15s ease, background 0.15s ease, scale 0.12s ease;
  animation: card-in 0.35s cubic-bezier(0.22, 1, 0.36, 1) both;
  animation-delay: var(--card-delay, 0ms);
}

@keyframes card-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.version-row:hover {
  border-color: var(--line-2);
  background: var(--glass);
}
.version-row:active { scale: 0.985; }

.version-row.active {
  border-color: var(--accent);
  background: var(--accent-soft);
}

.version-row-main {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.version-row-label {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--ink);
}

.version-row-meta {
  font-size: 11.5px;
  color: var(--ink-4);
}

.version-row-tail {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.version-status {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 7px;
  border-radius: 999px;
}

.status-latest {
  background: color-mix(in srgb, var(--accent, var(--ink)) 12%, transparent);
  color: var(--accent, var(--ink));
}

.status-stable {
  background: color-mix(in srgb, var(--ok) 10%, transparent);
  color: var(--ok);
}

.status-beta {
  background: var(--warn-tint);
  color: var(--warn);
}

.version-row-check {
  color: var(--accent, var(--ink));
  font-size: 16px;
}

@media (prefers-reduced-motion: reduce) {
  .version-row {
    animation: none;
  }
}

body.motion-reduced .version-row {
  animation: none;
}
</style>
