#[cfg(test)]
mod tests {

    use crate::grammar::token_adapter::TokenAdapter;
    use crate::lexer::Token;
    use crate::ll1::analyzer::SyntaxAnalyzer;
    use crate::ll1::load_and_transform_grammar;
    use crate::ll1::sets::{compute_first_with_trace, compute_follow_with_trace};
    use crate::ll1::table::build_parse_table;

    #[test]
    fn test_expression_parsing() {
        // 1. Load and Transform Grammar
        let grammar_text = "E->T | E+T;\nT->F | T*F;\nF->i | (E);";
        let grammar = load_and_transform_grammar(grammar_text);

        // 2. Compute Sets & Table
        let (first, _) = compute_first_with_trace(&grammar);
        let start_symbol = "E";
        let (follow, _) = compute_follow_with_trace(&grammar, &first, start_symbol);

        // Build table (expect success)
        let table_res = build_parse_table(&grammar, &first, &follow);
        assert!(
            table_res.is_ok(),
            "Table build failed: {:?}",
            table_res.err()
        );
        let table = table_res.unwrap();

        // 3. Mock Token Stream for (a+b)*(c+d);
        // ( a + b ) * ( c + d ) ;
        let tokens = vec![
            mk_sym("("),
            mk_id("a"),
            mk_sym("+"),
            mk_id("b"),
            mk_sym(")"),
            mk_sym("*"),
            mk_sym("("),
            mk_id("c"),
            mk_sym("+"),
            mk_id("d"),
            mk_sym(")"),
            mk_sym(";"),
            mk_eof(),
        ];

        // 4. Run Analyzer
        // 4. Run Analyzer
        let adapter = TokenAdapter::new();
        let analyzer = SyntaxAnalyzer::new(&table, start_symbol, &adapter).with_trace();
        let result = analyzer.parse(&tokens);

        // 5. Assert
        println!("Trace:");
        for step in &result.trace {
            println!("{}", step);
        }

        if let Some(e) = &result.error {
            println!("Error: {}", e);
        }

        assert!(result.success, "Parsing failed for (a+b)*(c+d)");
    }

    fn mk_id(val: &str) -> Token {
        Token {
            rule_id: 1,
            kind: "IDENTIFIER".to_string(),
            value: val.to_string(),
            dfa_label: String::new(),
            start: 0,
            len: 1,
        }
    }

    fn mk_sym(val: &str) -> Token {
        Token {
            rule_id: 5,
            kind: "SYMBOL".to_string(),
            value: val.to_string(),
            dfa_label: String::new(),
            start: 0,
            len: 1,
        }
    }

    fn mk_eof() -> Token {
        Token {
            rule_id: 99,
            kind: "#".to_string(),
            value: "".to_string(),
            dfa_label: String::new(),
            start: 0,
            len: 0,
        }
    }
}
