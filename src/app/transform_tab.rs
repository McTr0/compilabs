//! 文法转换标签页

use crate::grammar::{parse_bnf, parse_textbook, Grammar, GrammarFormat};
use crate::transform;
use eframe::egui;

/// 可嵌入的文法转换标签页
pub struct GrammarTransformTab {
    input_text: String,
    original_grammar: Option<Grammar>,
    transformed_grammar: Option<Grammar>,
    output_text: String,
    input_format: GrammarFormat,
    output_format: GrammarFormat,
    file_path: String,
    output_path: String,
    error: Option<String>,
}

impl GrammarTransformTab {
    pub fn new() -> Self {
        Self {
            input_text: String::new(),
            original_grammar: None,
            transformed_grammar: None,
            output_text: String::new(),
            input_format: GrammarFormat::Textbook,
            output_format: GrammarFormat::Textbook,
            file_path: crate::config::TRANSFORM_GRAMMAR_FILE_PATH.to_string(),
            output_path: "src/config/grammar_out.txt".to_string(),
            error: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let available_width = ui.available_width();
        let available_height = ui.available_height();
        let column_width = (available_width - 20.0) / 2.0;

        ui.horizontal_centered(|ui| {
            // 左侧：输入区域
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.label(egui::RichText::new("原始文法").strong().size(28.0));
                ui.add_space(5.0);

                // 控制按钮行
                ui.horizontal(|ui| {
                    let file_name = std::path::Path::new(&self.file_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy();

                    if ui
                        .button(egui::RichText::new(format!("📂 从 {} 加载", file_name)).size(18.0))
                        .clicked()
                    {
                        if let Ok(content) = std::fs::read_to_string(&self.file_path) {
                            self.input_text = content;
                            self.error = None;
                        } else {
                            self.error = Some("无法读取文件".to_string());
                        }
                    }

                    if ui
                        .button(egui::RichText::new("📋 复制 ε").size(18.0))
                        .clicked()
                    {
                        ui.ctx().copy_text("ε".to_string());
                    }

                    if ui
                        .button(egui::RichText::new("🔍 解析").size(18.0))
                        .clicked()
                    {
                        self.parse_only();
                    }
                });

                ui.horizontal(|ui| {
                    if ui
                        .button(egui::RichText::new("(1) 消除左递归").size(18.0))
                        .clicked()
                    {
                        self.parse_and_eliminate();
                    }

                    if ui
                        .button(egui::RichText::new("(2) 提取左因子").size(18.0))
                        .clicked()
                    {
                        self.extract_left_factors();
                    }

                    if ui
                        .button(egui::RichText::new("🔄 一键转换").size(18.0))
                        .clicked()
                    {
                        self.transform_all();
                    }
                });

                // 输入格式选择
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("输入格式:").size(18.0));
                    ui.selectable_value(
                        &mut self.input_format,
                        GrammarFormat::Textbook,
                        egui::RichText::new("教科书").size(18.0),
                    );
                    ui.selectable_value(
                        &mut self.input_format,
                        GrammarFormat::Bnf,
                        egui::RichText::new("BNF").size(18.0),
                    );
                });

                // 输入编辑区
                let text_height = available_height - 150.0;
                egui::ScrollArea::vertical()
                    .id_salt("transform_input_scroll")
                    .max_height(text_height)
                    .show(ui, |ui| {
                        let response = ui.add_sized(
                            egui::vec2(column_width - 10.0, text_height),
                            egui::TextEdit::multiline(&mut self.input_text)
                                .font(egui::FontId::monospace(18.0))
                                .hint_text("在此输入文法..."),
                        );

                        if let Some(ref err) = self.error {
                            if response.changed() {
                                self.error = None;
                            } else {
                                ui.label(
                                    egui::RichText::new(format!("⚠ {}", err))
                                        .color(egui::Color32::from_rgb(200, 100, 100))
                                        .size(18.0),
                                );
                            }
                        }
                    });
            });

            ui.separator();

            // 右侧：输出区域
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.label(egui::RichText::new("转换结果").strong().size(28.0));

                // 输出格式选择
                let format_changed = ui
                    .horizontal(|ui| {
                        ui.label(egui::RichText::new("输出格式:").size(18.0));
                        let t = ui.selectable_value(
                            &mut self.output_format,
                            GrammarFormat::Textbook,
                            egui::RichText::new("教科书").size(18.0),
                        );
                        let b = ui.selectable_value(
                            &mut self.output_format,
                            GrammarFormat::Bnf,
                            egui::RichText::new("BNF").size(18.0),
                        );

                        if ui
                            .button(egui::RichText::new("🗑 清除").size(18.0))
                            .clicked()
                        {
                            self.clear();
                        }

                        if ui
                            .button(egui::RichText::new("💾 导出").size(18.0))
                            .clicked()
                        {
                            self.export_to_file();
                        }
                        t.changed() || b.changed()
                    })
                    .inner;

                if format_changed {
                    if let Some(grammar) = self.transformed_grammar.clone() {
                        self.update_output(&grammar);
                    }
                }

                // 统计信息
                if let Some(ref grammar) = self.transformed_grammar {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "非终结符: {} | 终结符: {} | 产生式: {}",
                                grammar.non_terminals.len(),
                                grammar.terminals.len(),
                                grammar.productions.len()
                            ))
                            .size(18.0),
                        );
                    });
                }

                // 输出显示区
                let output_height = available_height - 120.0;
                egui::ScrollArea::vertical()
                    .id_salt("transform_output_scroll")
                    .max_height(output_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, output_height),
                            egui::TextEdit::multiline(&mut self.output_text)
                                .font(egui::FontId::monospace(18.0)),
                        );
                    });
            });
        });
    }

    fn parse_and_eliminate(&mut self) {
        self.error = None;
        let result = match self.input_format {
            GrammarFormat::Textbook => parse_textbook(&self.input_text),
            GrammarFormat::Bnf => parse_bnf(&self.input_text),
        };

        match result {
            Ok(g) => {
                self.original_grammar = Some(g.clone());
                let mut transformed = g;
                transform::eliminate_all(&mut transformed);
                self.update_output(&transformed);
                self.transformed_grammar = Some(transformed);
            }
            Err(e) => {
                self.error = Some(format!("解析错误: {}", e));
                self.output_text = format!("解析错误: {}", e);
            }
        }
    }

    fn extract_left_factors(&mut self) {
        let grammar = self
            .transformed_grammar
            .as_ref()
            .or(self.original_grammar.as_ref());
        if let Some(g) = grammar {
            let mut transformed = g.clone();
            transform::extract_all(&mut transformed);
            self.update_output(&transformed);
            self.transformed_grammar = Some(transformed);
        }
    }

    fn transform_all(&mut self) {
        self.parse_and_eliminate();
        if self.original_grammar.is_some() && self.error.is_none() {
            self.extract_left_factors();
        }
    }

    fn parse_only(&mut self) {
        self.error = None;
        let result = match self.input_format {
            GrammarFormat::Textbook => parse_textbook(&self.input_text),
            GrammarFormat::Bnf => parse_bnf(&self.input_text),
        };

        match result {
            Ok(g) => {
                self.original_grammar = Some(g.clone());
                self.transformed_grammar = Some(g.clone());
                self.update_output(&g);
            }
            Err(e) => {
                self.error = Some(format!("解析错误: {}", e));
                self.output_text = format!("解析错误: {}", e);
            }
        }
    }

    fn clear(&mut self) {
        self.original_grammar = None;
        self.transformed_grammar = None;
        self.output_text.clear();
        self.error = None;
    }

    fn update_output(&mut self, grammar: &Grammar) {
        self.output_text = match self.output_format {
            GrammarFormat::Textbook => grammar.to_textbook_string(),
            GrammarFormat::Bnf => grammar.to_bnf_string(),
        };
    }

    fn export_to_file(&mut self) {
        if let Some(ref g) = self.transformed_grammar {
            match g.export_to_file(&self.output_path) {
                Ok(_) => self.error = Some(format!("✓ 已导出到 {}", self.output_path)),
                Err(e) => self.error = Some(format!("导出失败: {}", e)),
            }
        }
    }
}
