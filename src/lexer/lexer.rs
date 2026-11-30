use super::token::{DfaTable, TokenDefinition};

/// Token扫描结果
#[derive(Debug, Clone)]
pub struct Token {
    pub rule_id: usize,    // 匹配到的 Token 规则 ID
    pub kind: String,      // Token 类型名称（如 "ID", "NUMBER"）
    pub value: String,     // Token 的字面值
    pub dfa_label: String, // 该状态对应 NFA 节点的集合标签
    pub start: usize,      // 在输入文本中的起始偏移量
    pub len: usize,        // Token 长度（字节数）
}

/// 词法分析器
pub struct Lexer<'a> {
    input: &'a str,
    cursor: usize,
    table: &'a DfaTable,
    rules: &'a [TokenDefinition],
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str, table: &'a DfaTable, rules: &'a [TokenDefinition]) -> Self {
        Self {
            input,
            cursor: 0,
            table,
            rules,
        }
    }

    /// 获取下一个Token（最长匹配原则 / Maximal Munch）
    pub fn next_token(&mut self) -> Option<Token> {
        // 跳过空白符
        while self.cursor < self.input.len() {
            let ch = self.input[self.cursor..].chars().next()?;
            if !ch.is_whitespace() {
                break;
            }
            self.cursor += ch.len_utf8();
        }

        if self.cursor >= self.input.len() {
            return None;
        }

        // 找到开始状态
        let start_state = self
            .table
            .rows
            .iter()
            .find(|row| row.is_start)
            .map(|row| row.state_id)
            .unwrap_or(0);

        let mut current_state_id = start_state;
        let mut last_accept_state = None;
        let mut last_accept_pos = None;
        let mut last_accept_label = None;
        let mut current_pos = self.cursor;

        let chars: Vec<char> = self.input[self.cursor..].chars().collect();

        // 1. 贪婪匹配循环
        for &ch in chars.iter() {
            // 查找当前状态的转移
            let current_row = self
                .table
                .rows
                .iter()
                .find(|r| r.state_id == current_state_id);

            if let Some(row) = current_row {
                // 查表转移
                match row.transitions.get(&ch) {
                    Some(&next_id) => {
                        current_state_id = next_id;
                        current_pos += ch.len_utf8();

                        // 转移后检查新状态是否为接受态
                        if let Some(next_row) =
                            self.table.rows.iter().find(|r| r.state_id == next_id)
                        {
                            if next_row.is_accept {
                                let rule_id = next_row.token_rule_id.unwrap_or(next_id as usize);
                                last_accept_state = Some(rule_id);
                                last_accept_pos = Some(current_pos);
                                last_accept_label = Some(next_row.label.clone());
                            }
                        }
                    }
                    None => break, // 无法转移，进入死状态
                }
            }
        }

        // 2. 结果生成与回溯（Backtracking）
        match (last_accept_state, last_accept_pos, last_accept_label) {
            (Some(rule_id), Some(end_pos), Some(label)) => {
                let len = end_pos - self.cursor;
                let value = self.input[self.cursor..end_pos].to_string();
                let start = self.cursor;
                self.cursor = end_pos; // 指针前进

                let kind = if rule_id < self.rules.len() {
                    self.rules[rule_id].name.clone()
                } else {
                    "UNKNOWN".to_string()
                };

                Some(Token {
                    rule_id,
                    kind,
                    value,
                    dfa_label: label,
                    start,
                    len,
                })
            }
            _ => {
                // 错误处理：无法识别的字符，跳过一个字符继续尝试
                let ch = self.input[self.cursor..].chars().next()?;
                self.cursor += ch.len_utf8();

                // 递归尝试下一个
                self.next_token()
            }
        }
    }

    /// 重置词法分析器到开头
    pub fn reset(&mut self) {
        self.cursor = 0;
    }

    /// 获取当前位置的剩余输入
    pub fn remaining(&self) -> &str {
        &self.input[self.cursor..]
    }

    /// 将所有Token收集到Vec中
    pub fn tokenize_all(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(token) = self.next_token() {
            tokens.push(token);
        }
        tokens
    }
}
