//! LL(1) 预测分析表构建

use crate::grammar::{Grammar, Symbol};
use crate::ll1::{first_of_sequence, FirstSets, FollowSets, Production};
use std::collections::HashMap;

/// 分析表条目
#[derive(Debug, Clone)]
pub struct TableEntry {
    /// 对应的产生式
    pub production: Production,
    /// 产生式序号（用于显示）
    pub prod_index: usize,
}

/// LL(1) 分析表
/// 键：(非终结符, 终结符)
/// 值：对应的产生式
pub type ParseTable = HashMap<(String, String), TableEntry>;

/// 分析表构建错误
#[derive(Debug, Clone)]
pub struct TableConflict {
    pub non_terminal: String,
    pub terminal: String,
    pub existing: Production,
    pub new: Production,
}

impl std::fmt::Display for TableConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "LL(1) 冲突: M[{}, {}] 已有 {} 和 {}",
            self.non_terminal, self.terminal, self.existing, self.new
        )
    }
}

/// 构建 LL(1) 分析表
///
/// 算法：
/// 对于每个产生式 A → α：
/// 1. 对于 FIRST(α) 中的每个终结符 a（a ≠ ε）：
///    将 A → α 加入 M[A, a]
/// 2. 如果 ε ∈ FIRST(α)：
///    对于 FOLLOW(A) 中的每个终结符 b：
///    将 A → α 加入 M[A, b]
pub fn build_parse_table(
    grammar: &Grammar,
    first_sets: &FirstSets,
    follow_sets: &FollowSets,
) -> Result<ParseTable, Vec<TableConflict>> {
    let mut table: ParseTable = HashMap::new();
    let mut conflicts: Vec<TableConflict> = Vec::new();
    let mut prod_counter = 0;

    for (nt, prods) in &grammar.productions {
        for prod in prods {
            prod_counter += 1;

            // 计算 FIRST(α)
            let first_alpha = first_of_sequence(&prod.0, first_sets);

            // 对于 FIRST(α) 中的每个终结符（除了 ε）
            for terminal in &first_alpha {
                if terminal == "ε" {
                    continue;
                }

                let key = (nt.clone(), terminal.clone());
                if let Some(existing) = table.get(&key) {
                    conflicts.push(TableConflict {
                        non_terminal: nt.clone(),
                        terminal: terminal.clone(),
                        existing: existing.production.clone(),
                        new: Production::new(nt.clone(), prod.0.clone()),
                    });
                } else {
                    table.insert(
                        key,
                        TableEntry {
                            production: Production::new(nt.clone(), prod.0.clone()),
                            prod_index: prod_counter,
                        },
                    );
                }
            }

            // 如果 ε ∈ FIRST(α)
            if first_alpha.contains("ε") {
                // 对于 FOLLOW(A) 中的每个终结符
                if let Some(follow_a) = follow_sets.get(nt) {
                    for terminal in follow_a {
                        let key = (nt.clone(), terminal.clone());
                        if let Some(existing) = table.get(&key) {
                            // 检查是否是同一个产生式
                            if existing.production.rhs != prod.0 {
                                conflicts.push(TableConflict {
                                    non_terminal: nt.clone(),
                                    terminal: terminal.clone(),
                                    existing: existing.production.clone(),
                                    new: Production::new(nt.clone(), prod.0.clone()),
                                });
                            }
                        } else {
                            table.insert(
                                key,
                                TableEntry {
                                    production: Production::new(nt.clone(), prod.0.clone()),
                                    prod_index: prod_counter,
                                },
                            );
                        }
                    }
                }
            }
        }
    }

    if conflicts.is_empty() {
        Ok(table)
    } else {
        Err(conflicts)
    }
}

/// 打印分析表
pub fn display_parse_table(table: &ParseTable, grammar: &Grammar) -> String {
    let mut output = String::new();
    output.push_str("\n=== LL(1) 分析表 ===\n");

    // 收集所有终结符（包括 #）
    let mut terminals: Vec<String> = grammar.terminals.iter().cloned().collect();
    terminals.push("#".to_string());
    terminals.sort();

    // 表头
    output.push_str(&format!("{:>6}", ""));
    for t in &terminals {
        output.push_str(&format!("{:>12}", t));
    }
    output.push('\n');

    // 分隔线
    output.push_str(&"-".repeat(6 + terminals.len() * 12));
    output.push('\n');

    // 按顺序显示非终结符
    let nt_order = ["S", "E", "E'", "T", "T'", "F"];
    for nt in nt_order {
        output.push_str(&format!("{:>6}", nt));
        for t in &terminals {
            let key = (nt.to_string(), t.clone());
            if let Some(entry) = table.get(&key) {
                // 简化显示：只显示右部
                let rhs: String = entry
                    .production
                    .rhs
                    .iter()
                    .map(|s| match s {
                        Symbol::NonTerminal(n) => n.clone(),
                        Symbol::Terminal(t) => t.clone(),
                        Symbol::Epsilon => "ε".to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join("");
                output.push_str(&format!("{:>12}", rhs));
            } else {
                output.push_str(&format!("{:>12}", ""));
            }
        }
        output.push('\n');
    }

    output
}
