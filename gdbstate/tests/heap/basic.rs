use crate::utils::{future::ExpectReady as _, gdb_from_source};
use aili_gdbstate::state::GdbStateGraph;
use aili_model::state::*;

#[test]
fn pointer_argument() {
    let mut gdb = gdb_from_source("int main (int argc, const char* const * argv) {}");
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let argv = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("argv".to_owned(), 0)])
        .unwrap();
    let argv0 = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    let argv00 = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Deref,
        ])
        .unwrap();
    assert_eq!(argv.node_type_class(), NodeTypeClass::Ref);
    assert_eq!(argv.node_type_id(), None);
    assert!(argv.value().is_some_and(|v| v != NodeValue::Uint(0)));
    assert_eq!(argv0.node_type_class(), NodeTypeClass::Ref);
    assert_eq!(argv0.node_type_id(), None);
    assert!(argv0.value().is_some_and(|v| v != NodeValue::Uint(0)));
    assert_eq!(argv00.node_type_class(), NodeTypeClass::Atom);
    assert_eq!(argv00.node_type_id(), Some("char"));
}

#[test]
fn pointer_copying() {
    let mut gdb = gdb_from_source(
        r"
        int main (int argc, const char* const * argv) {
            const char* p = argv[0];
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(4).unwrap();
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let argv00_id = state_graph
        .get_id_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("argv".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Deref,
        ])
        .unwrap();
    let deref_p_id = state_graph
        .get_id_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("p".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    // Both dereferences should point to the same node
    assert_eq!(argv00_id, deref_p_id);
}

#[test]
fn pointer_update() {
    let mut gdb = gdb_from_source(
        r"
        int main (int argc, const char* const * argv) {
            const char* p = argv[0], * q = p;
            /* breakpoint 1 */;
            ++q;
            /* breakpoint 2 */;
        }",
    );
    gdb.run_to_line(4).unwrap();
    let mut state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    gdb.run_to_line(6).unwrap();
    state_graph.update(&mut gdb).expect_ready().unwrap();
    let p = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("p".to_owned(), 0)])
        .unwrap();
    let q = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("q".to_owned(), 0)])
        .unwrap();
    // The pointers should be offset by one byte
    match (p.value(), q.value()) {
        (Some(NodeValue::Uint(p)), Some(NodeValue::Uint(q))) => assert_eq!(q, p + 1),
        _ => panic!("Pointers have unexpected values"),
    }
    // The targeted nodes should be different
    let deref_p = p.get_successor(&EdgeLabel::Deref);
    let deref_q = q.get_successor(&EdgeLabel::Deref);
    assert!(deref_p.is_some());
    assert!(deref_q.is_some());
    assert_ne!(deref_p, deref_q);
}

#[test]
fn pointer_to_local() {
    let mut gdb = gdb_from_source(
        r"
        int main(void) {
            int a = 0;
            int* p = &a;
            int* q;
            int z = 0;
            // This pointer points to a variable that comes, both alphabetically
            // and in declaration order, after the pointer,
            // so the backend might encounter it first as well
            q = &z;
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(11).unwrap();
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let a_id = state_graph
        .get_id_at_root(&[EdgeLabel::Main, EdgeLabel::Named("a".to_owned(), 0)])
        .unwrap();
    let z_id = state_graph
        .get_id_at_root(&[EdgeLabel::Main, EdgeLabel::Named("z".to_owned(), 0)])
        .unwrap();
    let p_deref_id = state_graph
        .get_id_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("p".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    let q_deref_id = state_graph
        .get_id_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("q".to_owned(), 0),
            EdgeLabel::Deref,
        ])
        .unwrap();
    assert_eq!(a_id, p_deref_id);
    assert_eq!(z_id, q_deref_id);
}

#[test]
fn dangling_reference_detachment() {
    let mut gdb = gdb_from_source(
        r"
        int main(void) {
            int* p;
            if (1) {
                int a = 42;
                p = &a;
                /* breakpoint 1 */ a = 0;
            }
            /* breakpoint 2 */;
        }",
    );
    gdb.run_to_line(7).unwrap();
    let mut state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    gdb.run_to_line(9).unwrap();
    state_graph.update(&mut gdb).expect_ready().unwrap();
    let pointer = state_graph
        .get_at_root(&[EdgeLabel::Main, EdgeLabel::Named("p".to_owned(), 0)])
        .unwrap();
    assert!(pointer.get_successor(&EdgeLabel::Deref).is_none());
}

#[test]
fn linked_list() {
    let mut gdb = gdb_from_source(
        r"
        #include<stdlib.h>

        struct node {
            struct node* next;
            int value;
        };

        int main(void) {
            struct node* head = (struct node*)malloc(sizeof(*head));
            head->value = 41;
            head->next = (struct node*)malloc(sizeof(*head));
            head->next->value = 42;
            head->next->next = (struct node*)malloc(sizeof(*head));
            head->next->next->value = 43;
            head->next->next->next = NULL;
            /* breakpoint */;
        }",
    );
    gdb.run_to_line(17).unwrap();
    let state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    let first = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("head".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("value".to_owned(), 0),
        ])
        .unwrap();
    let second = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("head".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("next".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("value".to_owned(), 0),
        ])
        .unwrap();
    let third = state_graph
        .get_at_root(&[
            EdgeLabel::Main,
            EdgeLabel::Named("head".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("next".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("next".to_owned(), 0),
            EdgeLabel::Deref,
            EdgeLabel::Named("value".to_owned(), 0),
        ])
        .unwrap();
    assert_eq!(first.value(), Some(NodeValue::Int(41)));
    assert_eq!(second.value(), Some(NodeValue::Int(42)));
    assert_eq!(third.value(), Some(NodeValue::Int(43)));
}

#[test]
fn reusing_deallocated_memory() {
    let mut gdb = gdb_from_source(
        r"
        #include <stdlib.h>

        int main(void) {
            int* p = (int*)malloc(sizeof(int));
            /* breakpoint 1 */;
            free(p);
            p = NULL;
            /* breakpoint 2 */;
            // This malloc might reuse the same address as the previous
            // The update at the last breakpoint should not fail because of this
            p = (int*)malloc(sizeof(int));
            /* breakpoint 3 */;
        }",
    );
    gdb.run_to_line(6).unwrap();
    let mut state_graph = GdbStateGraph::new(&mut gdb).expect_ready().unwrap();
    gdb.run_to_line(9).unwrap();
    state_graph.update(&mut gdb).expect_ready().unwrap();
    gdb.run_to_line(13).unwrap();
    state_graph.update(&mut gdb).expect_ready().unwrap();
}
