//! 分析表生成 (SLR)

use crate::grammar::Symbol;
use crate::slr1::collection::LR0Generator;
use crate::slr1::items::ItemSet;
use crate::slr1::sets::{FollowSets, Production};
use std::collections::HashMap;
use std::fmt;

/// 动作表条目
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Shift(usize),
    Reduce(Production),
    Accept,
    Error,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Shift(s) => write!(f, "s{}", s),
            Action::Reduce(p) => write!(f, "r({})", p), // 简化显示，或者显示产生式ID
            Action::Accept => write!(f, "acc"),
            Action::Error => write!(f, ""),
        }
    }
}

/// 分析表
#[derive(Debug, Clone)]
pub struct LRTable {
    pub action: HashMap<(usize, String), Action>, // (State, Terminal) -> Action
    pub goto: HashMap<(usize, String), usize>,    // (State, NonTerminal) -> State
}

impl LRTable {
    /// 获取指定状态下期望的终结符集合
    pub fn get_expected_terminals(&self, state: usize) -> Vec<String> {
        self.action
            .keys()
            .filter(|(s, _)| *s == state)
            .map(|(_, t)| t.clone())
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct TableConflict {
    pub state: usize,
    pub symbol: String,
    pub existing: Action,
    pub new: Action,
}

impl fmt::Display for TableConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "检测到 SLR 冲突！状态 {}: 符号 '{}': {:?} vs {:?}",
            self.state, self.symbol, self.existing, self.new
        )
    }
}

pub fn build_slr_table(
    generator: &LR0Generator,
    states: &[ItemSet],
    transitions: &HashMap<(usize, Symbol), usize>,
    follow_sets: &FollowSets,
) -> Result<LRTable, Vec<TableConflict>> {
    let mut action_table: HashMap<(usize, String), Action> = HashMap::new();
    let mut goto_table = HashMap::new();
    let mut conflicts = Vec::new();

    for state in states {
        // 1. Shift / Goto 动作
        // 遍历 transitions，如果是终结符 -> Shift，如果是非终结符 -> Goto
        // 注意：transitions 是我们从 collection 计算出来的
        for ((from, sym), to) in transitions {
            if *from == state.id {
                match sym {
                    Symbol::Terminal(t) => {
                        let key = (state.id, t.clone());
                        let act = Action::Shift(*to);
                        if let Some(existing) = action_table.get(&key) {
                            if *existing != act {
                                conflicts.push(TableConflict {
                                    state: state.id,
                                    symbol: t.clone(),
                                    existing: existing.clone(),
                                    new: act.clone(),
                                });
                            }
                        } else {
                            action_table.insert(key, act);
                        }
                    }
                    Symbol::NonTerminal(nt) => {
                        goto_table.insert((state.id, nt.clone()), *to);
                    }
                    _ => {}
                }
            }
        }

        // 2. Reduce / Accept 动作
        for item in &state.items {
            // A -> α .
            if item.dot_position == item.production.rhs.len() {
                if item.production.lhs == generator.augmented_start_symbol {
                    // S' -> S . (接受态)
                    // 只有当 lookahead 是 # 时
                    let key = (state.id, "#".to_string());
                    let act = Action::Accept;
                    if let Some(existing) = action_table.get(&key) {
                        if *existing != act {
                            conflicts.push(TableConflict {
                                state: state.id,
                                symbol: "#".to_string(),
                                existing: existing.clone(),
                                new: act.clone(),
                            });
                        }
                    } else {
                        action_table.insert(key, act);
                    }
                } else {
                    // A -> α .  => 根据产生式 A -> α 进行归约
                    // 对所有 a ∈ Follow(A) 执行归约动作
                    if let Some(follows) = follow_sets.get(&item.production.lhs) {
                        for follow_sym in follows {
                            let key = (state.id, follow_sym.clone());
                            let act = Action::Reduce(item.production.clone());

                            if let Some(existing) = action_table.get(&key) {
                                // 发生冲突：移进-归约 (Shift-Reduce) 或 归约-归约 (Reduce-Reduce)
                                if *existing != act {
                                    conflicts.push(TableConflict {
                                        state: state.id,
                                        symbol: follow_sym.clone(),
                                        existing: existing.clone(),
                                        new: act.clone(),
                                    });
                                }
                            } else {
                                action_table.insert(key, act);
                            }
                        }
                    }
                }
            }
        }
    }

    if conflicts.is_empty() {
        Ok(LRTable {
            action: action_table,
            goto: goto_table,
        })
    } else {
        Err(conflicts)
    }
}
