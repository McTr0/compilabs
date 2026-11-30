//! RPN 语义动作处理器
//!
//! 实现 SemanticActionHandler，用于生成逆波兰式

use crate::lexer::Token;
use crate::sdt::semantics::{SemanticActionHandler, SemanticValue};
use crate::slr1::sets::Production;

/// SDT 翻译处理器
///
/// 无状态处理器，将表达式翻译为逆波兰式
pub struct Handler;

impl Handler {
    pub fn new() -> Self {
        Self
    }
}

impl SemanticActionHandler for Handler {
    fn on_shift(&mut self, token: &Token) -> SemanticValue {
        SemanticValue::new_leaf(&token.value)
    }

    fn on_reduce(&mut self, prod: &Production, mut children: Vec<SemanticValue>) -> SemanticValue {
        // 将RHS符号转换为字符串列表以便匹配
        let rhs_string: Vec<String> = prod.rhs.iter().map(|s| s.to_string()).collect();
        let rhs_match: Vec<&str> = rhs_string.iter().map(|s| s.as_str()).collect();
        let lhs = prod.lhs.as_str();

        match (lhs, rhs_match.as_slice()) {
            // E -> T
            ("E", ["T"]) => children.pop().unwrap_or(SemanticValue::new_empty()),

            // E -> E + T
            ("E", ["E", "+", "T"]) => {
                let t = children.pop().unwrap_or(SemanticValue::new_empty());
                let _plus = children.pop();
                let e = children.pop().unwrap_or(SemanticValue::new_empty());

                let mut code = e.code;
                code.extend(t.code);
                code.push("+".to_string());

                SemanticValue {
                    code,
                    text: String::new(),
                    value: None,
                }
            }

            // T -> F
            ("T", ["F"]) => children.pop().unwrap_or(SemanticValue::new_empty()),

            // T -> T * F
            ("T", ["T", "*", "F"]) => {
                let f = children.pop().unwrap_or(SemanticValue::new_empty());
                let _mul = children.pop();
                let t = children.pop().unwrap_or(SemanticValue::new_empty());

                let mut code = t.code;
                code.extend(f.code);
                code.push("*".to_string());

                SemanticValue {
                    code,
                    text: String::new(),
                    value: None,
                }
            }

            // F -> i
            ("F", ["i"]) => children.pop().unwrap_or(SemanticValue::new_empty()),

            // F -> ( E )
            ("F", ["(", "E", ")"]) => {
                let _rparen = children.pop();
                let e = children.pop().unwrap_or(SemanticValue::new_empty());
                let _lparen = children.pop();
                e
            }

            // 默认动作的回退处理（如果只有1个子节点则复制它）
            _ => {
                if children.len() == 1 {
                    children.pop().unwrap()
                } else {
                    SemanticValue::new_empty()
                }
            }
        }
    }

    fn get_action_description(&self, prod: &Production) -> String {
        let rhs_string: Vec<String> = prod.rhs.iter().map(|s| s.to_string()).collect();
        let rhs_match: Vec<&str> = rhs_string.iter().map(|s| s.as_str()).collect();
        match (prod.lhs.as_str(), rhs_match.as_slice()) {
            ("E", ["E", "+", "T"]) => "E.code := E.code || T.code || '+'".to_string(),
            ("T", ["T", "*", "F"]) => "T.code := T.code || F.code || '*'".to_string(),
            ("F", ["(", "E", ")"]) => "F.code := E.code".to_string(),
            _ => format!("复制 {}", prod.lhs),
        }
    }
}
