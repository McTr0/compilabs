//! 自定义节点形状模块 - 空心圆节点，标签在圆内
//! 接受态节点显示为双环

use egui::{Color32, FontFamily, FontId, Pos2, Shape, Stroke, Vec2};
use egui_graphs::{DisplayNode, DrawContext, NodeProps};
use petgraph::{graph::IndexType, EdgeType};
use std::sync::RwLock;

/// 全局显示配置
static DISPLAY_SETTINGS: RwLock<DisplaySettings> = RwLock::new(DisplaySettings {
    label_font_scale: 0.5,
    node_radius: 25.0,
});

/// 显示设置
#[derive(Clone, Copy)]
pub struct DisplaySettings {
    pub label_font_scale: f32,
    pub node_radius: f32,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            label_font_scale: 0.5,
            node_radius: 25.0,
        }
    }
}

/// 初始化或更新显示设置
pub fn update_display_settings(settings: DisplaySettings) {
    if let Ok(mut s) = DISPLAY_SETTINGS.write() {
        *s = settings;
    }
}

pub fn init_display_settings(settings: DisplaySettings) {
    update_display_settings(settings)
}

fn get_display_settings() -> DisplaySettings {
    DISPLAY_SETTINGS
        .read()
        .map(|s| *s)
        .unwrap_or(DisplaySettings::default())
}

/// 节点数据载荷 - 包含标签和是否为接受态的信息
#[derive(Clone, Debug)]
pub struct NodePayload {
    pub label: String,
    pub is_accept: bool,
}

/// 空心圆节点形状（接受态显示双环）
#[derive(Clone)]
pub struct HollowCircleNodeShape {
    /// 节点位置
    pub location: Pos2,
    /// 节点标签
    pub label: String,
    /// 是否为接受态
    pub is_accept: bool,
    /// 圆的半径
    pub radius: f32,
    /// 标签字体缩放
    pub font_scale: f32,
    /// 是否被选中
    pub selected: bool,
    /// 是否被拖拽
    pub dragged: bool,
}

impl Default for HollowCircleNodeShape {
    fn default() -> Self {
        let settings = get_display_settings();
        Self {
            location: Pos2::ZERO,
            label: String::new(),
            is_accept: false,
            radius: settings.node_radius,
            font_scale: settings.label_font_scale,
            selected: false,
            dragged: false,
        }
    }
}

impl From<NodeProps<NodePayload>> for HollowCircleNodeShape {
    fn from(props: NodeProps<NodePayload>) -> Self {
        let settings = get_display_settings();
        Self {
            location: props.location(),
            label: props.payload.label.clone(),
            is_accept: props.payload.is_accept,
            radius: settings.node_radius,
            font_scale: settings.label_font_scale,
            selected: props.selected,
            dragged: props.dragged,
        }
    }
}

impl<E: Clone, Ty: EdgeType, Ix: IndexType> DisplayNode<NodePayload, E, Ty, Ix>
    for HollowCircleNodeShape
{
    fn closest_boundary_point(&self, dir: Vec2) -> Pos2 {
        // 返回圆周上距离指定方向最近的点
        self.location + dir.normalized() * self.radius
    }

    fn shapes(&mut self, ctx: &DrawContext<'_>) -> Vec<Shape> {
        let mut shapes = Vec::new();

        // 获取变换后的位置和缩放
        let center = ctx.meta.canvas_to_screen_pos(self.location);
        let radius = ctx.meta.canvas_to_screen_size(self.radius);

        // 确定颜色
        let stroke_color = if self.selected || self.dragged {
            Color32::from_rgb(100, 149, 237) // 高亮蓝色
        } else {
            Color32::from_rgb(70, 70, 70) // 默认深灰色
        };

        let stroke_width = if self.selected || self.dragged {
            3.0
        } else {
            2.0
        };

        // 绘制外圆
        shapes.push(Shape::circle_stroke(
            center,
            radius,
            Stroke::new(stroke_width, stroke_color),
        ));

        // 如果是接受态，绘制内圆（双环效果）
        if self.is_accept {
            let inner_radius = radius - 4.0;
            if inner_radius > 0.0 {
                shapes.push(Shape::circle_stroke(
                    center,
                    inner_radius,
                    Stroke::new(stroke_width, stroke_color),
                ));
            }
        }

        // 绘制圆内的标签
        let font_id = FontId::new(radius * self.font_scale, FontFamily::Proportional);
        let text_color = Color32::from_rgb(50, 50, 50);

        let galley = ctx
            .painter
            .layout_no_wrap(self.label.clone(), font_id, text_color);

        shapes.push(Shape::galley(
            Pos2::new(
                center.x - galley.size().x / 2.0,
                center.y - galley.size().y / 2.0,
            ),
            galley,
            Color32::TRANSPARENT,
        ));

        shapes
    }

    fn update(&mut self, state: &NodeProps<NodePayload>) {
        self.location = state.location();
        self.label = state.payload.label.clone();
        self.is_accept = state.payload.is_accept;
        self.selected = state.selected;
        self.dragged = state.dragged;
    }

    fn is_inside(&self, pos: Pos2) -> bool {
        // 检查点是否在圆内
        (pos - self.location).length() <= self.radius
    }
}
