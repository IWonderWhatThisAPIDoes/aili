use crate::utils::{future::ExpectReady as _, gdb_from_source};
use aili_gdbstate::{construct::ConstructWarning, state::GdbStateGraph};
use aili_style::cascade::CascadeStyle;

#[test]
fn shadowed_variable_warning() {
    let mut gdb = gdb_from_source(
        r"
        int main(void) {
            int a = 0;
            if (1) {
                int a = 1;
                /* breakpoint */ a = 0;
            }
        }",
    );
    gdb.run_to_line(6).unwrap();
    let mut got_warning = false;
    let mut state_graph =
        GdbStateGraph::new_with_hints(&mut gdb, &CascadeStyle::empty(), |warning| {
            if let ConstructWarning::UnreachableLocalVariable {
                name,
                discriminator,
                frame_index,
            } = warning
            {
                assert_eq!(name, "a");
                assert_eq!(discriminator, 0);
                assert_eq!(frame_index, 0);
                got_warning = true;
            } else {
                panic!("Unexpected warning received: {warning}");
            }
        })
        .expect_ready()
        .unwrap();
    state_graph.update(&mut gdb).expect_ready().unwrap();
    assert!(
        got_warning,
        "Shadowed local variable warning was not emitted"
    );
}
