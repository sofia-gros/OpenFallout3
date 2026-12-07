//! m45: actor node fetch, perk container apply, script chunk read.
use crate::common::*;

// ---- 00555360: actor node fetch ----

/// Fast path: with the list predicate true, a present actor failing
/// its own predicate is inserted and its form's vtable-0x94 result
/// returned. Slow path: build the node; with an existing anim object,
/// a found "Bip01" node feeds it and updates; without one, a found
/// node creates the anim object and updates. Returns the node.
pub fn fetch_actor_node(
    list_pred: bool,
    has_actor: bool,
    actor_pred: bool,
    has_anim: bool,
    bip_found: bool,
    v094_result: Option<u32>,
    node_id: u32,
    trace: &mut Trace,
) -> Option<u32> {
    if list_pred && has_actor && !actor_pred {
        ev(trace, "insert-actor".into());
        ev(trace, "return-v094".into());
        return v094_result;
    }
    if has_actor {
        ev(trace, "build-node".into());
        if has_anim {
            if bip_found {
                ev(trace, "anim-update".into());
                ev(trace, "node-update".into());
            }
        } else if bip_found {
            ev(trace, "create-anim".into());
            ev(trace, "node-update".into());
        }
        return Some(node_id);
    }
    None
}

// ---- 00543fd0: perk container apply ----

pub struct ContainerItem {
    pub playable_form: bool,
    pub has_script: bool,
    pub count: i32,
}

/// Gate (1, 3) first. Build the container from the function's form
/// list; with a target inventory, walk items: a playable form binds;
/// with a script, build one extra per count (each new extra replaces
/// the previous in the local) and add (bound, extra, 1); without,
/// add (bound, null, count).
pub fn apply_perk_container(
    gate_ok: bool,
    has_inventory: bool,
    items: &[ContainerItem],
    trace: &mut Trace,
) {
    if !gate_ok {
        return;
    }
    ev(trace, "build-container".into());
    if !has_inventory {
        return;
    }
    for item in items {
        if !item.playable_form {
            continue;
        }
        if item.has_script {
            for _ in 0..item.count.max(0) {
                ev(trace, "create-extra".into());
            }
            ev(trace, "add-item:extra:1".into());
        } else {
            ev(trace, format!("add-item:null:{}", item.count));
        }
    }
}

// ---- 00544400: script chunk read ----

pub enum ScriptChunk {
    VarDecl,
    VarName,
    Header,
    Compiled,
    RefForm,
    RefVar,
    Text2,
    Flags3,
    Other(u32),
}

/// One chunk per call, always returning true. SLSD creates the global
/// current variable, reads it and inserts it into the variables list;
/// SCVR names it (when it exists). SCHR reads the header (with swap
/// fix). SCDA reads the compiled blob into the compiled member. SCRO /
/// SCRV create references with the read id as form / variable id.
/// EDF2 forwards the text to the callee; EDF3 reads the flags.
pub fn read_script_chunk(
    chunk: &ScriptChunk,
    has_current_var: bool,
    swap: bool,
    trace: &mut Trace,
) -> bool {
    match chunk {
        ScriptChunk::VarDecl => {
            ev(trace, "new-current-var".into());
            ev(trace, "read-var".into());
            ev(trace, "insert-var".into());
        }
        ScriptChunk::VarName => {
            if has_current_var {
                ev(trace, "set-var-name".into());
            }
        }
        ScriptChunk::Header => {
            ev(trace, "read-header".into());
            if swap {
                ev(trace, "swap-header".into());
            }
        }
        ScriptChunk::Compiled => ev(trace, "read-compiled".into()),
        ScriptChunk::RefForm => ev(trace, "add-ref-form".into()),
        ScriptChunk::RefVar => ev(trace, "add-ref-var".into()),
        ScriptChunk::Text2 => ev(trace, "forward-text".into()),
        ScriptChunk::Flags3 => ev(trace, "read-flags".into()),
        ScriptChunk::Other(_) => {}
    }
    true
}
