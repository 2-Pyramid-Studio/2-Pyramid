/**
 * 用交叉淡化执行一次 DOM 变更。**雾面玻璃的主题切换与 OOBE 步骤切换共用这一条路径。**
 *
 * 两处共用不是图省事：动效语言只有一条，用户在首页学到的「切换长什么样」
 * 必须在 OOBE 里同样成立。各自实现一套迟早会走偏。
 *
 * 时长与曲线写在 shared.css 的 `::view-transition-old/new(root)` 上，
 * 任何 `startViewTransition` 调用都会自动拿到同一套淡化，不需要在这里传样式。
 * 经典纸墨风格仍走 useTheme 里的墨水揭示（revealInk）。
 *
 * @param commit   真正改 DOM 的那一步
 * @param onFallback 不支持 View Transitions 时的回落；不给就直接改
 */
export function revealSoft(commit: () => void, onFallback?: () => void) {
  const reduced =
    document.body.classList.contains('motion-reduced') ||
    window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;

  const start = (
    document as Document & {
      startViewTransition?: (cb: () => void) => {
        ready?: Promise<void>;
        finished: Promise<void>;
      };
    }
  ).startViewTransition;

  if (reduced || typeof start !== 'function') {
    onFallback?.();
    commit();
    return;
  }

  // 快照期间把光标也冻住，避免动画中途 hover 改了底色
  const root = document.documentElement;
  root.classList.add('theme-inking');

  // 过渡可能在回调跑起来之前就被中止（文档隐藏、渲染被抑制），
  // 那时主题不会自己换过去 —— 所以记住回调有没有跑过，没跑就补上。
  let committed = false;
  const runCommit = () => {
    if (committed) return;
    committed = true;
    commit();
  };

  const transition = start.call(document, runCommit);

  // ready 在过渡被跳过/中止时也会 reject，而且没人接 —— 漏成一条未捕获的
  // Promise 错误。这里接住它：动画本身没有「失败」可言，主题照常换。
  transition.ready?.catch(() => {});

  transition.finished
    .catch(() => {
      // 中止时 finished 会 reject：主题补上（若回调还没跑），并且不把这次
      // reject 漏成一条未捕获的 Promise 错误。
      runCommit();
    })
    .finally(() => {
      root.classList.remove('theme-inking');
    });
}
