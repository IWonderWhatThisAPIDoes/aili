use crate::utils::{future::ExpectReady as _, gdb_from_source};
use aili_gdbstate::{hints::PointerLengthHintKey, state::GdbStateGraph};
use aili_model::state::*;
use aili_style::{
    cascade::CascadeStyle,
    stylesheet::{
        StyleClause, StyleKey, StyleRule, Stylesheet,
        expression::*,
        selector::{EdgeMatcher, Selector, SelectorSegment},
    },
};

#[test]
fn constant_length_hint() {
    let hints = CascadeStyle::from(Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                SelectorSegment::Match(EdgeLabel::Main.into()),
                SelectorSegment::Match(EdgeMatcher::Named("argv".to_owned())),
            ]
            .into(),
        ),
        properties: vec![StyleClause {
            key: StyleKey::Property(PointerLengthHintKey::Length),
            value: Expression::Int(3),
        }],
    }]));
    let mut gdb = gdb_from_source("int main(int argc, char** argv) {}");
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let argv_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    let argv_0 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(0),
    ]);
    let argv_1 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(1),
    ]);
    let argv_2 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(2),
    ]);
    let argv_3 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(3),
    ]);
    assert_eq!(argv_length.value(), Some(NodeValue::Uint(3)));
    assert!(argv_0.is_some());
    assert!(argv_1.is_some());
    assert!(argv_2.is_some());
    assert!(argv_3.is_none());
}

#[test]
fn length_hint_from_variable() {
    let hints = CascadeStyle::from(Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                SelectorSegment::Match(EdgeLabel::Main.into()),
                SelectorSegment::Match(EdgeMatcher::Named("argv".to_owned())),
            ]
            .into(),
        ),
        properties: vec![
            StyleClause {
                key: StyleKey::Variable("--len".to_owned()),
                value: Expression::Int(3),
            },
            StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::Variable("--len".to_owned()),
            },
        ],
    }]));
    let mut gdb = gdb_from_source("int main(int argc, char** argv) {}");
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let argv_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    let argv_0 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(0),
    ]);
    let argv_1 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(1),
    ]);
    let argv_2 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(2),
    ]);
    let argv_3 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("argv".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(3),
    ]);
    assert_eq!(argv_length.value(), Some(NodeValue::Uint(3)));
    assert!(argv_0.is_some());
    assert!(argv_1.is_some());
    assert!(argv_2.is_some());
    assert!(argv_3.is_none());
}

#[test]
fn variable_length_hint() {
    let hints = CascadeStyle::from(Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeLabel::Main.into())].into()),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--argc".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("argc".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Named("argv".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::Variable("--argc".to_owned()),
            }],
        },
    ]));
    let mut gdb = gdb_from_source("int main(int argc, char** argv) {}");
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let argc = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("argc".to_owned(), 0)])
        .unwrap();
    let argv_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    assert_eq!(argc.value(), argv_length.value());
}

#[test]
fn resize_array_with_length_hint() {
    let hints = CascadeStyle::from(Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeLabel::Main.into())].into()),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--len".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("len".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Named("p".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::Variable("--len".to_owned()),
            }],
        },
    ]));
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        int main(void) {
            int len = 2;
            int* p = malloc(len * sizeof(*p));
            /* breakpoint 1 */;
            len = 4;
            p = malloc(len * sizeof(*p));
            /* breakpoint 2 */;
        }",
    );
    gdb.run_to_line(7).unwrap();
    let mut state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    gdb.run_to_line(10).unwrap();
    state_graph
        .update_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let p_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("p".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    let p_3 = state_graph.get_at_root(&[
        EdgeLabel::Main,
        EdgeLabel::Named("p".to_owned(), 0),
        EdgeLabel::Deref,
        EdgeLabel::Index(3),
    ]);
    assert_eq!(p_length.value(), Some(NodeValue::Uint(4)));
    assert!(p_3.is_some());
}

#[test]
fn variable_shadowing_in_length_hints() {
    // main {
    //   --a: @("defaultA");
    //   --b: @("defaultB");
    // }
    // main "sA" {
    //   --a: @("extra");
    // }
    // main "sB" {
    //   --b: @("extra");
    // }
    // main *:s "p" {
    //   length: --a + --b;
    // }
    let hints = CascadeStyle::from(Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeLabel::Main.into())].into()),
            properties: vec![
                StyleClause {
                    key: StyleKey::Variable("--a".to_owned()),
                    value: Expression::Select(
                        LimitedSelector::from_path([
                            EdgeLabel::Named("defaultA".to_owned(), 0).into()
                        ])
                        .into(),
                    ),
                },
                StyleClause {
                    key: StyleKey::Variable("--b".to_owned()),
                    value: Expression::Select(
                        LimitedSelector::from_path([
                            EdgeLabel::Named("defaultB".to_owned(), 0).into()
                        ])
                        .into(),
                    ),
                },
            ],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Named("sA".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--a".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("extra".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Named("sB".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--b".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("extra".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Any),
                    SelectorSegment::Condition(Expression::BinaryOperator(
                        Expression::UnaryOperator(
                            UnaryOperator::NodeTypeName,
                            Expression::Select(LimitedSelector::default().into()).into(),
                        )
                        .into(),
                        BinaryOperator::Eq,
                        Expression::String("s".to_owned()).into(),
                    )),
                    SelectorSegment::Match(EdgeMatcher::Named("p".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::BinaryOperator(
                    Expression::Variable("--a".to_owned()).into(),
                    BinaryOperator::Plus,
                    Expression::Variable("--b".to_owned()).into(),
                ),
            }],
        },
    ]));
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        typedef struct s {
            int extra;
            int* p;
        } s;

        int main(void) {
            int defaultA = 1, defaultB = 1;
            s sA, sB;
            sA.extra = 2;
            sB.extra = 3;
            sA.p = (int*)malloc(sizeof(int) * (sA.extra + defaultB));
            sB.p = (int*)malloc(sizeof(int) * (defaultA + sB.extra));
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(16).unwrap();
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let sa_p_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("sA".to_owned(), 0),
            EdgeLabel::Named("p".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    let sb_p_length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("sB".to_owned(), 0),
            EdgeLabel::Named("p".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    assert_eq!(sa_p_length.value(), Some(NodeValue::Uint(3)));
    assert_eq!(sb_p_length.value(), Some(NodeValue::Uint(4)));
}

#[test]
fn triangle_array_length_hints() {
    let hints = CascadeStyle::from(Stylesheet(vec![StyleRule {
        selector: Selector::from_path(
            [
                SelectorSegment::Match(EdgeLabel::Main.into()),
                SelectorSegment::Match(EdgeMatcher::Named("arr".to_owned())),
                SelectorSegment::Match(EdgeMatcher::AnyIndex),
            ]
            .into(),
        ),
        properties: vec![StyleClause {
            key: StyleKey::Property(PointerLengthHintKey::Length),
            value: Expression::BinaryOperator(
                Expression::MagicVariable(MagicVariableKey::EdgeIndex).into(),
                BinaryOperator::Plus,
                Expression::Int(1).into(),
            ),
        }],
    }]));
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        int main(void) {
            const int size = 3;
            int* arr[size];
            for (int i = 0; i < size; ++i)
                arr[i] = malloc((i + 1) * sizeof(**arr));
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(9).unwrap();
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    for i in 0..3 {
        let length = state_graph
            .get_at_root(&[
                EdgeLabel::Main,
                EdgeLabel::Named("arr".to_owned(), 0),
                EdgeLabel::Index(i),
                EdgeLabel::Deref,
                EdgeLabel::Length,
            ])
            .unwrap();
        assert_eq!(length.value(), Some(NodeValue::Uint(i as u64 + 1)));
    }
}

#[test]
fn char_array() {
    let mut gdb = gdb_from_source(r#"int main(void) { const char s[] = "abc"; }"#);
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let array = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("s".to_owned(), 0)])
        .unwrap();
    let length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("s".to_owned(), 0),
            EdgeLabel::Length,
        ])
        .unwrap();
    assert!(array.node_type_class() == NodeTypeClass::Array);
    assert!(length.value() == Some(NodeValue::Uint(4)));
}

#[test]
fn pointer_to_array() {
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        int main(void) {
            int (* arr)[2] = (int(*)[2])malloc(sizeof(int) * 2);
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(6).unwrap();
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let array = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("arr".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    let length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("arr".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    assert!(array.node_type_class() == NodeTypeClass::Array);
    assert!(length.value() == Some(NodeValue::Uint(2)));
}

#[test]
fn length_hint_on_heap() {
    // :array {
    //   --len: @("len");
    // }
    // :array "ptr" {
    //   length: --len;
    // }
    let hints = CascadeStyle::from(Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::anything_any_number_of_times(),
                    SelectorSegment::Condition(Expression::BinaryOperator(
                        Expression::UnaryOperator(
                            UnaryOperator::NodeTypeName,
                            Expression::Select(LimitedSelector::default().into()).into(),
                        )
                        .into(),
                        BinaryOperator::Eq,
                        Expression::String("array".to_owned()).into(),
                    )),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--len".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("len".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::anything_any_number_of_times(),
                    SelectorSegment::Condition(Expression::BinaryOperator(
                        Expression::UnaryOperator(
                            UnaryOperator::NodeTypeName,
                            Expression::Select(LimitedSelector::default().into()).into(),
                        )
                        .into(),
                        BinaryOperator::Eq,
                        Expression::String("array".to_owned()).into(),
                    )),
                    SelectorSegment::Match(EdgeMatcher::Named("ptr".to_owned())),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::Variable("--len".to_owned()),
            }],
        },
    ]));
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        typedef struct array {
            int* ptr;
            size_t len;
        } array;

        int main(void) {
            array* a = (array*)malloc(sizeof(*a));
            a->len = 3;
            a->ptr = (int*)malloc(sizeof(*a->ptr) * a->len);
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(13).unwrap();
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let array = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("a".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("ptr".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    let length = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("a".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("ptr".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Length,
        ])
        .unwrap();
    assert!(array.node_type_class() == NodeTypeClass::Array);
    assert!(length.value() == Some(NodeValue::Uint(3)));
}

#[test]
fn length_hint_across_heap_boundary() {
    // main {
    //   --size: @("size");
    // }
    // main "a" .alt(, ref []) {
    //   length: --size;
    // }
    let hints = CascadeStyle::from(Stylesheet(vec![
        StyleRule {
            selector: Selector::from_path([SelectorSegment::Match(EdgeLabel::Main.into())].into()),
            properties: vec![StyleClause {
                key: StyleKey::Variable("--size".to_owned()),
                value: Expression::Select(
                    LimitedSelector::from_path([EdgeLabel::Named("size".to_owned(), 0).into()])
                        .into(),
                ),
            }],
        },
        StyleRule {
            selector: Selector::from_path(
                [
                    SelectorSegment::Match(EdgeLabel::Main.into()),
                    SelectorSegment::Match(EdgeMatcher::Named("a".to_owned())),
                    SelectorSegment::Branch(vec![
                        [].into(),
                        [
                            SelectorSegment::Match(EdgeLabel::Deref.into()),
                            SelectorSegment::Match(EdgeMatcher::AnyIndex),
                        ]
                        .into(),
                    ]),
                ]
                .into(),
            ),
            properties: vec![StyleClause {
                key: StyleKey::Property(PointerLengthHintKey::Length),
                value: Expression::Variable("--size".to_owned()),
            }],
        },
    ]));
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        int main(void) {
            size_t size = 3;
            int** a = (int**)malloc(sizeof(*a) * size);
            for (size_t i = 0; i < size; ++i)
                a[i] = (int*)malloc(sizeof(**a) * size);
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(9).unwrap();
    let state_graph = GdbStateGraph::new_with_hints(&mut gdb, &hints, |_| {})
        .expect_ready()
        .unwrap();
    let array_id = state_graph
        .get_id_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("a".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    let array = state_graph.get(&array_id).unwrap();
    let length = state_graph.get_at(&array_id, &[EdgeLabel::Length]).unwrap();
    assert!(array.node_type_class() == NodeTypeClass::Array);
    assert!(length.value() == Some(NodeValue::Uint(3)));
    for i in 0..3 {
        let inner_array = state_graph
            .get_at(&array_id, &[EdgeLabel::Index(i), EdgeLabel::Deref])
            .unwrap();
        let inner_length = state_graph
            .get_at(
                &array_id,
                &[EdgeLabel::Index(i), EdgeLabel::Deref, EdgeLabel::Length],
            )
            .unwrap();
        assert!(inner_array.node_type_class() == NodeTypeClass::Array);
        assert!(inner_length.value() == Some(NodeValue::Uint(3)));
    }
}
