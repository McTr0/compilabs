//! 分析表显示标签页

use crate::slr1::table::{Action, LRTable};
use eframe::egui;

pub struct TableTab {
    table: Option<LRTable>,
    terminals: Vec<String>,
    non_terminals: Vec<String>,
    productions: Vec<String>,
}

impl TableTab {
    pub fn new(
        table: LRTable,
        terminals: Vec<String>,
        non_terminals: Vec<String>,
        productions: Vec<String>,
    ) -> Self {
        Self {
            table: Some(table),
            terminals,
            non_terminals,
            productions,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let _available_width = ui.available_width();
        let available_height = ui.available_height();

        if self.table.is_none() {
            ui.label(egui::RichText::new("表未初始化").size(16.0));
            return;
        }
        let table = self.table.as_ref().unwrap();

        // 使用 columns 布局：左侧产生式，右侧分析表
        ui.columns(2, |columns| {
            // 左侧：产生式列表
            columns[0].vertical(|ui| {
                ui.label(egui::RichText::new("拓广文法").strong().size(20.0));
                ui.separator();

                egui::ScrollArea::vertical()
                    .id_salt("productions_scroll")
                    .max_height(available_height - 100.0)
                    .show(ui, |ui| {
                        for (idx, prod_str) in self.productions.iter().enumerate() {
                            if idx == 0 {
                                // Highlight the augmented production (S' -> S)
                                ui.label(
                                    egui::RichText::new(format!("({}) {}", idx, prod_str))
                                        .monospace()
                                        .size(16.0)
                                        .color(egui::Color32::from_rgb(0, 150, 100)),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!("({}) {}", idx, prod_str))
                                        .monospace()
                                        .size(16.0),
                                );
                            }
                        }
                    });
            });

            // 右侧：SLR 分析表
            columns[1].vertical(|ui| {
                ui.label(egui::RichText::new("ACTION / GOTO 表").strong().size(20.0));
                ui.separator();

                egui::ScrollArea::both()
                    .id_salt("lr_table_scroll")
                    .max_height(available_height - 100.0)
                    .show(ui, |ui| {
                        egui::Grid::new("lr_table_grid")
                            .striped(true)
                            .spacing([8.0, 6.0])
                            .min_col_width(45.0)
                            .show(ui, |ui| {
                                // 表头第一行：ACTION 和 GOTO 标题
                                ui.label(egui::RichText::new("状态").strong().size(14.0));

                                // ACTION 区域
                                for t in &self.terminals {
                                    let display = if t == "#" { "#" } else { t };
                                    ui.label(egui::RichText::new(display).strong().size(14.0));
                                }

                                ui.label(egui::RichText::new("|").size(14.0));

                                // GOTO 区域
                                for nt in &self.non_terminals {
                                    ui.label(egui::RichText::new(nt).strong().size(14.0));
                                }
                                ui.end_row();

                                // 数据行
                                let max_state_action =
                                    table.action.keys().map(|k| k.0).max().unwrap_or(0);
                                let max_state_goto =
                                    table.goto.keys().map(|k| k.0).max().unwrap_or(0);
                                let max_state = max_state_action.max(max_state_goto);

                                for state_id in 0..=max_state {
                                    ui.label(egui::RichText::new(state_id.to_string()).size(14.0));

                                    // ACTION 列
                                    for t in &self.terminals {
                                        let text = if let Some(action) =
                                            table.action.get(&(state_id, t.clone()))
                                        {
                                            format_action(action)
                                        } else {
                                            "".to_string()
                                        };
                                        ui.label(egui::RichText::new(&text).monospace().size(14.0));
                                    }

                                    ui.label("|");

                                    // GOTO 列
                                    for nt in &self.non_terminals {
                                        let text = if let Some(next_state) =
                                            table.goto.get(&(state_id, nt.clone()))
                                        {
                                            next_state.to_string()
                                        } else {
                                            "".to_string()
                                        };
                                        ui.label(egui::RichText::new(&text).monospace().size(14.0));
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });
        });
    }
}

fn format_action(action: &Action) -> String {
    match action {
        Action::Shift(s) => format!("S{}", s),
        Action::Reduce(prod) => format!("r{}", prod.id),
        Action::Accept => "acc".to_string(),
        Action::Error => "err".to_string(),
    }
}
