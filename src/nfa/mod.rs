//! 逐步 NFA 分裂系统 (HIR 分裂器 / The Splitter)
//!
//! 本模块实现核心的"下一步"逻辑:
//! - 图中边存储为 `Pending(Hir)` (可分裂) 或 `Final(label)`
//! - `next_step()` 每次点击只替换一条 pending 边
//!
//! 公共 API 有意从子模块中重新导出，以保持调用点简洁
//! (例如 `use nfa::{NfaSystem, EdgeState, hir_to_pretty_regex, EPSILON};`)

pub const EPSILON: &str = "ε";

pub mod pretty;
pub mod system;

pub use pretty::{hir_to_pretty_regex, init_pretty_settings, ClassDisplayMode, PrettySettings};
pub use system::{EdgeState, NfaGraph, NfaSystem, NodeData};

// 测试模块已注释掉 - 文件不存在
// #[cfg(test)]
// mod tests;
