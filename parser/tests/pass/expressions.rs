use crate::mock_error_handler::ExpectErrors;
use aili_model::state::{EdgeLabel, NodeTypeClass};
use aili_parser::parse_stylesheet;
use aili_style::stylesheet::{expression::*, selector::*, *};

#[test]
fn arihhmetic_operators() {
    let source = ":: { a: -1 - 3 * 2 + 4 / 2 % +5 }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".to_owned())),
            value: Expression::BinaryOperator(
                Expression::BinaryOperator(
                    Expression::UnaryOperator(
                        expression::UnaryOperator::Minus,
                        Expression::Int(1).into(),
                    )
                    .into(),
                    BinaryOperator::Minus,
                    Expression::BinaryOperator(
                        Expression::Int(3).into(),
                        BinaryOperator::Mul,
                        Expression::Int(2).into(),
                    )
                    .into(),
                )
                .into(),
                BinaryOperator::Plus,
                Expression::BinaryOperator(
                    Expression::BinaryOperator(
                        Expression::Int(4).into(),
                        BinaryOperator::Div,
                        Expression::Int(2).into(),
                    )
                    .into(),
                    BinaryOperator::Mod,
                    Expression::UnaryOperator(
                        expression::UnaryOperator::Plus,
                        Expression::Int(5).into(),
                    )
                    .into(),
                )
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn empty_select_expression() {
    let source = ":: { value: @ }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("value".to_owned())),
            value: Expression::Select(LimitedSelector::default().into()),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn logical_operators() {
    let source = ":: { value: @ || --a && !--b || --i == 0 }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("value".to_owned())),
            value: Expression::BinaryOperator(
                Expression::BinaryOperator(
                    Expression::Select(LimitedSelector::default().into()).into(),
                    BinaryOperator::Or,
                    Expression::BinaryOperator(
                        Expression::Variable("--a".to_owned()).into(),
                        BinaryOperator::And,
                        Expression::UnaryOperator(
                            expression::UnaryOperator::Not,
                            Expression::Variable("--b".to_owned()).into(),
                        )
                        .into(),
                    )
                    .into(),
                )
                .into(),
                BinaryOperator::Or,
                Expression::BinaryOperator(
                    Expression::Variable("--i".to_owned()).into(),
                    BinaryOperator::Eq,
                    Expression::Int(0).into(),
                )
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn select_expression_with_path() {
    let source = ":: { value: @(\"a\" [42]) }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("value".to_owned())),
            value: Expression::Select(
                LimitedSelector::from_path([
                    EdgeLabel::Named("a".to_owned(), 0).into(),
                    EdgeLabel::Index(42).into(),
                ])
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn ternary_operator() {
    let source = ":: { value: --a && --b ? \"true\" : 1 + --a }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("value".to_owned())),
            value: Expression::Conditional(
                Expression::BinaryOperator(
                    Expression::Variable("--a".to_owned()).into(),
                    BinaryOperator::And,
                    Expression::Variable("--b".to_owned()).into(),
                )
                .into(),
                Expression::String("true".to_owned()).into(),
                Expression::BinaryOperator(
                    Expression::Int(1).into(),
                    BinaryOperator::Plus,
                    Expression::Variable("--a".to_owned()).into(),
                )
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn named_operators() {
    let source = ":: { a: isset(--i); b: is-root(@); c: typename(@); d: val(@); }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("a".to_owned())),
                value: Expression::UnaryOperator(
                    expression::UnaryOperator::IsSet,
                    Expression::Variable("--i".to_owned()).into(),
                ),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("b".to_owned())),
                value: Expression::UnaryOperator(
                    expression::UnaryOperator::NodeIsA(NodeTypeClass::Root),
                    Expression::Select(LimitedSelector::default().into()).into(),
                ),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("c".to_owned())),
                value: Expression::UnaryOperator(
                    expression::UnaryOperator::NodeTypeName,
                    Expression::Select(LimitedSelector::default().into()).into(),
                ),
            },
            StyleClause {
                key: StyleKey::Property(RawPropertyKey::Property("d".to_owned())),
                value: Expression::UnaryOperator(
                    expression::UnaryOperator::NodeValue,
                    Expression::Select(LimitedSelector::default().into()).into(),
                ),
            },
        ],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn conditional_operator_precedence() {
    let source = ":: { a: 1 ? --a && 2 ? 3 : 4 : --a && 5 }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("a".to_owned())),
            value: Expression::Conditional(
                Expression::Int(1).into(),
                Expression::Conditional(
                    Expression::BinaryOperator(
                        Expression::Variable("--a".to_owned()).into(),
                        BinaryOperator::And,
                        Expression::Int(2).into(),
                    )
                    .into(),
                    Expression::Int(3).into(),
                    Expression::Int(4).into(),
                )
                .into(),
                Expression::BinaryOperator(
                    Expression::Variable("--a".to_owned()).into(),
                    BinaryOperator::And,
                    Expression::Int(5).into(),
                )
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn dynamic_index_matcher_in_expression() {
    let source = ":: { parent: @([--len - 1][--i]) }";
    let index_expression = Expression::BinaryOperator(
        Expression::Variable("--len".to_owned()).into(),
        BinaryOperator::Minus,
        Expression::Int(1).into(),
    );
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("parent".to_owned())),
            value: Expression::Select(
                LimitedSelector::from_path([
                    LimitedEdgeMatcher::DynIndex(index_expression),
                    LimitedEdgeMatcher::DynIndex(Expression::Variable("--i".to_owned())),
                ])
                .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn dynamic_index_matcher_in_selector() {
    let source = ":: [--len - 1] [--i] { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                // Dynamic index matcher unrolls
                SelectorSegment::Match(EdgeMatcher::AnyIndex),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::MagicVariable(MagicVariableKey::EdgeIndex).into(),
                    BinaryOperator::Eq,
                    Expression::BinaryOperator(
                        Expression::Variable("--len".to_owned()).into(),
                        BinaryOperator::Minus,
                        Expression::Int(1).into(),
                    )
                    .into(),
                )),
                SelectorSegment::Match(EdgeMatcher::AnyIndex),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::MagicVariable(MagicVariableKey::EdgeIndex).into(),
                    BinaryOperator::Eq,
                    Expression::Variable("--i".to_owned()).into(),
                )),
            ]
            .into(),
        ),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn select_origin_override() {
    let source = ":: { parent: @((@) main) }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::default(),
        properties: vec![StyleClause {
            key: StyleKey::Property(RawPropertyKey::Property("parent".to_owned())),
            value: Expression::Select(
                LimitedSelector::from_path([EdgeLabel::Main.into()])
                    .with_origin(Expression::Select(LimitedSelector::default().into()))
                    .into(),
            ),
        }],
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}
