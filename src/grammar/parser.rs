//! 文法解析器模块
//!
//! 支持 BNF 格式和教科书格式的文法解析

use crate::grammar::{Grammar, Symbol};

/// 解析错误，包含行号信息
#[derive(Debug, Clone)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "第 {} 行: {}", self.line, self.message)
    }
}

/// 判断字符是否表示空产生式 (epsilon)
fn is_epsilon(s: &str) -> bool {
    let s = s.trim();
    matches!(s, "ε" | "epsilon" | "@" | "~" | "eps" | "EPSILON")
}

/// 解析教科书格式的文法
///
/// 格式规则：
/// - 大写字母表示非终结符，S 为默认起始符号
/// - 小写字母和其他符号为终结符
/// - 每行一个产生式：`S->Qc` 或 `S -> Q c`
/// - 支持管道符分隔候选式：`S->a|b`
/// - 空产生式：`ε`, `epsilon`, `@`, `~`
///
/// # Examples
/// ```text
/// S->Qc
/// S->c
/// Q->Rb|b
/// R->Sa|a|epsilon
/// ```
pub fn parse_textbook(input: &str) -> Result<Grammar, ParseError> {
    let mut grammar = Grammar::new();

    for (line_num, line) in input.lines().enumerate() {
        let line = line.trim();

        // 跳过空行和注释
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }

        // 移除行尾分号
        let line = line.trim_end_matches(';');

        // 按 -> 分割
        let parts: Vec<&str> = line.split("->").collect();
        if parts.len() != 2 {
            return Err(ParseError {
                line: line_num + 1,
                message: format!("缺少 '->' 或格式错误: '{}'", line),
            });
        }

        let lhs = parts[0].trim();
        if lhs.is_empty() {
            return Err(ParseError {
                line: line_num + 1,
                message: "左部为空".to_string(),
            });
        }

        // 验证左部是否为单个大写字母（非终结符）
        if lhs.len() != 1 || !lhs.chars().next().unwrap().is_ascii_uppercase() {
            return Err(ParseError {
                line: line_num + 1,
                message: format!("左部必须是单个大写字母（非终结符），但得到: '{}'", lhs),
            });
        }

        let rhs_str = parts[1].trim();

        // 按 | 分割多个候选式
        let alternatives: Vec<&str> = rhs_str.split('|').collect();

        for alt in alternatives {
            let alt = alt.trim();
            if alt.is_empty() {
                continue;
            }

            let symbols = parse_textbook_rhs(alt)?;
            grammar.add_production(lhs.to_string(), symbols);
        }
    }

    // 设置起始符号为 S（如果存在）
    if grammar.non_terminals.contains("S") {
        grammar.set_start_symbol("S".to_string());
    }

    Ok(grammar)
}

/// 解析教科书格式的右部
fn parse_textbook_rhs(rhs: &str) -> Result<Vec<Symbol>, ParseError> {
    let rhs = rhs.trim();

    // 检查是否为空产生式
    if is_epsilon(rhs) {
        return Ok(vec![Symbol::Epsilon]);
    }

    let mut symbols = Vec::new();

    // 判断是否使用空格分隔
    if rhs.contains(' ') {
        // 空格分隔模式：支持多字符符号
        for part in rhs.split_whitespace() {
            symbols.push(classify_symbol(part));
        }
    } else {
        // 单字符模式：每个字符是一个符号
        for c in rhs.chars() {
            if c.is_whitespace() {
                continue;
            }
            symbols.push(classify_char(c));
        }
    }

    Ok(symbols)
}

/// 根据字符分类符号（单字符模式）
fn classify_char(c: char) -> Symbol {
    if c.is_ascii_uppercase() {
        Symbol::NonTerminal(c.to_string())
    } else {
        Symbol::Terminal(c.to_string())
    }
}

/// 根据字符串分类符号（多字符模式）
fn classify_symbol(s: &str) -> Symbol {
    if is_epsilon(s) {
        Symbol::Epsilon
    } else if s.chars().all(|c| c.is_ascii_uppercase()) && !s.is_empty() {
        // 全大写则为非终结符
        Symbol::NonTerminal(s.to_string())
    } else if s.starts_with('<') && s.ends_with('>') {
        // <S> 形式也认为是非终结符
        let inner = &s[1..s.len() - 1];
        Symbol::NonTerminal(inner.to_string())
    } else {
        Symbol::Terminal(s.to_string())
    }
}

/// 解析 BNF 格式的文法
///
/// 格式规则：
/// - 非终结符用尖括号包围：`<S>`, `<expr>`
/// - 产生式用 `::=` 分隔
/// - 候选式用 `|` 分隔
/// - 符号之间用空格分隔
///
/// # Examples
/// ```text
/// <S> ::= <Q> c | c
/// <Q> ::= <R> b | b
/// <R> ::= <S> a | a | epsilon
/// ```
pub fn parse_bnf(input: &str) -> Result<Grammar, ParseError> {
    let mut grammar = Grammar::new();

    for (line_num, line) in input.lines().enumerate() {
        let line = line.trim();

        // 跳过空行和注释
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }

        // 按 ::= 分割
        let parts: Vec<&str> = line.split("::=").collect();
        if parts.len() != 2 {
            // 尝试使用 -> 作为备选
            let parts: Vec<&str> = line.split("->").collect();
            if parts.len() != 2 {
                return Err(ParseError {
                    line: line_num + 1,
                    message: format!("缺少 '::=' 或 '->' 分隔符: '{}'", line),
                });
            }
            parse_bnf_line(&mut grammar, &parts, line_num)?;
            continue;
        }

        parse_bnf_line(&mut grammar, &parts, line_num)?;
    }

    Ok(grammar)
}

/// 解析 BNF 格式的单行
fn parse_bnf_line(
    grammar: &mut Grammar,
    parts: &[&str],
    line_num: usize,
) -> Result<(), ParseError> {
    let lhs = parts[0].trim();

    // 提取非终结符名称（去除尖括号）
    let lhs_name = if lhs.starts_with('<') && lhs.ends_with('>') {
        &lhs[1..lhs.len() - 1]
    } else {
        lhs
    };

    if lhs_name.is_empty() {
        return Err(ParseError {
            line: line_num + 1,
            message: "左部为空".to_string(),
        });
    }

    let rhs_str = parts[1].trim();

    // 按 | 分割多个候选式
    let alternatives: Vec<&str> = rhs_str.split('|').collect();

    for alt in alternatives {
        let alt = alt.trim();
        if alt.is_empty() {
            continue;
        }

        let symbols = parse_bnf_rhs(alt);
        grammar.add_production(lhs_name.to_string(), symbols);
    }

    Ok(())
}

/// 解析 BNF 格式的右部
fn parse_bnf_rhs(rhs: &str) -> Vec<Symbol> {
    let rhs = rhs.trim();

    // 检查是否为空产生式
    if is_epsilon(rhs) {
        return vec![Symbol::Epsilon];
    }

    let mut symbols = Vec::new();

    // BNF 格式使用空格分隔符号
    for part in rhs.split_whitespace() {
        if is_epsilon(part) {
            symbols.push(Symbol::Epsilon);
        } else if part.starts_with('<') && part.ends_with('>') {
            // 非终结符
            let inner = &part[1..part.len() - 1];
            symbols.push(Symbol::NonTerminal(inner.to_string()));
        } else {
            // 终结符：去除可能的引号包裹
            let terminal = strip_quotes(part);
            symbols.push(Symbol::Terminal(terminal.to_string()));
        }
    }

    symbols
}

/// 去除字符串两端的引号（单引号或双引号）
fn strip_quotes(s: &str) -> &str {
    if (s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')) {
        if s.len() >= 2 {
            return &s[1..s.len() - 1];
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_textbook() {
        let input = r#"
S->Qc
S->c
Q->Rb|b
R->Sa|a
"#;
        let grammar = parse_textbook(input).unwrap();
        assert_eq!(grammar.start_symbol, Some("S".to_string()));
        assert_eq!(grammar.productions.get("S").unwrap().len(), 2);
        assert_eq!(grammar.productions.get("Q").unwrap().len(), 2);
        assert_eq!(grammar.productions.get("R").unwrap().len(), 2);
    }

    #[test]
    fn test_parse_textbook_epsilon() {
        let input = "S->a|epsilon";
        let grammar = parse_textbook(input).unwrap();
        let bodies = grammar.productions.get("S").unwrap();
        assert_eq!(bodies.len(), 2);
        assert!(bodies.iter().any(|b| b.0.contains(&Symbol::Epsilon)));
    }

    #[test]
    fn test_parse_bnf() {
        let input = r#"
<S> ::= <Q> c | c
<Q> ::= <R> b | b
<R> ::= <S> a | a
"#;
        let grammar = parse_bnf(input).unwrap();
        assert_eq!(grammar.start_symbol, Some("S".to_string()));
        assert_eq!(grammar.productions.get("S").unwrap().len(), 2);
    }
}
