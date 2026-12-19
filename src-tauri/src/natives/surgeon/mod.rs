//! `natives/surgeon`：Surgeon 级任务：就地修改已有贴图与 UI（含 GUI 切片 `gui_surgeon_tx`）。
//!
//! 模块声明留在 `natives/mod.rs`（用 `#[path]` 指向本目录），`crate::natives::<名字>` 路径不变。
//! 本目录的模块体靠 `use super::*;` 引用 `natives` 的共享项（`Outcome` / `TaskDecl` / `Tx` /
//! `read_dimensions` / 各 `macro_rules!`），而 `super` 在这里指的是本模块——
//! 所以下面这行 `pub use` 必须保留，否则共享项全部解析不到。

#![allow(unused_imports)]
pub use crate::natives::*;

