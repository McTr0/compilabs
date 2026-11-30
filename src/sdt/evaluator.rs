//! RPN 计算器 - 使用栈计算后缀表达式

/// 计算后缀表达式
pub fn evaluate(rpn: &[String]) -> Result<i64, String> {
    let mut stack: Vec<i64> = Vec::new();

    for token in rpn {
        // 尝试解析为数字
        if let Ok(num) = token.parse::<i64>() {
            stack.push(num);
        } else {
            // 是运算符
            match token.as_str() {
                "+" | "-" | "*" | "/" => {
                    if stack.len() < 2 {
                        return Err(format!("运算符 '{}' 需要两个操作数", token));
                    }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();

                    let result = match token.as_str() {
                        "+" => a + b,
                        "-" => a - b,
                        "*" => a * b,
                        "/" => {
                            if b == 0 {
                                return Err("除数不能为零".to_string());
                            }
                            a / b
                        }
                        _ => unreachable!(),
                    };
                    stack.push(result);
                }
                _ => return Err(format!("未知变量或符号: '{}'", token)),
            }
        }
    }

    if stack.len() != 1 {
        return Err(format!(
            "计算后栈中有 {} 个元素，应该只有 1 个",
            stack.len()
        ));
    }

    Ok(stack.pop().unwrap())
}

/// 带步骤追踪的计算
#[derive(Debug, Clone)]
pub struct EvaluationStep {
    pub token: String,
    pub action: String,
    pub stack: Vec<i64>,
    //用于表头显示
    pub is_header: bool,
    pub header_text: String,
}

impl EvaluationStep {
    pub fn new_header(text: String) -> Self {
        Self {
            token: String::new(),
            action: String::new(),
            stack: Vec::new(),
            is_header: true,
            header_text: text,
        }
    }
}

/// 计算栈状态（用于统一追踪显示）
#[derive(Debug, Clone)]
pub struct CalcState {
    pub action: String,
    pub stack_display: String,
}

/// 带计算栈状态追踪的计算
pub fn evaluate_with_calc_states(rpn: &[String]) -> (Result<i64, String>, Vec<CalcState>) {
    let mut stack: Vec<i64> = Vec::new();
    let mut states: Vec<CalcState> = Vec::new();

    for token in rpn {
        let token_trim = token.trim();
        if let Ok(num) = token_trim.parse::<i64>() {
            stack.push(num);
            states.push(CalcState {
                action: format!("压入 {}", num),
                stack_display: stack
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            });
        } else {
            match token_trim {
                "+" | "-" | "*" | "/" => {
                    if stack.len() < 2 {
                        return (
                            Err(format!(
                                "运算符 '{}' 需要两个操作数 (Stack: {:?})",
                                token, stack
                            )),
                            states,
                        );
                    }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();

                    let result = match token_trim {
                        "+" => a + b,
                        "-" => a - b,
                        "*" => a * b,
                        "/" => {
                            if b == 0 {
                                return (Err("除数不能为零".to_string()), states);
                            }
                            a / b
                        }
                        _ => unreachable!(),
                    };

                    stack.push(result);
                    states.push(CalcState {
                        action: format!("{} {} {} = {}", a, token, b, result),
                        stack_display: stack
                            .iter()
                            .map(|n| n.to_string())
                            .collect::<Vec<_>>()
                            .join(" "),
                    });
                }
                _ => return (Err(format!("未知变量或符号: '{}'", token)), states),
            }
        }
    }

    if stack.len() != 1 {
        return (
            Err(format!("计算后栈中有 {} 个元素: {:?}", stack.len(), stack)),
            states,
        );
    }

    (Ok(stack.pop().unwrap()), states)
}

pub fn evaluate_with_trace(rpn: &[String]) -> (Result<i64, String>, Vec<EvaluationStep>) {
    let mut stack: Vec<i64> = Vec::new();
    let mut trace: Vec<EvaluationStep> = Vec::new();

    for token in rpn {
        let token_trim = token.trim();
        if let Ok(num) = token_trim.parse::<i64>() {
            stack.push(num);
            trace.push(EvaluationStep {
                token: token.clone(),
                action: format!("压入 {}", num),
                stack: stack.clone(),
                is_header: false,
                header_text: String::new(),
            });
        } else {
            match token_trim {
                "+" | "-" | "*" | "/" => {
                    if stack.len() < 2 {
                        return (
                            Err(format!(
                                "运算符 '{}' 需要两个操作数 (Stack: {:?})",
                                token, stack
                            )),
                            trace,
                        );
                    }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();

                    let result = match token_trim {
                        "+" => a + b,
                        "-" => a - b,
                        "*" => a * b,
                        "/" => {
                            if b == 0 {
                                return (Err("除数不能为零".to_string()), trace);
                            }
                            a / b
                        }
                        _ => unreachable!(),
                    };

                    trace.push(EvaluationStep {
                        token: token.clone(),
                        action: format!("{} {} {} = {}", a, token, b, result),
                        stack: stack.clone(),
                        is_header: false,
                        header_text: String::new(),
                    });

                    stack.push(result);

                    // 更新栈显示
                    if let Some(last) = trace.last_mut() {
                        last.stack = stack.clone();
                    }
                }
                _ => return (Err(format!("未知变量或符号: '{}'", token)), trace),
            }
        }
    }

    if stack.len() != 1 {
        return (
            Err(format!("计算后栈中有 {} 个元素: {:?}", stack.len(), stack)),
            trace,
        );
    }

    (Ok(stack.pop().unwrap()), trace)
}
