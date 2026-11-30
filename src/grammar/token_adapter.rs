use crate::lexer::Token;
use std::collections::HashMap;

/// 词法单元到语法符号的适配器
///
/// 用于统一管理如何将 Lexer 生成的 Token 映射到 Parser 需要的终结符（Terminal）。
/// 例如：将 INTEGER_DEC(123) 映射为语法符号 "i"，或将 IDENTIFIER(abc) 映射为 "abc"。
#[derive(Clone, Debug)]
pub struct TokenAdapter {
    /// 映射规则: TokenKind -> TerminalSymbol
    /// 将特定的 Token 类型映射到固定的语法符号名称
    pub kind_map: HashMap<String, String>,

    /// 透传列表: 这些 TokenKind 将直接使用其 Value 作为语法符号
    pub pass_through_kinds: Vec<String>,
}

impl Default for TokenAdapter {
    fn default() -> Self {
        let mut kind_map = HashMap::new();
        // 默认整型映射为 "i" (根据常见教科书文法)
        kind_map.insert("INTEGER_DEC".to_string(), "i".to_string());
        kind_map.insert("INTEGER_OCT".to_string(), "i".to_string());
        kind_map.insert("INTEGER_HEX".to_string(), "i".to_string());

        kind_map.insert("IDENTIFIER".to_string(), "i".to_string());

        Self {
            kind_map,
            pass_through_kinds: vec![
                "SYMBOL".to_string(),
                // "IDENTIFIER".to_string()
            ],
        }
    }
}

impl TokenAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    /// 根据配置将 Token 转换为语法终结符
    pub fn get_terminal(&self, token: &Token) -> String {
        // 1. 特殊处理：分号作为行结束符，统一映射为 #
        if token.value == ";" {
            return "#".to_string();
        }

        // 2. 特殊处理：EOF
        if token.kind == "#" {
            return "#".to_string();
        }

        // 3. 检查是否在透传列表中 (Pass Through) -> 使用 Value
        if self.pass_through_kinds.iter().any(|k| k == &token.kind) {
            if token.value.is_empty() {
                return token.kind.clone();
            }
            return token.value.clone();
        }

        // 4. 检查映射表 (Map) -> 使用映射目标
        if let Some(mapped) = self.kind_map.get(&token.kind) {
            return mapped.clone();
        }

        // 5. 默认回退策略
        // 如果有值则用值，否则用类型名
        if token.value.is_empty() {
            token.kind.clone()
        } else {
            token.value.clone()
        }
    }
}
