use crate::mock_error_handler::ExpectErrors;
use aili_parser::parse_stylesheet;
use aili_style::stylesheet::{expression::*, selector::*, *};

#[test]
fn minimal_empty_rule() {
    let source = ":: { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn assign_unquoted_to_unquoted() {
    let source = ":: { abc:def }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("abc".to_owned())),
            value: Expression::String("def".to_owned()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn assign_single_letter_to_single_letter() {
    let source = ":: { a:b }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".to_owned())),
            value: Expression::String("b".to_owned()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn multiple_clauses_with_trailing_semicolon() {
    let source = ":: { a: 1; b: 2; }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".to_owned())),
                value: Expression::Int(1),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("b".to_owned())),
                value: Expression::Int(2),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn variable_invocations() {
    let source = ":: { --i: --j }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Variable("--i".to_owned()),
            value: Expression::Variable("--j".to_owned()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn special_property_keys() {
    let source =
        ":: { display: unset; \"display\": \"unset\"; parent: true; target: false; \"--i\": 1 }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("display".to_owned())),
                value: Expression::Unset,
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::QuotedProperty("display".to_owned())),
                value: Expression::String("unset".to_owned()),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("parent".to_owned())),
                value: Expression::Bool(true),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("target".to_owned())),
                value: Expression::Bool(false),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::QuotedProperty("--i".to_owned())),
                value: Expression::Int(1),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn fragment_attributes() {
    let source = ":: { start/a: a; end/b: b }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::FragmentProperty(
                    "start".to_owned(),
                    "a".to_owned(),
                )),
                value: Expression::String("a".to_owned()),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::FragmentProperty(
                    "end".to_owned(),
                    "b".to_owned(),
                )),
                value: Expression::String("b".to_owned()),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}
