//! LR 语法分析器

use crate::grammar::token_adapter::TokenAdapter;
use crate::grammar::Symbol;
use crate::lexer::Token;
use crate::slr1::table::{Action, LRTable};
use std::fmt;

/// 解析错误
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub position: usize,
    pub expected: Vec<String>,
    pub found: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

#[derive(Debug)]
pub struct ParseResult {
    pub success: bool,
    pub error: Option<ParseError>,
    pub trace: Vec<String>,
}

impl ParseResult {
    pub fn ok(trace: Vec<String>) -> Self {
        Self {
            success: true,
            error: None,
            trace,
        }
    }

    pub fn err(error: ParseError, trace: Vec<String>) -> Self {
        Self {
            success: false,
            error: Some(error),
            trace,
        }
    }
}

pub struct SyntaxAnalyzer<'a> {
    table: &'a LRTable,
    adapter: &'a TokenAdapter,
}

impl<'a> SyntaxAnalyzer<'a> {
    pub fn new(table: &'a LRTable, adapter: &'a TokenAdapter) -> Self {
        Self { table, adapter }
    }

    /// 解析从 token_index 开始的 tokens，直到遇到分号或 EOF
    pub fn parse_from(&self, tokens: &[Token], start_index: usize) -> (ParseResult, usize) {
        let mut state_stack: Vec<usize> = Vec::new();
        let mut symbol_stack: Vec<String> = Vec::new();
        let mut trace: Vec<String> = Vec::new();
        let mut step_num = 0;

        // 初始化
        state_stack.push(0);
        symbol_stack.push("#".to_string());

        let mut token_index = start_index;

        // 格式化状态栈
        fn format_state_stack(stack: &[usize]) -> String {
            stack
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join("")
        }

        // 格式化符号栈
        fn format_symbol_stack(stack: &[String]) -> String {
            stack.join("")
        }

        // 格式化输入串
        // 注意：闭包可以捕获 self，所以可以直接使用 self.adapter
        let format_input = |tokens: &[Token], start_index: usize| -> String {
            let mut parts: Vec<String> = Vec::new();
            for t in &tokens[start_index..] {
                if t.kind == "#" || t.value == ";" {
                    parts.push("#".to_string());
                    break;
                } else {
                    parts.push(t.value.clone());
                }
            }
            if parts.is_empty() || parts.last().map(|s| s.as_str()) != Some("#") {
                parts.push("#".to_string());
            }
            parts.join(" ")
        };

        // 创建分析过程追踪记录 (Trace)
        fn make_trace(
            step: usize,
            symbol_stack: &str,
            input: &str,
            action_desc: &str,
            state_stack: &str,
            action_entry: &str,
            goto_entry: &str,
        ) -> String {
            format!(
                "{}|||{}|||{}|||{}|||{}|||{}|||{}",
                step, symbol_stack, input, action_desc, state_stack, action_entry, goto_entry
            )
        }

        loop {
            let current_state = *state_stack.last().unwrap();

            // 获取当前 Token
            let (token, _is_eof) = if token_index < tokens.len() {
                (&tokens[token_index], false)
            } else {
                return self.handle_eof(trace, step_num, &state_stack, &symbol_stack, token_index);
            };

            let is_line_end = token.value == ";";

            // 确定 Lookahead (前进符)
            let lookahead_key = if is_line_end {
                "#".to_string()
            } else {
                self.adapter.get_terminal(token)
            };

            // 查 ACTION 表
            let action_entry = self
                .table
                .action
                .get(&(current_state, lookahead_key.clone()));

            // === 关键修改：先记录当前状态快照，再执行动作 ===
            let curr_state_str = format_state_stack(&state_stack);
            let curr_symbol_str = format_symbol_stack(&symbol_stack);
            let curr_input_str = format_input(tokens, token_index);

            match action_entry {
                Some(Action::Shift(next_state)) => {
                    step_num += 1;

                    // 1. 记录移进前的状态
                    trace.push(make_trace(
                        step_num,
                        &curr_symbol_str,
                        &curr_input_str,
                        "移进",
                        &curr_state_str,
                        &format!("S{}", next_state),
                        "",
                    ));

                    // 2. 执行移进
                    state_stack.push(*next_state);
                    let sym_display = self.adapter.get_terminal(token);
                    symbol_stack.push(sym_display);
                    token_index += 1;
                }
                Some(Action::Reduce(prod)) => {
                    step_num += 1;

                    // 计算弹出数量
                    let mut pop_k = prod.rhs.len();
                    if pop_k == 1 && prod.rhs[0] == Symbol::Epsilon {
                        pop_k = 0;
                    }

                    // 计算 GOTO（在弹出前先算出暴露的状态）
                    // 我们需要知道弹出后会暴露哪个状态
                    let will_expose_state = if pop_k < state_stack.len() {
                        state_stack[state_stack.len() - 1 - pop_k]
                    } else {
                        0
                    };

                    let goto_result = self.table.goto.get(&(will_expose_state, prod.lhs.clone()));
                    let goto_str = match goto_result {
                        Some(gs) => gs.to_string(),
                        None => String::new(),
                    };

                    // 格式化产生式右部
                    let rhs_str = if pop_k == 0 {
                        "ε".to_string()
                    } else {
                        prod.rhs
                            .iter()
                            .map(|s| s.to_string())
                            .collect::<Vec<_>>()
                            .join("")
                    };

                    // 1. 记录归约前的状态（显示当前状态）
                    trace.push(make_trace(
                        step_num,
                        &curr_symbol_str,
                        &curr_input_str,
                        &format!("归约({}→{})", prod.lhs, rhs_str),
                        &curr_state_str,
                        &format!("r{}", prod.id),
                        &goto_str,
                    ));

                    // 2. 执行归约：弹出
                    for _ in 0..pop_k {
                        state_stack.pop();
                        symbol_stack.pop();
                    }

                    // 3. 执行 GOTO
                    if let Some(goto_state) = goto_result {
                        state_stack.push(*goto_state);
                        symbol_stack.push(prod.lhs.clone());
                    } else {
                        return (
                            ParseResult::err(
                                ParseError {
                                    message: format!(
                                        "Goto Error: GOTO[{}, {}] 未定义",
                                        will_expose_state, prod.lhs
                                    ),
                                    position: token.start,
                                    expected: vec![],
                                    found: format!("State {} on {}", will_expose_state, prod.lhs),
                                },
                                trace,
                            ),
                            token_index,
                        );
                    }
                }
                Some(Action::Accept) => {
                    step_num += 1;
                    trace.push(make_trace(
                        step_num,
                        &curr_symbol_str,
                        &curr_input_str,
                        "接受",
                        &curr_state_str,
                        "acc",
                        "",
                    ));
                    if is_line_end {
                        token_index += 1;
                    }
                    return (ParseResult::ok(trace), token_index);
                }
                Some(Action::Error) | None => {
                    step_num += 1;
                    trace.push(make_trace(
                        step_num,
                        &curr_symbol_str,
                        &curr_input_str,
                        "错误",
                        &curr_state_str,
                        "err",
                        "",
                    ));
                    return (
                        ParseResult::err(
                            ParseError {
                                message: "Unexpected symbol".to_string(), // 这里的 message 其实不会被用到，因为 expected 不为空
                                position: token.start,
                                expected: self.table.get_expected_terminals(current_state),
                                found: self.adapter.get_terminal(token),
                            },
                            trace,
                        ),
                        token_index,
                    );
                }
            }
        }
    }

    fn handle_eof(
        &self,
        trace: Vec<String>,
        step_num: usize,
        state_stack: &[usize],
        symbol_stack: &[String],
        token_index: usize,
    ) -> (ParseResult, usize) {
        let current_state = *state_stack.last().unwrap();
        let action_entry = self.table.action.get(&(current_state, "#".to_string()));

        let curr_state_str: String = state_stack
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join("");
        let curr_symbol_str: String = symbol_stack.join("");

        let mut trace = trace;
        let step = step_num + 1;

        match action_entry {
            Some(Action::Accept) => {
                trace.push(format!(
                    "{}|||{}|||#|||接受|||{}|||acc|||",
                    step, curr_symbol_str, curr_state_str
                ));
                (ParseResult::ok(trace), token_index)
            }
            _ => {
                trace.push(format!(
                    "{}|||{}|||#|||错误|||{}|||err|||",
                    step, curr_symbol_str, curr_state_str
                ));
                (
                    ParseResult::err(
                        ParseError {
                            message: "Unexpected end of input".to_string(),
                            position: 0,
                            expected: self.table.get_expected_terminals(current_state),
                            found: "#".to_string(),
                        },
                        trace,
                    ),
                    token_index,
                )
            }
        }
    }
}
