use crate::mock_error_handler::ExpectErrors;
use aili_parser::{ParseError, SyntaxError, parse_stylesheet};
use aili_style::stylesheet::{expression::*, selector::*, *};

#[test]
fn invalid_selector() {
    // The affected rules should be discarded, but all others should be retained
    let source = ":: { } # { }  main > } { } }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn invalid_first_selector() {
    let source = ":: / { }";
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(Stylesheet::default(), parsed_stylesheet);
}

#[test]
fn invalid_selector_without_body() {
    let source = ":: { } :: /";
    let expected_stylesheet = Stylesheet(vec![StyleRule::default()]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn invalid_first_selector_without_body() {
    let source = ":: /";
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(Stylesheet::default(), parsed_stylesheet);
}

#[test]
fn unclosed_rule_body() {
    let source = ":: % { } :: { --a: b ";
    let expected_stylesheet = Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeMatcher::AnyNamed)].into()),
            properties: Vec::new(),
        },
        StyleRule {
            selector: Selector::default(),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--a".to_owned()),
                value: Expression::String("b".to_owned()),
            }],
        },
    ]);
    let parsed_stylesheet = parse_stylesheet(
        source,
        ExpectErrors::exact([ParseError {
            error_data: SyntaxError::UnterminatedRule.into(),
            line_number: 1,
        }])
        .f(),
    )
    .expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn unclosed_rule_with_invalid_selector() {
    let source = ":: % { } :: / {";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path([SelectorSegment::Match(EdgeMatcher::AnyNamed)].into()),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn missing_semicolon() {
    let source = ":: { a: a; b: b /* missing semicolon */ c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard both "b" and "c" because they are not separated
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn missing_semicolon_after_first() {
    let source = ":: { a: a /* missing semicolon */ b: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            // Discard both "a" and "b" because they are not separated
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn empty_clause_right_hand_side() {
    let source = ":: { a: a; b: /* missing rhs */; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard "b" because it is incomplete
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn empty_first_clause_right_hand_side() {
    let source = ":: { a: /* missing rhs */; b: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            // Discard "a" because it is incomplete
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("b".into())),
                value: Expression::String("b".into()),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn missing_clause_separator() {
    let source = ":: { a: a; b /* missing colon */ b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard "b" because it is incomplete
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn missing_first_clause_separator() {
    let source = ":: { a /* missing colon */ a; b: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            // Discard "a" because it is incomplete
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("b".into())),
                value: Expression::String("b".into()),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn missing_clause_separator_and_right_hand_side() {
    let source = ":: { a: a; b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard "b" because it is incomplete
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn multiple_tokens_on_left_hand_side() {
    let source = ":: { a: a; b b: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard "b" because it is malformed
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn invalid_token_on_left_hand_side() {
    let source = ":: { a: a; 42: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard "b" because it is malformed
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn invalid_token_on_first_left_hand_side() {
    let source = ":: { 42: a; b: b; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            // Discard "a" because it is malformed
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("b".into())),
                value: Expression::String("b".into()),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn extra_semicolon() {
    let source = ":: { a: a; ; c: c }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".into())),
                value: Expression::String("a".into()),
            },
            // Discard second clause because it is empty
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".into())),
                value: Expression::String("c".into()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn extra_semicolon_at_end() {
    let source = ":: { a: a; ; }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".into())),
            value: Expression::String("a".into()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn extra_semicolon_at_start() {
    let source = ":: { ; a: a }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".into())),
            value: Expression::String("a".into()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn invalid_clause_in_unclosed_rule() {
    let source = ":: { a: a; b: b:";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".into())),
            value: Expression::String("a".into()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::some().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}
