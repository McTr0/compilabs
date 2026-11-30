//! 统一语法分析标签页
//!
//! 支持 LL(1) 和 SLR(1) 两种分析模式切换

use crate::grammar::token_adapter::TokenAdapter;
use crate::lexer::{DfaTable, Lexer, Token, TokenDefinition};
use crate::ll1::analyzer::SyntaxAnalyzer as LL1Analyzer;
use crate::sdt::{evaluate_with_calc_states, Handler, Translator};
use crate::slr1::analyzer::SyntaxAnalyzer as SLR1Analyzer;
use crate::slr1::table::LRTable;
use eframe::egui;

/// 分析模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalysisMode {
    LL1,
    SLR1,
    SDT,
}

/// 统一的分析状态
pub struct AnalysisState {
    pub input_text: String,
    pub lex_result: String,
    pub parse_result: String,
    pub last_tokens: Vec<Token>,
    pub last_parse_ok: Option<bool>,
    pub trace_steps: Vec<String>,
    pub rpn_trace: Vec<crate::sdt::TraceStep>,
    pub rpn_log: String,
    pub last_mode: Option<AnalysisMode>,
}

impl Default for AnalysisState {
    fn default() -> Self {
        Self {
            input_text: String::new(),
            lex_result: String::new(),
            parse_result: String::new(),
            last_tokens: Vec::new(),
            last_parse_ok: None,
            trace_steps: Vec::new(),
            rpn_trace: Vec::new(),
            rpn_log: String::new(),
            last_mode: None,
        }
    }
}

pub struct AnalysisTab {
    // 共享词法数据
    dfa_table: DfaTable,
    token_rules: Vec<TokenDefinition>,

    // LL(1) 数据
    ll1_table: Option<crate::ll1::table::ParseTable>,
    ll1_start_symbol: Option<String>,

    // SLR(1) 数据
    slr1_table: Option<LRTable>,

    // 当前模式
    selected_mode: AnalysisMode,
}

impl AnalysisTab {
    pub fn new(
        dfa_table: DfaTable,
        token_rules: Vec<TokenDefinition>,
        ll1_table: Option<crate::ll1::table::ParseTable>,
        ll1_start_symbol: Option<String>,
        slr1_table: Option<LRTable>,
    ) -> Self {
        Self {
            dfa_table,
            token_rules,
            ll1_table,
            ll1_start_symbol,
            slr1_table,
            selected_mode: AnalysisMode::LL1,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui, state: &mut AnalysisState) {
        let available_width = ui.available_width();
        let available_height = ui.available_height();

        ui.horizontal_centered(|ui| {
            let column_width = (available_width - 20.0) / 2.0;

            // 左侧：输入控制区
            ui.vertical(|ui| {
                ui.set_width(column_width);
                ui.set_height(available_height);

                ui.label(egui::RichText::new("语法分析").strong().size(28.0));
                ui.add_space(5.0);

                // 模式选择
                let current_mode = self.selected_mode;

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("分析模式:").size(18.0));
                    ui.radio_value(
                        &mut self.selected_mode,
                        AnalysisMode::LL1,
                        egui::RichText::new("LL(1)").size(18.0),
                    );
                    ui.radio_value(
                        &mut self.selected_mode,
                        AnalysisMode::SLR1,
                        egui::RichText::new("SLR(1)").size(18.0),
                    );
                    ui.radio_value(
                        &mut self.selected_mode,
                        AnalysisMode::SDT,
                        egui::RichText::new("SDT").size(18.0),
                    );
                });

                // If mode changed, clear results but KEEP lex_result
                if self.selected_mode != current_mode {
                    state.parse_result.clear();
                    state.trace_steps.clear();
                    state.rpn_trace.clear();
                    state.last_parse_ok = None;
                }

                ui.add_space(5.0);

                // 文件加载与清空
                ui.horizontal(|ui| {
                    let file_name = std::path::Path::new(crate::config::PARSE_FILE_PATH)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy();

                    if ui
                        .button(egui::RichText::new(format!("📂 从 {} 加载", file_name)).size(18.0))
                        .clicked()
                    {
                        match std::fs::read_to_string(crate::config::PARSE_FILE_PATH) {
                            Ok(content) => state.input_text = content,
                            Err(e) => state.parse_result = format!("无法读取文件: {}", e),
                        }
                    }

                    if ui
                        .button(egui::RichText::new("🗑 清空").size(18.0))
                        .clicked()
                    {
                        state.input_text.clear();
                        state.lex_result.clear();
                        state.parse_result.clear();
                        state.last_tokens.clear();
                        state.last_parse_ok = None;
                        state.trace_steps.clear();
                        state.rpn_trace.clear();
                    }
                });

                // 执行按钮
                ui.horizontal(|ui| {
                    if ui
                        .button(egui::RichText::new("🔤 词法分析").size(18.0))
                        .clicked()
                    {
                        self.do_lex(state);
                    }

                    if ui
                        .button(egui::RichText::new("🔍 语法分析").size(18.0))
                        .clicked()
                    {
                        self.do_parse(state);
                    }
                });

                ui.add_space(10.0);

                // 输入框
                let input_height = available_height - 200.0;
                egui::ScrollArea::vertical()
                    .id_salt("unified_input_scroll")
                    .max_height(input_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, input_height),
                            egui::TextEdit::multiline(&mut state.input_text)
                                .font(egui::FontId::monospace(18.0))
                                .hint_text("在此输入代码..."),
                        );
                    });
            });

            ui.separator();

            // 右侧：结果显示区
            ui.vertical(|ui| {
                ui.set_width(column_width);
                ui.set_height(available_height);

                ui.label(egui::RichText::new("分析结果").strong().size(28.0));
                ui.add_space(5.0);

                // Token 显示
                ui.label(egui::RichText::new("Token序列:").strong().size(20.0));
                let token_height = (available_height - 120.0) / 2.0;
                egui::ScrollArea::vertical()
                    .id_salt("unified_token_scroll")
                    .max_height(token_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, token_height),
                            egui::TextEdit::multiline(&mut state.lex_result.as_str())
                                .font(egui::FontId::monospace(16.0)),
                        );
                    });

                ui.add_space(10.0);

                // 语法分析结果
                let mode_str = match self.selected_mode {
                    AnalysisMode::LL1 => "LL(1)",
                    AnalysisMode::SLR1 => "SLR(1)",
                    AnalysisMode::SDT => "SDT",
                };
                ui.label(
                    egui::RichText::new(format!("{} 分析结果:", mode_str))
                        .strong()
                        .size(20.0),
                );
                let result_height = (available_height - 100.0) / 2.0;
                egui::ScrollArea::vertical()
                    .id_salt("unified_result_scroll")
                    .max_height(result_height)
                    .show(ui, |ui| {
                        ui.add_sized(
                            egui::vec2(column_width - 10.0, result_height),
                            egui::TextEdit::multiline(&mut state.parse_result.as_str())
                                .font(egui::FontId::monospace(18.0)),
                        );
                    });
            });
        });
    }

    /// 执行词法分析
    fn do_lex(&mut self, state: &mut AnalysisState) {
        state.lex_result.clear();
        state.last_tokens.clear();

        let mut lexer = Lexer::new(&state.input_text, &self.dfa_table, &self.token_rules);
        let tokens = lexer.tokenize_all();

        let mut output = String::new();
        let mut count = 0;
        for token in &tokens {
            let kind_cn = match token.kind.as_str() {
                "INTEGER_DEC" => "整数",
                "INTEGER_OCT" => "八进制",
                "INTEGER_HEX" => "十六进制",
                "IDENTIFIER" => "标识符",
                "SYMBOL" => "运算符",
                "KEYWORD" => "关键字",
                "DELIMITER" => "分隔符",
                _ => &token.kind,
            };

            let value_display = if token.value.chars().count() == 1 {
                format!("'{}'", token.value)
            } else if token.value.is_empty() {
                "EOF".to_string()
            } else {
                token.value.clone()
            };

            // Calculate padding manually for visual alignment
            // Chinese chars (non-ascii) count as width 2, others 1
            let width_fn =
                |s: &str| -> usize { s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum() };

            let kind_width = width_fn(kind_cn);
            let kind_padding = if kind_width < 10 { 10 - kind_width } else { 0 };

            let val_str = format!("({})", value_display);
            let val_width = width_fn(&val_str);
            let val_padding = if val_width < 10 { 10 - val_width } else { 0 };

            output.push_str(kind_cn);
            output.push_str(&" ".repeat(kind_padding));
            output.push_str(&val_str);
            output.push_str(&" ".repeat(val_padding));

            count += 1;
            if count % 3 == 0 {
                output.push('\n');
            }
        }

        state.lex_result = output;
        state.last_tokens = tokens;
    }

    /// 执行语法分析（分发到对应模式）
    fn do_parse(&mut self, state: &mut AnalysisState) {
        state.parse_result.clear();
        state.trace_steps.clear();
        state.rpn_trace.clear();
        state.last_parse_ok = None;

        if state.last_tokens.is_empty() {
            state.parse_result = "请先进行词法分析".to_string();
            return;
        }

        // 设置本次分析的模式
        state.last_mode = Some(self.selected_mode);

        match self.selected_mode {
            AnalysisMode::LL1 => self.do_ll1_parse(state),
            AnalysisMode::SLR1 => self.do_slr1_parse(state),
            AnalysisMode::SDT => self.do_rpn_parse(state),
        }
    }

    fn do_ll1_parse(&self, state: &mut AnalysisState) {
        if self.ll1_table.is_none() || self.ll1_start_symbol.is_none() {
            state.parse_result = "LL(1) 分析表未生成".to_string();
            return;
        }

        // 预处理 Tokens (添加 EOF)
        let mut tokens = state.last_tokens.clone();
        if tokens.last().map(|t| t.kind.as_str()) != Some("#") {
            tokens.push(Token {
                rule_id: 0,
                kind: "#".to_string(),
                value: "#".to_string(),
                dfa_label: String::new(),
                start: 0,
                len: 0,
            });
        }

        let adapter = TokenAdapter::new(); // Create new or use shared if field exists
        let analyzer = LL1Analyzer::new(
            self.ll1_table.as_ref().unwrap(),
            self.ll1_start_symbol.as_ref().unwrap(),
            &adapter,
        )
        .with_trace();

        // 逐行解析
        let mut current_pos = 0;
        let mut line_count = 0;
        let mut full_results = String::new();
        let mut full_trace = Vec::new();
        let mut all_ok = true;

        while current_pos < tokens.len() {
            if tokens[current_pos].kind == "#" {
                break;
            }

            line_count += 1;

            // 1. Find end of statement (semicolon or EOF)
            let mut end_pos = current_pos;
            while end_pos < tokens.len()
                && tokens[end_pos].value != ";"
                && tokens[end_pos].kind != "#"
            {
                end_pos += 1;
            }

            // 2. Extract statement tokens and ensure EOF
            let mut stmt_tokens = tokens[current_pos..end_pos].to_vec();
            stmt_tokens.push(Token {
                rule_id: 0,
                kind: "#".to_string(),
                value: "#".to_string(),
                dfa_label: String::new(),
                start: 0,
                len: 0,
            });

            // 3. Parse statement
            let mut temp_pos = 0;
            let result = analyzer.parse_from(&stmt_tokens, &mut temp_pos);

            // 4. Update status (strict: all must succeed)
            if !result.success {
                all_ok = false;
            }

            // 5. Get source text for display (from original tokens)
            let mut line_source = Vec::new();
            for i in current_pos..end_pos {
                line_source.push(tokens[i].value.clone());
            }
            // Include semicolon in display if present
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                line_source.push(";".to_string());
            }
            let source_str = line_source.join(" ");

            // 6. Advance position
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                current_pos = end_pos + 1;
            } else {
                current_pos = end_pos;
                // If stopped at #, skip it next loop or break
                if current_pos < tokens.len() && tokens[current_pos].kind == "#" {
                    current_pos += 1;
                }
            }

            if result.success {
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));
                full_results.push_str("✓ 正确。\n\n");
            } else {
                let err = result
                    .error
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "Unknown".to_string());
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));
                full_results.push_str(&format!("✗ 错误：{}\n\n", err));
            }

            // Trace
            full_trace.push(format!("--- Line {} Trace ---", line_count));
            if !result.trace.is_empty() {
                full_trace.extend(result.trace);
            } else {
                full_trace.push("（无追踪数据）".to_string());
            }
            full_trace.push(String::new());
        }

        state.parse_result = full_results;
        state.trace_steps = full_trace;
        state.last_parse_ok = Some(all_ok);
    }

    fn do_slr1_parse(&self, state: &mut AnalysisState) {
        if self.slr1_table.is_none() {
            state.parse_result = "SLR(1) 分析表未生成".to_string();
            return;
        }

        let tokens = state.last_tokens.clone();
        // The overall EOF is handled by the statement splitting logic now.
        // if tokens.last().map(|t| t.kind.as_str()) != Some("#") {
        //     tokens.push(Token {
        //         rule_id: 0,
        //         kind: "#".to_string(),
        //         value: String::new(),
        //         dfa_label: String::new(),
        //         start: 0,
        //         len: 0,
        //     });
        // }

        let adapter = TokenAdapter::new();
        let analyzer = SLR1Analyzer::new(self.slr1_table.as_ref().unwrap(), &adapter);

        let mut current_pos = 0;
        let mut line_count = 0;
        let mut full_results = String::new();
        let mut full_trace = Vec::new();
        let mut all_ok = true;

        while current_pos < tokens.len() {
            if tokens[current_pos].kind == "#" {
                break;
            }

            line_count += 1;

            // 1. Find end of statement
            let mut end_pos = current_pos;
            while end_pos < tokens.len()
                && tokens[end_pos].value != ";"
                && tokens[end_pos].kind != "#"
            {
                end_pos += 1;
            }

            // 2. Prepare tokens
            let mut stmt_tokens = tokens[current_pos..end_pos].to_vec();
            stmt_tokens.push(Token {
                rule_id: 0,
                kind: "#".to_string(),
                value: "#".to_string(),
                dfa_label: String::new(),
                start: 0,
                len: 0,
            });

            // 3. Parse
            // SLR1 analyzer.parse_from: &Vec<Token>, usize -> (ParseResult, usize)
            let (result, _) = analyzer.parse_from(&stmt_tokens, 0); // Always start from 0 of sub-slice

            // 4. Update status
            if !result.success {
                all_ok = false;
            }

            // 5. Source text
            let mut line_source = Vec::new();
            for i in current_pos..end_pos {
                line_source.push(tokens[i].value.clone());
            }
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                line_source.push(";".to_string());
            }
            let source_str = line_source.join(" ");

            // 6. Advance
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                current_pos = end_pos + 1;
            } else {
                current_pos = end_pos;
                if current_pos < tokens.len() && tokens[current_pos].kind == "#" {
                    current_pos += 1;
                }
            }

            if result.success {
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));
                full_results.push_str("✓ 正确。\n\n");
            } else {
                let err = result
                    .error
                    .clone()
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "Unknown".to_string());
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));
                full_results.push_str(&format!("✗ 错误：{}\n\n", err));
            }

            // Trace
            full_trace.push(format!("--- Line {} Trace ---", line_count));
            if !result.trace.is_empty() {
                full_trace.extend(result.trace);
            } else {
                full_trace.push("（无追踪数据）".to_string());
            }
            full_trace.push(String::new());
        }

        state.parse_result = full_results;
        state.trace_steps = full_trace;
        state.last_parse_ok = Some(all_ok);
    }

    fn do_rpn_parse(&self, state: &mut AnalysisState) {
        if self.slr1_table.is_none() {
            state.parse_result = "SLR(1) 分析表未生成 (RPN 需要 SLR1 表)".to_string();
            return;
        }

        let tokens = state.last_tokens.clone();

        let mut current_pos = 0;
        let mut line_count = 0;
        let mut full_results = String::new();
        // RPN mode relies on trace_steps in rpn_trace tab, but we clear standard trace_steps
        let mut all_ok = true;

        // Clear only RPN trace - standard trace steps are for Syntax analysis
        state.rpn_trace.clear();
        state.trace_steps.clear();

        while current_pos < tokens.len() {
            if tokens[current_pos].kind == "#" {
                break;
            }

            line_count += 1;
            let mut end_pos = current_pos;
            while end_pos < tokens.len()
                && tokens[end_pos].value != ";"
                && tokens[end_pos].kind != "#"
            {
                end_pos += 1;
            }

            let mut stmt_tokens = tokens[current_pos..end_pos].to_vec();
            stmt_tokens.push(Token {
                rule_id: 0,
                kind: "#".to_string(),
                value: "#".to_string(),
                dfa_label: String::new(),
                start: 0,
                len: 0,
            });

            // Source text
            let mut line_source = Vec::new();
            for i in current_pos..end_pos {
                line_source.push(tokens[i].value.clone());
            }
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                line_source.push(";".to_string());
            }
            let source_str = line_source.join(" ");

            // Advance
            if end_pos < tokens.len() && tokens[end_pos].value == ";" {
                current_pos = end_pos + 1;
            } else {
                current_pos = end_pos;
                if current_pos < tokens.len() && tokens[current_pos].kind == "#" {
                    current_pos += 1;
                }
            }

            // RPN Logic
            let handler = Handler::new();
            let adapter = TokenAdapter::new(); // Local adapter
            let mut translator =
                Translator::new(self.slr1_table.as_ref().unwrap(), handler, &adapter);
            let rpn_result = translator.translate(&stmt_tokens);

            state
                .rpn_trace
                .push(crate::sdt::TraceStep::new_header(format!(
                    "第 {} 行: {}",
                    line_count,
                    source_str.trim_end_matches(';')
                )));
            state.rpn_trace.extend(rpn_result.trace);

            if rpn_result.success {
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));

                let (eval_res, calc_states) = evaluate_with_calc_states(&rpn_result.rpn);
                for calc_state in calc_states {
                    let step = crate::sdt::TraceStep {
                        step: state.rpn_trace.len() + 1,
                        symbol_stack: String::new(),
                        input: String::new(),
                        action: calc_state.action,
                        state_stack: String::new(),
                        action_entry: String::new(),
                        goto_entry: String::new(),
                        semantic_stack: String::new(),
                        semantic_action: String::new(),
                        calc_stack: calc_state.stack_display,
                        is_header: false,
                        header_text: String::new(),
                    };
                    state.rpn_trace.push(step);
                }

                match eval_res {
                    Ok(val) => {
                        full_results.push_str(&format!(
                            "    RPN: {}\n    结果: {}\n\n",
                            rpn_result.rpn_string, val
                        ));
                    }
                    Err(e) => {
                        all_ok = false;
                        full_results.push_str(&format!(
                            "    RPN: {}\n    计算错误: {}\n\n",
                            rpn_result.rpn_string, e
                        ));
                    }
                }
            } else {
                all_ok = false;
                full_results.push_str(&format!("({}) {}\n", line_count, source_str));
                full_results.push_str(&format!(
                    "    翻译错误: {}\n\n",
                    rpn_result.error.unwrap_or_default()
                ));
            }
        }

        state.parse_result = full_results;
        state.last_parse_ok = Some(all_ok);
    }
}
