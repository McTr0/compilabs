//! 文法转换模块

pub mod left_factor;
pub mod left_recursion;

pub use left_factor::*;
pub use left_recursion::*;

use crate::grammar::{Grammar, ProductionBody, Symbol};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Write};

/// 非终结符生成风格
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NonTerminalStyle {
    /// 撇号风格：A', A'', A'''
    Prime,
    /// 下划线数字风格：A_1, A_2, A_3
    Underscore,
}

impl Default for NonTerminalStyle {
    fn default() -> Self {
        Self::Prime
    }
}

/// 生成新的非终结符名称（支持风格配置）
///
/// # 参数
/// - `grammar`: 当前文法，用于检查符号是否已存在
/// - `base`: 基础非终结符名称
/// - `style`: 生成风格
pub fn generate_new_non_terminal_with_style(
    grammar: &Grammar,
    base: &str,
    style: NonTerminalStyle,
) -> String {
    match style {
        NonTerminalStyle::Prime => {
            let mut name = format!("{}'", base);
            while grammar.non_terminals.contains(&name) {
                name.push('\'');
            }
            name
        }
        NonTerminalStyle::Underscore => {
            let mut index = 1;
            loop {
                let name = format!("{}_{}", base, index);
                if !grammar.non_terminals.contains(&name) {
                    return name;
                }
                index += 1;
            }
        }
    }
}

/// 文法转换器 trait
pub trait GrammarTransformer {
    /// 代入: 将 source 非终结符的产生式代入到 target 的产生式中
    fn substitute(&mut self, target: &str, source: &str);

    /// 消除不可达符号
    fn remove_unreachable(&mut self);

    /// 导出到文件 (Start Symbol 在首行)
    fn export_to_file(&self, path: &str) -> io::Result<()>;

    /// 格式化输出
    fn to_formatted_string(&self) -> String;
}

impl GrammarTransformer for Grammar {
    /// 代入: 将 source 的产生式代入到 target 的产生式中
    /// 如果 target 有产生式 A → Bγ，且 source=B 有产生式 B → δ₁|δ₂
    /// 则替换为 A → δ₁γ | δ₂γ
    fn substitute(&mut self, target: &str, source: &str) {
        // 获取 source 的所有产生式右部
        let source_bodies: Vec<Vec<Symbol>> = match self.productions.get(source) {
            Some(bodies) => bodies.iter().map(|b| b.0.clone()).collect(),
            None => return,
        };

        // 获取 target 的产生式并进行替换
        if let Some(target_bodies) = self.productions.get_mut(target) {
            let mut new_bodies: Vec<ProductionBody> = Vec::new();

            for body in target_bodies.iter() {
                // 检查产生式是否以 source 开头
                if let Some(Symbol::NonTerminal(nt)) = body.0.first() {
                    if nt == source {
                        // 需要代入: A → Bγ 变成 A → δ₁γ | δ₂γ
                        let gamma: Vec<Symbol> = body.0[1..].to_vec();
                        for delta in &source_bodies {
                            let mut new_body = delta.clone();
                            new_body.extend(gamma.clone());
                            new_bodies.push(ProductionBody(new_body));
                        }
                    } else {
                        new_bodies.push(body.clone());
                    }
                } else {
                    new_bodies.push(body.clone());
                }
            }

            *target_bodies = new_bodies;
        }
    }

    /// 消除不可达符号
    fn remove_unreachable(&mut self) {
        let start = match &self.start_symbol {
            Some(s) => s.clone(),
            None => return,
        };

        // BFS 找到所有可达的非终结符
        let mut reachable: HashSet<String> = HashSet::new();
        let mut queue: Vec<String> = vec![start];

        while let Some(nt) = queue.pop() {
            if reachable.contains(&nt) {
                continue;
            }
            reachable.insert(nt.clone());

            if let Some(bodies) = self.productions.get(&nt) {
                for body in bodies {
                    for sym in &body.0 {
                        if let Symbol::NonTerminal(s) = sym {
                            if !reachable.contains(s) {
                                queue.push(s.clone());
                            }
                        }
                    }
                }
            }
        }

        // 删除不可达的产生式
        self.productions.retain(|k, _| reachable.contains(k));

        // 更新非终结符集合
        self.non_terminals.retain(|nt| reachable.contains(nt));
    }

    /// 导出到文件
    fn export_to_file(&self, path: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        write!(file, "{}", self.to_formatted_string())?;
        Ok(())
    }

    /// 格式化输出 (Start Symbol 在首行)
    fn to_formatted_string(&self) -> String {
        let mut output = String::new();
        let keys = self.sorted_keys();

        for lhs in keys {
            if let Some(bodies) = self.productions.get(lhs) {
                let rhs: Vec<String> = bodies
                    .iter()
                    .map(|b| {
                        if b.0.is_empty() {
                            "ε".to_string()
                        } else {
                            b.0.iter()
                                .map(|s| s.to_string())
                                .collect::<Vec<_>>()
                                .join("")
                        }
                    })
                    .collect();
                output.push_str(&format!("{} -> {}\n", lhs, rhs.join(" | ")));
            }
        }

        output
    }
}
