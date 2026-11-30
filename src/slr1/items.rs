//! LR 项目与集合定义

use crate::grammar::Symbol;
use crate::slr1::sets::Production;
use std::collections::BTreeSet;
use std::fmt;

/// LR(0) 项目
/// A -> alpha . beta
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LRItem {
    pub production: Production,
    pub dot_position: usize,
}

impl LRItem {
    pub fn new(production: Production, dot_position: usize) -> Self {
        Self {
            production,
            dot_position,
        }
    }

    /// 获取点号后面的符号
    pub fn next_symbol(&self) -> Option<&Symbol> {
        self.production.rhs.get(self.dot_position)
    }

    /// 移动点号
    pub fn advance(&self) -> Option<Self> {
        if self.dot_position < self.production.rhs.len() {
            Some(Self {
                production: self.production.clone(),
                dot_position: self.dot_position + 1,
            })
        } else {
            None
        }
    }
}

impl fmt::Display for LRItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} → ", self.production.lhs)?;
        for (i, sym) in self.production.rhs.iter().enumerate() {
            if i == self.dot_position {
                write!(f, "• ")?;
            } else {
                write!(f, " ")?; // 前导空格
            }
            write!(f, "{}", sym)?;
        }
        if self.dot_position == self.production.rhs.len() {
            write!(f, " •")?;
        }
        Ok(())
    }
}

/// 项目集 (State)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSet {
    pub id: usize,
    pub items: BTreeSet<LRItem>,
}

impl ItemSet {
    pub fn new(id: usize, items: BTreeSet<LRItem>) -> Self {
        Self { id, items }
    }

    pub fn kernel_items(&self) -> Vec<&LRItem> {
        self.items
            .iter()
            .filter(|item| item.dot_position > 0 || item.production.lhs == "S'")
            .collect()
    }

    pub fn closure_items(&self) -> Vec<&LRItem> {
        self.items
            .iter()
            .filter(|item| item.dot_position == 0 && item.production.lhs != "S'")
            .collect()
    }
}
