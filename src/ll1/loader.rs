use crate::grammar::{parse_textbook, Grammar};
use crate::transform::{left_factor, left_recursion};

/// 从文本加载并转换文法
///
/// 1. 解析原始文法
/// 2. 消除左递归
/// 3. 提取左公因子
pub fn load_and_transform_grammar(text: &str) -> Grammar {
    let mut grammar = parse_custom_grammar(text);
    left_recursion::eliminate_all(&mut grammar);
    left_factor::extract_all(&mut grammar);
    grammar
}

fn parse_custom_grammar(input: &str) -> Grammar {
    parse_textbook(input).expect("文法解析失败")
}
