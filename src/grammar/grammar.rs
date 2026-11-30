//! 文法数据结构模块
//!
//! 定义文法的核心数据结构，支持 BNF 和教科书格式解析

use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fmt;

/// 文法输入格式
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GrammarFormat {
    /// 教科书格式：大写=非终结符，S=起始符，小写=终结符
    Textbook,
    /// BNF 格式：<S> ::= ...
    Bnf,
}

impl Default for GrammarFormat {
    fn default() -> Self {
        Self::Textbook
    }
}
/// 文法符号
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Symbol {
    /// 非终结符
    NonTerminal(String),
    /// 终结符
    Terminal(String),
    /// 空符号 ε
    Epsilon,
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Symbol::NonTerminal(s) => write!(f, "{}", s),
            Symbol::Terminal(s) => write!(f, "{}", s),
            Symbol::Epsilon => write!(f, "ε"),
        }
    }
}

/// 产生式右部（一个候选式）
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductionBody(pub Vec<Symbol>);

impl fmt::Display for ProductionBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            write!(f, "ε")
        } else {
            let symbols: Vec<String> = self.0.iter().map(|s| s.to_string()).collect();
            write!(f, "{}", symbols.join(" "))
        }
    }
}

/// 文法结构
///
/// 使用 BTreeMap 存储产生式，Key 为左部非终结符：
/// - 自动合并相同左部的产生式
/// - 保证输出顺序稳定（按字典序）
/// - 便于后续 FIRST/FOLLOW 集计算
#[derive(Default, Debug, Clone)]
pub struct Grammar {
    /// 起始符号
    pub start_symbol: Option<String>,
    /// 产生式集合：左部 -> 多个候选右部
    pub productions: BTreeMap<String, Vec<ProductionBody>>,
    /// 终结符集合
    pub terminals: HashSet<String>,
    /// 非终结符集合
    pub non_terminals: HashSet<String>,
}

impl Grammar {
    /// 创建空文法
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加产生式，自动合并同左部
    pub fn add_production(&mut self, lhs: String, rhs: Vec<Symbol>) {
        // 维护非终结符集合
        self.non_terminals.insert(lhs.clone());

        // 维护符号集合
        for sym in &rhs {
            match sym {
                Symbol::Terminal(s) => {
                    self.terminals.insert(s.clone());
                }
                Symbol::NonTerminal(s) => {
                    self.non_terminals.insert(s.clone());
                }
                Symbol::Epsilon => {}
            }
        }

        // 维护起始符号（第一个加入的左部）
        if self.start_symbol.is_none() {
            self.start_symbol = Some(lhs.clone());
        }

        // 插入并合并
        self.productions
            .entry(lhs)
            .or_default()
            .push(ProductionBody(rhs));
    }

    /// 获取指定非终结符的所有产生式右部
    pub fn get_productions_for(&self, non_term: &str) -> Option<&Vec<ProductionBody>> {
        self.productions.get(non_term)
    }

    /// 判断符号是否为终结符
    pub fn is_terminal(&self, sym: &Symbol) -> bool {
        matches!(sym, Symbol::Terminal(_) | Symbol::Epsilon)
    }

    /// 判断符号是否为非终结符
    pub fn is_non_terminal(&self, sym: &Symbol) -> bool {
        matches!(sym, Symbol::NonTerminal(_))
    }

    /// 设置起始符号
    pub fn set_start_symbol(&mut self, start: String) {
        self.start_symbol = Some(start);
    }

    /// 输出为 BNF 格式
    pub fn to_bnf_string(&self) -> String {
        let mut output = String::new();

        output.push_str("=== 文法 (BNF 格式) ===\n");

        if let Some(start) = &self.start_symbol {
            output.push_str(&format!("起始符号: <{}>\n", start));
        }

        output.push_str(&format!("\n终结符: {{ {} }}\n", {
            let mut terms: Vec<_> = self.terminals.iter().collect();
            terms.sort();
            terms
                .iter()
                .map(|s| {
                    if s.chars().count() == 1 {
                        format!("'{}'", s)
                    } else {
                        s.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        }));

        output.push_str(&format!("非终结符: {{ {} }}\n", {
            let mut non_terms: Vec<_> = self.non_terminals.iter().collect();
            non_terms.sort();
            non_terms
                .iter()
                .map(|s| format!("<{}>", s))
                .collect::<Vec<_>>()
                .join(", ")
        }));

        output.push_str("\n产生式:\n");

        // 起始符号优先显示
        let keys = self.sorted_keys();

        for lhs in keys {
            if let Some(bodies) = self.productions.get(lhs) {
                let rhs_parts: Vec<String> = bodies
                    .iter()
                    .map(|body| {
                        if body.0.is_empty() {
                            "ε".to_string()
                        } else {
                            body.0
                                .iter()
                                .map(|sym| match sym {
                                    Symbol::NonTerminal(s) => format!("<{}>", s),
                                    Symbol::Terminal(s) => s.clone(),
                                    Symbol::Epsilon => "ε".to_string(),
                                })
                                .collect::<Vec<_>>()
                                .join(" ")
                        }
                    })
                    .collect();

                output.push_str(&format!("  <{}> ::= {}\n", lhs, rhs_parts.join(" | ")));
            }
        }

        output
    }

    /// 输出为教科书格式
    pub fn to_textbook_string(&self) -> String {
        let mut output = String::new();

        output.push_str("=== 文法 (教科书格式) ===\n");

        if let Some(start) = &self.start_symbol {
            output.push_str(&format!("起始符号: {}\n", start));
        }

        output.push_str(&format!("\n终结符: {{ {} }}\n", {
            let mut terms: Vec<_> = self.terminals.iter().collect();
            terms.sort();
            terms
                .iter()
                .map(|s| {
                    if s.chars().count() == 1 {
                        format!("'{}'", s)
                    } else {
                        s.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        }));

        output.push_str(&format!("非终结符: {{ {} }}\n", {
            let mut non_terms: Vec<_> = self.non_terminals.iter().collect();
            non_terms.sort();
            non_terms
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        }));

        output.push_str("\n产生式:\n");

        // 起始符号优先显示
        let keys = self.sorted_keys();

        for lhs in keys {
            if let Some(bodies) = self.productions.get(lhs) {
                let rhs_parts: Vec<String> = bodies
                    .iter()
                    .map(|body| {
                        if body.0.is_empty() {
                            "ε".to_string()
                        } else {
                            body.0
                                .iter()
                                .map(|sym| sym.to_string())
                                .collect::<Vec<_>>()
                                .join("") // 教科书格式不使用空格分隔
                        }
                    })
                    .collect();

                output.push_str(&format!("  {} → {}\n", lhs, rhs_parts.join(" | ")));
            }
        }

        output
    }

    /// 导出文法到文件
    pub fn export_to_file(&self, path: &str) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;
        let mut file = File::create(path)?;
        write!(file, "{}", self.to_textbook_string())
    }

    /// 获取排序后的产生式键（起始符号优先）
    /// 获取排序后的产生式键（起始符号优先，然后按BFS遍历顺序，最后是未达符号按字典序）
    pub fn sorted_keys(&self) -> Vec<&String> {
        let mut keys = Vec::new();
        let mut visited = std::collections::HashSet::new();

        if let Some(start) = &self.start_symbol {
            if self.productions.contains_key(start) {
                let mut queue = std::collections::VecDeque::new();
                queue.push_back(start);
                visited.insert(start);

                while let Some(current) = queue.pop_front() {
                    keys.push(current);

                    if let Some(bodies) = self.productions.get(current) {
                        for body in bodies {
                            for sym in &body.0 {
                                if let Symbol::NonTerminal(nt) = sym {
                                    if !visited.contains(nt) && self.productions.contains_key(nt) {
                                        visited.insert(nt);
                                        queue.push_back(nt);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 添加剩余的不可达符号 (按字典序)
        let mut remaining: Vec<&String> = self
            .productions
            .keys()
            .filter(|k| !visited.contains(k))
            .collect();
        remaining.sort();
        keys.extend(remaining);

        keys
    }
}

impl fmt::Display for Grammar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 默认使用教科书格式
        write!(f, "{}", self.to_textbook_string())
    }
}
