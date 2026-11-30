//! LR(0) 项目集族与转换函数

use crate::grammar::{Grammar, Symbol};
use crate::slr1::items::{ItemSet, LRItem};
use crate::slr1::sets::Production;
use std::collections::{BTreeSet, HashMap, HashSet};

/// 核心逻辑类
pub struct LR0Generator {
    pub grammar: Grammar,
    pub start_symbol: String,
    pub augmented_start_symbol: String,
    pub augmented_productions: Vec<Production>,
    pub terminals: HashSet<String>,
    pub non_terminals: HashSet<String>,
}

impl LR0Generator {
    pub fn new(grammar: &Grammar, start_symbol: &str) -> Self {
        use crate::transform::{generate_new_non_terminal_with_style, NonTerminalStyle};

        let mut productions = Vec::new();
        let mut id_counter = 0;

        // 生成唯一的增广起始符号 (如 S', S'' 等)
        let augmented_start =
            generate_new_non_terminal_with_style(grammar, start_symbol, NonTerminalStyle::Prime);

        // 0. 增广文法: AugmentedStart -> StartSymbol
        productions.push(Production::new(
            &augmented_start,
            vec![Symbol::NonTerminal(start_symbol.to_string())],
            id_counter,
        ));
        id_counter += 1;

        // 收集其他产生式
        // 对 LHS 进行排序以确保执行过程的确定性 (Deterministic)
        let mut sorted_lhs: Vec<_> = grammar.productions.keys().cloned().collect();
        sorted_lhs.sort();

        for lhs in sorted_lhs {
            if let Some(prods) = grammar.productions.get(&lhs) {
                for prod_body in prods {
                    productions.push(Production::new(
                        lhs.clone(),
                        prod_body.0.clone(),
                        id_counter,
                    ));
                    id_counter += 1;
                }
            }
        }

        // 收集符号
        let mut terminals = HashSet::new();

        // 从文法中获取终结符
        if !grammar.terminals.is_empty() {
            terminals = grammar.terminals.iter().cloned().collect();
        }

        // 非终结符
        let mut non_terminals: HashSet<String> = grammar.productions.keys().cloned().collect();
        non_terminals.insert(augmented_start.clone()); // 添加增广符号

        Self {
            grammar: grammar.clone(),
            start_symbol: start_symbol.to_string(),
            augmented_start_symbol: augmented_start,
            augmented_productions: productions,
            terminals,
            non_terminals,
        }
    }

    /// 求闭包 Closure(I)
    pub fn closure(&self, items: &BTreeSet<LRItem>) -> BTreeSet<LRItem> {
        let mut closure_set = items.clone();
        let mut changed = true;

        while changed {
            changed = false;
            let mut new_items = Vec::new();

            for item in &closure_set {
                // A -> α . B β
                if let Some(Symbol::NonTerminal(nt)) = item.next_symbol() {
                    // 找到所有 B -> γ 的产生式
                    for prod in &self.augmented_productions {
                        if &prod.lhs == nt {
                            // 添加项目 B -> . γ
                            let new_item = LRItem::new(prod.clone(), 0);
                            if !closure_set.contains(&new_item) {
                                new_items.push(new_item);
                            }
                        }
                    }
                }
            }

            for item in new_items {
                if closure_set.insert(item) {
                    changed = true;
                }
            }
        }

        closure_set
    }

    /// 求转移函数 Goto(I, X)
    pub fn goto(&self, items: &BTreeSet<LRItem>, symbol: &Symbol) -> BTreeSet<LRItem> {
        let mut j = BTreeSet::new();

        for item in items {
            // A -> α . X β
            if let Some(next) = item.next_symbol() {
                if next == symbol {
                    if let Some(advanced_item) = item.advance() {
                        j.insert(advanced_item);
                    }
                }
            }
        }

        self.closure(&j)
    }

    /// 构建 LR(0) 项目集规范族
    /// 返回: (States List, Goto Transitions Map)
    /// 转移函数: (起始状态ID, 符号) -> 目标状态ID
    pub fn build_canonical_collection(&self) -> (Vec<ItemSet>, HashMap<(usize, Symbol), usize>) {
        let mut states: Vec<ItemSet> = Vec::new();
        let mut transitions: HashMap<(usize, Symbol), usize> = HashMap::new();
        let mut visited_states: HashMap<BTreeSet<LRItem>, usize> = HashMap::new(); // 项目集到状态ID的映射

        // 初始状态: Closure({S' -> . S})
        // S' 位于产生式列表的首位 (索引为 0)
        let first_prod = &self.augmented_productions[0];
        let mut initial_items = BTreeSet::new();
        initial_items.insert(LRItem::new(first_prod.clone(), 0));
        let initial_state_items = self.closure(&initial_items);

        let initial_state = ItemSet::new(0, initial_state_items.clone());
        states.push(initial_state);
        visited_states.insert(initial_state_items, 0);

        let mut processed_idx = 0;
        while processed_idx < states.len() {
            let current_state_items = states[processed_idx].items.clone();
            let current_id = processed_idx;
            processed_idx += 1;

            // 收集该状态中所有出现在点后面的符号
            let mut symbols_after_dot = BTreeSet::new(); // 使用集合去重
            for item in &current_state_items {
                if let Some(sym) = item.next_symbol() {
                    symbols_after_dot.insert(sym.clone());
                }
            }

            for sym in symbols_after_dot {
                let goto_items = self.goto(&current_state_items, &sym);
                if goto_items.is_empty() {
                    continue;
                }

                let target_state_id = if let Some(&id) = visited_states.get(&goto_items) {
                    id
                } else {
                    let new_id = states.len();
                    let new_state = ItemSet::new(new_id, goto_items.clone());
                    states.push(new_state);
                    visited_states.insert(goto_items, new_id);
                    new_id
                };

                transitions.insert((current_id, sym), target_state_id);
            }
        }

        (states, transitions)
    }
}
