//! 文法与 FIRST/FOLLOW 集计算模块
//! 简化版，去除 analysis_trace 依赖

pub use crate::grammar::{Grammar, Symbol};
use std::collections::{HashMap, HashSet};

/// FIRST 集计算结果
pub type FirstSets = HashMap<String, HashSet<String>>;

/// FOLLOW 集计算结果
pub type FollowSets = HashMap<String, HashSet<String>>;

/// 产生式结构（简化版，用于分析表）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Production {
    pub lhs: String,
    pub rhs: Vec<Symbol>,
    pub id: usize,
}

impl Production {
    pub fn new(lhs: impl Into<String>, rhs: Vec<Symbol>, id: usize) -> Self {
        Self {
            lhs: lhs.into(),
            rhs,
            id,
        }
    }
}

impl std::fmt::Display for Production {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} → ", self.lhs)?;
        if self.rhs.is_empty() {
            write!(f, "ε")
        } else {
            for (i, sym) in self.rhs.iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}", sym)?;
            }
            Ok(())
        }
    }
}

/// 计算 FIRST 集
pub fn compute_first(grammar: &Grammar) -> FirstSets {
    let mut first_sets: FirstSets = HashMap::new();

    // 初始化所有非终结符的FIRST集为空
    for nt in grammar.productions.keys() {
        first_sets.insert(nt.clone(), HashSet::new());
    }
    for prods in grammar.productions.values() {
        for prod in prods {
            for sym in &prod.0 {
                if let Symbol::NonTerminal(nt) = sym {
                    first_sets.entry(nt.clone()).or_default();
                }
            }
        }
    }

    // 迭代计算直到不动点
    let mut changed = true;
    while changed {
        changed = false;

        for (lhs, prods) in &grammar.productions {
            for prod in prods {
                if prod.0.is_empty() {
                    let entry = first_sets.entry(lhs.clone()).or_default();
                    if entry.insert("ε".to_string()) {
                        changed = true;
                    }
                    continue;
                }

                let mut all_have_epsilon = true;

                for sym in &prod.0 {
                    match sym {
                        Symbol::Terminal(t) => {
                            let entry = first_sets.entry(lhs.clone()).or_default();
                            if entry.insert(t.clone()) {
                                changed = true;
                            }
                            all_have_epsilon = false;
                            break;
                        }
                        Symbol::Epsilon => {
                            let entry = first_sets.entry(lhs.clone()).or_default();
                            if entry.insert("ε".to_string()) {
                                changed = true;
                            }
                            break;
                        }
                        Symbol::NonTerminal(y) => {
                            let y_first = first_sets.get(y).cloned().unwrap_or_default();
                            let has_epsilon = y_first.contains("ε");

                            for token in &y_first {
                                if token != "ε" {
                                    let entry = first_sets.entry(lhs.clone()).or_default();
                                    if entry.insert(token.clone()) {
                                        changed = true;
                                    }
                                }
                            }

                            if !has_epsilon {
                                all_have_epsilon = false;
                                break;
                            }
                        }
                    }
                }

                if all_have_epsilon {
                    let entry = first_sets.entry(lhs.clone()).or_default();
                    if entry.insert("ε".to_string()) {
                        changed = true;
                    }
                }
            }
        }
    }

    first_sets
}

/// 计算 FOLLOW 集
pub fn compute_follow(grammar: &Grammar, first_sets: &FirstSets, start_symbol: &str) -> FollowSets {
    let mut follow_sets: FollowSets = HashMap::new();

    // 初始化
    let mut all_non_terminals: HashSet<String> = HashSet::new();
    for (lhs, prods) in &grammar.productions {
        all_non_terminals.insert(lhs.clone());
        for prod in prods {
            for sym in &prod.0 {
                if let Symbol::NonTerminal(nt) = sym {
                    all_non_terminals.insert(nt.clone());
                }
            }
        }
    }

    for nt in all_non_terminals {
        follow_sets.insert(nt, HashSet::new());
    }

    // # 加入 Start Symbol
    if let Some(entry) = follow_sets.get_mut(start_symbol) {
        entry.insert("#".to_string());
    }

    let mut changed = true;
    while changed {
        changed = false;
        let mut updates: Vec<(String, String)> = Vec::new();

        for (lhs, prods) in &grammar.productions {
            for prod in prods {
                for (i, sym) in prod.0.iter().enumerate() {
                    if let Symbol::NonTerminal(b) = sym {
                        let beta = &prod.0[i + 1..];

                        let first_beta = first_of_sequence(beta, first_sets);
                        for token in &first_beta {
                            if token != "ε" {
                                updates.push((b.clone(), token.clone()));
                            }
                        }

                        if first_beta.contains("ε") {
                            if let Some(lhs_follow) = follow_sets.get(lhs) {
                                for token in lhs_follow {
                                    updates.push((b.clone(), token.clone()));
                                }
                            }
                        }
                    }
                }
            }
        }

        for (nt, token) in updates {
            if let Some(set) = follow_sets.get_mut(&nt) {
                if set.insert(token) {
                    changed = true;
                }
            }
        }
    }

    follow_sets
}

pub fn first_of_sequence(symbols: &[Symbol], first_sets: &FirstSets) -> HashSet<String> {
    let mut result = HashSet::new();

    if symbols.is_empty() {
        result.insert("ε".to_string());
        return result;
    }

    for sym in symbols {
        match sym {
            Symbol::Terminal(t) => {
                result.insert(t.clone());
                return result;
            }
            Symbol::Epsilon => {
                result.insert("ε".to_string());
                return result;
            }
            Symbol::NonTerminal(nt) => {
                if let Some(nt_first) = first_sets.get(nt) {
                    for s in nt_first {
                        if s != "ε" {
                            result.insert(s.clone());
                        }
                    }
                    if !nt_first.contains("ε") {
                        return result;
                    }
                } else {
                    return result;
                }
            }
        }
    }

    result.insert("ε".to_string());
    result
}
