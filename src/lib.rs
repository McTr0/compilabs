//! Compilabs - 编译器实验库
//!
//! 提供 NFA/DFA 构建、词法分析、文法解析以及 LL(1)/SLR 语法分析支持。

pub mod app;
pub mod config;
pub mod dfa;
pub mod edge;
pub mod grammar;
pub mod lexer;
pub mod ll1;
pub mod nfa;
pub mod node;
pub mod sdt;
pub mod slr1;
pub mod transform;
