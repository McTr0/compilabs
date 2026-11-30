use egui_graphs::{Graph, Layout, LayoutState};
use serde::{Deserialize, Serialize};

/// 空布局：不自动改写节点位置（用于保留我们指定的初始坐标）
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LayoutStateFixed;

impl LayoutState for LayoutStateFixed {}

#[derive(Debug, Default)]
pub struct LayoutFixed {
    pub state: LayoutStateFixed,
}

impl Layout<LayoutStateFixed> for LayoutFixed {
    fn next<N, E, Ty, Ix, Dn, De>(&mut self, _g: &mut Graph<N, E, Ty, Ix, Dn, De>, _: &egui::Ui)
    where
        N: Clone,
        E: Clone,
        Ty: petgraph::EdgeType,
        Ix: petgraph::stable_graph::IndexType,
        Dn: egui_graphs::DisplayNode<N, E, Ty, Ix>,
        De: egui_graphs::DisplayEdge<N, E, Ty, Ix, Dn>,
    {
    }

    fn state(&self) -> LayoutStateFixed {
        self.state.clone()
    }

    fn from_state(state: LayoutStateFixed) -> impl Layout<LayoutStateFixed> {
        Self { state }
    }
}

/// 计算DFA图的层次化布局位置
pub fn compute_dfa_layered_positions(
    table: &crate::lexer::DfaTable,
    idx_map: &std::collections::HashMap<u32, petgraph::stable_graph::NodeIndex<u32>>,
    node_radius: f32,
) -> Vec<egui::Pos2> {
    use std::collections::{HashMap, VecDeque};

    // 找到开始状态
    let start_state_id = table
        .rows
        .iter()
        .find(|row| row.is_start)
        .map(|row| row.state_id)
        .unwrap_or(0);

    // BFS计算深度
    let mut depth: HashMap<u32, usize> = HashMap::new();
    let mut queue = VecDeque::new();
    depth.insert(start_state_id, 0);
    queue.push_back(start_state_id);

    while let Some(state_id) = queue.pop_front() {
        let d = depth[&state_id];

        // 找到对应的行
        if let Some(row) = table.rows.iter().find(|r| r.state_id == state_id) {
            for &target in row.transitions.values() {
                if !depth.contains_key(&target) {
                    depth.insert(target, d + 1);
                    queue.push_back(target);
                }
            }
        }
    }

    // 按深度分组
    let mut levels: HashMap<usize, Vec<u32>> = HashMap::new();
    for row in &table.rows {
        let d = *depth.get(&row.state_id).unwrap_or(&0);
        levels.entry(d).or_default().push(row.state_id);
    }

    // 排序每层的状态（按state_id）
    for states in levels.values_mut() {
        states.sort_unstable();
    }

    // 计算位置
    let dx = node_radius.max(1.0) * 12.0;
    let dy = node_radius.max(1.0) * 4.0;

    let mut positions = vec![egui::Pos2::ZERO; table.rows.len()];

    for (d, states) in levels {
        let x = d as f32 * dx;
        let count = states.len() as f32;

        for (i, &state_id) in states.iter().enumerate() {
            let y = (i as f32 - (count - 1.0) * 0.5) * dy;

            // 找到对应的新索引
            if let Some(&new_idx) = idx_map.get(&state_id) {
                let idx = new_idx.index();
                if idx < positions.len() {
                    positions[idx] = egui::Pos2::new(x, y);
                }
            }
        }
    }

    positions
}
