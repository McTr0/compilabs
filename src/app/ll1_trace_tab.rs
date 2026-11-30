//! LL(1) 分析表与过程追踪标签页

use crate::ll1::table::ParseTable;
use eframe::egui;

use super::analysis_tab::AnalysisState;

pub struct TraceTab {
    parse_table: ParseTable,
    terminals: Vec<String>,
    non_terminals: Vec<String>,
}

impl TraceTab {
    pub fn new(
        parse_table: ParseTable,
        terminals: Vec<String>,
        non_terminals: Vec<String>,
    ) -> Self {
        Self {
            parse_table,
            terminals,
            non_terminals,
        }
    }

    pub fn draw(&self, ui: &mut egui::Ui, state: &AnalysisState) {
        let available_width = ui.available_width();
        let available_height = ui.available_height();

        let column_width = (available_width - 20.0) / 2.0;

        ui.horizontal_centered(|ui| {
            // 左侧：LL(1) 分析表
            ui.vertical(|ui| {
                ui.set_width(column_width);
                ui.label(egui::RichText::new("LL(1) 预测分析表").strong().size(28.0));
                ui.add_space(5.0);

                egui::ScrollArea::both()
                    .id_salt("trace_tab_table_scroll")
                    .max_height(available_height - 60.0)
                    .show(ui, |ui| {
                        egui::Grid::new("trace_tab_table_grid")
                            .striped(true)
                            .spacing([20.0, 8.0])
                            .min_col_width(60.0)
                            .show(ui, |ui| {
                                // 表头 - 使用 # 代替 $
                                ui.label(egui::RichText::new("").strong().size(18.0));
                                for term in &self.terminals {
                                    let display_term =
                                        if term == "#" { "#" } else { term.as_str() };
                                    ui.label(egui::RichText::new(display_term).strong().size(18.0));
                                }
                                ui.end_row();

                                // 表格内容
                                for nt in &self.non_terminals {
                                    ui.label(egui::RichText::new(nt).strong().size(18.0));
                                    for term in &self.terminals {
                                        let key = (nt.clone(), term.clone());
                                        if let Some(entry) = self.parse_table.get(&key) {
                                            // 将产生式中的 $ 替换为 #
                                            let prod_str =
                                                format!("{}", entry.production).replace("#", "#");
                                            ui.label(egui::RichText::new(prod_str).size(16.0));
                                        } else {
                                            ui.label("");
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });

            ui.separator();

            // 右侧：分析过程追踪
            ui.vertical(|ui| {
                ui.set_width(column_width);
                ui.label(egui::RichText::new("分析过程追踪").strong().size(28.0));
                ui.add_space(5.0);

                if state.trace_steps.is_empty() {
                    ui.label("请先在「语法分析」标签页运行分析");
                    return;
                }

                egui::ScrollArea::vertical()
                    .id_salt("trace_tab_steps_scroll")
                    .max_height(available_height - 60.0)
                    .show(ui, |ui| {
                        egui::Grid::new("trace_tab_steps_grid")
                            .striped(true)
                            .spacing([15.0, 8.0])
                            .min_col_width(column_width / 3.5)
                            .show(ui, |ui| {
                                // 表头
                                ui.label(egui::RichText::new("分析栈").strong().size(18.0));
                                ui.label(egui::RichText::new("输入串").strong().size(18.0));
                                ui.label(egui::RichText::new("动作 / 附注").strong().size(18.0));
                                ui.end_row();

                                // 解析并显示步骤
                                // 新格式: "stack|||input|||action"
                                for step in &state.trace_steps {
                                    let parts: Vec<&str> = step.split("|||").collect();
                                    if parts.len() >= 2 {
                                        let stack_str = parts[0].trim();
                                        let input_str = parts[1].trim();
                                        let action_str = if parts.len() >= 3 {
                                            parts[2].trim()
                                        } else {
                                            ""
                                        };

                                        ui.label(
                                            egui::RichText::new(stack_str).monospace().size(16.0),
                                        );
                                        ui.label(
                                            egui::RichText::new(input_str).monospace().size(16.0),
                                        );
                                        ui.label(egui::RichText::new(action_str).size(16.0));
                                        ui.end_row();
                                    } else {
                                        // 旧格式兼容或其他格式
                                        ui.label(egui::RichText::new(step).size(16.0));
                                        ui.label("");
                                        ui.label("");
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            });
        });
    }
}
