//! 左递归消除模块

use super::{generate_new_non_terminal_with_style, NonTerminalStyle};
use crate::grammar::{Grammar, ProductionBody, Symbol};

/// 消除单个非终结符的直接左递归
/// A → Aα₁ | Aα₂ | β₁ | β₂ 转换为:
/// A  → β₁A' | β₂A'
/// A' → α₁A' | α₂A' | ε
pub fn eliminate_direct(grammar: &mut Grammar, non_terminal: &str) -> bool {
    let bodies = match grammar.productions.get(non_terminal) {
        Some(b) => b.clone(),
        None => return false,
    };

    // 分离左递归和非左递归产生式
    let mut alphas: Vec<Vec<Symbol>> = Vec::new(); // 左递归后缀 α
    let mut betas: Vec<Vec<Symbol>> = Vec::new(); // 非左递归产生式 β

    for body in &bodies {
        if let Some(Symbol::NonTerminal(nt)) = body.0.first() {
            if nt == non_terminal {
                // A → Aα, 提取 α
                let alpha = body.0[1..].to_vec();
                // 只有当 α 不为空时才记录（避免 A → A 这种情况）
                if !alpha.is_empty() {
                    alphas.push(alpha);
                }
            } else {
                betas.push(body.0.clone());
            }
        } else {
            betas.push(body.0.clone());
        }
    }

    // 没有左递归
    if alphas.is_empty() {
        return false;
    }

    // 处理 β 为空的情况 (只有左递归产生式)
    // A的产生式右端不会有任何元素，A‘不可达被删除

    let new_nt =
        generate_new_non_terminal_with_style(grammar, non_terminal, NonTerminalStyle::default());

    // 构建新的 A 产生式: A → βA'
    let mut new_a_bodies: Vec<ProductionBody> = Vec::new();
    for beta in &betas {
        let mut new_body = beta.clone();
        // 如果 beta 是 ε, 则 A → A'
        if new_body.len() == 1 && new_body[0] == Symbol::Epsilon {
            new_body = vec![Symbol::NonTerminal(new_nt.clone())];
        } else {
            new_body.push(Symbol::NonTerminal(new_nt.clone()));
        }
        new_a_bodies.push(ProductionBody(new_body));
    }

    // 构建新的 A' 产生式: A' → αA' | ε
    let mut new_a_prime_bodies: Vec<ProductionBody> = Vec::new();
    for alpha in &alphas {
        let mut new_body = alpha.clone();
        new_body.push(Symbol::NonTerminal(new_nt.clone()));
        new_a_prime_bodies.push(ProductionBody(new_body));
    }
    // 添加 ε 产生式
    new_a_prime_bodies.push(ProductionBody(vec![Symbol::Epsilon]));

    // 更新文法
    grammar
        .productions
        .insert(non_terminal.to_string(), new_a_bodies);
    grammar
        .productions
        .insert(new_nt.clone(), new_a_prime_bodies);
    grammar.non_terminals.insert(new_nt);

    true
}

/// 消除所有左递归 (Paull 算法)
/// 对非终结符排序，依次代入并消除直接左递归
/// 最后删除不可达符号
pub fn eliminate_all(grammar: &mut Grammar) {
    use super::GrammarTransformer;

    // 获取非终结符列表并排序 (起始符号在前)
    let mut non_terminals: Vec<String> = grammar.non_terminals.iter().cloned().collect();

    // 起始符号排第一
    if let Some(start) = &grammar.start_symbol {
        non_terminals.sort_by(|a, b| {
            if a == start {
                std::cmp::Ordering::Less
            } else if b == start {
                std::cmp::Ordering::Greater
            } else {
                a.cmp(b)
            }
        });
    } else {
        non_terminals.sort();
    }

    let n = non_terminals.len();

    for i in 0..n {
        // 对于 Aᵢ, 将所有 Aⱼ (j < i) 代入
        for j in 0..i {
            grammar.substitute(&non_terminals[i], &non_terminals[j]);
        }

        // 消除 Aᵢ 的直接左递归
        eliminate_direct(grammar, &non_terminals[i]);
    }

    // 最后一步：删除不可达符号
    grammar.remove_unreachable();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direct_left_recursion() {
        let mut g = Grammar::default();
        // E → E + T | T
        g.add_production(
            "E".to_string(),
            vec![
                Symbol::NonTerminal("E".to_string()),
                Symbol::Terminal("+".to_string()),
                Symbol::NonTerminal("T".to_string()),
            ],
        );
        g.add_production("E".to_string(), vec![Symbol::NonTerminal("T".to_string())]);
        g.set_start_symbol("E".to_string());

        eliminate_direct(&mut g, "E");

        // 应该生成 E' 非终结符
        assert!(g.productions.contains_key("E'"));
    }
}
