/// Token 定义与优先级
#[derive(Clone, Debug)]
pub struct TokenDefinition {
    pub id: usize,       // 唯一标识
    pub name: String,    // 比如 "INTEGER"
    pub regex: String,   // 比如 "if", "[0-9]+"
    pub priority: usize, // 优先级：数字越小优先级越高 (关键字 > 标识符)
}

impl TokenDefinition {
    pub fn new(
        id: usize,
        name: impl Into<String>,
        regex: impl Into<String>,
        priority: usize,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            regex: regex.into(),
            priority,
        }
    }
}

/// DFA 转换表的一行
#[derive(Clone, Debug)]
pub struct DfaTableRow {
    pub state_id: u32,
    pub label: String, // 状态标签（由NFA状态集合组成）
    pub is_start: bool,
    pub is_accept: bool,
    pub token_rule_id: Option<usize>, // 如果是接受态，它是哪个 Token？
    pub nfa_states: Vec<u32>,         // 该DFA状态对应的NFA节点集合

    // 核心数据：列是字符，值是目标状态ID
    // 使用 BTreeMap 保证列按字符顺序排列
    pub transitions: std::collections::BTreeMap<char, u32>,
}

/// DFA 转换表
#[derive(Clone, Debug)]
pub struct DfaTable {
    pub rows: Vec<DfaTableRow>,
    pub alphabet: Vec<char>, // 表头：所有出现过的终结符
}

impl DfaTable {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            alphabet: Vec::new(),
        }
    }
}

impl Default for DfaTable {
    fn default() -> Self {
        Self::new()
    }
}
