//! 项目集族显示标签页

use crate::grammar::Symbol;
use crate::slr1::items::ItemSet;
use eframe::egui;
use std::collections::HashMap;

pub struct ItemsTab {
    pub states: Vec<ItemSet>,
    pub transitions: HashMap<(usize, Symbol), usize>,
    pub selected_state: Option<usize>,
}

impl ItemsTab {
    pub fn new(states: Vec<ItemSet>, transitions: HashMap<(usize, Symbol), usize>) -> Self {
        Self {
            states,
            transitions,
            selected_state: None,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let available_height = ui.available_height();

        // 使用 columns 代替 horizontal，避免高度限制
        ui.columns(2, |columns| {
            // 左侧：状态列表
            columns[0].vertical(|ui| {
                ui.label(egui::RichText::new("状态列表").strong().size(20.0));
                ui.separator();

                egui::ScrollArea::vertical()
                    .id_salt("items_list_scroll")
                    .max_height(available_height - 80.0)
                    .show(ui, |ui| {
                        for state in &self.states {
                            let text = format!("I{}: {} 项", state.id, state.items.len());
                            let selected = self.selected_state == Some(state.id);
                            if ui
                                .selectable_label(selected, egui::RichText::new(&text).size(16.0))
                                .clicked()
                            {
                                self.selected_state = Some(state.id);
                            }
                        }
                    });
            });

            // 右侧：项目集详情
            columns[1].vertical(|ui| {
                ui.label(egui::RichText::new("项目集详情").strong().size(20.0));
                ui.separator();

                if let Some(id) = self.selected_state {
                    if let Some(state) = self.states.iter().find(|s| s.id == id) {
                        ui.label(egui::RichText::new(format!("项目集 I{}", id)).size(18.0));
                        ui.add_space(5.0);

                        egui::ScrollArea::vertical()
                            .id_salt("items_details_scroll")
                            .max_height(available_height - 180.0)
                            .show(ui, |ui| {
                                // 显示核心项目
                                ui.label(
                                    egui::RichText::new("【核心项目】")
                                        .strong()
                                        .size(16.0)
                                        .color(egui::Color32::from_rgb(100, 180, 100)),
                                );
                                for item in state.kernel_items() {
                                    ui.label(
                                        egui::RichText::new(format!("  {}", item))
                                            .monospace()
                                            .size(15.0)
                                            .color(egui::Color32::from_rgb(100, 180, 100)),
                                    );
                                }

                                // 显示闭包项目
                                let closure_items = state.closure_items();
                                if !closure_items.is_empty() {
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("【闭包项目】")
                                            .strong()
                                            .size(16.0)
                                            .color(egui::Color32::GRAY),
                                    );
                                    for item in &closure_items {
                                        ui.label(
                                            egui::RichText::new(format!("  {}", item))
                                                .monospace()
                                                .size(15.0)
                                                .color(egui::Color32::GRAY),
                                        );
                                    }
                                }

                                ui.add_space(10.0);

                                // 显示转移
                                ui.label(egui::RichText::new("转移:").strong().size(16.0));
                                let mut transitions_from_state: Vec<_> = self
                                    .transitions
                                    .iter()
                                    .filter(|((from, _), _)| *from == id)
                                    .collect();
                                transitions_from_state
                                    .sort_by_key(|((_, sym), to)| (format!("{}", sym), *to));

                                if transitions_from_state.is_empty() {
                                    ui.label(
                                        egui::RichText::new("  (无转移)").italics().size(14.0),
                                    );
                                } else {
                                    for ((_, sym), to) in transitions_from_state {
                                        let sym_str = match sym {
                                            Symbol::Terminal(t) => format!("'{}'", t),
                                            Symbol::NonTerminal(nt) => nt.clone(),
                                            Symbol::Epsilon => "ε".to_string(),
                                        };
                                        let transition_text =
                                            format!("  I{} --[{}]--> I{}", id, sym_str, to);
                                        ui.label(
                                            egui::RichText::new(&transition_text)
                                                .monospace()
                                                .size(15.0),
                                        );
                                    }
                                }
                            });
                    }
                } else {
                    ui.label(
                        egui::RichText::new("请选择一个状态查看详情")
                            .size(16.0)
                            .italics(),
                    );
                }
            });
        });
    }
}
