//! SmartEdgeShape - 基于 DefaultEdgeShape 的实现

use egui::{
    epaint::{CubicBezierShape, TextShape},
    Color32, FontFamily, FontId, Pos2, Shape, Stroke, Vec2,
};
use egui_graphs::{DisplayEdge, DrawContext, EdgeProps, Node};
use petgraph::{graph::IndexType, EdgeType};
use std::f32::consts::PI;
use std::sync::RwLock;

use crate::edge::EdgePayload;
use crate::node::{HollowCircleNodeShape, NodePayload};

/// 全局边配置
static EDGE_SETTINGS: RwLock<EdgeSettings> = RwLock::new(EdgeSettings {
    width: 2.0,
    tip_size: 15.0,
    curve_size: 20.0,
    loop_size: 3.0,
    label_size: 14.0,
    next_edge_color: Color32::YELLOW,
});

/// 边设置
#[derive(Clone, Copy)]
pub struct EdgeSettings {
    pub width: f32,
    pub tip_size: f32,
    pub curve_size: f32,
    pub loop_size: f32,
    pub label_size: f32,
    pub next_edge_color: Color32,
}

impl Default for EdgeSettings {
    fn default() -> Self {
        Self {
            width: 2.0,
            tip_size: 15.0,
            curve_size: 20.0,
            loop_size: 3.0,
            label_size: 14.0,
            next_edge_color: Color32::YELLOW,
        }
    }
}

/// 初始化或更新边设置
pub fn update_edge_settings(settings: EdgeSettings) {
    if let Ok(mut s) = EDGE_SETTINGS.write() {
        *s = settings;
    }
}

pub fn init_edge_settings(settings: EdgeSettings) {
    update_edge_settings(settings)
}

fn get_edge_settings() -> EdgeSettings {
    EDGE_SETTINGS
        .read()
        .map(|s| *s)
        .unwrap_or(EdgeSettings::default())
}

/// SmartEdgeShape - 基于 DefaultEdgeShape 的实现
#[derive(Clone, Debug)]
pub struct SmartEdgeShape {
    pub order: usize,
    pub selected: bool,
    pub is_next: bool,
    pub width: f32,
    pub tip_size: f32,
    pub tip_angle: f32,
    pub curve_size: f32,
    pub loop_size: f32,
    pub label_size: f32,
    pub label_text: String,
}

impl Default for SmartEdgeShape {
    fn default() -> Self {
        let settings = get_edge_settings();
        Self {
            order: 0,
            selected: false,
            is_next: false,
            width: settings.width,
            tip_size: settings.tip_size,
            tip_angle: PI / 6.0,
            curve_size: settings.curve_size,
            loop_size: settings.loop_size,
            label_size: settings.label_size,
            label_text: String::new(),
        }
    }
}

impl From<EdgeProps<EdgePayload>> for SmartEdgeShape {
    fn from(props: EdgeProps<EdgePayload>) -> Self {
        Self {
            order: props.order,
            selected: props.selected,
            is_next: props.payload.is_next,
            label_text: props.label.clone(),
            ..Default::default()
        }
    }
}

impl<Ty: EdgeType, Ix: IndexType>
    DisplayEdge<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape> for SmartEdgeShape
{
    fn shapes(
        &mut self,
        start: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        end: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        ctx: &DrawContext<'_>,
    ) -> Vec<Shape> {
        let mut res = Vec::new();

        let settings = get_edge_settings();

        // 仅高亮显示边线/箭头，不包括标签文本
        let edge_color = if self.selected {
            Color32::from_rgb(100, 149, 237)
        } else if self.is_next {
            // 高亮显示即将分裂的边
            settings.next_edge_color
        } else {
            Color32::from_rgb(128, 128, 128)
        };

        let label_color = if self.selected {
            Color32::from_rgb(100, 149, 237)
        } else {
            Color32::from_rgb(128, 128, 128)
        };

        let stroke = Stroke::new(self.width, edge_color);

        let is_loop = start.id() == end.id();
        let label_visible = !self.label_text.is_empty();

        let start_loc = start.location();
        let end_loc = end.location();

        let dir = if is_loop {
            Vec2::new(-1.0, 0.0)
        } else {
            (end_loc - start_loc).normalized()
        };

        // 计算连接点 - 使用节点位置和半径计算
        let radius = start.display().radius;
        let start_connector = start_loc + dir * radius;
        let end_connector = if is_loop {
            start_loc - dir * radius
        } else {
            let end_radius = end.display().radius;
            end_loc - dir * end_radius
        };

        let start_screen = ctx.meta.canvas_to_screen_pos(start_connector);
        let end_screen = ctx.meta.canvas_to_screen_pos(end_connector);
        let tip_size = ctx.meta.canvas_to_screen_size(self.tip_size);

        if is_loop {
            // 自环
            let node_radius = (start_connector - start_loc).length();
            let loop_shapes = self.draw_loop(
                ctx.meta.canvas_to_screen_pos(start_loc),
                ctx.meta.canvas_to_screen_size(node_radius),
                self.loop_size,
                stroke,
                tip_size,
                edge_color,
            );
            res.extend(loop_shapes.clone());

            if label_visible {
                if let Some(first) = loop_shapes.first() {
                    let anchor = self.get_shape_anchor(first, start_screen, end_screen);
                    let size = ctx.meta.canvas_to_screen_size(self.label_size);
                    res.push(self.draw_label(ctx, size, label_color, anchor));
                }
            }
        } else {
            // 方法2：在屏幕坐标下绘制曲线时，控制点偏移也必须按缩放转换到屏幕单位，
            // 否则画布缩放会导致相对曲率变化。
            let curve_size_screen = ctx.meta.canvas_to_screen_size(self.curve_size);
            let curved_shapes = self.draw_curved(
                start_screen,
                end_screen,
                curve_size_screen,
                stroke,
                tip_size,
                edge_color,
            );
            res.extend(curved_shapes.clone());

            if label_visible {
                if let Some(first) = curved_shapes.first() {
                    let anchor = self.get_shape_anchor(first, start_screen, end_screen);
                    let size = ctx.meta.canvas_to_screen_size(self.label_size);
                    res.push(self.draw_label(ctx, size, label_color, anchor));
                }
            }
        }

        res
    }

    fn update(&mut self, state: &EdgeProps<EdgePayload>) {
        self.order = state.order;
        self.selected = state.selected;
        self.is_next = state.payload.is_next;
        self.label_text = state.label.clone();
    }

    fn is_inside(
        &self,
        start: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        end: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        pos: Pos2,
    ) -> bool {
        let is_loop = start.id() == end.id();
        let is_curved = self.order > 0;

        if is_loop {
            self.is_inside_loop(start, pos)
        } else if is_curved {
            self.is_inside_curve(start, end, pos)
        } else {
            self.is_inside_line(start, end, pos)
        }
    }
}

impl SmartEdgeShape {
    fn draw_straight(
        &self,
        start: Pos2,
        end: Pos2,
        stroke: Stroke,
        tip_size: f32,
        color: Color32,
    ) -> Vec<Shape> {
        let mut shapes = Vec::new();
        shapes.push(Shape::line_segment([start, end], stroke));

        let dir = (end - start).normalized();
        shapes.push(self.draw_arrow_tip(end, dir, tip_size, color));

        shapes
    }

    fn draw_curved(
        &self,
        start: Pos2,
        end: Pos2,
        curve_size: f32,
        stroke: Stroke,
        tip_size: f32,
        color: Color32,
    ) -> Vec<Shape> {
        let mut shapes = Vec::new();

        let diff = end - start;
        let distance = diff.length();

        // 处理零长度情况，回退到直线
        if distance < 0.001 {
            return self.draw_straight(start, end, stroke, tip_size, color);
        }

        let dir = diff / distance;
        let perpendicular = Vec2::new(-dir.y, dir.x);

        // 偏移量（屏幕单位）：curve_size 已按缩放转换为 screen size
        let curve_offset = -curve_size * (self.order + 1) as f32;

        // 原始实现：两个控制点都在中点位置
        let mid = Pos2::new((start.x + end.x) / 2.0, (start.y + end.y) / 2.0);
        let control1 = mid + perpendicular * curve_offset;
        let control2 = mid + perpendicular * curve_offset;

        let curve = CubicBezierShape::from_points_stroke(
            [start, control1, control2, end],
            false,
            Color32::TRANSPARENT,
            stroke,
        );
        shapes.push(Shape::CubicBezier(curve));

        // 箭头方向沿曲线末端切线
        let curve_end_dir = (end - control2).normalized();
        shapes.push(self.draw_arrow_tip(end, curve_end_dir, tip_size, color));

        shapes
    }

    fn draw_loop(
        &self,
        center: Pos2,
        node_size: f32,
        loop_size: f32,
        stroke: Stroke,
        tip_size: f32,
        color: Color32,
    ) -> Vec<Shape> {
        let mut shapes = Vec::new();

        // 原始实现: 交点角度 = 45°
        let center_horizon_angle = PI / 4.0;
        let y_intersect = center.y - node_size * center_horizon_angle.sin();

        // 起点: 左上方 45°
        let edge_start = Pos2::new(
            center.x - node_size * center_horizon_angle.cos(),
            y_intersect,
        );
        // 终点: 右上方 45°
        let edge_end = Pos2::new(
            center.x + node_size * center_horizon_angle.cos(),
            y_intersect,
        );

        // loop_size 包含 order 的偏移
        let param = self.order as f32;
        let actual_loop_size = node_size * (loop_size + param);

        // 控制点1: 左上角
        let control_point1 = Pos2::new(center.x - actual_loop_size, center.y - actual_loop_size);
        // 控制点2: 右上角
        let control_point2 = Pos2::new(center.x + actual_loop_size, center.y - actual_loop_size);

        // 曲线方向: edge_end → control1 → control2 → edge_start
        let curve = CubicBezierShape::from_points_stroke(
            [edge_start, control_point1, control_point2, edge_end],
            false,
            Color32::TRANSPARENT,
            stroke,
        );
        shapes.push(Shape::CubicBezier(curve));

        // 箭头指向 edge_start
        let arrow_dir = (edge_end - control_point2).normalized();
        shapes.push(self.draw_arrow_tip(edge_end, arrow_dir, tip_size, color));

        shapes
    }

    fn draw_arrow_tip(&self, tip: Pos2, dir: Vec2, size: f32, color: Color32) -> Shape {
        let angle = self.tip_angle;

        let left = Vec2::new(
            dir.x * angle.cos() - dir.y * angle.sin(),
            dir.x * angle.sin() + dir.y * angle.cos(),
        );
        let right = Vec2::new(
            dir.x * angle.cos() + dir.y * angle.sin(),
            -dir.x * angle.sin() + dir.y * angle.cos(),
        );

        let left_point = tip - left * size;
        let right_point = tip - right * size;

        Shape::convex_polygon(vec![tip, left_point, right_point], color, Stroke::NONE)
    }

    fn draw_label(&self, ctx: &DrawContext<'_>, size: f32, color: Color32, anchor: Pos2) -> Shape {
        let galley = ctx.painter.layout_no_wrap(
            self.label_text.clone(),
            FontId::new(size.max(10.0), FontFamily::Monospace),
            color,
        );

        let label_width = galley.rect.width();
        let label_height = galley.rect.height();
        let pos = Pos2::new(anchor.x - label_width / 2.0, anchor.y - label_height);

        TextShape::new(pos, galley, color).into()
    }

    fn get_shape_anchor(&self, shape: &Shape, start: Pos2, end: Pos2) -> Pos2 {
        match shape {
            Shape::CubicBezier(cubic) => Self::median_point(cubic),
            Shape::LineSegment { points, .. } => {
                (*points.first().unwrap() + points.last().unwrap().to_vec2()) / 2.0
            }
            _ => Pos2::new((start.x + end.x) / 2.0, (start.y + end.y) / 2.0),
        }
    }

    fn median_point(curve: &CubicBezierShape) -> Pos2 {
        let flattened = curve.flatten(Some(1.0_f32));
        *flattened.get(flattened.len() / 2).unwrap_or(&Pos2::ZERO)
    }

    fn is_inside_loop<Ty: EdgeType, Ix: IndexType>(
        &self,
        node: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        pos: Pos2,
    ) -> bool {
        let node_radius = node.display().radius;
        let center = node.location();
        let radius = node_radius + self.loop_size * 10.0;
        let loop_center = Pos2::new(center.x, center.y - radius);
        let dist = (pos - loop_center).length();
        (dist - radius).abs() < self.width * 2.0
    }

    fn is_inside_line<Ty: EdgeType, Ix: IndexType>(
        &self,
        start: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        end: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        pos: Pos2,
    ) -> bool {
        distance_segment_to_point(start.location(), end.location(), pos) <= self.width * 2.0
    }

    fn is_inside_curve<Ty: EdgeType, Ix: IndexType>(
        &self,
        start: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        end: &Node<NodePayload, EdgePayload, Ty, Ix, HollowCircleNodeShape>,
        pos: Pos2,
    ) -> bool {
        let dir = (end.location() - start.location()).normalized();
        let perpendicular = Vec2::new(-dir.y, dir.x);
        let offset = self.order as f32 * self.curve_size;

        let start_pt = start.location();
        let end_pt = end.location();
        let mid = Pos2::new((start_pt.x + end_pt.x) / 2.0, (start_pt.y + end_pt.y) / 2.0);
        let control = mid + perpendicular * offset;

        let curve = CubicBezierShape::from_points_stroke(
            [start_pt, control, control, end_pt],
            false,
            Color32::TRANSPARENT,
            Stroke::new(self.width, Color32::default()),
        );

        is_point_on_curve(pos, &curve, self.width * 2.0)
    }
}

fn distance_segment_to_point(a: Pos2, b: Pos2, point: Pos2) -> f32 {
    let ac = point - a;
    let ab = b - a;

    let d = a + proj(ac, ab);
    let ad = d - a;

    let k = if ab.x.abs() > ab.y.abs() {
        if ab.x != 0.0 {
            ad.x / ab.x
        } else {
            0.0
        }
    } else {
        if ab.y != 0.0 {
            ad.y / ab.y
        } else {
            0.0
        }
    };

    if k <= 0.0 {
        (point - a).length()
    } else if k >= 1.0 {
        (point - b).length()
    } else {
        (point - d).length()
    }
}

fn proj(a: Vec2, b: Vec2) -> Vec2 {
    let dot = b.dot(b);
    if dot == 0.0 {
        Vec2::ZERO
    } else {
        let k = a.dot(b) / dot;
        Vec2::new(k * b.x, k * b.y)
    }
}

fn is_point_on_curve(point: Pos2, curve: &CubicBezierShape, tolerance: f32) -> bool {
    for p in curve.flatten(Some(1.0_f32)) {
        if p.distance(point) < tolerance {
            return true;
        }
    }
    false
}
