use crate::lexer::{DfaTable, DfaTableRow, TokenDefinition};
use crate::nfa::{EdgeState, NfaSystem};
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::EdgeRef;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// DFA状态（由NFA状态集合组成）
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DfaState {
    /// NFA状态的集合（ε-closure）
    pub nfa_states: BTreeSet<NodeIndex<u32>>,
}

impl DfaState {
    pub fn new() -> Self {
        Self {
            nfa_states: BTreeSet::new(),
        }
    }

    pub fn from_states(states: BTreeSet<NodeIndex<u32>>) -> Self {
        Self { nfa_states: states }
    }
}

impl NfaSystem {
    /// 计算ε闭包：从给定的状态集合出发，通过所有ε转换能到达的状态集合
    pub fn epsilon_closure(&self, states: &BTreeSet<NodeIndex<u32>>) -> BTreeSet<NodeIndex<u32>> {
        let mut closure = states.clone();
        let mut queue: VecDeque<_> = states.iter().copied().collect();

        while let Some(state) = queue.pop_front() {
            for edge in self.graph.edges(state) {
                let target = edge.target();
                let weight = edge.weight();

                match weight {
                    EdgeState::Final(label) if label == "ε" => {
                        if closure.insert(target) {
                            queue.push_back(target);
                        }
                    }
                    _ => {}
                }
            }
        }

        closure
    }

    /// 从给定状态集合出发，通过字符c能到达的状态集合（不包括ε闭包）
    pub fn move_on_char(
        &self,
        states: &BTreeSet<NodeIndex<u32>>,
        c: char,
    ) -> BTreeSet<NodeIndex<u32>> {
        let mut result = BTreeSet::new();

        for &state in states {
            for edge in self.graph.edges(state) {
                match edge.weight() {
                    // 单字符边：精确匹配
                    EdgeState::Final(label)
                        if label.len() == 1 && label.chars().next() == Some(c) =>
                    {
                        result.insert(edge.target());
                    }
                    // 字符集边或选择分支（Alternation）边：解析并检查字符是否匹配
                    EdgeState::Final(label) if self.char_matches_label(c, label) => {
                        result.insert(edge.target());
                    }
                    _ => {}
                }
            }
        }

        result
    }

    /// 检查字符是否匹配标签内容（支持字符集和选择分支）
    fn char_matches_label(&self, c: char, label: &str) -> bool {
        // 尝试解析为HIR并检查匹配
        if let Ok(hir) = regex_syntax::Parser::new().parse(label) {
            use regex_syntax::hir::{Class, HirKind};

            match hir.kind() {
                HirKind::Class(cls) => {
                    // 字符类匹配
                    match cls {
                        Class::Unicode(u) => u
                            .ranges()
                            .iter()
                            .any(|range| c >= range.start() && c <= range.end()),
                        Class::Bytes(b) => {
                            // 尝试将字符转为字节匹配
                            if c.is_ascii() {
                                let byte = c as u8;
                                b.ranges()
                                    .iter()
                                    .any(|range| byte >= range.start() && byte <= range.end())
                            } else {
                                false
                            }
                        }
                    }
                }
                HirKind::Alternation(alts) => {
                    // Alternation: 检查是否匹配任一分支
                    alts.iter().any(|alt| {
                        if let HirKind::Literal(lit) = alt.kind() {
                            // Literal 包含字节序列，检查是否为单字符
                            let bytes = &lit.0;
                            if bytes.len() == 1 && bytes[0].is_ascii() {
                                bytes[0] as char == c
                            } else {
                                // 尝试UTF-8解码
                                if let Ok(s) = std::str::from_utf8(bytes) {
                                    s.chars().count() == 1 && s.chars().next() == Some(c)
                                } else {
                                    false
                                }
                            }
                        } else {
                            false
                        }
                    })
                }
                HirKind::Literal(lit) => {
                    // 单字符literal
                    let bytes = &lit.0;
                    if bytes.len() == 1 && bytes[0].is_ascii() {
                        bytes[0] as char == c
                    } else {
                        // 尝试UTF-8解码
                        if let Ok(s) = std::str::from_utf8(bytes) {
                            s.chars().count() == 1 && s.chars().next() == Some(c)
                        } else {
                            false
                        }
                    }
                }
                _ => false,
            }
        } else {
            false
        }
    }

    /// 收集 NFA 中所有的输入字符（即输入字母表）
    pub fn get_all_input_chars(&self) -> Vec<char> {
        let mut chars = BTreeSet::new();

        for edge in self.graph.edge_indices() {
            if let Some(EdgeState::Final(label)) = self.graph.edge_weight(edge) {
                // 忽略ε
                if label == "ε" {
                    continue;
                }

                // 单字符
                if label.len() == 1 {
                    if let Some(c) = label.chars().next() {
                        chars.insert(c);
                    }
                    continue;
                }

                // 尝试解析为 HIR 以提取字符
                if let Ok(hir) = regex_syntax::Parser::new().parse(label) {
                    use regex_syntax::hir::{Class, HirKind};

                    match hir.kind() {
                        HirKind::Class(cls) => {
                            match cls {
                                Class::Unicode(u) => {
                                    // 从Unicode类中提取所有字符
                                    for range in u.ranges() {
                                        for c in range.start()..=range.end() {
                                            chars.insert(c);
                                        }
                                    }
                                }
                                Class::Bytes(b) => {
                                    // 从Bytes类中提取ASCII字符
                                    for range in b.ranges() {
                                        for byte in range.start()..=range.end() {
                                            if byte.is_ascii() {
                                                chars.insert(byte as char);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        HirKind::Alternation(alts) => {
                            // 从alternation中提取字符
                            for alt in alts {
                                if let HirKind::Literal(lit) = alt.kind() {
                                    // 从literal字节序列中提取字符
                                    let bytes = &lit.0;
                                    if bytes.len() == 1 && bytes[0].is_ascii() {
                                        chars.insert(bytes[0] as char);
                                    } else if let Ok(s) = std::str::from_utf8(bytes) {
                                        for c in s.chars() {
                                            chars.insert(c);
                                        }
                                    }
                                }
                            }
                        }
                        HirKind::Literal(lit) => {
                            // 从literal字节序列中提取字符
                            let bytes = &lit.0;
                            if bytes.len() == 1 && bytes[0].is_ascii() {
                                chars.insert(bytes[0] as char);
                            } else if let Ok(s) = std::str::from_utf8(bytes) {
                                for c in s.chars() {
                                    chars.insert(c);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        chars.into_iter().collect()
    }

    /// 子集构造法：将NFA转换为DFA表格
    pub fn build_dfa_table(&self, rules: &[TokenDefinition]) -> DfaTable {
        if self.start.is_none() {
            return DfaTable::default();
        }

        let start_idx = self.start.unwrap();

        // 1. 计算初始状态的ε闭包
        let mut initial_set = BTreeSet::new();
        initial_set.insert(start_idx);
        let initial_closure = self.epsilon_closure(&initial_set);
        let initial_dfa_state = DfaState::from_states(initial_closure);

        // 2. 收集字母表
        let mut alphabet: Vec<char> = self.get_all_input_chars();
        alphabet.sort();

        // 3. DFA状态映射
        let mut dfa_states: Vec<DfaState> = vec![initial_dfa_state.clone()];
        let mut state_map: HashMap<DfaState, u32> = HashMap::new();
        state_map.insert(initial_dfa_state.clone(), 0);

        let mut queue = VecDeque::new();
        queue.push_back(0u32); // 初始状态ID

        // 4. 子集构造主循环
        while let Some(state_id) = queue.pop_front() {
            let current_dfa_state = dfa_states[state_id as usize].clone();

            for &c in &alphabet {
                // 计算经过字符c的转移
                let next_states = self.move_on_char(&current_dfa_state.nfa_states, c);
                if next_states.is_empty() {
                    continue;
                }

                // 计算ε闭包
                let next_closure = self.epsilon_closure(&next_states);
                let next_dfa_state = DfaState::from_states(next_closure);

                // 检查是否是新状态
                if !state_map.contains_key(&next_dfa_state) {
                    let new_id = dfa_states.len() as u32;
                    state_map.insert(next_dfa_state.clone(), new_id);
                    dfa_states.push(next_dfa_state);
                    queue.push_back(new_id);
                }
            }
        }

        // 5. 构建转换表
        let mut table_rows = Vec::new();

        for (state_id, dfa_state) in dfa_states.iter().enumerate() {
            // --- 解决接受态冲突：选择优先级最高的规则 ---
            let mut best_rule_id = None;
            let mut best_priority = usize::MAX;

            for &nfa_idx in &dfa_state.nfa_states {
                if let Some(&rule_id) = self.accept_mapping.get(&nfa_idx) {
                    let priority = rules[rule_id].priority;
                    if priority < best_priority {
                        best_priority = priority;
                        best_rule_id = Some(rule_id);
                    }
                }
            }

            // 构建转移映射
            let mut transitions = BTreeMap::new();
            for &c in &alphabet {
                let next_states = self.move_on_char(&dfa_state.nfa_states, c);
                if next_states.is_empty() {
                    continue;
                }
                let next_closure = self.epsilon_closure(&next_states);
                let next_dfa_state = DfaState::from_states(next_closure);

                if let Some(&target_id) = state_map.get(&next_dfa_state) {
                    transitions.insert(c, target_id);
                }
            }

            // 收集NFA节点ID列表（按索引排序）
            let mut nfa_node_ids: Vec<u32> = dfa_state
                .nfa_states
                .iter()
                .map(|idx| idx.index() as u32)
                .collect();
            nfa_node_ids.sort();

            // 生成状态标签：使用NFA节点的原始标签
            let label = if dfa_state.nfa_states.is_empty() {
                "∅".to_string()
            } else {
                let labels: Vec<String> = dfa_state
                    .nfa_states
                    .iter()
                    .map(|&idx| self.get_node_label(idx))
                    .collect();
                format!("{{{}}}", labels.join(","))
            };

            // 检查是否包含开始节点
            let is_start = dfa_state.nfa_states.contains(&start_idx);

            // 检查是否为接受状态：
            // 1. 如果有token规则映射（lexer模式），使用token规则
            // 2. 否则检查是否包含任何NFA接受节点
            let is_accept = if best_rule_id.is_some() {
                true
            } else {
                // 检查DFA状态是否包含任何NFA接受节点
                dfa_state
                    .nfa_states
                    .iter()
                    .any(|&nfa_idx| self.accepts.contains(&nfa_idx))
            };

            table_rows.push(DfaTableRow {
                state_id: state_id as u32,
                label,
                is_start,
                is_accept,
                token_rule_id: best_rule_id,
                nfa_states: nfa_node_ids,
                transitions,
            });
        }

        DfaTable {
            rows: table_rows,
            alphabet,
        }
    }
}
