use std::collections::VecDeque;

use egui::Pos2;
use petgraph::stable_graph::{EdgeIndex, NodeIndex, StableGraph};
use petgraph::Directed;
use regex_syntax::hir::{Class, Hir, HirKind, Repetition};

use super::{hir_to_pretty_regex, EPSILON};

#[derive(Clone, Debug)]
pub struct NodeData {
    pub pos: Pos2,
    pub is_start: bool,
    pub is_accept: bool,
}

#[derive(Clone, Debug)]
pub enum EdgeState {
    Pending(Hir),
    Final(String),
}

pub type NfaGraph = StableGraph<NodeData, EdgeState, Directed, u32>;

#[derive(Clone, Debug, Default)]
pub struct NfaSystem {
    pub graph: NfaGraph,
    pub start: Option<NodeIndex<u32>>,
    pub accepts: Vec<NodeIndex<u32>>,
    pub queue: VecDeque<EdgeIndex<u32>>,
    /// 映射：NFA 节点索引 -> 规则 ID（用于DFA转换时识别Token类型）
    pub accept_mapping: std::collections::HashMap<NodeIndex<u32>, usize>,
}

impl NfaSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, pos: Pos2) -> NodeIndex<u32> {
        self.graph.add_node(NodeData {
            pos,
            is_start: false,
            is_accept: false,
        })
    }

    pub fn add_start(&mut self, pos: Pos2) -> NodeIndex<u32> {
        let idx = self.graph.add_node(NodeData {
            pos,
            is_start: true,
            is_accept: false,
        });
        self.start = Some(idx);
        idx
    }

    pub fn add_accept(&mut self, pos: Pos2) -> NodeIndex<u32> {
        let idx = self.graph.add_node(NodeData {
            pos,
            is_start: false,
            is_accept: true,
        });
        self.accepts.push(idx);
        idx
    }

    pub fn add_pending_edge(
        &mut self,
        s: NodeIndex<u32>,
        t: NodeIndex<u32>,
        h: Hir,
    ) -> EdgeIndex<u32> {
        let idx = self.graph.add_edge(s, t, EdgeState::Pending(h));
        self.queue.push_back(idx);
        idx
    }

    pub fn add_final_edge(
        &mut self,
        s: NodeIndex<u32>,
        t: NodeIndex<u32>,
        label: &str,
    ) -> EdgeIndex<u32> {
        self.graph
            .add_edge(s, t, EdgeState::Final(label.to_string()))
    }

    fn add_edge_from_hir(&mut self, s: NodeIndex<u32>, t: NodeIndex<u32>, mut hir: Hir) {
        // 规范化处理，移除不影响可见标签的包装器
        loop {
            match hir.kind() {
                HirKind::Capture(c) => hir = (*c.sub).clone(),
                HirKind::Concat(subs) if subs.len() == 1 => hir = subs[0].clone(),
                HirKind::Alternation(subs) if subs.len() == 1 => hir = subs[0].clone(),
                _ => break,
            }
        }

        match hir.kind() {
            HirKind::Empty | HirKind::Look(_) => {
                self.add_final_edge(s, t, EPSILON);
            }
            HirKind::Class(cls) => {
                // 如果配置决定将其显示为 Alternation (a|b|c)，则保持为 Pending 边，
                // 让用户可以通过点击继续分裂它。
                if super::pretty::should_render_as_alternation(cls) {
                    self.add_pending_edge(s, t, hir);
                } else {
                    let label = hir_to_pretty_regex(&hir);
                    self.add_final_edge(s, t, &label);
                }
            }
            HirKind::Literal(lit) => {
                // 多字符字面量应保持为 Pending 以便逐步分裂
                // 单字符字面量立即变为 Final，避免出现看似无操作的点击
                // (Pending "a" -> Final "a")
                if lit.0.as_ref().len() <= 1 {
                    let label = hir_to_pretty_regex(&hir);
                    self.add_final_edge(s, t, &label);
                } else {
                    self.add_pending_edge(s, t, hir);
                }
            }
            _ => {
                self.add_pending_edge(s, t, hir);
            }
        }
    }

    pub fn is_finished(&self) -> bool {
        !self
            .graph
            .edge_weights()
            .any(|w| matches!(w, EdgeState::Pending(_)))
    }

    /// 根据节点属性获取节点标签
    pub fn get_node_label(&self, idx: NodeIndex<u32>) -> String {
        if let Some(data) = self.graph.node_weight(idx) {
            if data.is_start {
                "S".to_string()
            } else if data.is_accept {
                format!("Acc{}", idx.index())
            } else {
                format!("{}", idx.index())
            }
        } else {
            format!("{}", idx.index())
        }
    }

    /// 从解析后的 HIR 初始化新系统
    ///
    /// 初始图为: `start --Pending(hir)--> accept`
    pub fn from_hir(hir: Hir) -> Self {
        let mut sys = Self::new();

        // 简单的默认位置（画布坐标），UI可以稍后覆盖
        let start = sys.add_start(Pos2::new(-120.0, 0.0));
        let accept = sys.add_accept(Pos2::new(120.0, 0.0));
        sys.add_edge_from_hir(start, accept, hir);
        sys
    }

    pub fn from_regex(pattern: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let hir = regex_syntax::Parser::new().parse(pattern)?;
        Ok(Self::from_hir(hir))
    }

    /// 点击“下一步” -> 分裂队列中正好一个 Pending 状态的边
    pub fn next_step(&mut self) {
        // 1) 弹出元素 (跳过陈旧条目，确保每次点击尽可能产生进展)
        let (edge_idx, source, target, mut hir) = loop {
            let Some(edge_idx) = self.queue.pop_front() else {
                return;
            };

            let Some(edge_weight) = self.graph.edge_weight(edge_idx) else {
                continue;
            };
            let Some((source, target)) = self.graph.edge_endpoints(edge_idx) else {
                continue;
            };

            match edge_weight {
                EdgeState::Pending(h) => {
                    break (edge_idx, source, target, h.clone());
                }
                EdgeState::Final(_) => continue,
            }
        };

        // 规范化处理，移除会消耗点击但不产生可见分裂的包装器
        // (捕获括号、1元素 concat/alt 等)
        loop {
            match hir.kind() {
                HirKind::Capture(c) => {
                    hir = (*c.sub).clone();
                }
                HirKind::Concat(subs) if subs.is_empty() => {
                    hir = Hir::empty();
                }
                HirKind::Concat(subs) if subs.len() == 1 => {
                    hir = subs[0].clone();
                }
                HirKind::Alternation(subs) if subs.len() == 1 => {
                    hir = subs[0].clone();
                }
                _ => break,
            }
        }

        let start_pos = self.graph[source].pos;
        let end_pos = self.graph[target].pos;

        // 3) 移除旧边
        self.graph.remove_edge(edge_idx);

        // 4) 分裂
        match hir.kind() {
            // --- 情况 1: 连接 (Concat) ---
            HirKind::Concat(subs) => {
                if subs.is_empty() {
                    self.add_final_edge(source, target, EPSILON);
                    return;
                }

                if subs.len() == 1 {
                    self.add_edge_from_hir(source, target, subs[0].clone());
                    return;
                }

                let mid_pos = midpoint(start_pos, end_pos);
                let mid_node = self.add_node(mid_pos);

                // 左部: 第一个元素
                self.add_edge_from_hir(source, mid_node, subs[0].clone());

                // 右部: 剩余部分
                if subs.len() == 2 {
                    self.add_edge_from_hir(mid_node, target, subs[1].clone());
                } else {
                    // regex-syntax provides smart constructor
                    let rest_hir = Hir::concat(subs[1..].to_vec());
                    self.add_edge_from_hir(mid_node, target, rest_hir);
                }
            }

            // --- 情况 2: 选择 (Alternation) ---
            HirKind::Alternation(subs) => {
                for sub in subs.iter() {
                    self.add_edge_from_hir(source, target, sub.clone());
                }
            }

            // --- 情况 3: 重复 (Repetition) ---
            HirKind::Repetition(rep) => {
                let label = hir_to_pretty_regex(&hir);
                self.split_repetition(source, target, start_pos, end_pos, rep, &label);
            }

            // --- 情况 4: 原子 (Atom) ---
            HirKind::Literal(lit) => {
                let bytes = lit.0.as_ref();
                // 解析剩余字面量为正则模式时需要转义 regex 元字符，
                // 但显示时我们倾向于使用原始字符
                let escape_for_parse = |ch: char| match ch {
                    '.' | '^' | '#' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|'
                    | '\\' => {
                        format!("\\{}", ch)
                    }
                    _ => ch.to_string(),
                };

                let split: Option<(String, String)> = if bytes.len() <= 1 {
                    None
                } else if let Ok(s) = std::str::from_utf8(bytes) {
                    let mut iter = s.chars();
                    match iter.next() {
                        None => None,
                        Some(first) => {
                            let rest: String = iter.collect();
                            if rest.is_empty() {
                                None
                            } else {
                                let first_label = first.to_string();
                                let mut rest_pattern = String::new();
                                for ch in rest.chars() {
                                    rest_pattern.push_str(&escape_for_parse(ch));
                                }
                                Some((first_label, rest_pattern))
                            }
                        }
                    }
                } else {
                    let first_label = format!("\\x{:02X}", bytes[0]);
                    let mut rest_pattern = String::new();
                    for b in &bytes[1..] {
                        rest_pattern.push_str(&format!("\\x{:02X}", b));
                    }
                    Some((first_label, rest_pattern))
                };

                if let Some((first_label, rest_pattern)) = split {
                    let mid_pos = midpoint(start_pos, end_pos);
                    let mid_node = self.add_node(mid_pos);

                    // 第一个字符变为 Final 转移
                    self.add_final_edge(source, mid_node, &first_label);

                    // 剩余字符保持为 Pending 字面量，用户可以
                    // 继续点击 "下一步" 进一步分裂
                    if let Ok(rest_hir) = regex_syntax::Parser::new().parse(&rest_pattern) {
                        self.add_edge_from_hir(mid_node, target, rest_hir);
                    } else {
                        // 回退: 如果解析失败，保持为 Final
                        self.add_final_edge(mid_node, target, &rest_pattern);
                    }
                    return;
                }

                let label = hir_to_pretty_regex(&hir);
                self.add_final_edge(source, target, &label);
            }

            HirKind::Class(cls) => {
                // 如果配置决定将其显示为 Alternation (a|b|c)，则直接分裂为多条 Final 边
                if super::pretty::should_render_as_alternation(cls) {
                    match cls {
                        Class::Unicode(u) => {
                            for range in u.ranges() {
                                for c in range.start()..=range.end() {
                                    self.add_final_edge(source, target, &c.to_string());
                                }
                            }
                        }
                        Class::Bytes(b) => {
                            for range in b.ranges() {
                                for c in range.start()..=range.end() {
                                    self.add_final_edge(source, target, &format!("{}", c as char));
                                }
                            }
                        }
                    }
                    return;
                }

                // 大字符类：保持紧凑显示，直接变成 Final 边
                // 例如 [a-z] 会显示为 "[a-z]" 而不是展开成 26 条边
                let label = hir_to_pretty_regex(&hir);
                self.add_final_edge(source, target, &label);
            }

            // --- 情况 5: 类 Epsilon (Empty/Look) ---
            HirKind::Empty | HirKind::Look(_) => {
                self.add_final_edge(source, target, EPSILON);
            }

            HirKind::Capture(c) => {
                self.add_pending_edge(source, target, (*c.sub).clone());
            }
        }
    }

    fn split_repetition(
        &mut self,
        source: NodeIndex<u32>,
        target: NodeIndex<u32>,
        start_pos: Pos2,
        end_pos: Pos2,
        rep: &Repetition,
        original_label: &str,
    ) {
        // regex-syntax 0.8.x encodes repetition via (min, max).
        // *  => min=0, max=None
        // +  => min=1, max=None
        // ?  => min=0, max=Some(1)
        let sub = (*rep.sub).clone();

        if rep.min == 0 && rep.max.is_none() {
            // A*  =>  S -ε-> Loop -ε-> T,  Loop -A-> Loop
            let loop_pos = midpoint(start_pos, end_pos);
            let loop_node = self.add_node(loop_pos);

            self.add_final_edge(source, loop_node, EPSILON);
            self.add_final_edge(loop_node, target, EPSILON);
            self.add_edge_from_hir(loop_node, loop_node, sub);
            return;
        }

        if rep.min == 1 && rep.max.is_none() {
            // A+  =>  S -A-> Loop, Loop -ε-> T, Loop -A-> Loop
            let loop_pos = midpoint(start_pos, end_pos);
            let loop_node = self.add_node(loop_pos);

            self.add_edge_from_hir(source, loop_node, sub.clone());
            self.add_final_edge(loop_node, target, EPSILON);
            self.add_edge_from_hir(loop_node, loop_node, sub);
            return;
        }

        if rep.min == 0 && rep.max == Some(1) {
            // A? => either ε or A
            self.add_final_edge(source, target, EPSILON);
            self.add_edge_from_hir(source, target, sub);
            return;
        }

        // 尚未在 "教学" 子集中：暂时保持为 Final 边
        // (你可以稍后扩展以支持 {m}, {m,n}, {m,} 使用相同的分裂器样式)
        self.add_final_edge(source, target, original_label);
    }
}

fn midpoint(a: Pos2, b: Pos2) -> Pos2 {
    Pos2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

impl TryFrom<&str> for NfaSystem {
    type Error = Box<dyn std::error::Error>;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::from_regex(value)
    }
}

impl NfaSystem {
    /// 从多个正则表达式模式构建NFA系统
    ///
    /// 创建一个公共起始节点，每个模式对应一个独立的接受节点。
    /// 返回构建的NfaSystem和可能的错误信息。
    pub fn from_patterns(patterns: &[String]) -> (Self, Option<String>) {
        if patterns.is_empty() {
            return (Self::new(), Some("未配置正则表达式模式".to_string()));
        }

        let mut sys = Self::new();
        let start = sys.add_start(Pos2::new(-120.0, 0.0));

        // 接受节点垂直分布
        let dy = 80.0;
        let y0 = -dy * ((patterns.len().saturating_sub(1)) as f32) * 0.5;

        for (i, pat) in patterns.iter().enumerate() {
            let hir = match regex_syntax::Parser::new().parse(pat) {
                Ok(h) => h,
                Err(e) => return (Self::new(), Some(format!("模式 {} 解析错误: {e}", i + 1))),
            };

            let accept = sys.add_accept(Pos2::new(120.0, y0 + dy * i as f32));
            sys.add_pending_edge(start, accept, hir);
            // 记录accept节点对应的token规则索引
            sys.accept_mapping.insert(accept, i);
        }

        (sys, None)
    }
}
