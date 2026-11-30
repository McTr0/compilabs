//! LL(1) 分析过程追踪模块
//!
//! 定义 FIRST/FOLLOW 集计算过程的详细记录数据结构

use std::collections::{HashMap, HashSet};

/// FIRST 集计算结果的类型别名
pub type FirstSets = HashMap<String, HashSet<String>>;

/// FOLLOW 集计算结果的类型别名
pub type FollowSets = HashMap<String, HashSet<String>>;

/// 描述单步操作的类型
#[derive(Clone, Debug)]
pub enum StepType {
    /// 初始化
    Init,
    /// 向 FIRST 集添加元素
    FirstAdd {
        symbol: String,
        token: String,
        source: String,
    },
    /// 向 FOLLOW 集添加元素
    FollowAdd {
        symbol: String,
        token: String,
        source: String,
    },
    /// 迭代检查点
    IterationCheck { changed: bool, iteration: usize },
    /// 计算结束
    Finished,
}

/// 记录每一步状态的快照
#[derive(Clone, Debug)]
pub struct AnalysisStep {
    /// 步骤索引
    pub step_index: usize,
    /// 当前动作类型
    pub action: StepType,
    /// 用于UI显示的人类可读描述
    pub description: String,
    /// 当前集合快照
    pub sets: HashMap<String, HashSet<String>>,
}

/// 分析日志：步骤序列
pub type AnalysisLog = Vec<AnalysisStep>;

impl AnalysisStep {
    /// 创建一个新的分析步骤（带集合快照）
    pub fn new(
        step_index: usize,
        action: StepType,
        description: String,
        sets: HashMap<String, HashSet<String>>,
    ) -> Self {
        Self {
            step_index,
            action,
            description,
            sets,
        }
    }
}
