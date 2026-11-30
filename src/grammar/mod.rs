//! 文法模块
//!
//! 提供核心文法数据结构及解析支持。

mod grammar;
pub mod parser;
pub mod token_adapter;

pub use grammar::*;
pub use parser::{parse_bnf, parse_textbook};
