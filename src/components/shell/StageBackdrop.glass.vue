<script setup lang="ts">
/**
 * 舞台背景 —— 全应用共用的一块「台面」。
 *
 * 所有主页面共用同一块地面，页面切换时背景不动，只有内容在换。
 *
 * 它只做一件事：给玻璃一个可以透的东西。
 *
 * 上一版只有三团很淡的径向光，压得太低 —— 面板盖上去几乎透不出差别，
 * 玻璃读成了一块白板。这一版在径向光之外加了两条斜向光带和一团亮部：
 * 光带有方向、有边（模糊半径比径向渐变小得多），所以玻璃盖上去时
 * 能看出「底下的东西被糊开了」，而不是一片均匀的白。
 *
 * 颜色全部跟着 --accent 走 —— 用户换主题色，背景跟着换。
 */
withDefaults(
  defineProps<{
    /** 加载页过渡时用：false 时整层不可见，true 时淡入 */
    revealed?: boolean;
  }>(),
  { revealed: true },
);
</script>

<template>
  <div class="stage-bg" :class="{ on: revealed }" aria-hidden="true">
    <div class="bg-glow"></div>
    <div class="bg-band band-a"></div>
    <div class="bg-band band-b"></div>
    <div class="bg-orb"></div>
  </div>
</template>

<style scoped>
.stage-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
  /* 与 index.html 加载页、App.vue 的 html/body 同色 —— 三处必须一致，
     否则过渡或页面切换的瞬间会闪一下别的底色 */
  background: var(--bg);
}

/*
 * 底光：三团很淡的径向光，负责把整块底色「养」出一点冷暖，不让它是一张白纸。
 */
.bg-glow {
  position: absolute;
  inset: -10%;
  background:
    radial-gradient(46% 40% at 14% 6%, color-mix(in srgb, var(--accent) 18%, transparent) 0%, transparent 68%),
    radial-gradient(42% 38% at 88% 94%, color-mix(in srgb, var(--accent) 13%, transparent) 0%, transparent 66%),
    radial-gradient(58% 48% at 60% 32%, rgba(255, 255, 255, 0.9) 0%, transparent 70%);
  transition: opacity 900ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
}

/*
 * 光带：两条斜向的色带，角度一致（-12deg），一条压在舞台左上、一条压在右下。
 *
 * 它们是「有形状」的底 —— 模糊半径只有 70px，比径向渐变硬得多，
 * 所以玻璃面板盖上去时，边缘会有一道被糊开的色阶，而不是均匀的白。
 * 两条同向不同位，中间正好空出内容区：卡片落在两条光带之间，
 * 既借到了底，又不会整块被染成强调色。
 */
.bg-band {
  position: absolute;
  border-radius: 999px;
  filter: blur(80px);
  transition: opacity 900ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
}

.band-a {
  left: -10%;
  top: 20%;
  width: 76%;
  height: 26%;
  transform: rotate(-12deg);
  background: color-mix(in srgb, var(--accent) 19%, transparent);
}

.band-b {
  right: -12%;
  bottom: 10%;
  width: 60%;
  height: 22%;
  transform: rotate(-12deg);
  background: color-mix(in srgb, var(--accent) 12%, transparent);
}

/*
 * 亮部：一团偏上的白光。玻璃面板盖在它上面时，上半截透出一点亮，
 * 下半截是底色 —— 面板因此有了「厚度」。没有它，玻璃只是一块灰板。
 */
.bg-orb {
  position: absolute;
  left: 54%;
  top: -22%;
  width: 44%;
  aspect-ratio: 1;
  border-radius: 50%;
  filter: blur(100px);
  background: rgba(255, 255, 255, 0.9);
  transition: opacity 900ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1));
}

/*
 * 深色：亮部要收得很低（近黑底上 7% 的白才读得出「光」），
 * 右下那条换成一点紫，避免深色下满屏都是蓝。
 */
[data-theme='dark'] .bg-glow {
  background:
    radial-gradient(46% 40% at 14% 6%, color-mix(in srgb, var(--accent) 24%, transparent) 0%, transparent 68%),
    radial-gradient(42% 38% at 88% 94%, rgba(120, 92, 255, 0.16) 0%, transparent 66%),
    radial-gradient(58% 48% at 60% 32%, rgba(255, 255, 255, 0.05) 0%, transparent 70%);
}
[data-theme='dark'] .band-a { background: color-mix(in srgb, var(--accent) 26%, transparent); }
[data-theme='dark'] .band-b { background: rgba(120, 92, 255, 0.18); }
[data-theme='dark'] .bg-orb { background: rgba(255, 255, 255, 0.07); }

/* 未显现：整层退到不可见，由父级在合适时机切成 .on */
.stage-bg:not(.on) .bg-glow,
.stage-bg:not(.on) .bg-band,
.stage-bg:not(.on) .bg-orb { opacity: 0; }

@media (prefers-reduced-motion: reduce) {
  .bg-glow, .bg-band, .bg-orb { transition: none; }
}
</style>