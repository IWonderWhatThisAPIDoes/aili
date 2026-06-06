use crate::mock_error_handler::ExpectErrors;
use aili_model::state::{EdgeLabel, NodeTypeClass};
use aili_parser::parse_stylesheet;
use aili_style::stylesheet::{expression::*, selector::*, *};

#[test]
fn selector_edge_matchers() {
    let source = "main next ret ref len [] [42] \"a\" \"b\"#1 * % { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path(SelectorPath(
            std::iter::once(SelectorSegment::anything_any_number_of_times())
                .chain(
                    [
                        EdgeLabel::Main.into(),
                        EdgeLabel::Next.into(),
                        EdgeLabel::Result.into(),
                        EdgeLabel::Deref.into(),
                        EdgeLabel::Length.into(),
                        EdgeMatcher::AnyIndex,
                        EdgeLabel::Index(42).into(),
                        EdgeMatcher::Named("a".to_owned()),
                        EdgeLabel::Named("b".to_owned(), 1).into(),
                        EdgeMatcher::Any,
                        EdgeMatcher::AnyNamed,
                    ]
                    .into_iter()
                    .map(SelectorSegment::Match),
                )
                .collect(),
        )),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn selector_pseudo_elements() {
    let source = "::::edge { } ::::extra { } ::::extra(hello-world) { } :: main::edge::extra { }";
    let expected_stylesheet = Stylesheet(vec![
        StyleRule {
            selector: Selector::default().selecting_edge(),
            properties: Vec::new(),
        },
        StyleRule {
            selector: Selector::default().with_extra("".to_owned()),
            properties: Vec::new(),
        },
        StyleRule {
            selector: Selector::default().with_extra("hello-world".to_owned()),
            properties: Vec::new(),
        },
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeLabel::Main.into())].into())
                .selecting_edge()
                .with_extra("".to_owned()),
            properties: Vec::new(),
        },
    ]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn branched_selectors() {
    let source = ":: .many(.alt(next ret, .many(%))) { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [SelectorSegment::AnyNumberOfTimes(
                [SelectorSegment::Branch(vec![
                    [
                        SelectorSegment::Match(EdgeLabel::Next.into()),
                        SelectorSegment::Match(EdgeLabel::Result.into()),
                    ]
                    .into(),
                    [SelectorSegment::AnyNumberOfTimes(
                        [SelectorSegment::Match(EdgeMatcher::AnyNamed)].into(),
                    )]
                    .into(),
                ])]
                .into(),
            )]
            .into(),
        ),
        properties: Vec::new(),
    }]);
    let parsed_stylesheet =
        parse_stylesheet(source, ExpectErrors::none().f()).expect("Stylesheet should have parsed");
    assert_eq!(expected_stylesheet, parsed_stylesheet);
}

#[test]
fn restricted_selector() {
    let source = ":: .many(*.if(--c)).if(--i == 0) { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                SelectorSegment::AnyNumberOfTimes(
                    [
                        SelectorSegment::Match(EdgeMatcher::Any),
                        SelectorSegment::Condition(Expression::Variable("--c".to_owned())),
                    ]
                    .into(),
                ),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::Variable("--i".to_owned()).into(),
                    BinaryOperator::Eq,
                    Expression::Int(0).into(),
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
fn type_assertions_in_selectors() {
    let source = ":: :struct :\"struct\" :vector :\"vector\" { }";
    let expected_stylesheet = Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                SelectorSegment::Condition(Expression::UnaryOperator(
                    UnaryOperator::NodeIsA(NodeTypeClass::Struct),
                    Expression::Select(LimitedSelector::default().into()).into(),
                )),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::UnaryOperator(
                        UnaryOperator::NodeTypeName,
                        Expression::Select(LimitedSelector::default().into()).into(),
                    )
                    .into(),
                    BinaryOperator::Eq,
                    Expression::String("struct".to_owned()).into(),
                )),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::UnaryOperator(
                        UnaryOperator::NodeTypeName,
                        Expression::Select(LimitedSelector::default().into()).into(),
                    )
                    .into(),
                    BinaryOperator::Eq,
                    Expression::String("vector".to_owned()).into(),
                )),
                SelectorSegment::Condition(Expression::BinaryOperator(
                    Expression::UnaryOperator(
                        UnaryOperator::NodeTypeName,
                        Expression::Select(LimitedSelector::default().into()).into(),
                    )
                    .into(),
                    BinaryOperator::Eq,
                    Expression::String("vector".to_owned()).into(),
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
