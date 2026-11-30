//! SLR(1) 分析标签页 - 简化版

use crate::grammar::{parse_textbook, Grammar, Symbol};
use eframe::egui;

/// SLR(1) 分析标签页
pub struct SLR1Tab {
    input_text: String,
    output_text: String,
    grammar: Option<Grammar>,
    error: Option<String>,
}

impl SLR1Tab {
    pub fn new() -> Self {
        Self {
            input_text: String::new(),
            output_text: String::new(),
            grammar: None,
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

                ui.label(egui::RichText::new("输入文法").strong().size(24.0));
                ui.add_space(5.0);

                ui.horizontal(|ui| {
                    if ui
                        .button(egui::RichText::new("📂 加载").size(16.0))
                        .clicked()
                    {
                        if let Ok(content) = std::fs::read_to_string("src/config/grammar.txt") {
                            self.input_text = content;
                            self.error = None;
                        }
                    }

                    if ui
                        .button(egui::RichText::new("🔨 分析").size(16.0))
                        .clicked()
                    {
                        self.analyze();
                    }

                    if ui
                        .button(egui::RichText::new("🗑 清除").size(16.0))
                        .clicked()
                    {
                        self.clear();
                    }
                });

                let text_height = available_height - 100.0;
                egui::ScrollArea::vertical()
                    .id_salt("slr1_input_scroll")
                    .max_height(text_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, text_height),
                            egui::TextEdit::multiline(&mut self.input_text)
                                .font(egui::FontId::monospace(16.0))
                                .hint_text("输入文法..."),
                        );
                    });

                if let Some(ref err) = self.error {
                    ui.label(
                        egui::RichText::new(format!("⚠ {}", err))
                            .color(egui::Color32::RED)
                            .size(14.0),
                    );
                }
            });

            ui.separator();

            // 右侧：结果显示
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.label(egui::RichText::new("SLR(1) 分析结果").strong().size(24.0));
                ui.add_space(5.0);

                let output_height = available_height - 60.0;
                egui::ScrollArea::vertical()
                    .id_salt("slr1_output_scroll")
                    .max_height(output_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, output_height),
                            egui::TextEdit::multiline(&mut self.output_text)
                                .font(egui::FontId::monospace(14.0))
                                .interactive(false),
                        );
                    });
            });
        });
    }

    fn analyze(&mut self) {
        self.error = None;
        self.output_text.clear();

        match parse_textbook(&self.input_text) {
            Ok(grammar) => {
                let mut output = String::new();

                output.push_str("=== 文法信息 ===\n\n");

                if let Some(ref start) = grammar.start_symbol {
                    output.push_str(&format!("起始符号: {}\n", start));
                }

                output.push_str(&format!(
                    "非终结符: {}\n",
                    grammar
                        .non_terminals
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
                output.push_str(&format!(
                    "终结符: {}\n",
                    grammar
                        .terminals
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ));

                output.push_str("\n=== 产生式 ===\n\n");
                let mut prod_num = 0;
                for (lhs, bodies) in &grammar.productions {
                    for body in bodies {
                        output.push_str(&format!("({}) {} → {}\n", prod_num, lhs, body));
                        prod_num += 1;
                    }
                }

                output.push_str("\n=== SLR(1) 分析 ===\n");
                output.push_str("(完整的 LR(0) 项目集和 SLR(1) 表构建功能待集成)\n");

                self.output_text = output;
                self.grammar = Some(grammar);
            }
            Err(e) => {
                self.error = Some(format!("解析错误: {}", e));
            }
        }
    }

    fn clear(&mut self) {
        self.input_text.clear();
        self.output_text.clear();
        self.grammar = None;
        self.error = None;
    }
}
