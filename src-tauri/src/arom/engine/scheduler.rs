use crate::arom::Tier;
use std::collections::{HashMap, HashSet, VecDeque};

pub use crate::arom::engine::conversion_maps::{ConversionMaps, VersionMap};
use std::sync::{Arc, RwLock};
use std::sync::atomic::{AtomicUsize, Ordering};

use rayon::prelude::*;

use crate::arom::engine::error::{EngineError, EngineResult};
use crate::{log_error, log_info, log_warn};

/// 任务类型：`Parallel` 允许同阶段内并发，`Exclusive`/`Hybrid` 串行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskType {
    Parallel,
    Exclusive,
    Hybrid,
}

type TaskFn = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

#[derive(Clone)]
struct Task {
    name: Arc<str>,
    task_type: TaskType,
    tier: Tier,
    task: TaskFn,
}


pub struct Scheduler {
    conversion_maps: ConversionMaps,
    /// 已注册任务的实现表，按名字索引——`execute_version_conversion` 只从这里取任务。
    task_registry: HashMap<String, Task>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            conversion_maps: ConversionMaps::new(),
            task_registry: HashMap::new(),
        }
    }

    pub fn register_task<F>(&mut self, name: &str, task_type: TaskType, tier: Tier, task: F)
    where
        F: Fn() -> Result<(), String> + Send + Sync + 'static,
    {
        let task = Task {
            name: Arc::from(name),
            task_type,
            tier,
            task: Arc::new(task),
        };

        self.task_registry.insert(name.to_string(), task);
    }

    pub fn calculate_path(&self, source: u32, target: u32) -> EngineResult<Vec<(u32, u32)>> {
        let maps = if target >= source {
            &self.conversion_maps.forward
        } else {
            &self.conversion_maps.reverse
        };

        let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(from, to) in maps.keys() {
            graph.entry(from).or_default().push(to);
        }

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut parent: HashMap<u32, u32> = HashMap::new();

        queue.push_back(source);
        visited.insert(source);

        while let Some(current) = queue.pop_front() {
            if current == target {
                let mut path = Vec::new();
                let mut node = target;
                while node != source {
                    let prev = match parent.get(&node) {
                        Some(prev) => *prev,
                        None => {
                            return Err(EngineError::PathNotFound { source, target });
                        }
                    };
                    path.push((prev, node));
                    node = prev;
                }
                path.reverse();
                return Ok(path);
            }

            if let Some(neighbors) = graph.get(&current) {
                for &neighbor in neighbors {
                    if visited.insert(neighbor) {
                        parent.insert(neighbor, current);
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        Err(EngineError::PathNotFound { source, target })
    }

    pub fn get_tasks_for_path(&self, path: &[(u32, u32)]) -> Vec<String> {
        let mut ordered = Vec::new();
        let mut seen = HashSet::new();

        for &(from, to) in path {
            if let Some(tasks) = self.conversion_maps.forward.get(&(from, to)) {
                for task in tasks {
                    if seen.insert(task.clone()) {
                        ordered.push(task.clone());
                    }
                }
            }
            if let Some(tasks) = self.conversion_maps.reverse.get(&(from, to)) {
                for task in tasks {
                    if seen.insert(task.clone()) {
                        ordered.push(task.clone());
                    }
                }
            }
        }

        ordered
    }

    fn get_tasks_for_path_with_rules(&self, path: &[(u32, u32)], target_version: u32) -> Vec<String> {
        let mut ordered = Vec::new();
        let mut seen = HashSet::new();

        for &(from, to) in path {
            if let Some(tasks) = self.conversion_maps.forward.get(&(from, to)) {
                for task in tasks {
                    if from == 9 && to == 12 && target_version > 15 && task == "fix_tabs" {
                        continue;
                    }
                    if seen.insert(task.clone()) {
                        ordered.push(task.clone());
                    }
                }
            }
            if let Some(tasks) = self.conversion_maps.reverse.get(&(from, to)) {
                for task in tasks {
                    if seen.insert(task.clone()) {
                        ordered.push(task.clone());
                    }
                }
            }
        }

        ordered
    }

    pub fn execute_version_conversion(
        &mut self,
        source_version: u32,
        target_version: u32,
        pack_name: &str,
    ) -> EngineResult<()> {
        log_info!(
            "start version conversion: {} -> {}",
            source_version,
            target_version
        );

        let path = self.calculate_path(source_version, target_version)?;
        log_info!("resolved conversion path: {:?}", path);

        let task_names = self.get_tasks_for_path_with_rules(&path, target_version);
        log_info!("tasks selected: {:?}", task_names);

        let filtered_tasks: Vec<Task> = task_names
            .iter()
            .filter_map(|task_name| self.task_registry.get(task_name).cloned())
            .collect();

        let total_tasks = filtered_tasks.len();
        // `pack_name` 只是进度显示用的标签（`ProgressTracker::new`），没有任何任务读它。
        let progress = Arc::new(ProgressTracker::new(total_tasks, pack_name.to_string()));
        // 用引用执行，避免再 clone 一整份 Task 列表
        self.execute_tasks(&filtered_tasks, Some(progress))?;

        Ok(())
    }

    /// 版本对 → 该跑哪些任务（有序名字）。选择逻辑与 [`Self::execute_version_conversion`]
    /// 完全一致（同一对私有方法），只是把「选哪些」与「怎么跑」分开；生产驱动
    /// [`crate::native_run`] 取这份顺序逐任务派发 `Tx`——计划顺序的唯一来源就是这里。
    pub fn plan(&self, source_version: u32, target_version: u32) -> EngineResult<Vec<String>> {
        let path = self.calculate_path(source_version, target_version)?;
        Ok(self.get_tasks_for_path_with_rules(&path, target_version))
    }

    fn execute_tasks(
        &self,
        tasks: &[Task],
        progress: Option<Arc<ProgressTracker>>,
    ) -> EngineResult<()> {
        // 只按 tier 分桶保存引用；Arc<TaskFn>/Arc<str> 保证并行阶段廉价克隆
        let mut eraser: Vec<&Task> = Vec::new();
        let mut architect: Vec<&Task> = Vec::new();
        let mut surgeon: Vec<&Task> = Vec::new();
        let mut closure: Vec<&Task> = Vec::new();

        for task in tasks {
            match task.tier {
                Tier::Eraser => eraser.push(task),
                Tier::Architect => architect.push(task),
                Tier::Surgeon => surgeon.push(task),
                Tier::Closure => closure.push(task),
            }
        }

        self.execute_serial_tier("Eraser", &eraser, progress.clone())?;
        self.execute_parallel_capable_tier("Architect", &architect, false, progress.clone())?;
        self.execute_parallel_capable_tier("Surgeon", &surgeon, true, progress.clone())?;
        self.execute_serial_tier("Closure", &closure, progress.clone())?;

        Ok(())
    }

    fn execute_serial_tier(
        &self,
        tier_name: &'static str,
        tasks: &[&Task],
        progress: Option<Arc<ProgressTracker>>,
    ) -> EngineResult<()> {
        if tasks.is_empty() {
            return Ok(());
        }

        log_info!("tier start [{}], tasks={}", tier_name, tasks.len());
        let mut failures = Vec::new();

        for task in tasks {
            if let Some(progress) = &progress {
                progress.start_task(&task.name);
            }
            if let Err(reason) = (task.task)() {
                let wrapped = EngineError::Task {
                    task: task.name.to_string(),
                    reason,
                }
                .to_string();
                log_error!("{}", wrapped);
                failures.push(wrapped);
            }
            if let Some(progress) = &progress {
                progress.bump(&task.name);
            }
        }

        if failures.is_empty() {
            log_info!("tier done [{}]", tier_name);
            return Ok(());
        }

        Err(EngineError::Tier {
            tier: tier_name,
            failures,
        })
    }

    fn execute_parallel_capable_tier(
        &self,
        tier_name: &'static str,
        tasks: &[&Task],
        use_pool_guard: bool,
        progress: Option<Arc<ProgressTracker>>,
    ) -> EngineResult<()> {
        if tasks.is_empty() {
            return Ok(());
        }

        log_info!("tier start [{}], tasks={}", tier_name, tasks.len());

        // Hybrid 与 Exclusive 仍串行；仅 TaskType::Parallel 并行。
        // pool_guard：并行批持有读锁，随后串行任务持写锁 —— 保证同层
        // 内「先并行、后独占」的 happens-before，而不是保护贴图池本身。
        let (parallel, serial): (Vec<&Task>, Vec<&Task>) = tasks
            .iter()
            .copied()
            .partition(|task| matches!(task.task_type, TaskType::Parallel));

        let mut failures = Vec::new();

        let pool_guard = Arc::new(RwLock::new(()));

        let parallel_failures: Vec<String> = parallel
            .par_iter()
            .filter_map(|task| {
                let started = std::time::Instant::now();
                let run = || (task.task)().map_err(|reason| EngineError::Task {
                    task: task.name.to_string(),
                    reason,
                });

                let result = if use_pool_guard {
                    match pool_guard.read() {
                        Ok(_guard) => run(),
                        Err(_) => Err(EngineError::LockPoisoned("scheduler.texture_pool_guard")),
                    }
                } else {
                    run()
                };
                record_task_time(&task.name, tier_name, started.elapsed(), true);

                if let Some(progress) = &progress {
                    progress.bump(&task.name);
                }

                result.err().map(|e| {
                    let msg = e.to_string();
                    log_error!("{}", msg);
                    msg
                })
            })
            .collect();
        failures.extend(parallel_failures);

        for task in serial {
            let task_name = task.name.as_ref();
            let started = std::time::Instant::now();
            let result = if use_pool_guard {
                match pool_guard.write() {
                    Ok(_guard) => (task.task)(),
                    Err(_) => Err(EngineError::LockPoisoned("scheduler.texture_pool_guard").to_string()),
                }
            } else {
                (task.task)()
            };
            record_task_time(task_name, tier_name, started.elapsed(), false);

            if let Err(reason) = result {
                let wrapped = EngineError::Task {
                    task: task_name.to_string(),
                    reason,
                }
                .to_string();
                log_error!("{}", wrapped);
                failures.push(wrapped);
            }
            if let Some(progress) = &progress {
                progress.bump(task_name);
            }
        }

        if failures.is_empty() {
            log_info!("tier done [{}]", tier_name);
            return Ok(());
        }

        Err(EngineError::Tier {
            tier: tier_name,
            failures,
        })
    }
}

// ── 逐任务耗时记录（性能画像） ───────────────────────────────
//
// 每次转换把每个任务的耗时段记进全局表，转换结束后由 `process_zip_timed` 取走并输出
// top-N。并行任务的时间包含线程争用，衡量的是"墙钟占用"而非纯 CPU 时间。

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskTiming {
    pub task: String,
    pub tier: &'static str,
    pub seconds: f32,
    /// 并行任务的时间含线程争用（墙钟占用），不是纯 CPU 时间。
    pub parallel: bool,
}

lazy_static::lazy_static! {
    static ref TASK_TIMINGS: std::sync::Mutex<Vec<TaskTiming>> =
        std::sync::Mutex::new(Vec::new());
}

/// 记录一个任务的耗时（供 [`take_task_timings`] 汇总）。驱动 `native_run` 按 `plan` 逐任务
/// 派发 `Tx` 时也写同一份记录，否则正向转换的 `task_profile` 恒为空。
pub fn record_task_time(task: &str, tier: &'static str, elapsed: std::time::Duration, parallel: bool) {
    if let Ok(mut list) = TASK_TIMINGS.lock() {
        list.push(TaskTiming {
            task: task.to_string(),
            tier,
            seconds: elapsed.as_secs_f32(),
            parallel,
        });
    }
}

/// 取走并清空本次转换的任务耗时记录（按耗时降序）。
pub fn take_task_timings() -> Vec<TaskTiming> {
    let mut list = match TASK_TIMINGS.lock() {
        Ok(mut l) => std::mem::take(&mut *l),
        Err(_) => Vec::new(),
    };
    list.sort_by(|a, b| b.seconds.partial_cmp(&a.seconds).unwrap_or(std::cmp::Ordering::Equal));
    list
}

struct ProgressTracker {
    total: usize,
    /// Arc-shared so the live-ticker thread can read it without taking the tracker's other locks.
    done: std::sync::Arc<AtomicUsize>,
    /// Instant the current task started executing, `None` between tasks; the live ticker reads
    /// it to compute the fraction. Arc-shared for the same reason as `done`.
    current_started: std::sync::Arc<std::sync::Mutex<Option<std::time::Instant>>>,
    /// Live progress reporter: while a task is in flight, a background thread ticks every `TICK`
    /// ms and emits fractional `Progress: ...` lines. Without it the frontend would only see one
    /// jump per task boundary, which makes the bar feel frozen on large packs.
    live_handle: std::sync::Mutex<Option<LiveHandle>>,
    prefix: String,
}

/// 进度 ticker 的停止信号：`(是否已停止, 唤醒条件变量)`。用 `Condvar::wait_timeout` 代替
/// `sleep`：任务结束时立刻唤醒 ticker 线程，避免 `join()` 白等一个完整的 TICK
/// （每个任务最多 200 ms 的隐性开销）。
type TickerStop = std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>;

struct LiveHandle {
    stop: TickerStop,
    join: Option<std::thread::JoinHandle<()>>,
}

impl ProgressTracker {
    fn new(total: usize, pack_name: String) -> Self {
        let trimmed = pack_name.trim();
        let prefix = if trimmed.is_empty() {
            String::new()
        } else {
            format!("[{}] ", trimmed)
        };
        Self {
            total: total.max(1),
            done: std::sync::Arc::new(AtomicUsize::new(0)),
            current_started: std::sync::Arc::new(std::sync::Mutex::new(None)),
            live_handle: std::sync::Mutex::new(None),
            prefix,
        }
    }

    /// Mark `task_name` as in-flight and start the live ticker.
    /// Called right *before* executing the task so the frontend
    /// sees smooth motion between bumps.
    fn start_task(&self, task_name: &str) {
        if let Ok(mut g) = self.current_started.lock() {
            *g = Some(std::time::Instant::now());
        }
        self.spawn_live_ticker(task_name.to_string());
    }

    fn bump(&self, task_name: &str) {
        self.stop_live_ticker();
        let current = self.done.fetch_add(1, Ordering::SeqCst) + 1;
        // Log every 50th module plus the final one. Repacking alone can emit 1000+ lines in
        // ~1.5s; that flood wastes CPU, bloats the log file and, combined with a parallel
        // batch, starves the WebView2 renderer process (dead buttons / frozen animations
        // during conversion). The live ticker still gives smooth per-200ms feedback.
        if current % 50 == 0 || current == self.total {
            let percent = (current * 100) / self.total;
            log_info!(
                "{}Progress: {}/{} ({}%) - {}",
                self.prefix,
                current,
                self.total,
                percent,
                task_name
            );
        }
    }

    fn stop_live_ticker(&self) {
        let handle = self.live_handle.lock().ok().and_then(|mut g| g.take());
        if let Some(mut h) = handle {
            // 置位 + 唤醒：ticker 若正在 wait_timeout 会立即返回，join 不再等待
            {
                let (lock, cvar) = &*h.stop;
                if let Ok(mut stopped) = lock.lock() {
                    *stopped = true;
                    cvar.notify_all();
                }
            }
            if let Some(j) = h.join.take() {
                let _ = j.join();
            }
        }
    }

    fn spawn_live_ticker(&self, task_name: String) {
        // Stop any in-flight ticker (defensive — start_task should only run between bumps).
        self.stop_live_ticker();

        let stop: TickerStop =
            std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
        let done = std::sync::Arc::clone(&self.done);
        let started = std::sync::Arc::clone(&self.current_started);
        let total = self.total;
        let prefix = self.prefix.clone();
        let stop_clone = stop.clone();

        // We don't know each task's true duration, so we use a conservative 1500 ms estimate.
        // The fractional component is clamped to [0, 0.95] so we never reach the next task
        // boundary — that's the integer bump's job. Wrong estimates only affect the bar's slope.
        const TICK_MS: u64 = 200;
        const ESTIMATED_TASK_MS: u128 = 1500;

        let join = std::thread::Builder::new()
            .name("progress-ticker".into())
            .spawn(move || {
                let (lock, cvar) = &*stop_clone;
                loop {
                    // 可中断等待：stop 时 Condvar 会立刻唤醒，不再睡满 TICK。先查谓词再等待，
                    // 避免"通知发生在未等待期间"造成的丢唤醒。
                    let guard = match lock.lock() {
                        Ok(g) => g,
                        Err(_) => break,
                    };
                    if *guard {
                        break;
                    }
                    let (guard, _timeout) = match cvar
                        .wait_timeout(guard, std::time::Duration::from_millis(TICK_MS))
                    {
                        Ok(pair) => pair,
                        Err(_) => break,
                    };
                    if *guard {
                        break;
                    }
                    drop(guard);

                    let done_now = done.load(Ordering::Relaxed);
                    let elapsed_ms = started
                        .lock()
                        .ok()
                        .and_then(|g| g.map(|i| i.elapsed().as_millis()))
                        .unwrap_or(0);
                    let within = (elapsed_ms as f64 / ESTIMATED_TASK_MS as f64).min(0.95);
                    let fractional = done_now as f64 + within;
                    let percent = ((fractional / total as f64) * 100.0) as u32;
                    log_info!(
                        "{}Progress: {:.1}/{} ({}%) - {}",
                        prefix,
                        fractional,
                        total,
                        percent,
                        task_name
                    );
                }
            })
            .expect("failed to spawn progress ticker thread");

        if let Ok(mut g) = self.live_handle.lock() {
            *g = Some(LiveHandle {
                stop,
                join: Some(join),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `plan()` 只暴露「选哪些任务」，不得改变选择结果：名字非空、无重复、正反向不同。
    #[test]
    fn plan_exposes_the_same_selection_as_execution() {
        let scheduler = Scheduler::new();

        let forward = scheduler.plan(1, 97).expect("plan 1 -> 97");
        assert!(!forward.is_empty(), "1 → 97 应当有任务");
        let mut deduped = forward.clone();
        deduped.sort();
        deduped.dedup();
        assert_eq!(deduped.len(), forward.len(), "计划里不应有重复名字：{forward:?}");

        let reverse = scheduler.plan(97, 1).expect("plan 97 -> 1");
        assert!(!reverse.is_empty(), "97 → 1 应当有任务");
        assert_ne!(forward, reverse, "正向与反向的计划不应相同");
    }

    /// `execute_version_conversion` 必须按阶段分桶执行，而不是按计划顺序、也不是按注册顺序。
    ///
    /// 驱动 `native_run` 自己按计划顺序逐任务派发 `Tx`，Bedrock 边任务仍走本引擎，因此分桶
    /// 语义是本引擎与驱动不同、最容易被无声改掉的地方。用例取 `(1,97)` 计划里阶段不同、且
    /// 计划顺序与阶段顺序相反的三项，并按计划逆序注册，于是"注册顺序"这第三种可能也被排除。
    #[test]
    fn execution_buckets_by_tier_not_by_plan_or_registration_order() {
        let names = [
            "convert_animated_textures",    // Eraser
            "generate_tipped_arrow_images", // Architect
            "fix_ui_survival",              // Surgeon
        ];

        // ① 先钉住计划顺序：必须是 Architect → Surgeon → Eraser（与阶段顺序相反）
        let probe = Scheduler::new();
        let plan = probe.plan(1, 97).expect("plan 1 -> 97");
        let in_plan: Vec<&str> = plan
            .iter()
            .map(String::as_str)
            .filter(|n| names.contains(n))
            .collect();
        assert_eq!(
            in_plan,
            vec![
                "generate_tipped_arrow_images",
                "fix_ui_survival",
                "convert_animated_textures"
            ],
            "计划顺序变了——本用例的判据依赖它与阶段顺序相反"
        );

        let dir = tempfile::tempdir().expect("tempdir");
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));

        let mut scheduler = Scheduler::new();
        // ② 按计划逆序注册（Surgeon → Architect → Eraser）
        for (name, tier) in [
            ("fix_ui_survival", Tier::Surgeon),
            ("generate_tipped_arrow_images", Tier::Architect),
            ("convert_animated_textures", Tier::Eraser),
        ] {
            let log = std::sync::Arc::clone(&log);
            let marker = dir.path().join(format!("{name}.done"));
            scheduler.register_task(name, TaskType::Parallel, tier, move || {
                std::fs::write(&marker, b"done").map_err(|e| e.to_string())?;
                log.lock()
                    .map_err(|_| "log poisoned".to_string())?
                    .push(name.to_string());
                Ok(())
            });
        }

        scheduler
            .execute_version_conversion(1, 97, "bucketing-test")
            .expect("execute_version_conversion");

        // ③ 执行顺序必须是阶段分桶，而不是计划顺序或注册顺序
        let executed = log.lock().expect("log").clone();
        assert_eq!(
            executed,
            vec![
                "convert_animated_textures",
                "generate_tipped_arrow_images",
                "fix_ui_survival"
            ],
            "执行顺序必须是阶段分桶（Eraser → Architect → Surgeon）；实际：{executed:?}"
        );
        for name in names {
            assert!(
                dir.path().join(format!("{name}.done")).exists(),
                "`{name}` 在计划里，必须被执行"
            );
        }
    }

    fn has(map: &VersionMap, key: (u32, u32), task: &str) -> bool {
        map.get(&key)
            .map(|v| v.iter().any(|t| t == task))
            .unwrap_or(false)
    }

    /// (6,7) 升版必须同时登记雪球贴图生成与着色器体系适配——`HashMap::insert` 是覆盖语义，
    /// 拆成两条 insert 会让先写的那条静默失效。
    #[test]
    fn forward_6_to_7_keeps_both_tasks() {
        let maps = ConversionMaps::new();
        assert!(
            has(&maps.forward, (6, 7), "generate_snow_bucket"),
            "(6,7) 丢失 generate_snow_bucket：HashMap::insert 覆盖语义导致任务被吞"
        );
        assert!(
            has(&maps.forward, (6, 7), "adapt_java_shaders"),
            "(6,7) 丢失 adapt_java_shaders"
        );
    }

    /// (7,6) 降版必须保留着色器体系适配：一条空表 insert 会覆盖有效登记。
    #[test]
    fn reverse_7_to_6_keeps_shader_task() {
        let maps = ConversionMaps::new();
        assert!(
            has(&maps.reverse, (7, 6), "adapt_java_shaders"),
            "(7,6) 丢失 adapt_java_shaders：空表 insert 覆盖了有效登记"
        );
    }

    /// (69,64) 逆变换应保留铜材质逆生成：先登记的空表会覆盖它。
    #[test]
    fn reverse_69_to_64_keeps_copper_tasks() {
        let maps = ConversionMaps::new();
        for task in [
            "reverse_generate_copper_ingot",
            "reverse_generate_copper_block",
            "reverse_generate_copper_tools",
            "reverse_generate_copper_armor_models",
        ] {
            assert!(
                has(&maps.reverse, (69, 64), task),
                "(69,64) 丢失 {}",
                task
            );
        }
    }


    /// 关键跨版本区间必须存在登记（空表也算登记，用于“只改 pack_format”的直通段）。
    #[test]
    fn core_segments_are_registered() {
        let maps = ConversionMaps::new();
        for key in [(1, 2), (5, 6), (6, 7), (7, 8), (88, 97), (97, 104), (97, 1000), (104, 1000)] {
            assert!(maps.forward.contains_key(&key), "forward 缺少区间 {:?}", key);
        }
        for key in [(7, 6), (6, 5), (97, 88), (104, 97), (1000, 97), (1000, 104)] {
            assert!(maps.reverse.contains_key(&key), "reverse 缺少区间 {:?}", key);
        }
        assert!(
            has(&maps.forward, (97, 104), "adapt_java_shaders"),
            "26.3 → 26.4 必须走着色器适配"
        );
        assert!(
            has(&maps.reverse, (104, 97), "adapt_java_shaders"),
            "26.4 → 26.3 也必须走着色器适配"
        );
    }

    /// 1.21.4+ 物品模型定义的两个任务必须挂在正确的版本边上，位置有语义：
    /// `generate_item_definitions` 在 `(42,46)`（机制在 46 才诞生，更早的边会写到不存在的
    /// 机制上，更晚的边会漏掉从头升上来的包）；`generate_cit_item_definitions` 在 `(46,55)`
    /// （默认定义已由上一项写好，它在最外层包一个 `select`）。
    ///
    /// 本用例同时钉住"各自只出现一处"：`get_tasks_for_path_with_rules` 按 `seen` 去重，重复
    /// 登记只会让计划里多出永远不生效的死条目。
    #[test]
    fn modern_item_definition_tasks_sit_on_the_right_edges() {
        let maps = ConversionMaps::new();
        assert!(
            has(&maps.forward, (42, 46), "generate_item_definitions"),
            "(42,46) 丢失 generate_item_definitions：物品定义在 46 才诞生，必须挂在这条边"
        );
        assert!(
            has(&maps.forward, (46, 55), "generate_cit_item_definitions"),
            "(46,55) 丢失 generate_cit_item_definitions"
        );

        // 每个任务在整张前向表里**恰好出现一次**（不是"至少一次"）
        for name in [
            "generate_item_definitions",
            "generate_cit_item_definitions",
        ] {
            let edges: Vec<(u32, u32)> = maps
                .forward
                .iter()
                .filter(|(_, tasks)| tasks.iter().any(|t| t == name))
                .map(|(edge, _)| *edge)
                .collect();
            assert_eq!(
                edges.len(),
                1,
                "`{name}` 应当只在一条边上登记，实际在 {edges:?}"
            );
        }
        // 反向：46 之前的边上**一个都不该有**（那是死条目，且会误导）
        for (edge, tasks) in maps.forward.iter() {
            if edge.1 <= 42 {
                assert!(
                    !tasks.iter().any(|t| t.starts_with("generate_item_definition")
                        || t.starts_with("generate_cit_item")),
                    "{edge:?} 不该登记物品定义任务（那是 46 之后的事）"
                );
            }
        }
    }
}
