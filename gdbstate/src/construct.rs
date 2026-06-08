//! Construction of a [`GdbStateGraph`] using a [`GdbMiSession`].

use crate::{
    gdbmi::{
        result::{Error, ErrorResponse, Result},
        session::GdbMiSession,
        types::*,
    },
    hints::PointerLengthHintKey,
    state::*,
};
use aili_model::state::*;
use aili_style::{
    cascade::{CascadeStyle, SelectionCaret, SelectorResolver},
    eval::{context::EvaluationContext, evaluate, unwrap_node_value, variable_pool::VariablePool},
    stylesheet::StyleKey,
    values::PropertyValue,
};
use derive_more::{Debug, Deref, DerefMut, Display};
use regex::Regex;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::LazyLock,
};

/// Non-blocking error type emitted by the [`GdbStateGraph`] construction.
#[derive(Debug, Display)]
pub enum ConstructWarning {
    /// GDB returned an error when attempting to delete a variable object.
    #[display("could not delete variable object {var_object}: {response}")]
    DeleteVariableFailed {
        var_object: VariableObject,
        response: ErrorResponse,
    },

    /// GDB returned a variable object that has the dynamic flag set.
    ///
    /// This should only be possible if a pretty-printer is installed,
    /// GDB should not create dynamic objects by default.
    #[display("variable object {_0} has the dynamic flag")]
    DynamicVarObject(VariableObject),

    /// GDB returned a variable object update with the `new_type_name` field set.
    ///
    /// This should not be possible in a language that does not have static types.
    #[display("type of variable object {var_object} changed to {new_type_name}")]
    VarObjectTypeChanged {
        var_object: VariableObject,
        new_type_name: String,
    },

    /// Variable object ID was found in the graph,
    /// but there is no node corresponding to it.
    #[display("variable object {_0} is dangling")]
    DanglingVarObject(VariableObject),

    /// Broken invariant. `referer` refers to `dereference`,
    /// but it is not in its list of referers.
    #[display(
        "variable object {referer} points to {dereference}, but is not listed as its referer"
    )]
    UnmatchedReferer {
        referer: VariableObject,
        dereference: VariableObject,
    },

    /// A variable is not known to the graph as local, but GDB reported
    /// that it is going out of scope.
    #[display("variable object {_0} which is not a local variable went out of scope")]
    ExpiringNonLocalVariable(VariableObject),

    /// Two state nodes are related in a way that violates the structure
    /// of the state graph.
    #[display(
        "invalid state node relation: {parent} and {child} are connected with edge {edge_label:?}"
    )]
    InvalidNodeRelation {
        parent: GdbStateNodeId,
        child: GdbStateNodeId,
        edge_label: EdgeLabel,
    },

    /// Length hint was resolved on an entity that is not a pointer variable.
    #[display(
        "rule {rule_index} designates array length hint to node {node_id} which is not a pointer"
    )]
    LengthHintOnNonPointer {
        node_id: GdbStateNodeId,
        rule_index: usize,
    },

    /// GDB returned something that could not be parsed as number on an address query
    #[display("address query result could not be parsed as number: {_0:?}")]
    BadAddress(String),

    /// Array index is too large for the state graph to represent
    #[display("array index {_0} is too large")]
    ArrayIndexOutOfRange(String),

    /// Local variable was shadowed before being loaded
    #[display("new local variable {name}#{discriminator} on frame {frame_index} is shadowed")]
    UnreachableLocalVariable {
        name: String,
        discriminator: usize,
        frame_index: usize,
    },
}

impl ConstructWarning {
    pub fn extra_note(&self) -> Option<&'static str> {
        match self {
            ConstructWarning::DeleteVariableFailed { .. } => {
                Some("The variable may have already been deleted.")
            }
            ConstructWarning::DynamicVarObject(_) => Some(
                "Dynamic variable objects must be explicitly enabled. Please do not enable them in a managed session.",
            ),
            ConstructWarning::VarObjectTypeChanged { .. } => None,
            ConstructWarning::DanglingVarObject(_) => {
                Some("This is an internal logic error in aili-gdbstate.")
            }
            ConstructWarning::UnmatchedReferer { .. } => {
                Some("This is an internal logic error in aili-gdbstate.")
            }
            ConstructWarning::ExpiringNonLocalVariable(_) => None,
            ConstructWarning::InvalidNodeRelation { .. } => {
                Some("This is an internal logic error in aili-gdbstate.")
            }
            ConstructWarning::LengthHintOnNonPointer { .. } => {
                Some("Double check your length hint sheet.")
            }
            ConstructWarning::BadAddress(_) => None,
            ConstructWarning::ArrayIndexOutOfRange(_) => None,
            ConstructWarning::UnreachableLocalVariable { .. } => Some(
                "The debugger needs to pause when the variable is in scope but not yet shadowed in order to load it.",
            ),
        }
    }
}

impl GdbStateGraph {
    /// Constructs a state graph that only consists of the root node
    pub fn empty() -> Self {
        Self {
            root_node: GdbStateNode::new(NodeTypeClass::Root),
            stack_trace: Vec::new(),
            variables: HashMap::new(),
            length_nodes: HashMap::new(),
            address_mapping: BTreeMap::new(),
            resolved_length_hints: HashMap::new(),
        }
    }

    /// Constructs a new state graph using a provided GDB session.
    ///
    /// This function sends commands to GDB and awaits responses
    /// asynchronously.
    pub async fn new(gdb: &mut impl GdbMiSession) -> Result<Self> {
        Self::new_with_hints(gdb, &CascadeStyle::empty(), |_| {}).await
    }

    /// Constructs a new state graph using a provided GDB session
    /// and a hint sheet to help deduce what each block of allocated memory is.
    ///
    /// This function sends commands to GDB and awaits responses
    /// asynchronously.
    pub async fn new_with_hints(
        gdb: &mut impl GdbMiSession,
        pointer_hints: &CascadeStyle<PointerLengthHintKey>,
        warning_handler: impl FnMut(ConstructWarning),
    ) -> Result<Self> {
        let mut graph = Self::empty();
        let mut writer = GdbStateGraphWriter::new(&mut graph, gdb, pointer_hints, warning_handler);
        writer.update_stack_trace().await?;
        writer.resolve_length_hints_from(&GdbStateNodeId::Root);
        writer.resolve_deferred_dereferences().await?;
        Ok(graph)
    }

    /// Updates an existing state graph using a provided GDB session.
    ///
    /// It is assumed that it is the same session that was passed
    /// to [`GdbStateGraph::new`] in order to recude the number
    /// of commands that need to be invoked. Modifying the session
    /// in between calls can yield unexpected results.
    pub async fn update(&mut self, gdb: &mut impl GdbMiSession) -> Result<()> {
        self.update_with_hints(gdb, &CascadeStyle::empty(), |_| {})
            .await
    }

    /// Updates an existing state graph using a provided GDB session
    /// and a hint sheet to help deduce what each block of allocated memory is.
    ///
    /// It is assumed that it is the same session and hint sheet that was passed
    /// to [`GdbStateGraph::new`] in order to recude the number
    /// of commands that need to be invoked. Modifying the session
    /// in between calls can yield unexpected results.
    pub async fn update_with_hints(
        &mut self,
        gdb: &mut impl GdbMiSession,
        pointer_hints: &CascadeStyle<PointerLengthHintKey>,
        warning_handler: impl FnMut(ConstructWarning),
    ) -> Result<()> {
        let mut writer = GdbStateGraphWriter::new(self, gdb, pointer_hints, warning_handler);
        writer.update_variable_objects().await?;
        writer.update_stack_trace().await?;
        writer.resolve_length_hints_from(&GdbStateNodeId::Root);
        writer.resolve_deferred_dereferences().await?;
        Ok(())
    }

    /// Erases all variable objects associated with this state graph
    /// from the provided GDB session.
    pub async fn drop_variable_objects(
        &self,
        gdb: &mut impl GdbMiSession,
        mut warning_handler: impl FnMut(ConstructWarning),
    ) -> Result<()> {
        for (variable_handle, node) in &self.variables {
            // Only top level nodes need to be deleted,
            // the rest will be cleaned up by GDB recursively
            if node.is_top_level() {
                let result = gdb.var_delete(variable_handle).await;
                match result {
                    Ok(()) => {}
                    // If deleting this variable fails, warn the user
                    Err(Error::ErrorResponse(err)) => {
                        warning_handler(ConstructWarning::DeleteVariableFailed {
                            var_object: variable_handle.clone(),
                            response: err,
                        })
                    }
                    // Other errors are critical
                    Err(err) => return Err(err),
                }
            }
        }
        Ok(())
    }
}

/// Helper object for constructing and updating [`GdbStateGraph`]
/// using a [`GdbMiSession`].
#[derive(Deref, DerefMut)]
struct GdbStateGraphWriter<'a, 'e, T: GdbMiSession> {
    /// The graph that is being updated.
    #[deref]
    #[deref_mut]
    graph: &'a mut GdbStateGraph,

    /// GDB session from which information is obtained.
    gdb: &'a mut T,

    /// Stylesheet that provides hints to help
    /// deduce the length of arrays.
    pointer_hint_sheet: &'a CascadeStyle<PointerLengthHintKey>,

    /// References to [`NodeTypeClass::Ref`] nodes whose
    /// [`EdgeLabel::Deref`] should be evaluated later.
    deferred_pointers: VecDeque<VariableObject>,

    /// Cloned stylesheet resolution variable pools
    /// at each [`NodeTypeClass::Ref`] node.
    stylesheet_snapshots: HashMap<
        VariableObject,
        (
            VariablePool<&'a str, GdbStateNodeId>,
            SelectorResolver<'a, GdbStateNodeId>,
        ),
    >,

    /// Callback that receives warnings emitted by the builder.
    warn: std::cell::RefCell<Box<dyn FnMut(ConstructWarning) + 'e>>,
}

impl<'a, 'e, T: GdbMiSession> GdbStateGraphWriter<'a, 'e, T> {
    fn new(
        graph: &'a mut GdbStateGraph,
        gdb: &'a mut T,
        pointer_hints: &'a CascadeStyle<PointerLengthHintKey>,
        warning_handler: impl FnMut(ConstructWarning) + 'e,
    ) -> Self {
        Self {
            pointer_hint_sheet: pointer_hints,
            graph,
            gdb,
            deferred_pointers: VecDeque::new(),
            stylesheet_snapshots: HashMap::new(),
            warn: std::cell::RefCell::new(Box::new(warning_handler)),
        }
    }

    async fn update_variable_objects(&mut self) -> Result<()> {
        let changelist = self.gdb.var_update(PrintValues::SimpleValues).await?;
        for change in &changelist {
            self.update_variable_object(change).await?;
        }
        Ok(())
    }

    async fn update_variable_object(&mut self, var_object: &VariableObjectUpdate) -> Result<()> {
        if var_object.dynamic {
            (self.warn.borrow_mut())(ConstructWarning::DynamicVarObject(
                var_object.object.clone(),
            ));
        }
        if let Some(new_type_name) = &var_object.new_type_name {
            (self.warn.borrow_mut())(ConstructWarning::VarObjectTypeChanged {
                var_object: var_object.object.clone(),
                new_type_name: new_type_name.clone(),
            });
        }
        if var_object.in_scope != InScope::True {
            self.variable_object_out_of_scope(&var_object.object)
                .await?;
        } else if let Some(variable) = self.variables.get_mut(&var_object.object) {
            // Otherwise, the value must have changed, so reevaluate it
            let new_value = var_object.value.as_deref().and_then(Self::parse_node_value);
            variable.value = new_value;
            // If the variable is a pointer, update its dereference
            if variable.type_class == NodeTypeClass::Ref {
                if let Some(GdbStateNodeId::VarObject(old_deref_id)) =
                    variable.remove_successor(&EdgeLabel::Deref)
                {
                    let dropped_last_ref = self.free_dereference(&var_object.object, &old_deref_id);
                    if dropped_last_ref {
                        self.remove_variables_recursive(&old_deref_id);
                    }
                }
                // Resolve the dereference later
                self.add_deferred_dereference(var_object.object.clone());
            }
        }
        // If we do not know about the object, someone else must have
        // created it in the session, so we ignore it
        Ok(())
    }

    fn add_deferred_dereference(&mut self, var_object: VariableObject) {
        self.deferred_pointers.push_back(var_object);
    }

    async fn resolve_deferred_dereferences(&mut self) -> Result<()> {
        while let Some(ref_object) = self.deferred_pointers.pop_front() {
            // Get the pointer node, bail if it has been removed
            let Some(node) = self.variables.get_mut(&ref_object) else {
                continue;
            };
            // Get the pointer's type name so we can cast properly
            let pointer_type_name = node.type_name.clone();
            // If it's a null pointer, it should not appear in the state graph
            let Some(NodeValue::Uint(address)) = node.value else {
                continue;
            };
            if address == 0 {
                continue;
            }
            let can_access_target_address = self
                .gdb
                .data_evaluate_expression(&format!("*(char*){address}"))
                .await
                .is_ok();
            if !can_access_target_address {
                continue;
            }
            let Some(type_name) = pointer_type_name else {
                continue;
            };
            // Get the length of the array if it exists
            let length_hint = self
                .resolved_length_hints
                .get(&ref_object)
                .and_then(|hint| {
                    let context = EvaluationContext::from_graph(
                        self.graph,
                        GdbStateNodeId::VarObject(ref_object.clone()),
                    );
                    let unwrapped_hint = unwrap_node_value(hint.clone(), &context);
                    if let PropertyValue::Value(NodeValue::Uint(l)) = unwrapped_hint {
                        Some(l)
                    } else {
                        None
                    }
                });
            // TODO: Some errors can be ignored here
            let deref_var_object = self
                .get_or_create_dereference_variable_node(address, &type_name, length_hint)
                .await?;
            self.link_dereference_relation(&ref_object, &deref_var_object);
            // Resolve the hint sheet from that node
            // so we can correctly identify pointers on the heap
            if let Some((variable_pool, mut resolver)) =
                self.stylesheet_snapshots.get(&ref_object).cloned()
            {
                resolver.push_edge(&EdgeLabel::Deref);
                self.resolve_length_hints_from_snapshot(
                    &GdbStateNodeId::VarObject(deref_var_object),
                    variable_pool,
                    resolver,
                );
            }
        }
        Ok(())
    }

    /// Unlinks a variable node from a pointer node that refers to it,
    /// updating reference counts.
    ///
    /// ## Parameters
    /// `referer_handle` - handle to the pointer node.
    /// `deference_handle` - handle to the variable node pointed to by the pointer.
    ///
    /// ## Returns
    /// True if the dereference node is heap-allocated and has no other
    /// pointers referencing it, meaning it should be destroyed to prevent leaks.
    /// Marked as `#[must_use]` to ensure this is always handled.
    #[must_use]
    fn free_dereference(
        &mut self,
        referer_handle: &VariableObject,
        dereference_handle: &VariableObject,
    ) -> bool {
        let Some(dereference_node) = self.variables.get_mut(dereference_handle) else {
            (self.warn.borrow_mut())(ConstructWarning::DanglingVarObject(
                dereference_handle.clone(),
            ));
            return false;
        };
        let Some(referer_index) = dereference_node
            .referers
            .iter()
            .enumerate()
            .find(|(_, r)| *r == referer_handle)
            .map(|(i, _)| i)
        else {
            (self.warn.borrow_mut())(ConstructWarning::UnmatchedReferer {
                referer: referer_handle.clone(),
                dereference: dereference_handle.clone(),
            });
            return false;
        };
        // Remove the expiring referer from the list of referers
        dereference_node.referers.swap_remove(referer_index);
        // If the node has been leaked (is heap-allocated)
        // and has no remaining referers, destroy it
        dereference_node.referers.is_empty() && dereference_node.parent.is_none()
    }

    async fn variable_object_out_of_scope(&mut self, var_object: &VariableObject) -> Result<()> {
        // The variable has gone out of scope, so we destroy it
        let parent_node = self.remove_variables_recursive(var_object);
        // Remove the reference to it from its parent frame
        if let Some(GdbStateNodeId::Frame(frame_index)) = parent_node {
            if let Some(frame) = self.stack_trace.get_mut(frame_index) {
                frame.remove_successor_by_id(&GdbStateNodeId::VarObject(var_object.clone()));
            }
        } else {
            // Only local variables can go out of scope
            (self.warn.borrow_mut())(ConstructWarning::ExpiringNonLocalVariable(
                var_object.clone(),
            ));
        }
        self.gdb.var_delete(var_object).await?;
        Ok(())
    }

    fn remove_variables_recursive(&mut self, handle: &VariableObject) -> Option<GdbStateNodeId> {
        let mut to_remove = vec![handle.clone()];
        let mut parent = None;
        while let Some(handle) = to_remove.pop() {
            if let Some((parent_id, deferred)) = self.remove_variable(&handle) {
                // If this is the first node (the one passed to the function as argument),
                // save its parent so we can return it at the end
                parent.get_or_insert(parent_id);
                // Mark all children to be removed
                to_remove.extend(deferred);
            }
        }
        parent.flatten()
    }

    /// Removes a variable node and updates other structures to maintain invariants.
    ///
    /// ## Parameters
    /// - `handle` - handle to the variable node to remove.
    ///
    /// ## Returns
    /// ID of the parent node, if the variable was not root,
    /// and handles to all variable nodes that have become dangling
    /// and should also be removed. Marked as `#[must_use]` so this is not forgotten.
    #[must_use]
    fn remove_variable(
        &mut self,
        handle: &VariableObject,
    ) -> Option<(Option<GdbStateNodeId>, Vec<VariableObject>)> {
        let node = self.variables.remove(handle)?;
        // Keep track of what children need to be removed as well
        let mut to_remove = Vec::new();
        // If the node has an address, remove it from the address map
        if let Some(address) = node.address {
            self.address_mapping.remove(&address);
        }
        // If the node has a length hint, remove it from that map
        self.resolved_length_hints.remove(handle);
        // Unlink dangling references
        for referer in node.referers {
            if let Some(referer_node) = self.variables.get_mut(&referer) {
                referer_node.remove_successor(&EdgeLabel::Deref);
            } else {
                // Referers should be kept up-to-date
                (self.warn.borrow_mut())(ConstructWarning::DanglingVarObject(referer.clone()));
            }
        }
        // Remove all child nodes
        for (edge_label, next_object) in node.node.successors {
            match edge_label {
                // These edges are what one would reasonably expect here
                EdgeLabel::Named(_, _) | EdgeLabel::Index(_) | EdgeLabel::Length => {
                    match next_object {
                        GdbStateNodeId::Root | GdbStateNodeId::Frame(_) => {
                            // Structural invariant violation
                            (self.warn.borrow_mut())(ConstructWarning::InvalidNodeRelation {
                                parent: GdbStateNodeId::VarObject(handle.clone()),
                                child: next_object.clone(),
                                edge_label,
                            });
                        }
                        GdbStateNodeId::VarObject(v) => {
                            to_remove.push(v);
                        }
                        GdbStateNodeId::Length(v) => {
                            self.length_nodes.remove(&v);
                        }
                    }
                }
                // Dereference edges have their own freeing mechanism
                EdgeLabel::Deref => {
                    if let GdbStateNodeId::VarObject(dereference) = next_object {
                        let dropped_last_ref = self.free_dereference(handle, &dereference);
                        if dropped_last_ref {
                            to_remove.push(dereference);
                        }
                    } else {
                        // Only variable nodes should be pointed to by pointers
                        (self.warn.borrow_mut())(ConstructWarning::InvalidNodeRelation {
                            parent: GdbStateNodeId::VarObject(handle.clone()),
                            child: next_object,
                            edge_label,
                        });
                    }
                }
                // These edges cannot go from a variable node,
                // so we emit a warning if it ever happens
                EdgeLabel::Main | EdgeLabel::Next | EdgeLabel::Result => {
                    (self.warn.borrow_mut())(ConstructWarning::InvalidNodeRelation {
                        parent: GdbStateNodeId::VarObject(handle.clone()),
                        child: next_object,
                        edge_label,
                    });
                }
            }
        }
        Some((node.parent, to_remove))
    }

    async fn update_stack_trace(&mut self) -> Result<()> {
        let stack_trace = self.gdb.stack_list_frames().await?;
        // There is no way to tell if the top stack frame has
        // returned and then the same function was called
        // (as opposed to still being in that function),
        // so this update is done on a best-effort basis.
        //
        // Traverse the stack from the bottom up and update
        // everything after the first frame that does not match
        // the cached state
        let update_index = self
            .stack_trace
            .iter()
            // Reverse the trace from GDB, it lists frames starting from the top
            .zip(stack_trace.iter().rev())
            .enumerate()
            // Find the first function that does not have the same name
            // Unwrap is safe here because all stack frame nodes have a name
            .find(|(_, (cached, new))| cached.type_name.as_deref().unwrap() != new.func)
            .map(|(i, _)| i)
            // If all available frames match, at least the frames that are only
            // cached but no longer reported by GDB (or vice versa) must be updated
            .unwrap_or(self.stack_trace.len().min(stack_trace.len()));
        // Drop all cached frames starting at the first different frame
        self.drop_stack_frames_after(update_index);
        // New variables may have come into scope at the topmost unchanged frame
        if update_index > 0 {
            self.gdb
                .stack_select_frame(stack_trace[stack_trace.len() - update_index].level)
                .await?;
            self.update_local_variables(update_index - 1).await?;
        }
        // Create new frames starting at the first different frame
        let frames_to_push = stack_trace.into_iter().rev().skip(update_index);
        self.push_stack_frames(frames_to_push).await?;
        Ok(())
    }

    async fn update_local_variables(&mut self, frame_index: usize) -> Result<()> {
        let mut locals = self
            .gdb
            .stack_list_variables(PrintValues::NoValues, false)
            .await?;
        // Sort the output by name so that variables of the same name end up together
        locals.sort_by(|a, b| a.name.cmp(&b.name));
        let mut locals = locals.into_iter().peekable();
        // Go through all local variables
        while let Some(local) = locals.next() {
            let name = local.name;
            // How many variables of the same name are currently visible
            let mut overloads = 0;
            while locals.peek().is_some_and(|v| v.name == name) {
                overloads += 1;
                // Eat the other variables with this name, they do not have any useful information
                locals.next();
            }
            // We can only get one variable value, assume it is the one
            // with largest discriminator (the most recently declared one)
            let edge_id = EdgeLabel::Named(name.clone(), overloads);
            // Check that the parent (the stack frame node) knows about the variable
            let has_the_variable = self.stack_trace[frame_index]
                .successors
                .iter()
                .any(|(e, _)| *e == edge_id);
            // If the stack frame does not know about the variable, create it now
            if !has_the_variable {
                self.create_local_variable(frame_index, &name, edge_id)
                    .await?;
            }
            // Check that the stack knows about all shadowed variables as well,
            // and warn if it does not (they are not reachable from our current point)
            for discriminator in 0..overloads {
                let edge_id = EdgeLabel::Named(name.clone(), discriminator);
                let has_shadowed_variable = self.stack_trace[frame_index]
                    .successors
                    .iter()
                    .any(|(e, _)| *e == edge_id);
                // If the stack does not know about this variable,
                // there is nothing we can do. Warn the user
                if !has_shadowed_variable {
                    self.warn.borrow_mut()(ConstructWarning::UnreachableLocalVariable {
                        frame_index,
                        name: name.clone(),
                        discriminator,
                    });
                }
            }
        }
        Ok(())
    }

    async fn create_local_variable(
        &mut self,
        frame_index: usize,
        name: &str,
        edge_label: EdgeLabel,
    ) -> Result<()> {
        let var_object = self
            .gdb
            .var_create(VariableObjectFrameContext::CurrentFrame, name)
            .await?;
        let handle = self
            .create_variable_tree(var_object, Some(GdbStateNodeId::Frame(frame_index)))
            .await?;
        let id = GdbStateNodeId::VarObject(handle.clone());
        self.stack_trace[frame_index]
            .successors
            .push((edge_label, id));
        self.add_variable_to_address_map(name, handle, false)
            .await?;
        Ok(())
    }

    fn drop_stack_frames_after(&mut self, update_index: usize) {
        // Drop frames until there is the requested amount
        while self.stack_trace.len() > update_index {
            self.pop_stack_frame();
        }
        // Unlink the reference in the preceding node
        if update_index == 0 {
            self.root_node.remove_successor(&EdgeLabel::Main);
        } else {
            self.stack_trace[update_index - 1].remove_successor(&EdgeLabel::Next);
        }
    }

    /// Panics if the stack is empty
    fn pop_stack_frame(&mut self) {
        // Variable objects should be invalidated by GDB,
        // so we do not remove those manually
        self.stack_trace.pop().unwrap();
    }

    async fn push_stack_frames(
        &mut self,
        new_frames: impl IntoIterator<Item = StackFrame>,
    ) -> Result<()> {
        for frame in new_frames {
            self.push_stack_frame(frame).await?;
        }
        Ok(())
    }

    async fn push_stack_frame(&mut self, frame: StackFrame) -> Result<()> {
        // Get the expected index of the frame
        let frame_index = self.stack_trace.len();
        // Create the node and add it to the trace
        let mut frame_node = GdbStateNode::new(NodeTypeClass::Frame);
        frame_node.type_name = Some(frame.func);
        self.stack_trace.push(frame_node);
        // Link the frame to the previous one or to the root node
        if frame_index == 0 {
            self.root_node
                .successors
                .push((EdgeLabel::Main, GdbStateNodeId::Frame(0)));
        } else {
            self.stack_trace[frame_index - 1]
                .successors
                .push((EdgeLabel::Next, GdbStateNodeId::Frame(frame_index)));
        }
        // Populate all local variables
        self.gdb.stack_select_frame(frame.level).await?;
        self.update_local_variables(frame_index).await?;
        Ok(())
    }

    fn resolve_length_hints_from(&mut self, origin: &GdbStateNodeId) {
        let variable_pool = VariablePool::default();
        let resolver = SelectorResolver::new(self.pointer_hint_sheet.selector_machine());
        self.resolve_length_hints_from_snapshot(origin, variable_pool, resolver);
    }

    fn resolve_length_hints_from_snapshot(
        &mut self,
        origin: &GdbStateNodeId,
        mut variable_pool: VariablePool<&'a str, GdbStateNodeId>,
        mut resolver: SelectorResolver<'a, GdbStateNodeId>,
    ) {
        let mut resolved_hints = std::mem::take(&mut self.resolved_length_hints);
        let mut snapshots = std::mem::take(&mut self.stylesheet_snapshots);
        // If running from root, there is no preceding edge
        // Otherwise assume the entry point is after a dereference edge
        let preceding_edge = if *origin == GdbStateNodeId::Root {
            None
        } else {
            Some(EdgeLabel::Deref)
        };
        self.resolve_length_hints_with_resolver_from(
            origin,
            &mut resolver,
            &mut variable_pool,
            &mut resolved_hints,
            &mut snapshots,
            preceding_edge.as_ref(),
        );
        self.resolved_length_hints = resolved_hints;
        self.stylesheet_snapshots = snapshots;
    }

    fn resolve_length_hints_with_resolver_from(
        &self,
        origin: &GdbStateNodeId,
        resolver: &mut SelectorResolver<'a, GdbStateNodeId>,
        variable_pool: &mut VariablePool<&'a str, GdbStateNodeId>,
        resolved_hints: &mut HashMap<VariableObject, PropertyValue<GdbStateNodeId>>,
        snapshots: &mut HashMap<
            VariableObject,
            (
                VariablePool<&'a str, GdbStateNodeId>,
                SelectorResolver<'a, GdbStateNodeId>,
            ),
        >,
        previous_edge: Option<&EdgeLabel>,
    ) {
        let context = EvaluationContext::from_graph(self.graph, origin.clone())
            .with_variables(variable_pool)
            .with_optional_preceding_edge(previous_edge);
        let matched_rules = resolver.resolve_node(origin.clone(), &context);
        for (rule_index, caret) in matched_rules {
            let rule = self.pointer_hint_sheet.rule_at(rule_index);
            if caret == SelectionCaret::PrecedingEdge || rule.extra_label.is_some() {
                // This kind of rules should not appear here
                // Do not emit warning for this, it should be emitted elsewhere
                continue;
            }
            for property in &rule.properties {
                let context = EvaluationContext::from_graph(self.graph, origin.clone())
                    .with_variables(variable_pool)
                    .with_optional_preceding_edge(previous_edge);
                match &property.key {
                    StyleKey::Variable(name) => {
                        let variable_value = evaluate(&property.value, &context);
                        variable_pool.insert(name, variable_value);
                    }
                    StyleKey::Property(PointerLengthHintKey::Length) => {
                        // If it is a variable node, resolve the hint value
                        if let GdbStateNodeId::VarObject(var_object) = origin
                            && self
                                .variables
                                .get(var_object)
                                .is_some_and(|node| node.type_class == NodeTypeClass::Ref)
                        {
                            let length_value = evaluate(&property.value, &context);
                            resolved_hints.insert(var_object.clone(), length_value);
                        } else {
                            // Only pointer-type variables should be assigned lengths
                            (self.warn.borrow_mut())(ConstructWarning::LengthHintOnNonPointer {
                                node_id: origin.clone(),
                                rule_index,
                            });
                        }
                    }
                }
            }
        }
        // Return early if we know no selectors can match past this point
        if !resolver.has_edges_to_resolve() {
            return;
        }
        // Save a snapshot so we can return to it later
        if self
            .graph
            .get(origin)
            .is_some_and(|n| n.type_class == NodeTypeClass::Ref)
            && let GdbStateNodeId::VarObject(var_object) = origin
        {
            snapshots.insert(
                var_object.clone(),
                (variable_pool.snapshot(), resolver.snapshot()),
            );
        }
        for (edge_label, successor) in self
            .graph
            .get(origin)
            .into_iter()
            .flat_map(|n| &n.successors)
        {
            if *edge_label == EdgeLabel::Deref {
                // Do not resolve past a dereference edge,
                // each heap-allocated object will be the root of its own resolution
                continue;
            }

            variable_pool.push();
            resolver.push_edge(edge_label);
            self.resolve_length_hints_with_resolver_from(
                successor,
                resolver,
                variable_pool,
                resolved_hints,
                snapshots,
                Some(edge_label),
            );
            resolver.pop_edge();
            variable_pool.pop();
        }
    }

    #[expect(unused)]
    async fn populate_global_variables(&mut self) -> Result<()> {
        // Get all global variables across all files
        let query_result = self.gdb.symbol_info_variables().await?;
        for file in query_result {
            for symbol in &file.symbols {
                self.create_global_variable(symbol).await?;
            }
        }
        Ok(())
    }

    async fn create_global_variable(&mut self, variable_symbol: &Symbol) -> Result<()> {
        let edge_name = variable_symbol.name.clone();
        // Create the node
        let handle = self.read_global_variable_node(variable_symbol).await?;
        let id = GdbStateNodeId::VarObject(handle.clone());
        // Insert the node into root
        self.root_node.add_named_successor(edge_name, id);
        // Add the variable to address map
        self.add_variable_to_address_map(&variable_symbol.name, handle, true)
            .await?;
        Ok(())
    }

    async fn add_variable_to_address_map(
        &mut self,
        variable_name: &str,
        var_object: VariableObject,
        is_global: bool,
    ) -> Result<()> {
        let prefix = if is_global { "::" } else { "" };
        let address = self
            .gdb
            .data_evaluate_expression(&format!("&{prefix}{variable_name}"))
            .await?;
        if let Some(NodeValue::Uint(address)) = Self::parse_node_value(&address) {
            self.variables
                .get_mut(&var_object)
                .expect("The variable node was just created")
                .address = Some(address);
            self.address_mapping.insert(address, var_object);
            // TODO: Handle the case if the variable already exists
        } else {
            (self.warn.borrow_mut())(ConstructWarning::BadAddress(address));
        }
        Ok(())
    }

    async fn read_global_variable_node(
        &mut self,
        variable_symbol: &Symbol,
    ) -> Result<VariableObject> {
        let var_object = self
            .gdb
            .var_create(
                VariableObjectFrameContext::CurrentFrame,
                &format!("::{}", variable_symbol.name),
            )
            .await?;
        self.create_variable_tree(var_object, Some(GdbStateNodeId::Root))
            .await
    }

    async fn create_variable_tree(
        &mut self,
        var_object: VariableObjectData,
        parent: Option<GdbStateNodeId>,
    ) -> Result<VariableObject> {
        // Will contain handle to the root node (the one initially requested)
        // by the function's caller
        let mut root_handle = None;
        let mut to_construct = vec![DeferredVariableTree {
            parent_node: parent,
            node_data: var_object,
            successor_id: None,
        }];
        while let Some(requested_node) = to_construct.pop() {
            // If this is the first node (the one passed to the function as argument),
            // save its handle so we can return it at the end
            root_handle.get_or_insert(requested_node.node_data.object.clone());
            // Create the actual node
            let deferred = self.create_variable_tree_segment(requested_node).await?;
            // Explore the whole tree recursively
            to_construct.extend(deferred);
        }
        Ok(
            root_handle
                .expect("The loop has to run at least once, so this will always be assigned"),
        )
    }

    async fn create_variable_tree_segment(
        &mut self,
        requested_node: DeferredVariableTree,
    ) -> Result<Vec<DeferredVariableTree>> {
        if requested_node.node_data.dynamic {
            (self.warn.borrow_mut())(ConstructWarning::DynamicVarObject(
                requested_node.node_data.object.clone(),
            ));
        }
        let has_children = requested_node.node_data.numchild > 0;
        let is_container = requested_node
            .node_data
            .value
            .as_deref()
            .is_none_or(Self::is_value_of_container);
        let var_object_handle = requested_node.node_data.object.clone();
        self.create_variable_node(requested_node.node_data, requested_node.parent_node.clone());
        let mut deferred = Vec::new();
        if has_children {
            if is_container {
                // If there are children, now is the time to resolve them
                deferred = self
                    .after_create_container_variable_node(&var_object_handle)
                    .await?;
            } else {
                self.after_create_non_atom_variable_node(&var_object_handle);
            }
        }
        // Insert into parent if requested
        if let (Some(successor_id), Some(parent_id)) =
            (requested_node.successor_id, requested_node.parent_node)
        {
            let node_id = GdbStateNodeId::VarObject(var_object_handle);
            let parent_node = self.get_mut(&parent_id).expect("The node was just created");
            match successor_id {
                ContainerChildId::Named(name) => parent_node.add_named_successor(name, node_id),
                ContainerChildId::Index(index) => parent_node
                    .successors
                    .push((EdgeLabel::Index(index), node_id)),
            }
        }
        Ok(deferred)
    }

    fn after_create_non_atom_variable_node(&mut self, var_object: &VariableObject) {
        let node = self
            .variables
            .get_mut(var_object)
            .expect("The variable object must be mapped to a node");
        if node.value.is_some() {
            // If the value of the node parsed as an elementary value,
            // the node is a pointer
            node.type_class = NodeTypeClass::Ref;
            // Resolve the dereference later
            self.add_deferred_dereference(var_object.clone());
        }
    }

    async fn list_children_with_resolved_pseudo_children(
        &mut self,
        var_object: &VariableObject,
    ) -> Result<Vec<ChildVariableObject>> {
        let primary_children = self
            .gdb
            .var_list_children(var_object, PrintValues::SimpleValues)
            .await?;
        let mut children = Vec::new();
        for child in primary_children.children {
            if child.variable_object.type_name.is_some() {
                // Proper children are returned directly
                children.push(child);
            } else {
                // Pseudo-children are resolved first
                let nested_children = self
                    .gdb
                    .var_list_children(&child.variable_object.object, PrintValues::SimpleValues)
                    .await?;
                children.extend(nested_children.children);
            }
        }
        Ok(children)
    }

    async fn after_create_container_variable_node(
        &mut self,
        var_object: &VariableObject,
    ) -> Result<Vec<DeferredVariableTree>> {
        let children = self
            .list_children_with_resolved_pseudo_children(var_object)
            .await?;
        let container_kind = ContainerKind::deduce_from_children(&children)
            .expect("We have just verified that the node has children; type must be deducible");
        let node = self
            .variables
            .get_mut(var_object)
            .expect("The node was just created");
        node.type_class = container_kind.into();
        match container_kind {
            ContainerKind::Struct => Ok(children
                .into_iter()
                .map(|child| DeferredVariableTree {
                    parent_node: Some(GdbStateNodeId::VarObject(var_object.clone())),
                    node_data: child.variable_object,
                    successor_id: Some(ContainerChildId::Named(child.exp)),
                })
                .collect()),
            ContainerKind::Array => {
                // Remove the node's type if it was given one, array nodes do not have types
                node.type_name = None;
                // Cache the full length of the array so we can insert is as a node later
                let mut length = 0;
                let mut deferred = Vec::new();
                for child in children {
                    // Parse the variable's index
                    let Ok(index) = child.exp.parse() else {
                        // `ContainerKind::deduce_from_children` ensures that all
                        // children have numeric names, but the name may be too long
                        // to store in our variables
                        (self.warn.borrow_mut())(ConstructWarning::ArrayIndexOutOfRange(child.exp));
                        continue;
                    };
                    length = length.max(index + 1);
                    deferred.push(DeferredVariableTree {
                        parent_node: Some(GdbStateNodeId::VarObject(var_object.clone())),
                        node_data: child.variable_object,
                        successor_id: Some(ContainerChildId::Index(index)),
                    });
                }
                // Insert the length node
                let mut length_node = GdbStateNode::new(NodeTypeClass::Atom);
                length_node.value = Some(NodeValue::Uint(length as u64));
                self.length_nodes.insert(var_object.clone(), length_node);
                self.variables
                    .get_mut(var_object)
                    .expect("The node was just created")
                    .successors
                    .push((
                        EdgeLabel::Length,
                        GdbStateNodeId::Length(var_object.clone()),
                    ));
                Ok(deferred)
            }
            ContainerKind::Pointer => unreachable!(),
        }
    }

    fn link_dereference_relation(
        &mut self,
        referer_handle: &VariableObject,
        dereference_handle: &VariableObject,
    ) {
        self.variables
            .get_mut(referer_handle)
            .expect("Attempted to link dereference to nonexistent node")
            .successors
            .push((
                EdgeLabel::Deref,
                GdbStateNodeId::VarObject(dereference_handle.clone()),
            ));
        self.variables
            .get_mut(dereference_handle)
            .expect("Attempted to link referer to nonexistent node")
            .referers
            .push(referer_handle.clone());
    }

    async fn get_or_create_dereference_variable_node(
        &mut self,
        address: u64,
        pointer_type_name: &str,
        array_length: Option<u64>,
    ) -> Result<VariableObject> {
        // If the node already exists, return it right away
        if let Some(var_object) = self.address_mapping.get(&address) {
            return Ok(var_object.clone());
        }
        let length_suffix = array_length.map(|l| format!("@{l}")).unwrap_or_default();
        let deref_var_object = self
            .gdb
            .var_create(
                VariableObjectFrameContext::CurrentFrame,
                &format!("*({pointer_type_name}){address}{length_suffix}"),
            )
            .await?;
        let var_object = self.create_variable_tree(deref_var_object, None).await?;
        self.address_mapping.insert(address, var_object.clone());
        self.variables
            .get_mut(&var_object)
            .expect("The variable node was just created")
            .address = Some(address);
        Ok(var_object)
    }

    fn create_variable_node(
        &mut self,
        var_object: VariableObjectData,
        parent: Option<GdbStateNodeId>,
    ) {
        let node = self.new_variable_node(var_object.object, NodeTypeClass::Atom, parent);
        node.type_name =
            Some(Self::preprocess_type_name(var_object.type_name.expect(
                "Pseudo-child variable object encountered in unexpected context",
            )));
        node.value = var_object.value.as_deref().and_then(Self::parse_node_value);
    }

    fn new_variable_node(
        &mut self,
        id: VariableObject,
        type_class: NodeTypeClass,
        parent: Option<GdbStateNodeId>,
    ) -> &mut GdbStateNode {
        self.variables
            .entry(id)
            .insert_entry(GdbStateNodeForVariable::new(
                GdbStateNode::new(type_class),
                parent,
            ))
            .into_mut()
    }

    fn parse_node_value(mut s: &str) -> Option<NodeValue> {
        // GDB includes both numeric and character representation of chars
        // and char pointers, so we need to strip the character string
        static CHAR_VALUE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"^([+\-]?(?:0[xX])?[\da-fA-F]+)\s*(?:'.*'|".*"|<.*>)$"#).unwrap()
        });
        if let Some(caps) = CHAR_VALUE_REGEX.captures(s) {
            s = caps.get(1).unwrap().as_str()
        }
        if let Ok(u) = s.parse() {
            // Parse it as unsigned decimal
            Some(NodeValue::Uint(u))
        } else if let Ok(i) = s.parse() {
            // Parse it as signed decimal
            Some(NodeValue::Int(i))
        } else if let Some(h) = s.strip_prefix("0x") {
            // Parse it as hexadecimal
            u64::from_str_radix(h, 16).ok().map(NodeValue::Uint)
        } else {
            // It's probably a struct or array, so do not include a value
            None
        }
    }

    fn preprocess_type_name(mut name: String) -> String {
        // Const keyword should not be apart of the type name
        name = name
            .strip_prefix("const ")
            .map(str::to_owned)
            .unwrap_or(name);
        // This is C, so struct type names may include the struct keyword
        // We do not want that to be included, so we drop it if possible
        // But only if the type is actually only the struct - for example,
        // pointer types should keep their full names
        if let Some(short_name) = name.strip_prefix("struct ")
            && short_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            name = short_name.to_owned();
        }
        name
    }

    fn is_value_of_container(value: &str) -> bool {
        // Containers report their values in this format, if at all
        value.starts_with("{") || value.starts_with("[")
    }
}

impl GdbStateNode {
    fn new(type_class: NodeTypeClass) -> Self {
        Self {
            type_class,
            type_name: None,
            successors: Vec::new(),
            value: None,
        }
    }

    fn add_named_successor(&mut self, name: String, successor: GdbStateNodeId) {
        let existing_nodes_with_same_name = self
            .successors
            .iter()
            .filter(|(edge, _)| {
                if let EdgeLabel::Named(existing_name, _) = edge {
                    *existing_name == name
                } else {
                    false
                }
            })
            .count();
        let new_edge_label = EdgeLabel::Named(name, existing_nodes_with_same_name);
        self.successors.push((new_edge_label, successor));
    }

    fn remove_successor(&mut self, id: &EdgeLabel) -> Option<GdbStateNodeId> {
        let index = self
            .successors
            .iter()
            .enumerate()
            .find(|(_, (e, _))| e == id)?
            .0;
        Some(self.successors.swap_remove(index).1)
    }

    fn remove_successor_by_id(&mut self, id: &GdbStateNodeId) -> Option<EdgeLabel> {
        let index = self
            .successors
            .iter()
            .enumerate()
            .find(|(_, (_, v))| v == id)?
            .0;
        Some(self.successors.swap_remove(index).0)
    }
}

/// Information necessary to construct a variable tree.
struct DeferredVariableTree {
    /// ID of the parent node under which the tree is placed,
    /// or [`None`] if the node is a root node.
    parent_node: Option<GdbStateNodeId>,

    /// Information about the object that corresponds
    /// to the node whose creation was requested.
    node_data: VariableObjectData,

    /// Name or index of the child within its parent,
    /// if it should be inserted into the parent.
    /// [`None`] if it should not be inserted.
    successor_id: Option<ContainerChildId>,
}

/// Name or index of a child of a container node.
enum ContainerChildId {
    Named(String),
    Index(usize),
}

/// Enumerates categories of types that GDB reports as having child variables
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ContainerKind {
    /// Structure type, corresponds to [`NodeTypeClass::Struct`].
    Struct,

    /// Plain array type, corresponds to [`NodeTypeClass::Array`].
    Array,

    /// Raw pointer type, corresponds to [`NodeTypeClass::Ref`].
    Pointer,
}

impl ContainerKind {
    /// Deduces what kind of container a node is based on the names
    /// that GDB assigned to its children.
    /// - If there are no children, the type cannot be deduced.
    /// - If there is exactly one child and its name indicates dereference,
    ///   the parent is a [`ContainerKind::Pointer`].
    /// - If all children's names are decimal numbers,
    ///   the parent is a [`ContainerKind::Array`].
    /// - Otherwise, the parent is a [`ContainerKind::Struct`].
    fn deduce_from_children<'a>(
        children: impl IntoIterator<Item = &'a ChildVariableObject>,
    ) -> Option<Self> {
        let mut children = children.into_iter();
        let Some(first_child) = children.next() else {
            // If there are no children, refuse to deduce type
            return None;
        };
        let is_decimal =
            |child: &ChildVariableObject| child.exp.chars().all(|c| c.is_ascii_digit());
        if first_child.exp.starts_with('*') && children.next().is_none() {
            // Child's name is indicative of a dereference,
            // so it is a pointer
            Some(Self::Pointer)
        } else if is_decimal(first_child) && children.all(is_decimal) {
            // All children's names are decimal numbers,
            // so it is an indexed array
            Some(Self::Array)
        } else {
            // Nothing else fits, assume it is a struct
            Some(Self::Struct)
        }
    }
}

impl From<ContainerKind> for NodeTypeClass {
    fn from(value: ContainerKind) -> Self {
        match value {
            ContainerKind::Struct => Self::Struct,
            ContainerKind::Array => Self::Array,
            ContainerKind::Pointer => Self::Ref,
        }
    }
}
