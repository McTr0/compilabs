use crate::config::{DisplayConfig, TokenConfig};
use crate::edge::{EdgePayload, SmartEdgeShape};
use crate::lexer::{DfaTable, TokenDefinition};
use crate::nfa::NfaSystem;
use crate::node::{HollowCircleNodeShape, NodePayload};
use eframe::egui;
use egui_graphs::{Graph, GraphView, SettingsInteraction, SettingsNavigation, SettingsStyle};
use petgraph::{stable_graph::StableGraph, Directed};

use super::builder::build_display_graph;
use super::layout::{LayoutFixed, LayoutStateFixed};

// 定义类型别名 - 使用自定义节点和边形状
pub type MyGraph =
    Graph<NodePayload, EdgePayload, Directed, u32, HollowCircleNodeShape, SmartEdgeShape>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TabSelection {
    NfaGraph,
    NfaToDfa,
    LexicalAnalyzer,
    GrammarTransform,
    SetsTab,        // FIRST/FOLLOW Sets
    TraceTab,       // LL(1) 预测分析表与分析过程
    ItemsTab,       // LR(0) 项目集
    SLR1Table,      // SLR(1) 分析表
    SLR1Trace,      // SLR(1) 分析追踪
    SDTTrace,       // SDT 翻译追踪
    SyntaxAnalysis, // 统一语法分析
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DfaSubTab {
    Table,
    Graph,
}

pub struct CompilerApp {
    graph: MyGraph,
    display_config: DisplayConfig,
    system: NfaSystem,
    history: Vec<NfaSystem>,
    parse_error: Option<String>,
    dirty: bool,
    current_tab: TabSelection,

    // 词法分析 (DFA)
    dfa_sub_tab: DfaSubTab,
    dfa_table: Option<DfaTable>,
    dfa_graph: Option<MyGraph>,
    token_rules: Vec<TokenDefinition>,
    dfa_build_error: Option<String>,
    dfa_input_mode: crate::config::NfaInputMode,
    dfa_regex_patterns: Vec<String>,
    dfa_graph_config: crate::config::NfaGraphConfig,
    dfa_table_zoom: f32,

    // 共享编译器状态
    compiler_state: super::compiler_state::CompilerState,

    // 功能标签页
    lexer_tab: super::lexer_tab::LexerTab,
    transform_tab: super::transform_tab::GrammarTransformTab,

    // 数据依赖的标签页 (Option 包装)
    sets_tab: Option<super::sets_tab::SetsTab>,
    ll1_trace_tab: Option<super::ll1_trace_tab::TraceTab>,
    items_tab: Option<super::items_tab::ItemsTab>,
    slr1_table_tab: Option<super::slr1_table_tab::TableTab>,
    analysis_tab: Option<super::analysis_tab::AnalysisTab>,

    sdt_trace_tab: super::sdt_trace_tab::TraceTab,
    slr1_trace_tab: super::slr1_trace_tab::SLR1TraceTab,

    // 分析状态 (Trace States)
    analysis_state: super::analysis_tab::AnalysisState,
    sdt_analysis_state: super::sdt_trace_tab::SDTAnalysisState,
}

impl CompilerApp {
    pub fn new(
        display_config: DisplayConfig,
        dfa_input_mode: crate::config::NfaInputMode,
        regex_patterns: Vec<String>,
        nfa_graph_config: crate::config::NfaGraphConfig,
        token_configs: Vec<TokenConfig>,
    ) -> Self {
        // 1. 初始化 Token Rules
        let token_rules: Vec<TokenDefinition> = token_configs
            .iter()
            .map(|tc| TokenDefinition {
                id: tc.id,
                name: tc.name.clone(),
                regex: tc.regex.clone(),
                priority: tc.priority,
            })
            .collect();

        // 2. 决定 DFA/Lexer 使用的 patterns
        // 优先使用 token_rules 中的 regex，以确保 ID 映射一致
        // 如果 token_rules 为空，则回退到传入的 regex_patterns
        let dfa_patterns = if !token_rules.is_empty() {
            token_rules.iter().map(|t| t.regex.clone()).collect()
        } else {
            regex_patterns.clone() // fallback
        };

        // 3. NFA 状态图使用的 patterns (直接使用 NFA Graph 配置)
        let (system, parse_error) = NfaSystem::from_patterns(&regex_patterns);
        let graph = build_display_graph(&system, &display_config);

        let mut app = Self {
            graph,
            display_config,
            system,
            history: Vec::new(),
            parse_error,
            dirty: false,
            current_tab: TabSelection::NfaGraph,

            dfa_sub_tab: DfaSubTab::Table,
            dfa_table: None,
            dfa_graph: None,
            token_rules,
            dfa_build_error: None,
            dfa_input_mode,
            dfa_regex_patterns: dfa_patterns,
            dfa_graph_config: nfa_graph_config,
            dfa_table_zoom: 1.0,

            compiler_state: super::compiler_state::CompilerState::new(),

            lexer_tab: super::lexer_tab::LexerTab::new(),
            transform_tab: super::transform_tab::GrammarTransformTab::new(),

            sets_tab: None,
            ll1_trace_tab: None,
            items_tab: None,
            slr1_table_tab: None,
            analysis_tab: None,

            sdt_trace_tab: super::sdt_trace_tab::TraceTab::new(),
            slr1_trace_tab: super::slr1_trace_tab::SLR1TraceTab::new(),

            analysis_state: Default::default(),
            sdt_analysis_state: Default::default(),
        };

        // 尝试加载默认文法
        app.load_default_grammar();

        app
    }

    fn load_default_grammar(&mut self) {
        self.compiler_state.load_default_grammar();
        self.refresh_tabs();
    }

    fn refresh_tabs(&mut self) {
        let state = &self.compiler_state;

        // 1. 更新 FIRST/FOLLOW 集合标签页
        if let (Some(g), Some(_), Some(_)) = (
            Some(crate::ll1::load_and_transform_grammar(
                &std::fs::read_to_string(crate::config::GRAMMAR_FILE_PATH).unwrap_or_default(),
            )),
            &state.first_sets,
            &state.follow_sets,
        ) {
            self.sets_tab = Some(super::sets_tab::SetsTab::new(
                &g,
                state.first_log.clone(),
                state.follow_log.clone(),
            ));
        }

        // 2. 更新 LL(1) 分析过程标签页
        if let Some(table) = &state.ll1_table {
            self.ll1_trace_tab = Some(super::ll1_trace_tab::TraceTab::new(
                table.clone(),
                state.ll1_terminals.clone(),
                state.ll1_non_terminals.clone(),
            ));
        }

        // 3. 更新统一分析标签页 (需要 DFA)
        if let Some(dfa) = &self.dfa_table {
            let ll1_start = state.grammar.as_ref().and_then(|g| g.start_symbol.clone());

            self.analysis_tab = Some(super::analysis_tab::AnalysisTab::new(
                dfa.clone(),
                self.token_rules.clone(),
                state.ll1_table.clone(),
                ll1_start,
                state.slr1_table.clone(),
            ));
        }

        // 4. 更新 LR 项目集标签页
        if let (Some(items), _) = (&state.lr0_items, &state.lr0_transitions) {
            self.items_tab = Some(super::items_tab::ItemsTab::new(
                items.clone(),
                state.lr0_transitions.clone(),
            ));
        }

        // 5. 更新 SLR 分析表标签页
        if let Some(table) = &state.slr1_table {
            self.slr1_table_tab = Some(super::slr1_table_tab::TableTab::new(
                table.clone(),
                state.slr1_terminals.clone(),
                state.slr1_non_terminals.clone(),
                state.slr1_productions.clone(),
            ));
        }
    }

    fn show_nfa_graph_tab(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        // 处理全局按键 (方向键用于步进)
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            if let Some(prev) = self.history.pop() {
                self.system = prev;
                self.dirty = true;
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            if !self.system.is_finished() && self.parse_error.is_none() {
                self.history.push(self.system.clone());
                self.system.next_step();
                self.dirty = true;
            }
        }

        if let Some(err) = &self.parse_error {
            ui.label(format!("解析错误: {err}"));
        }

        ui.horizontal(|ui| {
            let can_step = !self.system.is_finished() && self.parse_error.is_none();
            let can_undo = !self.history.is_empty();

            if ui
                .add_enabled(can_undo, egui::Button::new("上一步 (←)"))
                .clicked()
            {
                if let Some(prev) = self.history.pop() {
                    self.system = prev;
                    self.dirty = true;
                }
            }

            if ui
                .add_enabled(can_step, egui::Button::new("下一步 (→)"))
                .clicked()
            {
                self.history.push(self.system.clone());
                self.system.next_step();
                self.dirty = true;
            }
        });
        ui.separator();

        // 配置图形显示设置
        let interaction_settings = SettingsInteraction::default()
            .with_dragging_enabled(self.display_config.dragging_enabled);

        let navigation_settings = SettingsNavigation::default()
            .with_zoom_and_pan_enabled(self.display_config.zoom_and_pan_enabled)
            .with_fit_to_screen_enabled(self.display_config.fit_to_screen_enabled);

        let style_settings =
            SettingsStyle::default().with_labels_always(self.display_config.labels_always);

        if self.dirty {
            self.graph = build_display_graph(&self.system, &self.display_config);
            self.dirty = false;
        }

        // 渲染图形 - 使用自定义空心圆节点形状和箭头边形状
        ui.add(
            &mut GraphView::<
                _,
                _,
                _,
                _,
                HollowCircleNodeShape,
                SmartEdgeShape,
                LayoutStateFixed,
                LayoutFixed,
            >::new(&mut self.graph)
            .with_interactions(&interaction_settings)
            .with_navigations(&navigation_settings)
            .with_styles(&style_settings),
        );
    }

    /// 生成智能边标签（类似 smart 模式的 class 显示）
    fn build_smart_edge_label(&self, chars: &[char]) -> String {
        if chars.is_empty() {
            return String::new();
        }

        if chars.len() == 1 {
            return chars[0].to_string();
        }

        // 检查是否可以用简洁的范围表示
        let ranges = self.find_char_ranges(chars);

        // 如果字符数量较小，使用 alternation
        if chars.len() <= 8 {
            // 使用 alternation 格式: (a|b|c)
            let alts: Vec<String> = chars.iter().map(|c| c.to_string()).collect();
            return format!("({})", alts.join("|"));
        }

        // 如果有连续范围，使用 class 格式
        if !ranges.is_empty() {
            let range_strs: Vec<String> = ranges
                .iter()
                .map(|(start, end)| {
                    if start == end {
                        format!("{}", start)
                    } else if *end as u32 == *start as u32 + 1 {
                        format!("{}{}", start, end)
                    } else {
                        format!("{}-{}", start, end)
                    }
                })
                .collect();

            return format!("[{}]", range_strs.join(""));
        }

        // 默认使用 alternation
        let alts: Vec<String> = chars.iter().map(|c| c.to_string()).collect();
        format!("({})", alts.join("|"))
    }

    /// 从字符列表中找出连续范围
    fn find_char_ranges(&self, chars: &[char]) -> Vec<(char, char)> {
        if chars.is_empty() {
            return vec![];
        }

        let mut ranges = Vec::new();
        let mut start = chars[0];
        let mut end = chars[0];

        for &ch in &chars[1..] {
            if ch as u32 == end as u32 + 1 {
                // 连续字符，扩展范围
                end = ch;
            } else {
                // 非连续，保存当前范围
                if (end as u32 - start as u32) >= 2 {
                    // 只保存长度 >= 3 的范围
                    ranges.push((start, end));
                }
                start = ch;
                end = ch;
            }
        }

        // 保存最后一个范围
        if (end as u32 - start as u32) >= 2 {
            ranges.push((start, end));
        }

        ranges
    }

    fn show_nfa_to_dfa_tab(&mut self, ui: &mut egui::Ui) {
        // 显示错误消息（如果有）
        if let Some(error) = &self.dfa_build_error {
            ui.colored_label(
                egui::Color32::from_rgb(255, 100, 100),
                format!("⚠️ {}", error),
            );
            ui.add_space(5.0);
        }

        // 构建DFA按钮
        ui.horizontal(|ui| {
            if ui.button("构建 DFA 转换表").clicked() {
                use super::builder::build_system_from_graph;

                // 清除之前的错误
                self.dfa_build_error = None;

                if self.token_rules.is_empty() {
                    self.dfa_build_error = Some("未配置Token规则".to_string());
                    return;
                }

                // 构建 DFA 专属的 NFA 系统（独立于可视化标签页）
                let (mut dfa_system, build_error) = match self.dfa_input_mode {
                    crate::config::NfaInputMode::Regex => {
                        NfaSystem::from_patterns(&self.dfa_regex_patterns)
                    }
                    crate::config::NfaInputMode::Graph => {
                        build_system_from_graph(&self.dfa_graph_config)
                    }
                };

                if let Some(error) = build_error {
                    self.dfa_build_error = Some(format!("NFA构建失败: {}", error));
                    return;
                }

                // 自动展开 NFA 至完全状态
                while !dfa_system.is_finished() {
                    dfa_system.next_step();
                }

                // 构建DFA表
                self.dfa_table = Some(dfa_system.build_dfa_table(&self.token_rules));

                // 自动更新 Unified Analysis Tab (依赖 DFA)
                if let Some(dfa) = &self.dfa_table {
                    let ll1_start = self
                        .compiler_state
                        .grammar
                        .as_ref()
                        .and_then(|g| g.start_symbol.clone());

                    self.analysis_tab = Some(super::analysis_tab::AnalysisTab::new(
                        dfa.clone(),
                        self.token_rules.clone(),
                        self.compiler_state.ll1_table.clone(),
                        ll1_start,
                        self.compiler_state.slr1_table.clone(),
                    ));
                }

                // 根据表格构建 DFA 图
                if let Some(table) = &self.dfa_table {
                    use egui_graphs::to_graph_custom;
                    // use petgraph::stable_graph::StableGraph; -- already imported

                    // 先构造底层 StableGraph
                    let mut sg: StableGraph<NodePayload, EdgePayload, Directed> =
                        StableGraph::default();
                    let mut idx_map: std::collections::HashMap<
                        u32,
                        petgraph::stable_graph::NodeIndex<u32>,
                    > = std::collections::HashMap::new();

                    // 创建所有节点
                    for row in table.rows.iter() {
                        let label = if row.is_start {
                            "S".to_string()
                        } else {
                            format!("{}", row.state_id)
                        };

                        let payload = NodePayload {
                            label,
                            is_accept: row.is_accept,
                        };
                        let new_idx = sg.add_node(payload);
                        idx_map.insert(row.state_id, new_idx);
                    }

                    // 使用层次化布局：从开始状态BFS计算深度
                    let pos_by_new_index = super::layout::compute_dfa_layered_positions(
                        table,
                        &idx_map,
                        self.display_config.node_radius,
                    );

                    // 聚合边：将相同起点和终点的边合并，生成智能标签
                    let mut edge_map: std::collections::HashMap<(u32, u32), Vec<char>> =
                        std::collections::HashMap::new();

                    for row in &table.rows {
                        for (ch, &target) in &row.transitions {
                            edge_map
                                .entry((row.state_id, target))
                                .or_insert_with(Vec::new)
                                .push(*ch);
                        }
                    }

                    // 为每条聚合的边创建智能标签并添加到图中
                    for ((source, target), mut chars) in edge_map {
                        if let (Some(&a), Some(&b)) = (idx_map.get(&source), idx_map.get(&target)) {
                            // 对字符排序以方便生成智能标签
                            chars.sort_unstable();

                            // 生成智能标签
                            let label = self.build_smart_edge_label(&chars);

                            sg.add_edge(
                                a,
                                b,
                                EdgePayload {
                                    label,
                                    is_next: false,
                                },
                            );
                        }
                    }

                    // 转为 MyGraph 并设置位置、标签
                    let graph = to_graph_custom(
                        &sg,
                        move |n| {
                            let idx = n.id().index();
                            if let Some(p) = pos_by_new_index.get(idx) {
                                n.set_location(*p);
                            }
                        },
                        |e| {
                            e.set_label(e.payload().label.clone());
                        },
                    );

                    self.dfa_graph = Some(graph);
                }
            }

            if self.dfa_table.is_some() {
                if ui.button("清除表格").clicked() {
                    self.dfa_table = None;
                    self.dfa_build_error = None;
                }
            }
        });

        ui.add_space(10.0);

        // 显示DFA表格和图
        if let Some(table) = &self.dfa_table {
            // 克隆table以避免借用冲突
            let table_clone = table.clone();

            // DFA 子标签页切换
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.dfa_sub_tab, DfaSubTab::Table, "转换表");
                ui.selectable_value(&mut self.dfa_sub_tab, DfaSubTab::Graph, "状态图");
            });
            ui.separator();

            match self.dfa_sub_tab {
                DfaSubTab::Table => {
                    // 表格视图
                    let zoom = self.dfa_table_zoom;
                    self.show_dfa_table(ui, &table_clone, zoom);
                }
                DfaSubTab::Graph => {
                    // 图视图
                    self.show_dfa_graph(ui);
                }
            }
        } else {
            ui.label("点击\"构建 DFA 转换表\"按钮生成DFA");
        }
    }

    fn show_dfa_table(&mut self, ui: &mut egui::Ui, table: &DfaTable, mut zoom: f32) {
        // 缩放控制
        ui.horizontal(|ui| {
            ui.label("表格缩放:");
            if ui.add(egui::Slider::new(&mut zoom, 0.5..=2.0)).changed() {
                self.dfa_table_zoom = zoom;
            }
        });
        ui.add_space(6.0);

        // 表格区域（固定高度）
        ui.allocate_ui(
            egui::vec2(ui.available_width(), ui.available_height()),
            |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        use egui_extras::{Column, TableBuilder};

                        // 局部样式缩放
                        ui.scope(|ui| {
                            let style = ui.style_mut();
                            for (_, font) in style.text_styles.iter_mut() {
                                font.size *= zoom;
                            }

                            TableBuilder::new(ui)
                                .striped(true)
                                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                                .column(Column::auto().at_least(60.0 * zoom)) // State ID
                                .column(Column::auto().at_least(120.0 * zoom)) // NFA States
                                .columns(Column::auto().at_least(50.0 * zoom), table.alphabet.len()) // 每个字符一列
                                .header(25.0 * zoom, |mut header| {
                                    header.col(|ui| {
                                        ui.strong("状态");
                                    });
                                    header.col(|ui| {
                                        ui.strong("NFA节点集");
                                    });
                                    for ch in &table.alphabet {
                                        header.col(|ui| {
                                            ui.strong(format!("'{}'", ch));
                                        });
                                    }
                                })
                                .body(|mut body| {
                                    for row in &table.rows {
                                        body.row(20.0 * zoom, |mut col| {
                                            // State ID列 - 使用序号
                                            col.col(|ui| {
                                                ui.label(row.state_id.to_string());
                                            });

                                            // NFA节点集列 - 显示NFA节点标签
                                            col.col(|ui| {
                                                ui.label(&row.label);
                                            });

                                            // 转移列
                                            for ch in &table.alphabet {
                                                col.col(|ui| {
                                                    if let Some(&target) = row.transitions.get(ch) {
                                                        ui.label(format!("{}", target));
                                                    } else {
                                                        ui.label("-");
                                                    }
                                                });
                                            }
                                        });
                                    }
                                });
                        });
                    });
            },
        );
    }

    fn show_dfa_graph(&mut self, ui: &mut egui::Ui) {
        if let Some(graph) = &mut self.dfa_graph {
            let interaction_settings = SettingsInteraction::default()
                .with_dragging_enabled(self.display_config.dragging_enabled);

            let navigation_settings = SettingsNavigation::default()
                .with_zoom_and_pan_enabled(self.display_config.zoom_and_pan_enabled)
                .with_fit_to_screen_enabled(self.display_config.fit_to_screen_enabled);

            let style_settings =
                SettingsStyle::default().with_labels_always(self.display_config.labels_always);

            ui.add(
                &mut GraphView::<
                    _,
                    _,
                    _,
                    _,
                    HollowCircleNodeShape,
                    SmartEdgeShape,
                    LayoutStateFixed,
                    LayoutFixed,
                >::new(graph)
                .with_interactions(&interaction_settings)
                .with_navigations(&navigation_settings)
                .with_styles(&style_settings),
            );
        } else {
            ui.label("DFA 图未生成");
        }
    }
}

impl eframe::App for CompilerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // 标签栏
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, TabSelection::NfaGraph, "NFA 状态图");
                ui.selectable_value(&mut self.current_tab, TabSelection::NfaToDfa, "NFA → DFA");
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::LexicalAnalyzer,
                    "词法分析",
                );
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::GrammarTransform,
                    "文法转换",
                );
                ui.selectable_value(&mut self.current_tab, TabSelection::SetsTab, "LL(1) 集合");
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::TraceTab,
                    "LL(1) 分析表与过程",
                );
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::ItemsTab,
                    "LR(0) 项目集",
                );
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::SLR1Table,
                    "SLR(1) 分析表",
                );
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::SLR1Trace,
                    "SLR(1) 追踪",
                );
                ui.selectable_value(&mut self.current_tab, TabSelection::SDTTrace, "SDT 追踪");
                ui.selectable_value(
                    &mut self.current_tab,
                    TabSelection::SyntaxAnalysis,
                    "语法分析",
                );
            });
            ui.separator();

            // 错误显示
            if let Some(err) = &self.compiler_state.grammar_error {
                ui.colored_label(egui::Color32::RED, err);
                if ui.button("重试加载文法").clicked() {
                    self.compiler_state.grammar_error = None;
                    self.load_default_grammar();
                }
            }

            match self.current_tab {
                TabSelection::NfaGraph => self.show_nfa_graph_tab(ctx, ui),
                TabSelection::NfaToDfa => self.show_nfa_to_dfa_tab(ui),
                TabSelection::LexicalAnalyzer => {
                    self.lexer_tab
                        .show(ui, self.dfa_table.as_ref(), &self.token_rules);
                }
                TabSelection::GrammarTransform => self.transform_tab.show(ui),
                TabSelection::SetsTab => {
                    if let Some(tab) = &mut self.sets_tab {
                        tab.draw(ui);
                    } else {
                        ui.label("文法未加载或集合计算失败");
                    }
                }
                TabSelection::TraceTab => {
                    if let Some(tab) = &self.ll1_trace_tab {
                        tab.draw(ui, &self.analysis_state);
                    } else {
                        ui.label("文法未加载");
                    }
                }
                TabSelection::ItemsTab => {
                    if let Some(tab) = &mut self.items_tab {
                        tab.draw(ui);
                    } else {
                        ui.label("LR(0) 项目集生成失败");
                    }
                }
                TabSelection::SLR1Table => {
                    if let Some(tab) = &mut self.slr1_table_tab {
                        tab.draw(ui);
                    }
                }
                TabSelection::SLR1Trace => {
                    self.slr1_trace_tab.draw(ui, &self.analysis_state);
                }
                TabSelection::SDTTrace => {
                    // 如果 AnalysisTab 生成了 RPN 追踪，则同步
                    if !self.analysis_state.rpn_trace.is_empty() {
                        self.sdt_analysis_state.translate_trace =
                            self.analysis_state.rpn_trace.clone();
                    }
                    self.sdt_trace_tab.draw(ui, &self.sdt_analysis_state);
                }
                TabSelection::SyntaxAnalysis => {
                    if let Some(tab) = &mut self.analysis_tab {
                        tab.draw(ui, &mut self.analysis_state);
                    } else {
                        ui.vertical_centered(|ui| {
                            ui.add_space(50.0);
                            ui.label(egui::RichText::new("⚠️ 语法分析不可用").size(24.0));
                            ui.add_space(5.0);
                            ui.label(
                                "请先在 「NFA → DFA」 标签页中点击 「构建 DFA 转换表」 按钮。",
                            );
                        });
                    }
                }
            }
        });
    }
}
