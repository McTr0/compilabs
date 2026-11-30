use crate::grammar::{parse_textbook, Grammar, Symbol};
use crate::ll1::sets::{
    compute_first_with_trace, compute_follow_with_trace, FirstSets, FollowSets,
};
use crate::ll1::table::{build_parse_table, ParseTable};
use crate::slr1::collection::LR0Generator;
use crate::slr1::items::ItemSet;
use crate::slr1::table::{build_slr_table, LRTable};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct CompilerState {
    pub grammar: Option<Grammar>,
    pub grammar_error: Option<String>,

    // LL(1) Data
    pub first_sets: Option<FirstSets>,
    pub follow_sets: Option<FollowSets>,
    pub first_log: crate::ll1::analysis_trace::AnalysisLog,
    pub follow_log: crate::ll1::analysis_trace::AnalysisLog,
    pub ll1_table: Option<ParseTable>,
    pub ll1_terminals: Vec<String>,
    pub ll1_non_terminals: Vec<String>,

    // SLR(1) Data
    pub lr0_items: Option<Vec<ItemSet>>,
    pub lr0_transitions: HashMap<(usize, Symbol), usize>,
    pub slr1_table: Option<LRTable>,
    pub slr1_terminals: Vec<String>,
    pub slr1_non_terminals: Vec<String>,
    pub slr1_productions: Vec<String>,
}

impl CompilerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_default_grammar(&mut self) {
        let grammar_path = crate::config::GRAMMAR_FILE_PATH;
        match std::fs::read_to_string(grammar_path) {
            Ok(content) => match parse_textbook(&content) {
                Ok(grammar) => {
                    self.grammar = Some(grammar);
                    self.compute_all();
                }
                Err(e) => {
                    self.grammar_error = Some(format!("文法解析错误: {}", e));
                }
            },
            Err(e) => {
                self.grammar_error = Some(format!("无法读取文法文件 ({}): {}", grammar_path, e));
            }
        }
    }

    pub fn compute_all(&mut self) {
        // Reset warnings/errors
        self.grammar_error = None;

        if let Some(grammar) = &self.grammar {
            // --- 0. Compute Context for SLR(1) (Original Grammar) ---
            let (slr_first, _) = compute_first_with_trace(grammar);
            let start_symbol_slr = grammar.start_symbol.as_deref().unwrap_or("S");
            let (slr_follow, _) = compute_follow_with_trace(grammar, &slr_first, start_symbol_slr);

            // --- LL(1) Specific Logic ---
            if let Ok(grammar_text) = std::fs::read_to_string(crate::config::GRAMMAR_FILE_PATH) {
                let ll1_grammar = crate::ll1::load_and_transform_grammar(&grammar_text);

                // 1. Compute FIRST/FOLLOW Sets
                let (first, first_log) = compute_first_with_trace(&ll1_grammar);
                let start_symbol = ll1_grammar.start_symbol.as_deref().unwrap_or("S");
                let (follow, follow_log) =
                    compute_follow_with_trace(&ll1_grammar, &first, start_symbol);

                self.first_sets = Some(first.clone());
                self.follow_sets = Some(follow.clone());
                self.first_log = first_log;
                self.follow_log = follow_log;

                // 2. Compute LL(1) Table
                let table_result = build_parse_table(&ll1_grammar, &first, &follow);

                if let Err(e) = &table_result {
                    self.grammar_error = Some(format!("LL(1) Conflicts: {:?}", e));
                }

                if let Ok(ll1_table) = table_result {
                    self.ll1_table = Some(ll1_table.clone());

                    // Extract terminals/non-terminals for LL(1)
                    self.ll1_non_terminals = ll1_grammar.productions.keys().cloned().collect();
                    let mut term_set = HashSet::new();
                    for prods in ll1_grammar.productions.values() {
                        for prod in prods {
                            for sym in &prod.0 {
                                if let Symbol::Terminal(t) = sym {
                                    term_set.insert(t.clone());
                                }
                            }
                        }
                    }
                    term_set.insert("#".to_string());
                    self.ll1_terminals = term_set.into_iter().collect();
                    self.ll1_terminals.sort();
                }
            } else {
                self.grammar_error = Some("无法读取文法文件用于LL(1)分析".to_string());
            }

            // --- SLR(1) Logic ---
            let start_symbol = grammar.start_symbol.as_deref().unwrap_or("S");
            let generator = LR0Generator::new(grammar, start_symbol);
            let (items, transitions) = generator.build_canonical_collection();

            self.lr0_items = Some(items.clone());
            self.lr0_transitions = transitions.clone();

            // Populate augmented productions for display (and potentially for reduction lookup)
            self.slr1_productions = generator
                .augmented_productions
                .iter()
                .map(|p| {
                    // Using manual formatting as Production might not impl Display perfectly for this UI
                    let rhs_str = if p.rhs.is_empty() {
                        "ε".to_string()
                    } else {
                        p.rhs
                            .iter()
                            .map(|s| s.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    format!("{} -> {}", p.lhs, rhs_str)
                })
                .collect();

            match build_slr_table(&generator, &items, &transitions, &slr_follow) {
                Ok(table) => {
                    self.slr1_table = Some(table);

                    // Extract terminals/non-terminals for SLR(1) from generator (includes S')
                    let mut nt_vec: Vec<String> = generator.non_terminals.iter().cloned().collect();
                    nt_vec.sort();
                    self.slr1_non_terminals = nt_vec;

                    let mut term_set = generator.terminals.clone();
                    term_set.insert("#".to_string());
                    let mut t_vec: Vec<String> = term_set.into_iter().collect();
                    t_vec.sort();
                    self.slr1_terminals = t_vec;
                }
                Err(e) => {
                    // Append error if grammar_error already exists? Or overwrite?
                    // Let's overwrite or distinct.
                    let err_msg = format!("SLR Table Build Error: {:?}", e);
                    if let Some(existing) = &self.grammar_error {
                        self.grammar_error = Some(format!("{}\n{}", existing, err_msg));
                    } else {
                        self.grammar_error = Some(err_msg);
                    }
                }
            }
        }
    }
}
