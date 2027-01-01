<template>
  <transition name="sidebar-overlay-fade">
    <div v-if="visible" class="sidebar-overlay" @click="visible = false"></div>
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
    <aside v-if="visible" class="sidebar-content size-panel" @click.stop tabindex="-1">
      <div class="panel-header">
        <h2 class="panel-title">{{ t('dialog.itemSize.title') }}</h2>
      </div>

      <div class="panel-body">
        <div class="search-bar-container">
          <div class="search-input-wrapper">
            <i class="ri-search-line search-icon"></i>
            <input
              v-model="searchText"
              class="search-input"
              :placeholder="t('dialog.itemSize.searchPlaceholder')"
            />
          </div>
        </div>

        <div class="items-list-container">
          <div v-if="filteredZoomInItems.length > 0" class="category-section">
            <h3 class="category-title">{{ t('dialog.itemSize.enlarge') }}</h3>
            <div class="items-grid">
              <div v-for="item in filteredZoomInItems" :key="item" class="item-row">
                <span class="item-id">{{ item }}</span>
                <div class="controls">
                  <div class="control-group">
                    <label>{{ t('dialog.itemSize.handheld') }}</label>
                    <select v-model="settings.big_item[item].handheld_scale" class="scale-select">
                      <option v-for="s in scales" :key="s" :value="s">{{ s }}</option>
                    </select>
                  </div>
                  <div class="control-group">
                    <label>{{ t('dialog.itemSize.dropped') }}</label>
                    <select v-model="settings.big_item[item].dropped_scale" class="scale-select">
                      <option v-for="s in scales" :key="s" :value="s">{{ s }}</option>
                    </select>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div v-if="filteredZoomOutItems.length > 0" class="category-section">
            <h3 class="category-title">{{ t('dialog.itemSize.shrink') }}</h3>
            <div class="items-grid">
              <div v-for="item in filteredZoomOutItems" :key="item" class="item-row">
                <span class="item-id">{{ item }}</span>
                <div class="controls">
                  <label class="checkbox-container">
                    <input type="checkbox" v-model="settings.small_item[item].should_shrink" />
                    <span class="checkmark"></span>
                    {{ t('dialog.itemSize.enableShrink') }}
                  </label>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="panel-footer">
        <div class="footer-btns">
          <button
            class="primary-btn"
            :disabled="isSaving"
            @click="saveAndClose"
          >
            <i class="ri-save-line" v-if="!isSaving"></i>
            <i class="ri-loader-4-line spin" v-else></i>
            {{ isSaving ? t('common.saving') : t('common.save') }}
          </button>
          <button class="ghost-btn back-btn" @click="visible = false">
            <i class="ri-arrow-go-back-line"></i>
            <span>{{ t('common.back') }}</span>
          </button>
        </div>
      </div>
    </aside>
  </transition>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, reactive } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { message } from '@tauri-apps/plugin-dialog';
import { useSidebarSlide } from '../composables/useSidebarSlide';

const { t } = useI18n();

const visible = defineModel<boolean>({ required: true });

const props = defineProps<{
  projectName: string
}>();

const {
  onBeforeEnter,
  onEnter,
  onAfterEnter,
  onBeforeLeave,
  onLeave,
  onAfterLeave,
} = useSidebarSlide({ shadow: '-12px 0 36px rgba(var(--ink-rgb), 0.08)' });

const searchText = ref('');
const isSaving = ref(false);
const scales = ["1x", "2x", "3x", "4x"];

const zoomInItemsList = [
  "anvil", "book", "chipped_anvil", "cobweb", "compass",
  "damaged_anvil", "elytra", "enchanted_golden_apple",
  "enchanting_table", "ender_pearl", "experience_bottle", "firework_rocket",
  "golden_apple", "golden_axe", "handheld_rod",
  "netherite_sword", "player_head", "slime_ball",
  "splash_potion", "totem_of_undying", "trident", "water_bucket"
];

const zoomOutItemsList = ["block", "generated", "handheld", "shield", "shield_blocking"];

const settings = reactive<{
  big_item: Record<string, { type: string, handheld_scale: string, dropped_scale: string }>,
  small_item: Record<string, { type: string, should_shrink: boolean }>
}>({
  big_item: {},
  small_item: {}
});

zoomInItemsList.forEach(item => {
  settings.big_item[item] = { type: 'zoom_in', handheld_scale: '1x', dropped_scale: '1x' };
});
zoomOutItemsList.forEach(item => {
  settings.small_item[item] = { type: 'zoom_out', should_shrink: false };
});

const filteredZoomInItems = computed(() => {
  if (!searchText.value) return zoomInItemsList;
  return zoomInItemsList.filter(item => item.toLowerCase().includes(searchText.value.toLowerCase()));
});

const filteredZoomOutItems = computed(() => {
  if (!searchText.value) return zoomOutItemsList;
  return zoomOutItemsList.filter(item => item.toLowerCase().includes(searchText.value.toLowerCase()));
});

const loadSettings = async () => {
  try {
    const data = await invoke<any>('get_overlay_json', { projectName: props.projectName });
    if (data.big_item) {
      Object.keys(data.big_item).forEach(key => {
        if (settings.big_item[key]) {
          settings.big_item[key].handheld_scale = data.big_item[key].handheld_scale || '1x';
          settings.big_item[key].dropped_scale = data.big_item[key].dropped_scale || '1x';
        }
      });
    }
    if (data.small_item) {
      Object.keys(data.small_item).forEach(key => {
        if (settings.small_item[key]) {
          settings.small_item[key].should_shrink = !!data.small_item[key].should_shrink;
        }
      });
    }
  } catch (error) {
    console.error('加载设置失败:', error);
  }
};

const saveAndClose = async () => {
  isSaving.value = true;
  try {
    const finalSettings: any = {};

    const bigItems: any = {};
    zoomInItemsList.forEach(item => {
      const s = settings.big_item[item];
      if (s.handheld_scale !== '1x' || s.dropped_scale !== '1x') {
        bigItems[item] = { ...s };
      }
    });
    if (Object.keys(bigItems).length > 0) finalSettings.big_item = bigItems;

    const smallItems: any = {};
    zoomOutItemsList.forEach(item => {
      const s = settings.small_item[item];
      if (s.should_shrink) {
        smallItems[item] = { ...s };
      }
    });
    if (Object.keys(smallItems).length > 0) finalSettings.small_item = smallItems;

    // Get current overlay.json to merge
    const currentData = await invoke<any>('get_overlay_json', { projectName: props.projectName });
    const mergedData = { ...currentData, ...finalSettings };

    // Replace big_item/small_item specifically
    mergedData.big_item = finalSettings.big_item;
    mergedData.small_item = finalSettings.small_item;

    await invoke('save_overlay_json', {
      projectName: props.projectName,
      data: mergedData
    });

    await message(t('dialog.itemSize.saved'), { title: t('dialog.itemSize.success'), kind: 'info' });
    visible.value = false;
  } catch (error) {
    console.error('保存失败:', error);
    await message(t('dialog.itemSize.saveFailed', { error }), { title: t('dialog.itemSize.error'), kind: 'error' });
  } finally {
    isSaving.value = false;
  }
};

onMounted(() => {
  loadSettings();
});
</script>

<style scoped>
/* 对齐转换页版本选择器 */
/* .sidebar-overlay 已统一到 shared.css —— 见那里的说明。
   页面级定义会因 scoped 的 data-v 获得更高特异度，留着会盖掉全局那份。 */

.size-panel.sidebar-content {
  position: fixed;
  top: 0;
  right: 0;
  width: min(520px, 94vw);
  height: 100vh;
  z-index: 201;
  /* 玻璃面（厚）来自 shared.css 的 .sidebar-content，这里不盖掉它 */
  display: flex;
  flex-direction: column;
  overflow: hidden;
  outline: none;
  opacity: 1 !important;
  transform: translateX(100%);
  box-shadow: -12px 0 36px rgba(var(--ink-rgb), 0.08);
  will-change: transform, box-shadow;
}

.panel-header {
  /* 顶部避开浮动窗口控制按钮 */
  padding: 56px 1.5rem 1rem;
  border-bottom: 1px solid var(--line);
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-shrink: 0;
}

.panel-title {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--ink);
}

.panel-body {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 24px;
  min-height: 0;
}

.search-bar-container {
  position: sticky;
  top: 0;
  /* 吸顶时要有自己的面，否则下面的行会从它底下透出来 */
  background: var(--glass-thick);
  -webkit-backdrop-filter: var(--blur-thick);
  backdrop-filter: var(--blur-thick);
  z-index: 10;
  padding-bottom: 12px;
}

.search-input-wrapper {
  position: relative;
}

.search-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--ink-4);
}

.search-input {
  width: 100%;
  padding: 10px 12px 10px 36px;
  border-radius: var(--r-2);
  border: 1px solid var(--line-2);
  background: rgba(var(--ink-rgb), 0.05);
  color: var(--ink);
  font-family: inherit;
  font-size: 13px;
  outline: none;
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}
.search-input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}

.category-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.category-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--ink);
  margin: 0;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--line);
}

.items-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 12px;
}

.item-row {
  background: rgba(var(--ink-rgb), 0.04);
  border: 1px solid var(--line);
  border-radius: var(--r-3);
  padding: 12px 16px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  transition: background 0.2s ease, border-color 0.2s ease;
}

.item-row:hover {
  background: rgba(var(--ink-rgb), 0.07);
  border-color: var(--line-2);
}

.item-id {
  font-family: var(--font-mono);
  font-size: 13px;
  color: var(--ink-2);
  font-weight: 600;
}

.controls {
  display: flex;
  gap: 12px;
}

.control-group {
  display: flex;
  align-items: center;
  gap: 6px;
}

.control-group label {
  font-size: 11px;
  font-weight: 700;
  color: var(--ink-4);
  text-transform: uppercase;
}

.scale-select {
  padding: 4px 8px;
  border-radius: var(--r-2);
  border: 1px solid var(--line-2);
  background: rgba(var(--ink-rgb), 0.05);
  color: var(--ink);
  font-family: inherit;
  font-size: 12px;
  cursor: pointer;
}

.checkbox-container {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--ink-2);
  cursor: pointer;
}

.panel-footer {
  padding: 12px 1.5rem;
  border-top: 1px solid var(--line);
  display: flex;
  justify-content: flex-end;
  align-items: center;
  flex-shrink: 0;
}

.footer-btns {
  display: flex;
  gap: 8px;
  align-items: center;
}

/* .primary-btn / .ghost-btn 都由 shared.css 提供，这里不再覆盖 ——
   页面级的「墨线边框 + 硬投影 + 下沉」是上一条语言的东西。 */

.spin {
  animation: ri-spin 1s linear infinite;
}

@keyframes ri-spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

/* @keyframes overlay-fade 已删除：模板用的是 <transition name="sidebar-overlay-fade">，
   那是 App.vue 的过渡类，和这个 keyframes 无关 —— 它没有任何引用方。 */
</style>
