//! 过程追踪标签页 - 显示语义栈可视化
//!
//! 按照用户建议，将表格拆分为两部分：
//! 1. 表 1：语法制导翻译过程 (生成 RPN)
//! 2. 表 2：RPN 计算过程 (Evaluation)

use crate::sdt::TraceStep;
use eframe::egui;

/// SDT 分析状态 - 用于保存翻译过程的追踪信息
#[derive(Default, Clone)]
pub struct SDTAnalysisState {
    pub translate_trace: Vec<TraceStep>,
}

pub struct TraceTab;

impl TraceTab {
    pub fn new() -> Self {
        Self
    }

    pub fn draw(&self, ui: &mut egui::Ui, state: &SDTAnalysisState) {
        let available_height = ui.available_height();

        ui.label(
            egui::RichText::new("语法制导翻译与 RPN 计算追踪")
                .strong()
                .size(28.0),
        );
        ui.separator();

        if state.translate_trace.is_empty() {
            ui.label(egui::RichText::new("请先在「语法分析」标签页运行分析").size(16.0));
            return;
        }

        // 分离翻译步骤和计算步骤
        let mut translation_steps = Vec::new();
        let mut calculation_steps = Vec::new();
        let mut current_header = String::new();
        let mut in_translation = true;

        for step in &state.translate_trace {
            if step.is_header {
                current_header = step.header_text.clone();
                in_translation = true;
                translation_steps.push(step.clone());
            } else if !step.calc_stack.is_empty() && step.state_stack.is_empty() {
                // 这是计算步骤（没有状态栈但有计算栈）
                if in_translation {
                    // 添加计算阶段的头部
                    calculation_steps.push(TraceStep::new_header(current_header.clone()));
                    in_translation = false;
                }
                calculation_steps.push(step.clone());
            } else {
                // 这是翻译步骤
                translation_steps.push(step.clone());
            }
        }

        let trace_height = (available_height - 140.0) / 2.0;

        // ═════════════════════════════════════════════════════
        // 表 1：语法制导翻译过程 (生成 RPN)
        // ═════════════════════════════════════════════════════
        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("表 1：语法制导翻译过程")
                .strong()
                .size(20.0)
                .color(egui::Color32::from_rgb(50, 120, 200)),
        );
        ui.add_space(3.0);

        egui::ScrollArea::both()
            .id_salt("translation_trace_scroll")
            .max_height(trace_height)
            .show(ui, |ui| {
                egui::Grid::new("translation_trace_grid")
                    .striped(true)
                    .spacing([10.0, 6.0])
                    .min_col_width(50.0)
                    .show(ui, |ui| {
                        // 表头 - 8列（按用户建议的格式）- 使用 lab5 的字体大小 16.0
                        ui.label(egui::RichText::new("步骤").strong().size(16.0));
                        ui.label(egui::RichText::new("状态栈").strong().size(16.0));
                        ui.label(egui::RichText::new("符号栈").strong().size(16.0));
                        ui.label(egui::RichText::new("剩余输入").strong().size(16.0));
                        ui.label(egui::RichText::new("ACTION").strong().size(16.0));
                        ui.label(egui::RichText::new("GOTO").strong().size(16.0));
                        ui.label(egui::RichText::new("语义栈").strong().size(16.0));
                        ui.label(egui::RichText::new("语义动作").strong().size(16.0));
                        ui.end_row();

                        // 数据行 - 使用 lab5 的字体大小 14.0
                        for step in &translation_steps {
                            if step.is_header {
                                // 表头行，跨列显示
                                ui.label(
                                    egui::RichText::new(&step.header_text)
                                        .strong()
                                        .color(egui::Color32::from_rgb(0, 100, 180))
                                        .size(16.0),
                                );
                                // 填充剩余7列为空
                                for _ in 0..7 {
                                    ui.label("");
                                }
                                ui.end_row();
                            } else {
                                // 正常数据行
                                ui.label(
                                    egui::RichText::new(step.step.to_string())
                                        .monospace()
                                        .size(14.0),
                                );
                                ui.label(
                                    egui::RichText::new(&step.state_stack)
                                        .monospace()
                                        .size(14.0),
                                );
                                ui.label(
                                    egui::RichText::new(&step.symbol_stack)
                                        .monospace()
                                        .size(14.0),
                                );
                                ui.label(egui::RichText::new(&step.input).monospace().size(14.0));
                                ui.label(
                                    egui::RichText::new(&step.action_entry)
                                        .monospace()
                                        .color(egui::Color32::from_rgb(200, 100, 0))
                                        .size(14.0),
                                );
                                ui.label(
                                    egui::RichText::new(&step.goto_entry)
                                        .monospace()
                                        .color(egui::Color32::from_rgb(0, 150, 100))
                                        .size(14.0),
                                );
                                ui.label(
                                    egui::RichText::new(&step.semantic_stack)
                                        .monospace()
                                        .size(14.0),
                                );
                                ui.label(
                                    egui::RichText::new(&step.semantic_action)
                                        .size(14.0)
                                        .color(egui::Color32::GRAY),
                                );
                                ui.end_row();
                            }
                        }
                    });
            });

        ui.add_space(15.0);
        ui.separator();
        ui.add_space(5.0);

        // ═════════════════════════════════════════════════════
        // 表 2：RPN 计算过程 (Evaluation)
        // ═════════════════════════════════════════════════════
        ui.label(
            egui::RichText::new("表 2：RPN 计算过程")
                .strong()
                .size(20.0)
                .color(egui::Color32::from_rgb(150, 80, 180)),
        );
        ui.add_space(3.0);

        if calculation_steps.is_empty() {
            ui.label(
                egui::RichText::new("暂无计算步骤")
                    .size(16.0)
                    .color(egui::Color32::GRAY),
            );
        } else {
            egui::ScrollArea::both()
                .id_salt("calculation_trace_scroll")
                .max_height(trace_height)
                .show(ui, |ui| {
                    egui::Grid::new("calculation_trace_grid")
                        .striped(true)
                        .spacing([10.0, 6.0])
                        .min_col_width(60.0)
                        .show(ui, |ui| {
                            // 表头 - 4列 - 使用 lab5 的字体大小 16.0
                            ui.label(egui::RichText::new("步骤").strong().size(16.0));
                            ui.label(egui::RichText::new("扫描 Token").strong().size(16.0));
                            ui.label(egui::RichText::new("动作").strong().size(16.0));
                            ui.label(egui::RichText::new("计算栈 (Stack)").strong().size(16.0));
                            ui.end_row();

                            // 数据行 - 使用 lab5 的字体大小 14.0
                            let mut calc_step_num = 0;
                            for step in &calculation_steps {
                                if step.is_header {
                                    // 表头行
                                    ui.label(
                                        egui::RichText::new(&step.header_text)
                                            .strong()
                                            .color(egui::Color32::from_rgb(150, 50, 180))
                                            .size(16.0),
                                    );
                                    for _ in 0..3 {
                                        ui.label("");
                                    }
                                    ui.end_row();
                                    calc_step_num = 0;
                                } else {
                                    calc_step_num += 1;
                                    // 解析动作以提取扫描的token
                                    let (token_display, action_type) =
                                        parse_calc_action(&step.action);

                                    ui.label(
                                        egui::RichText::new(calc_step_num.to_string())
                                            .monospace()
                                            .size(14.0),
                                    );
                                    ui.label(
                                        egui::RichText::new(token_display)
                                            .monospace()
                                            .size(14.0)
                                            .color(egui::Color32::from_rgb(50, 100, 200)),
                                    );
                                    ui.label(egui::RichText::new(action_type).size(14.0));
                                    ui.label(
                                        egui::RichText::new(format!("[{}]", &step.calc_stack))
                                            .monospace()
                                            .size(14.0)
                                            .color(egui::Color32::from_rgb(0, 130, 80)),
                                    );
                                    ui.end_row();
                                }
                            }
                        });
                });
        }
    }
}

/// 解析计算动作，分离出扫描的token和动作类型
fn parse_calc_action(action: &str) -> (String, String) {
    if action.starts_with("压入") {
        // 格式: "压入 X"
        let token = action.strip_prefix("压入 ").unwrap_or("").to_string();
        (token, "Push".to_string())
    } else if action.contains("=") {
        // 格式: "a op b = result"
        // 提取运算符
        let parts: Vec<&str> = action.split_whitespace().collect();
        if parts.len() >= 4 {
            let op = parts[1];
            (op.to_string(), format!("Calc: {}", action))
        } else {
            ("".to_string(), action.to_string())
        }
    } else {
        ("".to_string(), action.to_string())
    }
}
