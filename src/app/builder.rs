use crate::config::DisplayConfig;
use crate::edge::EdgePayload;
use crate::nfa::{hir_to_pretty_regex, EdgeState, NfaSystem};
use crate::node::NodePayload;
use eframe::egui;
use petgraph::stable_graph::StableGraph;
use petgraph::visit::EdgeRef;
use petgraph::Directed;
use std::collections::{HashMap, VecDeque};

use super::compilation_app::MyGraph;

/// 从图配置构建NFA系统
pub fn build_system_from_graph(
    graph_config: &crate::config::NfaGraphConfig,
) -> (NfaSystem, Option<String>) {
    use petgraph::stable_graph::NodeIndex;
    use std::collections::HashMap;

    if graph_config.nodes.is_empty() {
        return (
            NfaSystem::new(),
            Some("No NFA nodes configured".to_string()),
        );
    }

    let mut sys = NfaSystem::new();
    let mut node_map: HashMap<u32, NodeIndex<u32>> = HashMap::new();

    // 创建所有节点
    for node_config in &graph_config.nodes {
        let pos = egui::Pos2::new(node_config.x, node_config.y);

        let idx = if node_config.is_start {
            sys.add_start(pos)
        } else if node_config.is_accept {
            sys.add_accept(pos)
        } else {
            sys.add_node(pos)
        };

        node_map.insert(node_config.id, idx);
    }

    // 创建所有边（作为Final边，不再是Pending）
    for edge_config in &graph_config.edges {
        let Some(&from_idx) = node_map.get(&edge_config.from) else {
            return (
                NfaSystem::new(),
                Some(format!(
                    "Edge references unknown node: {}",
                    edge_config.from
                )),
            );
        };
        let Some(&to_idx) = node_map.get(&edge_config.to) else {
            return (
                NfaSystem::new(),
                Some(format!("Edge references unknown node: {}", edge_config.to)),
            );
        };

        sys.add_final_edge(from_idx, to_idx, &edge_config.label);
    }

    (sys, None)
}

pub fn build_display_graph(system: &NfaSystem, display: &DisplayConfig) -> MyGraph {
    fn unescape_label_for_display(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut it = s.chars().peekable();
        while let Some(ch) = it.next() {
            if ch == '\\' {
                match it.peek().copied() {
                    Some('x') => {
                        out.push('\\');
                        out.push('x');
                        it.next();
                    }
                    Some(next) => {
                        out.push(next);
                        it.next();
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    // 1) Compute a tidy "tree-like" layered layout (x increases with depth).
    let positions = compute_layered_positions(system, display);

    // 2) Convert NfaSystem graph into a StableGraph<NodePayload, EdgePayload> for egui_graphs.
    let mut g: StableGraph<NodePayload, EdgePayload, Directed> = StableGraph::default();
    let mut idx_map: HashMap<
        petgraph::stable_graph::NodeIndex<u32>,
        petgraph::stable_graph::NodeIndex<u32>,
    > = HashMap::new();
    let mut pos_by_new_index: Vec<egui::Pos2> = Vec::new();

    for old_idx in system.graph.node_indices() {
        let data = &system.graph[old_idx];
        let label = if data.is_start {
            "S".to_string()
        } else if data.is_accept {
            format!("Acc{}", old_idx.index())
        } else {
            format!("{}", old_idx.index())
        };

        let new_idx = g.add_node(NodePayload {
            label,
            is_accept: data.is_accept,
        });
        idx_map.insert(old_idx, new_idx);
        pos_by_new_index.push(*positions.get(&old_idx).unwrap_or(&data.pos));
    }

    // Determine the next edge that will be split (first non-stale pending edge in the queue).
    let next_pending = system
        .queue
        .iter()
        .copied()
        .find(|eid| matches!(system.graph.edge_weight(*eid), Some(EdgeState::Pending(_))));

    for eidx in system.graph.edge_indices() {
        let Some((a, b)) = system.graph.edge_endpoints(eidx) else {
            continue;
        };
        let label = match system.graph.edge_weight(eidx) {
            Some(EdgeState::Final(s)) => unescape_label_for_display(s),
            Some(EdgeState::Pending(h)) => hir_to_pretty_regex(h),
            None => continue,
        };

        let payload = EdgePayload {
            label,
            is_next: Some(eidx) == next_pending,
        };

        let Some(na) = idx_map.get(&a).copied() else {
            continue;
        };
        let Some(nb) = idx_map.get(&b).copied() else {
            continue;
        };
        g.add_edge(na, nb, payload);
    }

    // 3) Wrap into egui_graphs::Graph and set locations from our computed positions.
    egui_graphs::to_graph_custom(
        &g,
        move |n| {
            let idx = n.id().index();
            if let Some(p) = pos_by_new_index.get(idx) {
                n.set_location(*p);
            }
        },
        |e| {
            // Use edge payload as its label.
            e.set_label(e.payload().label.clone());
        },
    )
}

fn compute_layered_positions(
    system: &NfaSystem,
    display: &DisplayConfig,
) -> HashMap<petgraph::stable_graph::NodeIndex<u32>, egui::Pos2> {
    let Some(start) = system.start else {
        return HashMap::new();
    };

    // BFS depth from start (outgoing edges)
    let mut depth: HashMap<petgraph::stable_graph::NodeIndex<u32>, usize> = HashMap::new();
    let mut q = VecDeque::new();
    depth.insert(start, 0);
    q.push_back(start);

    while let Some(u) = q.pop_front() {
        let du = depth[&u];
        for edge in system.graph.edges(u) {
            let v = edge.target();
            if !depth.contains_key(&v) {
                depth.insert(v, du + 1);
                q.push_back(v);
            }
        }
    }

    // Group nodes by depth
    let mut levels: HashMap<usize, Vec<petgraph::stable_graph::NodeIndex<u32>>> = HashMap::new();
    for n in system.graph.node_indices() {
        let d = *depth.get(&n).unwrap_or(&0);
        levels.entry(d).or_default().push(n);
    }

    // Stable ordering inside a level based on previous vertical position
    // This prevents nodes from jumping around when new nodes are added.
    for nodes in levels.values_mut() {
        nodes.sort_by(|a, b| {
            let pos_a = system.graph[*a].pos;
            let pos_b = system.graph[*b].pos;
            // Sort by Y first
            pos_a
                .y
                .partial_cmp(&pos_b.y)
                .unwrap_or(std::cmp::Ordering::Equal)
                // Then by X (shouldn't matter much for same layer, but for consistency)
                .then(
                    pos_a
                        .x
                        .partial_cmp(&pos_b.x)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
                // Finally by index to ensure total ordering
                .then(a.index().cmp(&b.index()))
        });
    }

    // Increased spacing factor from 8.0 to 12.0 as requested
    let dx = display.node_radius.max(1.0) * 12.0;
    let dy = display.node_radius.max(1.0) * 4.0;

    let mut pos = HashMap::new();
    for (d, nodes) in levels {
        let x = d as f32 * dx;
        let count = nodes.len() as f32;

        for (i, n) in nodes.into_iter().enumerate() {
            let y = (i as f32 - (count - 1.0) * 0.5) * dy;
            pos.insert(n, egui::Pos2::new(x, y));
        }
    }
    pos
}
