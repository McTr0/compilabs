//! 文法与 FIRST/FOLLOW 集计算模块

use super::analysis_trace::{AnalysisLog, AnalysisStep, StepType};
pub use crate::grammar::{Grammar, Symbol};
use std::collections::{HashMap, HashSet};

/// FIRST 集计算结果
pub type FirstSets = HashMap<String, HashSet<String>>;

/// FOLLOW 集计算结果
pub type FollowSets = HashMap<String, HashSet<String>>;

/// 产生式结构（简化版，用于分析表）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Production {
    pub lhs: String,
    pub rhs: Vec<Symbol>,
}

impl Production {
    pub fn new(lhs: impl Into<String>, rhs: Vec<Symbol>) -> Self {
        Self {
            lhs: lhs.into(),
            rhs,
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

/// 计算 FIRST 集（带详细trace）
///
/// 按照教科书算法：
/// 1. 对任一终结符a, FIRST(a)={a}
/// 2. 对每个非终结符X连续使用规则直到FIRST集不再增大
///    - 若有X→a…,把a加入FIRST(X)
///    - 若有X→ε,把ε加入FIRST(X)
///    - 若有X→Y…,Y∈VN,把FIRST(Y)的所有非ε元素都加入FIRST(X)
///    - 若有X→Y1Y2…Yk,而Y1~Yi−1都有ε,则把FIRST(Yj)的所有非ε元素都加入FIRST(X)
///    - 若Y1～Yk均有ε产生式,则把ε也加入到FIRST(X)
pub fn compute_first_with_trace(grammar: &Grammar) -> (FirstSets, AnalysisLog) {
    let mut first_sets: FirstSets = HashMap::new();
    let mut log = Vec::new();
    let mut step_count = 0;

    // 步骤1: 初始化所有非终结符的FIRST集为空
    for nt in grammar.productions.keys() {
        first_sets.insert(nt.clone(), HashSet::new());
    }

    log.push(AnalysisStep::new(
        step_count,
        StepType::Init,
        "初始化：为所有非终结符创建空的FIRST集".to_string(),
        first_sets.clone(),
    ));
    step_count += 1;

    // 步骤2: 迭代计算直到不动点
    let mut changed = true;
    let mut iteration = 1;

    while changed {
        changed = false;

        for (lhs, prods) in &grammar.productions {
            for prod in prods {
                // prod.0 是 Vec<Symbol>
                if prod.0.is_empty() {
                    // X → ε
                    let entry = first_sets.get_mut(lhs).unwrap();
                    if entry.insert("ε".to_string()) {
                        changed = true;
                        log.push(AnalysisStep::new(
                            step_count,
                            StepType::FirstAdd {
                                symbol: lhs.clone(),
                                token: "ε".to_string(),
                                source: format!("{} → ε", lhs),
                            },
                            format!("因产生式 {} → ε，将 ε 加入 FIRST({})", lhs, lhs),
                            first_sets.clone(),
                        ));
                        step_count += 1;
                    }
                    continue;
                }

                // 处理产生式右部
                let mut all_have_epsilon = true;

                for (_i, sym) in prod.0.iter().enumerate() {
                    match sym {
                        Symbol::Terminal(t) => {
                            // 规则①: X → a... => FIRST(X) += {a}
                            let entry = first_sets.get_mut(lhs).unwrap();
                            if entry.insert(t.clone()) {
                                changed = true;
                                let prod_str = format!("{} → {}", lhs, symbols_to_string(&prod.0));
                                log.push(AnalysisStep::new(
                                    step_count,
                                    StepType::FirstAdd {
                                        symbol: lhs.clone(),
                                        token: t.clone(),
                                        source: prod_str.clone(),
                                    },
                                    format!(
                                        "产生式 {}，首符号是终结符 {}，将 {} 加入 FIRST({})",
                                        prod_str,
                                        quote_terminal(t),
                                        quote_terminal(t),
                                        lhs
                                    ),
                                    first_sets.clone(),
                                ));
                                step_count += 1;
                            }
                            all_have_epsilon = false;
                            break;
                        }
                        Symbol::Epsilon => {
                            // ε符号
                            let entry = first_sets.get_mut(lhs).unwrap();
                            if entry.insert("ε".to_string()) {
                                changed = true;
                                log.push(AnalysisStep::new(
                                    step_count,
                                    StepType::FirstAdd {
                                        symbol: lhs.clone(),
                                        token: "ε".to_string(),
                                        source: format!("{} → ...ε...", lhs),
                                    },
                                    format!("因产生式中有ε，将 ε 加入 FIRST({})", lhs),
                                    first_sets.clone(),
                                ));
                                step_count += 1;
                            }
                            break;
                        }
                        Symbol::NonTerminal(y) => {
                            // 规则②: X → Y... => FIRST(X) += FIRST(Y) - {ε}
                            if let Some(y_first) = first_sets.get(y).cloned() {
                                let has_epsilon = y_first.contains("ε");

                                for token in &y_first {
                                    if token != "ε" {
                                        let entry = first_sets.get_mut(lhs).unwrap();
                                        if entry.insert(token.clone()) {
                                            changed = true;
                                            let prod_str =
                                                format!("{} → {}", lhs, symbols_to_string(&prod.0));
                                            log.push(AnalysisStep::new(
                                                step_count,
                                                StepType::FirstAdd {
                                                    symbol: lhs.clone(),
                                                    token: token.clone(),
                                                    source: prod_str.clone(),
                                                },
                                                format!(
                                                    "产生式 {}，将 FIRST({}) 中的 {} 加入 FIRST({})",
                                                    prod_str, y, quote_terminal(token), lhs
                                                ),
                                                first_sets.clone(),
                                            ));
                                            step_count += 1;
                                        }
                                    }
                                }

                                if !has_epsilon {
                                    all_have_epsilon = false;
                                    break;
                                }
                                // 如果Y有ε，继续检查下一个符号
                            } else {
                                all_have_epsilon = false;
                                break;
                            }
                        }
                    }
                }

                // 如果所有符号都能推导出ε，则ε ∈ FIRST(X)
                if all_have_epsilon {
                    let entry = first_sets.get_mut(lhs).unwrap();
                    if entry.insert("ε".to_string()) {
                        changed = true;
                        log.push(AnalysisStep::new(
                            step_count,
                            StepType::FirstAdd {
                                symbol: lhs.clone(),
                                token: "ε".to_string(),
                                source: format!("{} → (全部可空)", lhs),
                            },
                            format!(
                                "因产生式 {} 右部所有符号都可推导ε，将 ε 加入 FIRST({})",
                                lhs, lhs
                            ),
                            first_sets.clone(),
                        ));
                        step_count += 1;
                    }
                }
            }
        }

        // 迭代检查点
        log.push(AnalysisStep::new(
            step_count,
            StepType::IterationCheck { changed, iteration },
            if changed {
                format!("第 {} 轮迭代结束，集合发生了变化，继续迭代", iteration)
            } else {
                format!("第 {} 轮迭代结束，集合未发生变化，计算完成", iteration)
            },
            first_sets.clone(),
        ));
        step_count += 1;
        iteration += 1;
    }

    // 完成标记
    log.push(AnalysisStep::new(
        step_count,
        StepType::Finished,
        "FIRST集计算完成".to_string(),
        first_sets.clone(),
    ));

    (first_sets, log)
}

/// 计算 FOLLOW 集（带详细trace）
///
/// 按照教科书算法：
/// 1. 对文法开始符S,把#加入FOLLOW(S)
/// 2. 若有A→αBβ,则将FIRST(β)\{ε}加入FOLLOW(B)
/// 3. 若有A→αB或A→αBβ且ε∈FIRST(β),则把FOLLOW(A)加入到FOLLOW(B)
pub fn compute_follow_with_trace(
    grammar: &Grammar,
    first_sets: &FirstSets,
    start_symbol: &str,
) -> (FollowSets, AnalysisLog) {
    let mut follow_sets: FollowSets = HashMap::new();
    let mut log = Vec::new();
    let mut step_count = 0;

    // 步骤1: 初始化所有非终结符的FOLLOW集为空
    // 注意：不仅要初始化作为左部的非终结符，还要初始化只出现在右部的非终结符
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

    log.push(AnalysisStep::new(
        step_count,
        StepType::Init,
        "初始化：为所有非终结符创建空的FOLLOW集".to_string(),
        follow_sets.clone(),
    ));
    step_count += 1;

    // 步骤2: 将 # 加入开始符号的FOLLOW集
    if let Some(entry) = follow_sets.get_mut(start_symbol) {
        entry.insert("#".to_string());
        log.push(AnalysisStep::new(
            step_count,
            StepType::FollowAdd {
                symbol: start_symbol.to_string(),
                token: "#".to_string(),
                source: "起始符号".to_string(),
            },
            format!("将结束符 # 加入开始符号 {} 的FOLLOW集", start_symbol),
            follow_sets.clone(),
        ));
        step_count += 1;
    }

    // 步骤3: 迭代应用规则直到不动点
    let mut changed = true;
    let mut iteration = 1;

    while changed {
        changed = false;

        let mut updates: Vec<(String, String, String)> = Vec::new(); // (B, token, reason)

        for (lhs, prods) in &grammar.productions {
            for prod in prods {
                for (i, sym) in prod.0.iter().enumerate() {
                    if let Symbol::NonTerminal(b) = sym {
                        let beta = &prod.0[i + 1..];

                        if beta.is_empty() {
                            // 规则③: A → αB,则 FOLLOW(B) += FOLLOW(A)
                            if let Some(lhs_follow) = follow_sets.get(lhs).cloned() {
                                let prod_str = format!("{} → {}", lhs, symbols_to_string(&prod.0));
                                for token in lhs_follow {
                                    updates.push((
                                        b.clone(),
                                        token.clone(),
                                        format!("产生式 {}，{} 在末尾", prod_str, b),
                                    ));
                                }
                            }
                        } else {
                            // 计算FIRST(β)
                            let first_beta = first_of_sequence(beta, first_sets);

                            // 规则②: FIRST(β) - {ε} → FOLLOW(B)
                            for token in &first_beta {
                                if token != "ε" {
                                    let prod_str =
                                        format!("{} → {}", lhs, symbols_to_string(&prod.0));
                                    let beta_str = symbols_to_string(beta);
                                    updates.push((
                                        b.clone(),
                                        token.clone(),
                                        format!(
                                            "产生式 {}，FIRST({}) 含 {}",
                                            prod_str,
                                            beta_str,
                                            quote_terminal(token)
                                        ),
                                    ));
                                }
                            }

                            // 规则③: 如果ε ∈ FIRST(β),则 FOLLOW(B) += FOLLOW(A)
                            if first_beta.contains("ε") {
                                if let Some(lhs_follow) = follow_sets.get(lhs).cloned() {
                                    let prod_str =
                                        format!("{} → {}", lhs, symbols_to_string(&prod.0));
                                    let beta_str = symbols_to_string(beta);
                                    for token in lhs_follow {
                                        updates.push((
                                            b.clone(),
                                            token.clone(),
                                            format!("产生式 {}，ε ∈ FIRST({})", prod_str, beta_str),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 应用更新
        for (nt, token, reason) in updates {
            // 使用 if let Some 避免 panic，虽然有了上面的全面初始化，这里应该总是 Some
            if let Some(set) = follow_sets.get_mut(&nt) {
                if set.insert(token.clone()) {
                    changed = true;
                    log.push(AnalysisStep::new(
                        step_count,
                        StepType::FollowAdd {
                            symbol: nt.clone(),
                            token: token.clone(),
                            source: reason.clone(),
                        },
                        format!(
                            "{}，将 {} 加入 FOLLOW({})",
                            reason,
                            quote_terminal(&token),
                            nt
                        ),
                        follow_sets.clone(),
                    ));
                    step_count += 1;
                }
            }
        }

        // 迭代检查点
        log.push(AnalysisStep::new(
            step_count,
            StepType::IterationCheck { changed, iteration },
            if changed {
                format!("第 {} 轮迭代结束，集合发生了变化，继续迭代", iteration)
            } else {
                format!("第 {} 轮迭代结束，集合未发生变化，计算完成", iteration)
            },
            follow_sets.clone(),
        ));
        step_count += 1;
        iteration += 1;
    }

    // 完成标记
    log.push(AnalysisStep::new(
        step_count,
        StepType::Finished,
        "FOLLOW集计算完成".to_string(),
        follow_sets.clone(),
    ));

    (follow_sets, log)
}

/// 计算符号序列的 FIRST 集（公开给table.rs使用）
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

/// 将符号序列转换为字符串（用于显示）
fn symbols_to_string(symbols: &[Symbol]) -> String {
    if symbols.is_empty() {
        return String::new();
    }
    symbols
        .iter()
        .map(|s| match s {
            Symbol::Terminal(t) => t.clone(),
            Symbol::NonTerminal(nt) => nt.clone(),
            Symbol::Epsilon => "ε".to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// 给终结符加引号
fn quote_terminal(t: &str) -> String {
    format!("'{}'", t)
}
