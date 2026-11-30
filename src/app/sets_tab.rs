//! FIRST/FOLLOW 集合构建可视化标签页

use crate::grammar::Grammar;
use crate::ll1::analysis_trace::{AnalysisLog, StepType};
use eframe::egui;
use std::collections::HashSet;

pub struct SetsTab {
    // 数据
    pub grammar_display: String,
    pub first_log: AnalysisLog,
    pub follow_log: AnalysisLog,

    // UI 状态 - 独立的步进控制
    pub first_step: usize,
    pub follow_step: usize,
}

impl SetsTab {
    pub fn new(grammar: &Grammar, first_log: AnalysisLog, follow_log: AnalysisLog) -> Self {
        Self {
            grammar_display: format_grammar(grammar),
            first_log,
            follow_log,
            first_step: 0,
            follow_step: 0,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let available_width = ui.available_width();
        let available_height = ui.available_height();

        // 三列布局：文法 | FIRST集 | FOLLOW集
        let column_width = (available_width - 30.0) / 3.0;

        ui.horizontal_centered(|ui| {
            // 左侧：LL1文法显示
            ui.vertical(|ui| {
                ui.set_width(column_width);

                ui.label(egui::RichText::new("转换后的LL(1)文法").strong().size(24.0));
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .id_salt("grammar_display_scroll")
                    .max_height(available_height - 60.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.grammar_display.as_str())
                                .font(egui::FontId::monospace(16.0))
                                .desired_width(f32::INFINITY)
                                .interactive(false),
                        );
                    });
            });

            ui.separator();

            // 中间：FIRST集构建过程
            ui.vertical(|ui| {
                ui.set_width(column_width);
                self.draw_first_panel(ui, available_height);
            });

            ui.separator();

            // 右侧：FOLLOW集构建过程
            ui.vertical(|ui| {
                ui.set_width(column_width);
                self.draw_follow_panel(ui, available_height);
            });
        });
    }

    /// 绘制 FIRST 集面板
    fn draw_first_panel(&mut self, ui: &mut egui::Ui, available_height: f32) {
        ui.label(egui::RichText::new("FIRST集构建").strong().size(24.0));
        ui.add_space(5.0);

        if self.first_log.is_empty() {
            ui.label("正在计算...");
            return;
        }

        let log_len = self.first_log.len();

        // 步进控制条
        ui.horizontal(|ui| {
            if ui
                .button(egui::RichText::new("⏪").size(18.0))
                .on_hover_text("回到开始")
                .clicked()
            {
                self.first_step = 0;
            }
            if ui
                .button(egui::RichText::new("◀").size(18.0))
                .on_hover_text("上一步")
                .clicked()
            {
                self.first_step = self.first_step.saturating_sub(1);
            }

            ui.label(
                egui::RichText::new(format!(
                    "{} / {}",
                    (self.first_step + 1).min(log_len),
                    log_len
                ))
                .size(16.0),
            );

            if ui
                .button(egui::RichText::new("▶").size(18.0))
                .on_hover_text("下一步")
                .clicked()
            {
                if self.first_step < log_len - 1 {
                    self.first_step += 1;
                }
            }
            if ui
                .button(egui::RichText::new("⏩").size(18.0))
                .on_hover_text("跳到最后")
                .clicked()
            {
                self.first_step = log_len.saturating_sub(1);
            }
        });

        ui.add_space(8.0);

        if self.first_step >= self.first_log.len() {
            return;
        }

        let step = &self.first_log[self.first_step];

        // 当前操作描述 - 放大
        ui.group(|ui| {
            ui.set_min_height(60.0);
            ui.label(egui::RichText::new("当前操作").strong().size(16.0));
            ui.add_space(3.0);
            ui.label(egui::RichText::new(&step.description).size(15.0));
        });

        ui.add_space(8.0);

        // 集合状态表格
        egui::ScrollArea::vertical()
            .id_salt("first_sets_table_scroll")
            .max_height(available_height - 220.0)
            .show(ui, |ui| {
                self.draw_sets_table(ui, &step.sets, &step.action, true);
            });
    }

    /// 绘制 FOLLOW 集面板
    fn draw_follow_panel(&mut self, ui: &mut egui::Ui, available_height: f32) {
        ui.label(egui::RichText::new("FOLLOW集构建").strong().size(24.0));
        ui.add_space(5.0);

        if self.follow_log.is_empty() {
            ui.label("正在计算...");
            return;
        }

        let log_len = self.follow_log.len();

        // 步进控制条
        ui.horizontal(|ui| {
            if ui
                .button(egui::RichText::new("⏪").size(18.0))
                .on_hover_text("回到开始")
                .clicked()
            {
                self.follow_step = 0;
            }
            if ui
                .button(egui::RichText::new("◀").size(18.0))
                .on_hover_text("上一步")
                .clicked()
            {
                self.follow_step = self.follow_step.saturating_sub(1);
            }

            ui.label(
                egui::RichText::new(format!(
                    "{} / {}",
                    (self.follow_step + 1).min(log_len),
                    log_len
                ))
                .size(16.0),
            );

            if ui
                .button(egui::RichText::new("▶").size(18.0))
                .on_hover_text("下一步")
                .clicked()
            {
                if self.follow_step < log_len - 1 {
                    self.follow_step += 1;
                }
            }
            if ui
                .button(egui::RichText::new("⏩").size(18.0))
                .on_hover_text("跳到最后")
                .clicked()
            {
                self.follow_step = log_len.saturating_sub(1);
            }
        });

        ui.add_space(8.0);

        if self.follow_step >= self.follow_log.len() {
            return;
        }

        let step = &self.follow_log[self.follow_step];

        // 当前操作描述 - 放大
        ui.group(|ui| {
            ui.set_min_height(60.0);
            ui.label(egui::RichText::new("当前操作").strong().size(16.0));
            ui.add_space(3.0);
            ui.label(egui::RichText::new(&step.description).size(15.0));
        });

        ui.add_space(8.0);

        // 集合状态表格
        egui::ScrollArea::vertical()
            .id_salt("follow_sets_table_scroll")
            .max_height(available_height - 220.0)
            .show(ui, |ui| {
                self.draw_sets_table(ui, &step.sets, &step.action, false);
            });
    }

    /// 绘制集合状态表格
    fn draw_sets_table(
        &self,
        ui: &mut egui::Ui,
        current_sets: &std::collections::HashMap<String, HashSet<String>>,
        action: &StepType,
        is_first: bool,
    ) {
        ui.group(|ui| {
            ui.label(
                egui::RichText::new(if is_first {
                    "FIRST集状态"
                } else {
                    "FOLLOW集状态"
                })
                .strong()
                .size(16.0),
            );

            ui.add_space(5.0);

            egui::Grid::new(if is_first {
                "first_grid"
            } else {
                "follow_grid"
            })
            .striped(true)
            .num_columns(2)
            .spacing([20.0, 6.0])
            .min_col_width(60.0)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("符号").strong().size(15.0));
                ui.label(
                    egui::RichText::new(if is_first { "FIRST集" } else { "FOLLOW集" })
                        .strong()
                        .size(15.0),
                );
                ui.end_row();

                let mut symbols: Vec<_> = current_sets.keys().collect();
                symbols.sort();

                for symbol in symbols {
                    ui.label(egui::RichText::new(symbol).size(14.0));

                    let set = &current_sets[symbol];
                    let set_str = format_set(set);

                    // 检查是否是刚添加的元素，高亮显示
                    let should_highlight = match action {
                        StepType::FirstAdd {
                            symbol: s, token, ..
                        } if is_first => s == symbol && set.contains(token),
                        StepType::FollowAdd {
                            symbol: s, token, ..
                        } if !is_first => s == symbol && set.contains(token),
                        _ => false,
                    };

                    if should_highlight {
                        ui.label(
                            egui::RichText::new(set_str)
                                .color(egui::Color32::GREEN)
                                .size(14.0),
                        );
                    } else {
                        ui.label(egui::RichText::new(set_str).size(14.0));
                    }

                    ui.end_row();
                }
            });
        });
    }
}

/// 格式化文法为多行字符串
fn format_grammar(grammar: &Grammar) -> String {
    let mut output = String::new();

    let mut keys: Vec<&String> = grammar.productions.keys().collect();
    keys.sort();

    for nt in keys {
        if let Some(prods) = grammar.productions.get(nt) {
            output.push_str(&format!("{} -> ", nt));

            let parts: Vec<String> = prods
                .iter()
                .map(|prod| {
                    if prod.0.is_empty() {
                        "ε".to_string()
                    } else {
                        prod.0
                            .iter()
                            .map(|sym| sym.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    }
                })
                .collect();

            output.push_str(&parts.join(" | "));
            output.push('\n');
        }
    }

    output
}

/// 格式化集合为字符串
fn format_set(set: &HashSet<String>) -> String {
    let mut items: Vec<&String> = set.iter().collect();
    items.sort();
    format!(
        "{{ {} }}",
        items
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    )
}
