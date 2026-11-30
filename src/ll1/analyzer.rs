//! LL(1) 语法分析器
//!
//! 使用 LL(1) 预测分析表进行语法分析

use crate::grammar::token_adapter::TokenAdapter;
use crate::grammar::Symbol;
use crate::lexer::Token;
use crate::ll1::table::ParseTable;

/// 解析错误
#[derive(Debug, Clone)]
pub struct ParseError {
    /// 错误消息
    pub message: String,
    /// 错误位置
    pub position: usize,
    /// 期望的符号
    pub expected: Vec<String>,
    /// 实际遇到的符号
    pub found: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.expected.is_empty() {
            write!(f, "{}", self.message)
        } else if self.expected.len() == 1 {
            write!(f, "期望 '{}'，但遇到 '{}'", self.expected[0], self.found)
        } else {
            write!(
                f,
                "期望 {} 之一，但遇到 '{}'",
                self.expected
                    .iter()
                    .map(|s| format!("'{}'", s))
                    .collect::<Vec<_>>()
                    .join(" 或 "),
                self.found
            )
        }
    }
}

/// 分析结果
#[derive(Debug)]
pub struct ParseResult {
    /// 是否成功
    pub success: bool,
    /// 错误信息（如果失败）
    pub error: Option<ParseError>,
    /// 分析过程追踪（可选）
    pub trace: Vec<String>,
}

impl ParseResult {
    pub fn ok() -> Self {
        Self {
            success: true,
            error: None,
            trace: Vec::new(),
        }
    }

    pub fn err(error: ParseError) -> Self {
        Self {
            success: false,
            error: Some(error),
            trace: Vec::new(),
        }
    }

    /// 创建错误结果但保留 trace
    pub fn err_with_trace(error: ParseError, trace: Vec<String>) -> Self {
        Self {
            success: false,
            error: Some(error),
            trace,
        }
    }
}

/// LL(1) 语法分析器
pub struct SyntaxAnalyzer<'a> {
    /// 分析表
    table: &'a ParseTable,
    /// 起始符号
    /// 起始符号
    start_symbol: String,
    /// 适配器
    adapter: &'a TokenAdapter,
    /// 是否启用追踪
    enable_trace: bool,
}

impl<'a> SyntaxAnalyzer<'a> {
    pub fn new(
        table: &'a ParseTable,
        start_symbol: impl Into<String>,
        adapter: &'a TokenAdapter,
    ) -> Self {
        Self {
            table,
            start_symbol: start_symbol.into(),
            adapter,
            enable_trace: false,
        }
    }

    /// 启用追踪
    pub fn with_trace(mut self) -> Self {
        self.enable_trace = true;
        self
    }

    /// 执行预测分析
    pub fn parse(&self, tokens: &[Token]) -> ParseResult {
        let mut index = 0;
        self.parse_from(tokens, &mut index)
    }

    /// 从指定索引开始执行预测分析
    /// index 会被更新为下一个待处理 Token 的位置
    pub fn parse_from(&self, tokens: &[Token], token_index: &mut usize) -> ParseResult {
        let mut stack: Vec<Symbol> = Vec::new();
        let mut trace: Vec<String> = Vec::new();

        // 初始化栈：# 在底部，起始符号在顶部
        stack.push(Symbol::Terminal("#".to_string()));
        stack.push(Symbol::NonTerminal(self.start_symbol.clone()));

        // 辅助函数：获取当前 token
        fn get_token<'a>(tokens: &'a [Token], index: usize) -> &'a Token {
            if index < tokens.len() {
                &tokens[index]
            } else {
                tokens.last().unwrap()
            }
        }

        // 辅助函数：格式化栈（# 在最前面，栈顶在最后面）
        fn format_stack(stack: &[Symbol], top: Option<&Symbol>) -> String {
            let mut parts: Vec<String> = stack
                .iter()
                .map(|s| match s {
                    Symbol::Terminal(t) if t == "#" => "#".to_string(),
                    other => other.to_string(),
                })
                .collect();
            if let Some(t) = top {
                parts.push(match t {
                    Symbol::Terminal(t) if t == "#" => "#".to_string(),
                    other => other.to_string(),
                });
            }
            parts.join(" ")
        }

        // 辅助函数：格式化输入串（只显示当前行，# 在最后面）
        fn format_input(tokens: &[Token], start_index: usize) -> String {
            let mut parts: Vec<String> = Vec::new();
            for t in &tokens[start_index..] {
                if t.kind == "#" || t.value == ";" {
                    parts.push("#".to_string());
                    break; // 遇到结束符就停止
                } else if t.value.is_empty() {
                    parts.push(t.kind.clone());
                } else {
                    parts.push(t.value.clone());
                }
            }
            // 确保 # 在最后
            if parts.is_empty() || parts.last().map(|s| s.as_str()) != Some("#") {
                parts.push("#".to_string());
            }
            parts.join(" ")
        }

        loop {
            if stack.is_empty() {
                let token = get_token(tokens, *token_index);
                if token.kind != "#" && token.value != ";" {
                    return ParseResult::err_with_trace(
                        ParseError {
                            message: format!("分析完成但还有剩余输入 '{}'", token.value),
                            position: token.start,
                            expected: vec!["#".to_string()],
                            found: token.kind.clone(),
                        },
                        trace,
                    );
                }
                break;
            }

            let top = stack.pop().unwrap();
            let token = get_token(tokens, *token_index);
            let terminal_kind = &token.kind;

            // 记录当前状态
            if self.enable_trace {
                let stack_str = format_stack(&stack, Some(&top));
                let input_str = format_input(tokens, *token_index);
                trace.push(format!("{}|||{}|||", stack_str, input_str));
            }

            match top {
                Symbol::Terminal(ref t) if t == "#" => {
                    if terminal_kind == "#" || token.value == ";" {
                        // 更新最后一条 trace 的动作
                        if self.enable_trace && !trace.is_empty() {
                            let last = trace.pop().unwrap();
                            trace.push(format!("{}成功", last));
                        }
                        let mut result = ParseResult::ok();
                        result.trace = trace;
                        return result;
                    } else {
                        return ParseResult::err_with_trace(
                            ParseError {
                                message: "期望输入结束".to_string(),
                                position: token.start,
                                expected: vec!["#".to_string()],
                                found: terminal_kind.clone(),
                            },
                            trace,
                        );
                    }
                }
                Symbol::Terminal(t) => {
                    // 使用适配器后的终结符进行匹配
                    let current_terminal = self.adapter.get_terminal(token);
                    if t == current_terminal {
                        *token_index += 1;
                        // 更新最后一条 trace 的动作
                        if self.enable_trace && !trace.is_empty() {
                            let last = trace.pop().unwrap();
                            trace.push(format!("{}匹配 '{}'", last, t));
                        }
                    } else {
                        // 更新最后一条 trace 的动作为错误
                        if self.enable_trace && !trace.is_empty() {
                            let last = trace.pop().unwrap();
                            trace.push(format!("{}错误: 期望 '{}'", last, t));
                        }
                        return ParseResult::err_with_trace(
                            ParseError {
                                message: "终结符不匹配".to_string(),
                                position: token.start,
                                expected: vec![t.clone()],
                                found: current_terminal,
                            },
                            trace,
                        );
                    }
                }
                Symbol::NonTerminal(nt) => {
                    // 查分析表 (使用适配器后的 Lookahead)
                    let lookahead = self.adapter.get_terminal(token);

                    let found_entry = self.table.get(&(nt.clone(), lookahead.clone()));

                    if let Some(entry) = found_entry {
                        for sym in entry.production.rhs.iter().rev() {
                            if *sym != Symbol::Epsilon {
                                stack.push(sym.clone());
                            }
                        }
                        // 更新最后一条 trace 的动作
                        if self.enable_trace && !trace.is_empty() {
                            let last = trace.pop().unwrap();
                            // 格式化产生式，将其中的 $ 替换为 #
                            let prod_str = format!("{}", entry.production);
                            trace.push(format!("{}{}", last, prod_str));
                        }
                    } else {
                        // 错误处理：收集所有可能的期望符号
                        let expected: Vec<String> = self
                            .table
                            .keys()
                            .filter(|(n, _)| n == &nt)
                            .map(|(_, t)| t.clone())
                            .collect();

                        // 更新最后一条 trace 的动作为错误
                        if self.enable_trace && !trace.is_empty() {
                            let last = trace.pop().unwrap();
                            trace.push(format!("{}错误: 无法展开 '{}'", last, nt));
                        }

                        return ParseResult::err_with_trace(
                            ParseError {
                                message: format!("无法展开非终结符 '{}'", nt),
                                position: token.start,
                                expected,
                                found: if token.value.is_empty() {
                                    terminal_kind.clone()
                                } else {
                                    format!("{} ('{}')", terminal_kind, token.value)
                                },
                            },
                            trace,
                        );
                    }
                }
                Symbol::Epsilon => {
                    // 更新最后一条 trace 的动作
                    if self.enable_trace && !trace.is_empty() {
                        let last = trace.pop().unwrap();
                        trace.push(format!("{}ε", last));
                    }
                    continue;
                }
            }
        }

        let mut result = ParseResult::ok();
        result.trace = trace;
        result
    }
}
