//! 语义动作处理器接口
//!
//! 定义 SemanticActionHandler trait，将语义动作从 LR 分析器中解耦

use crate::lexer::Token;
use crate::slr1::sets::Production;

/// 语义值 - 存储每个符号的属性
#[derive(Debug, Clone)]
pub struct SemanticValue {
    /// 后缀表达式片段 (CODE 属性)
    pub code: Vec<String>,
    /// 原始文本值（用于叶子节点）
    pub text: String,
    /// 数值（用于计算器场景）
    pub value: Option<f64>,
}

impl SemanticValue {
    /// 创建叶子节点的语义值（用于 Shift 时）
    pub fn new_leaf(text: &str) -> Self {
        Self {
            code: vec![text.to_string()],
            text: text.to_string(),
            value: text.parse().ok(),
        }
    }

    /// 创建空语义值
    pub fn new_empty() -> Self {
        Self {
            code: Vec::new(),
            text: String::new(),
            value: None,
        }
    }

    /// 创建带数值的语义值
    pub fn new_value(val: f64) -> Self {
        Self {
            code: Vec::new(),
            text: val.to_string(),
            value: Some(val),
        }
    }
}

/// 语义动作处理器接口
///
/// 使用 `&mut self` 以支持有状态的处理器（符号表、计数器等）
pub trait SemanticActionHandler {
    /// 当移进终结符时调用
    ///
    /// Handler 决定如何将 Token 包装成 SemanticValue
    fn on_shift(&mut self, token: &Token) -> SemanticValue;

    /// 当按产生式归约时调用
    ///
    /// - `prod`: 归约使用的产生式
    /// - `children`: 右部符号的语义值列表（已按正序排列）
    /// - 返回: 新的语义值（将压入语义栈）
    fn on_reduce(&mut self, prod: &Production, children: Vec<SemanticValue>) -> SemanticValue;

    /// 获取语义动作的描述（用于追踪显示）
    fn get_action_description(&self, prod: &Production) -> String {
        format!("按产生式 {} 归约", prod.id)
    }
}
