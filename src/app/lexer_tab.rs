use crate::lexer::Lexer;
use crate::lexer::{DfaTable, TokenDefinition};
use eframe::egui;

pub struct LexerTab {
    input_text: String,
    output_text: String,
}

impl Default for LexerTab {
    fn default() -> Self {
        Self {
            input_text: String::new(),
            output_text: String::new(),
        }
    }
}

impl LexerTab {
    pub fn new() -> Self {
        Self::default()
    }

    /// 格式化 Token 输出
    fn format_token(&self, token: &crate::lexer::Token, _rules: &[TokenDefinition]) -> String {
        let label = &token.dfa_label;

        if label.contains("Acc6") {
            // 关键字
            format!("<{}, ->", token.value)
        } else if label.contains("Acc5") {
            // 运算符和界符
            format!("<{}, ->", token.value)
        } else if label.contains("Acc1") {
            // 标识符
            format!("<0, {}>", token.value)
        } else if label.contains("Acc2") {
            // 十进制整数
            format!("<1, {}>", token.value)
        } else if label.contains("Acc3") {
            // 八进制整数
            format!("<2, {}>", token.value)
        } else if label.contains("Acc4") {
            // 十六进制整数
            format!("<3, {}>", token.value)
        } else {
            // 未知类型
            format!("<UNKNOWN, {}> (label: {})", token.value, label)
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        dfa_table: Option<&DfaTable>,
        token_rules: &[TokenDefinition],
    ) {
        ui.heading("词法分析器");
        ui.separator();

        let available_width = ui.available_width();
        let available_height = ui.available_height();
        let column_width = (available_width - 20.0) / 2.0;

        ui.horizontal_centered(|ui| {
            // 左侧：输入区域
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.strong("源代码输入");
                ui.horizontal(|ui| {
                    let file_name = std::path::Path::new(crate::config::TOKEN_FILE_PATH)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy();

                    if ui.button(format!("从 {} 加载", file_name)).clicked() {
                        if let Ok(content) = std::fs::read_to_string(crate::config::TOKEN_FILE_PATH)
                        {
                            self.input_text = content;
                        } else {
                            self.output_text =
                                format!("错误：无法读取 {}", crate::config::TOKEN_FILE_PATH);
                        }
                    }
                    if ui.button("▶ 开始分析").clicked() {
                        if let Some(table) = dfa_table {
                            let mut lexer = Lexer::new(&self.input_text, table, token_rules);
                            let tokens = lexer.tokenize_all();
                            self.output_text = tokens
                                .iter()
                                .map(|t| self.format_token(t, token_rules))
                                .collect::<Vec<_>>()
                                .join("\n");
                        } else {
                            self.output_text = "错误：请先构建 DFA 表".to_string();
                        }
                    }
                });

                let text_height = available_height - 80.0;
                egui::ScrollArea::vertical()
                    .id_salt("lexer_input_scroll")
                    .max_height(text_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, text_height),
                            egui::TextEdit::multiline(&mut self.input_text)
                                .font(egui::FontId::monospace(18.0)),
                        );
                    });
            });

            ui.separator();

            // 右侧：输出区域
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.strong("Token 输出（二元式）");

                let text_height = available_height - 35.0;
                egui::ScrollArea::vertical()
                    .id_salt("lexer_output_scroll")
                    .max_height(text_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, text_height),
                            egui::TextEdit::multiline(&mut self.output_text)
                                .font(egui::FontId::monospace(18.0)),
                        );
                    });
            });
        });
    }
}
