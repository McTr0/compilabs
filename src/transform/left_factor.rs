//! 左因子提取模块

use super::{generate_new_non_terminal_with_style, NonTerminalStyle};
use crate::grammar::{Grammar, ProductionBody, Symbol};

/// 找到一组产生式的最长公共前缀
fn find_longest_common_prefix(bodies: &[&Vec<Symbol>]) -> Vec<Symbol> {
    if bodies.is_empty() || bodies.len() == 1 {
        return Vec::new();
    }

    let first = &bodies[0];
    let mut prefix_len = 0;

    'outer: for i in 0..first.len() {
        let sym = &first[i];
        for body in bodies.iter().skip(1) {
            if i >= body.len() || &body[i] != sym {
                break 'outer;
            }
        }
        prefix_len = i + 1;
    }

    first[..prefix_len].to_vec()
}

/// 提取单个非终结符的左因子
/// 返回是否进行了提取
pub fn extract_factor(grammar: &mut Grammar, non_terminal: &str) -> bool {
    let bodies = match grammar.productions.get(non_terminal) {
        Some(b) if b.len() > 1 => b.clone(),
        _ => return false,
    };

    // 将产生式按首符号分组
    let mut groups: std::collections::HashMap<Option<Symbol>, Vec<usize>> =
        std::collections::HashMap::new();

    for (idx, body) in bodies.iter().enumerate() {
        let first = body.0.first().cloned();
        groups.entry(first).or_default().push(idx);
    }

    // 找有公共前缀的组
    let mut extracted = false;
    let mut new_bodies: Vec<ProductionBody> = Vec::new();
    let mut processed: std::collections::HashSet<usize> = std::collections::HashSet::new();

    for (_, indices) in groups.iter() {
        if indices.len() < 2 {
            continue;
        }

        // 获取这组产生式
        let group_bodies: Vec<&Vec<Symbol>> = indices.iter().map(|&i| &bodies[i].0).collect();

        let prefix = find_longest_common_prefix(&group_bodies);

        if prefix.is_empty() {
            continue;
        }

        // 找一个不冲突的新非终结符名
        let new_nt = generate_new_non_terminal_with_style(
            grammar,
            non_terminal,
            NonTerminalStyle::default(),
        );

        // 创建新产生式: A → αA'
        let mut new_a_body = prefix.clone();
        new_a_body.push(Symbol::NonTerminal(new_nt.clone()));
        new_bodies.push(ProductionBody(new_a_body));

        // 创建 A' 的产生式
        let mut new_nt_bodies: Vec<ProductionBody> = Vec::new();
        for &idx in indices {
            let suffix: Vec<Symbol> = bodies[idx].0[prefix.len()..].to_vec();
            if suffix.is_empty() {
                // 边界情况: 前缀就是整个产生式, 后缀是 ε
                new_nt_bodies.push(ProductionBody(vec![Symbol::Epsilon]));
            } else {
                new_nt_bodies.push(ProductionBody(suffix));
            }
            processed.insert(idx);
        }

        grammar.productions.insert(new_nt.clone(), new_nt_bodies);
        grammar.non_terminals.insert(new_nt);
        extracted = true;
    }

    // 保留未处理的产生式
    for (idx, body) in bodies.iter().enumerate() {
        if !processed.contains(&idx) {
            new_bodies.push(body.clone());
        }
    }

    if extracted {
        grammar
            .productions
            .insert(non_terminal.to_string(), new_bodies);
    }

    extracted
}

/// 递归提取所有非终结符的左因子
pub fn extract_all(grammar: &mut Grammar) {
    loop {
        let mut changed = false;
        let non_terminals: Vec<String> = grammar.non_terminals.iter().cloned().collect();

        for nt in non_terminals {
            if extract_factor(grammar, &nt) {
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_left_factor() {
        let mut g = Grammar::default();
        // S → ab | ac
        g.add_production(
            "S".to_string(),
            vec![
                Symbol::Terminal("a".to_string()),
                Symbol::Terminal("b".to_string()),
            ],
        );
        g.add_production(
            "S".to_string(),
            vec![
                Symbol::Terminal("a".to_string()),
                Symbol::Terminal("c".to_string()),
            ],
        );
        g.set_start_symbol("S".to_string());

        extract_factor(&mut g, "S");

        // 应该生成 S' 非终结符
        assert!(g.productions.contains_key("S'"));
    }

    #[test]
    fn test_left_factor_epsilon() {
        let mut g = Grammar::default();
        // S → ab | a
        g.add_production(
            "S".to_string(),
            vec![
                Symbol::Terminal("a".to_string()),
                Symbol::Terminal("b".to_string()),
            ],
        );
        g.add_production("S".to_string(), vec![Symbol::Terminal("a".to_string())]);
        g.set_start_symbol("S".to_string());

        extract_factor(&mut g, "S");

        // S' 应该包含 ε
        if let Some(bodies) = g.productions.get("S'") {
            let has_epsilon = bodies
                .iter()
                .any(|b| b.0.len() == 1 && b.0[0] == Symbol::Epsilon);
            assert!(has_epsilon);
        }
    }
}
