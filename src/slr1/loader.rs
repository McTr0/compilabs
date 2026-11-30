//! 文法加载器

use crate::grammar::{parse_textbook, Grammar};

/// 从文本加载文法
/// LR 分析不需要消除左递归或提取左公因子
pub fn load_grammar(text: &str) -> Grammar {
    parse_textbook(text).expect("文法解析失败")
}
