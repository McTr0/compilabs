//! 分析过程追踪模块
//!
//! 定义分析过程的详细记录数据结构

use std::collections::HashMap;

/// 描述单步操作的类型
#[derive(Clone, Debug)]
pub enum StepType {
    /// 初始化
    Init,
    /// 状态集操作 (Closure/Goto)
    StateGen {
        state_id: usize,
        description: String,
    },
    /// 分析表生成
    TableGen {
        state_id: usize,
        symbol: String,
        action: String,
    },
    /// 分析过程动作
    ParseAction {
        stack: String,
        input: String,
        action: String,
    },
    /// 计算结束
    Finished,
    /// 通用信息
    Info(String),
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
    /// 可选的数据快照 (这里先用通用Map，具体可视化再定)
    pub data: Option<HashMap<String, String>>,
}

/// 分析日志：步骤序列
pub type AnalysisLog = Vec<AnalysisStep>;

impl AnalysisStep {
    /// 创建一个新的分析步骤
    pub fn new(step_index: usize, action: StepType, description: String) -> Self {
        Self {
            step_index,
            action,
            description,
            data: None,
        }
    }
}
