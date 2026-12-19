    use super::*;

    /// `cut_gui` 的任务声明：范围覆盖 gui 子树（读 `container/*.png`、写 `sprites/**`），
    /// 与 `invoke_conversion.rs` 里登记的 `TaskType::Hybrid` / `Tier::Surgeon` 一致。
    pub fn decl() -> TaskDecl {
        TaskDecl::new("cut_gui", Tier::Surgeon)
            .reads(ScopeSet::prefix("assets/minecraft/textures/gui"))
            .writes(ScopeSet::prefix("assets/minecraft/textures/gui"))
            .exclusive(true)
    }

    // 以及它的两个助手 `collect_gui_files` / `write_layer_to_dir`（合计 ~90 行）。
    //
    // 它做的是「读 workdir 的 gui 子树 → 建内存包（`MemSource`）→ 跑 `Tx` → 把层写回
    // （`(15,18)`），而批次只能整体喂给旧引擎，`Tx` 形态只在批次之外可用。
    //
    // 步骤」也改成直接跑在驱动自己的 pack 上（`native_run` 里 `pack.tx("cut_gui_direct")`），
    // 于是这层往返**没有任何调用者**，已整体删除。
    //
    // 判据是冻结指纹：改动前后都是 4018 条目 / `0x75bb3260e7f578a6`——少了一趟
    // "序列化到磁盘再读回来"，产物一字未变。
