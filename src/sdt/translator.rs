//! RPN 翻译器 - 基于 LR 分析的语法制导翻译
//!
//! 在 LR 分析过程中执行语义动作，构建逆波兰式

use crate::grammar::token_adapter::TokenAdapter;
use crate::lexer::Token;
use crate::sdt::semantics::{SemanticActionHandler, SemanticValue};
use crate::slr1::sets::Production;
use crate::slr1::table::{Action, LRTable};

/// 翻译结果
#[derive(Debug, Clone)]
pub struct TranslationResult {
    pub success: bool,
    pub rpn: Vec<String>,   // 逆波兰式（后缀表达式）
    pub rpn_string: String, // 格式化的 RPN 字符串
    pub error: Option<String>,
    pub trace: Vec<TraceStep>, // 分析过程追踪
}

/// 统一的追踪步骤 - 包含LR解析和RPN计算的所有信息
#[derive(Debug, Clone)]
pub struct TraceStep {
    pub step: usize,
    pub symbol_stack: String,    // 符号栈
    pub input: String,           // 输入符号串
    pub action: String,          // 动作描述
    pub state_stack: String,     // 状态栈
    pub action_entry: String,    // ACTION表项
    pub goto_entry: String,      // GOTO表项
    pub semantic_stack: String,  // 语义栈（RPN片段）
    pub semantic_action: String, // 语义动作描述
    pub calc_stack: String,      // 计算栈（RPN求值时使用）
    // 用于表头显示
    pub is_header: bool,
    pub header_text: String,
}

impl TraceStep {
    pub fn new_header(text: String) -> Self {
        Self {
            step: 0,
            symbol_stack: String::new(),
            input: String::new(),
            action: String::new(),
            state_stack: String::new(),
            action_entry: String::new(),
            goto_entry: String::new(),
            semantic_stack: String::new(),
            semantic_action: String::new(),
            calc_stack: String::new(),
            is_header: true,
            header_text: text,
        }
    }
}

/// SDT 翻译器 - 使用策略模式委托语义动作
pub struct Translator<'a, H: SemanticActionHandler> {
    table: &'a LRTable,
    handler: H,
    adapter: &'a TokenAdapter,
}

impl<'a, H: SemanticActionHandler> Translator<'a, H> {
    pub fn new(table: &'a LRTable, handler: H, adapter: &'a TokenAdapter) -> Self {
        Self {
            table,
            handler,
            adapter,
        }
    }

    /// 翻译表达式为逆波兰式
    pub fn translate(&mut self, tokens: &[Token]) -> TranslationResult {
        let mut state_stack: Vec<usize> = vec![0];
        let mut symbol_stack: Vec<String> = vec!["#".to_string()];
        // 初始化语义栈，使用与 '#' 匹配的占位符
        let mut semantic_stack: Vec<SemanticValue> = vec![SemanticValue::new_empty()];
        let mut trace: Vec<TraceStep> = Vec::new();
        let mut token_index = 0;
        let mut step_num = 0;

        loop {
            let current_state = *state_stack.last().unwrap();

            // 获取当前输入符号
            let (terminal, _token_value) = if token_index < tokens.len() {
                let tok = &tokens[token_index];
                let term = self.adapter.get_terminal(&tok);
                let val = tok.value.clone();
                (term, val)
            } else {
                ("#".to_string(), "".to_string())
            };

            // 查找动作
            let action = self.table.action.get(&(current_state, terminal.clone()));

            // === 捕获当前状态快照 (Before Action) ===
            let curr_state_str = format_stack(&state_stack);
            let curr_symbol_str = format_symbols(&symbol_stack);
            let curr_input_str = self.format_remaining_input(tokens, token_index);
            let curr_semantic_stack_str = format_semantic_stack(&semantic_stack);

            // 格式化 ACTION 表项
            let action_entry_str = match action {
                Some(Action::Shift(s)) => format!("S{}", s),
                Some(Action::Reduce(p)) => format!("R{}", p.id),
                Some(Action::Accept) => "acc".to_string(),
                Some(Action::Error) | None => String::new(),
            };

            match action {
                Some(Action::Shift(next_state)) => {
                    step_num += 1;

                    // 1. 记录 Trace (Snapshot)
                    let step = TraceStep {
                        step: step_num,
                        symbol_stack: curr_symbol_str,
                        input: curr_input_str,
                        action: format!("移进 {}", terminal),
                        state_stack: curr_state_str,
                        action_entry: action_entry_str,
                        goto_entry: String::new(),
                        semantic_stack: curr_semantic_stack_str,
                        semantic_action: String::new(),
                        calc_stack: String::new(),
                        is_header: false,
                        header_text: String::new(),
                    };
                    trace.push(step);

                    // 2. 执行动作
                    state_stack.push(*next_state);
                    symbol_stack.push(terminal.clone());

                    // 调用语义动作处理器
                    let current_token = &tokens[token_index];
                    let sem_val = self.handler.on_shift(current_token);
                    semantic_stack.push(sem_val);

                    token_index += 1;
                }

                Some(Action::Reduce(prod)) => {
                    step_num += 1;

                    // 预计算 GOTO
                    let pop_count = prod.rhs.len();
                    // 模拟弹出后的栈顶状态
                    let exposed_state = if pop_count < state_stack.len() {
                        state_stack[state_stack.len() - 1 - pop_count]
                    } else {
                        0
                    };

                    let goto_val = self.table.goto.get(&(exposed_state, prod.lhs.clone()));
                    let goto_str = if let Some(g) = goto_val {
                        g.to_string()
                    } else {
                        String::new()
                    };

                    let semantic_action_desc = self.handler.get_action_description(prod);

                    // 1. 记录 Trace (Snapshot)
                    let step = TraceStep {
                        step: step_num,
                        symbol_stack: curr_symbol_str,
                        input: curr_input_str,
                        action: format!("归约 {} → {}", prod.lhs, self.format_rhs(prod)),
                        state_stack: curr_state_str,
                        action_entry: action_entry_str,
                        goto_entry: goto_str,
                        semantic_stack: curr_semantic_stack_str,
                        semantic_action: semantic_action_desc,
                        calc_stack: String::new(),
                        is_header: false,
                        header_text: String::new(),
                    };
                    trace.push(step);

                    // 2. 执行归约动作
                    // 弹出语义值 (先执行处理器逻辑以获取子项)
                    let mut children: Vec<SemanticValue> = Vec::new();
                    for _ in 0..pop_count {
                        children.push(semantic_stack.pop().unwrap_or(SemanticValue::new_empty()));
                    }
                    children.reverse();
                    let new_sem_val = self.handler.on_reduce(prod, children);

                    // 弹出状态/符号栈
                    for _ in 0..pop_count {
                        state_stack.pop();
                        symbol_stack.pop();
                    }

                    // 压入 LHS 和 GOTO
                    symbol_stack.push(prod.lhs.clone());
                    if let Some(g) = goto_val {
                        state_stack.push(*g);
                    }
                    // 压入新语义值
                    semantic_stack.push(new_sem_val);
                }

                Some(Action::Accept) => {
                    step_num += 1;
                    // 1. 记录 Trace
                    let step = TraceStep {
                        step: step_num,
                        symbol_stack: curr_symbol_str,
                        input: curr_input_str,
                        action: "接受".to_string(),
                        state_stack: curr_state_str,
                        action_entry: action_entry_str,
                        goto_entry: String::new(),
                        semantic_stack: curr_semantic_stack_str,
                        semantic_action: String::new(),
                        calc_stack: String::new(),
                        is_header: false,
                        header_text: String::new(),
                    };
                    trace.push(step);

                    // 最终结果
                    if let Some(final_val) = semantic_stack.last() {
                        let rpn = final_val.code.clone();
                        let rpn_string = rpn.join(",");
                        return TranslationResult {
                            success: true,
                            rpn,
                            rpn_string,
                            error: None,
                            trace,
                        };
                    } else {
                        return TranslationResult {
                            success: true,
                            rpn: Vec::new(),
                            rpn_string: String::new(),
                            error: Some("语义栈为空".to_string()),
                            trace,
                        };
                    }
                }

                _ => {
                    step_num += 1;
                    let step = TraceStep {
                        step: step_num,
                        symbol_stack: curr_symbol_str,
                        input: curr_input_str,
                        action: "错误".to_string(),
                        state_stack: curr_state_str,
                        action_entry: String::new(),
                        goto_entry: String::new(),
                        semantic_stack: curr_semantic_stack_str,
                        semantic_action: String::new(),
                        calc_stack: String::new(),
                        is_header: false,
                        header_text: String::new(),
                    };
                    trace.push(step);

                    return TranslationResult {
                        success: false,
                        rpn: Vec::new(),
                        rpn_string: String::new(),
                        error: Some(format!(
                            "状态 {} 遇到 '{}' 时无有效动作",
                            current_state, terminal
                        )),
                        trace,
                    };
                }
            }
        }
    }

    fn format_remaining_input(&self, tokens: &[Token], start: usize) -> String {
        tokens[start..]
            .iter()
            .map(|t| t.value.clone())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn format_rhs(&self, prod: &Production) -> String {
        if prod.rhs.is_empty() {
            "ε".to_string()
        } else {
            prod.rhs
                .iter()
                .map(|s| format!("{}", s))
                .collect::<Vec<_>>()
                .join(" ")
        }
    }
}

fn format_stack(stack: &[usize]) -> String {
    stack
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_symbols(stack: &[String]) -> String {
    stack.join(" ")
}

/// 格式化语义栈 - 统一使用列表形式，方便体现"栈"的概念
fn format_semantic_stack(stack: &[SemanticValue]) -> String {
    if stack.is_empty() {
        return "[]".to_string();
    }

    let elements: Vec<String> = stack
        .iter()
        .map(|s| {
            if s.code.is_empty() {
                "_".to_string() // 使用 _ 表示占位符或空
            } else if s.code.len() == 1 {
                s.code[0].clone() // 不加引号
            } else {
                // 多个元素的code，用逗号分隔
                format!(
                    "[{}]",
                    s.code
                        .iter()
                        //.map(|c| format!("\"{}\"", c))
                        .map(|c| c.clone())
                        .collect::<Vec<_>>()
                        .join(",")
                )
            }
        })
        .collect();

    format!("[{}]", elements.join(", "))
}
