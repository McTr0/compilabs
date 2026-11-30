//! SLR(1) 过程追踪标签页 - 显示语法分析过程步骤
//!
//! 显示 SLR(1) 分析的详细追踪信息，包括：
//! - 状态栈
//! - 符号栈
//! - 剩余输入
//! - ACTION/GOTO 动作

use super::analysis_tab::{AnalysisMode, AnalysisState};
use eframe::egui;

pub struct SLR1TraceTab;

impl SLR1TraceTab {
    pub fn new() -> Self {
        Self
    }

    pub fn draw(&self, ui: &mut egui::Ui, state: &AnalysisState) {
        let available_height = ui.available_height();

        ui.label(
            egui::RichText::new("SLR(1) 语法分析追踪")
                .strong()
                .size(28.0),
        );
        ui.separator();

        let has_slr_trace = if let Some(mode) = state.last_mode {
            mode == AnalysisMode::SLR1 && !state.trace_steps.is_empty()
        } else {
            false
        };

        if !has_slr_trace {
            ui.label(egui::RichText::new("请先在「语法分析」标签页运行分析").size(16.0));
            return;
        }

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("分析过程追踪表")
                .strong()
                .size(20.0)
                .color(egui::Color32::from_rgb(50, 120, 200)),
        );
        ui.add_space(3.0);

        let trace_height = available_height - 100.0;

        egui::ScrollArea::both()
            .id_salt("slr1_trace_scroll")
            .max_height(trace_height)
            .show(ui, |ui| {
                egui::Grid::new("slr1_trace_grid")
                    .striped(true)
                    .spacing([10.0, 6.0])
                    .min_col_width(50.0)
                    .show(ui, |ui| {
                        // 表头
                        ui.label(egui::RichText::new("步骤").strong().size(16.0));
                        ui.label(egui::RichText::new("状态栈").strong().size(16.0));
                        ui.label(egui::RichText::new("符号栈").strong().size(16.0));
                        ui.label(egui::RichText::new("剩余输入").strong().size(16.0));
                        ui.label(egui::RichText::new("ACTION").strong().size(16.0));
                        ui.label(egui::RichText::new("GOTO").strong().size(16.0));
                        ui.label(egui::RichText::new("动作").strong().size(16.0));
                        ui.end_row();

                        let mut step_num_counter = 0;
                        for trace_line in &state.trace_steps {
                            // 跳过空行
                            if trace_line.is_empty() {
                                continue;
                            }

                            // 检测是否是标题行 (如 "--- Line X Trace ---")
                            if trace_line.starts_with("---") {
                                ui.label(
                                    egui::RichText::new(trace_line)
                                        .strong()
                                        .color(egui::Color32::from_rgb(0, 100, 180))
                                        .size(16.0),
                                );
                                // 填充剩余6列为空
                                for _ in 0..6 {
                                    ui.label("");
                                }
                                ui.end_row();
                                step_num_counter = 0; // 重置步骤计数
                                continue;
                            }

                            // 检测特殊提示行
                            if trace_line.contains("无追踪数据") {
                                ui.label(
                                    egui::RichText::new(trace_line)
                                        .color(egui::Color32::GRAY)
                                        .size(14.0),
                                );
                                for _ in 0..6 {
                                    ui.label("");
                                }
                                ui.end_row();
                                continue;
                            }

                            step_num_counter += 1;
                            let parts = parse_trace_line(trace_line);

                            // 如果 parts.step 是 "?"，则使用计数器，否则使用 parts.step
                            let step_display = if parts.step == "?" {
                                step_num_counter.to_string()
                            } else {
                                parts.step
                            };

                            ui.label(egui::RichText::new(step_display).monospace().size(14.0));
                            ui.label(
                                egui::RichText::new(&parts.state_stack)
                                    .monospace()
                                    .size(14.0),
                            );
                            ui.label(
                                egui::RichText::new(&parts.symbol_stack)
                                    .monospace()
                                    .size(14.0),
                            );
                            ui.label(
                                egui::RichText::new(&parts.remaining_input)
                                    .monospace()
                                    .size(14.0),
                            );

                            // ACTION Entry Color
                            let action_entry_color = if parts.action_entry.starts_with('S') {
                                egui::Color32::from_rgb(200, 100, 0) // Shift Orange
                            } else if parts.action_entry.starts_with('r')
                                || parts.action_entry.starts_with('R')
                            {
                                egui::Color32::from_rgb(0, 150, 100) // Reduce Green
                            } else if parts.action_entry == "acc" {
                                egui::Color32::from_rgb(50, 100, 200) // Accept Blue
                            } else {
                                egui::Color32::GRAY
                            };

                            ui.label(
                                egui::RichText::new(&parts.action_entry)
                                    .monospace()
                                    .size(14.0)
                                    .color(action_entry_color),
                            );

                            ui.label(
                                egui::RichText::new(&parts.goto_entry)
                                    .monospace()
                                    .size(14.0),
                            );

                            // Description Color
                            let desc_color = if parts.action_desc.contains("移进") {
                                egui::Color32::from_rgb(200, 100, 0)
                            } else if parts.action_desc.contains("归约") {
                                egui::Color32::from_rgb(0, 150, 100)
                            } else if parts.action_desc.contains("接受") {
                                egui::Color32::from_rgb(50, 100, 200)
                            } else if parts.action_desc.contains("错误") {
                                egui::Color32::RED
                            } else {
                                egui::Color32::GRAY
                            };

                            ui.label(
                                egui::RichText::new(&parts.action_desc)
                                    .monospace()
                                    .size(14.0)
                                    .color(desc_color),
                            );
                            ui.end_row();
                        }
                    });
            });
    }
}

/// 解析后的 trace 行
struct ParsedTraceLine {
    step: String,
    symbol_stack: String,
    remaining_input: String,
    action_desc: String,
    state_stack: String,
    action_entry: String,
    goto_entry: String,
}

/// 解析 trace 行
fn parse_trace_line(line: &str) -> ParsedTraceLine {
    // 尝试按 "|||" 分隔
    if line.contains("|||") {
        let parts: Vec<&str> = line.split("|||").map(|s| s.trim()).collect();
        // 格式: step ||| symbol ||| input ||| desc ||| state ||| action ||| goto
        if parts.len() >= 7 {
            return ParsedTraceLine {
                step: parts[0].to_string(),
                symbol_stack: parts[1].to_string(),
                remaining_input: parts[2].to_string(),
                action_desc: parts[3].to_string(),
                state_stack: parts[4].to_string(),
                action_entry: parts[5].to_string(),
                goto_entry: parts[6].to_string(),
            };
        } else if parts.len() >= 3 {
            // Fallback for older format if any
            return ParsedTraceLine {
                step: "?".to_string(),
                symbol_stack: parts[0].to_string(),
                remaining_input: parts[1].to_string(),
                action_desc: parts[2].to_string(),
                state_stack: String::new(),
                action_entry: String::new(),
                goto_entry: String::new(),
            };
        }
    }

    // Fallback
    ParsedTraceLine {
        step: "?".to_string(),
        symbol_stack: String::new(),
        remaining_input: String::new(),
        action_desc: line.trim().to_string(),
        state_stack: String::new(),
        action_entry: String::new(),
        goto_entry: String::new(),
    }
}
