//! Node 模块
//!
//! 用于图形可视化的节点形状和载荷

mod payload;
mod shape;

// NodePayload 定义在 shape.rs 中
pub use shape::{
    init_display_settings, update_display_settings, DisplaySettings, HollowCircleNodeShape,
    NodePayload,
};
