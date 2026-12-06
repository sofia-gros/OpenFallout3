//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c10.rs

#[cfg(test)]
#[path = "c10_tests.rs"]
mod tests;

#[derive(Clone)]
pub struct Child324 {
    pub present: bool,
    pub v18: bool,
    pub source_present: bool,
    pub flag_bc: i32,
}

#[derive(Clone)]
pub struct Node324 {
    pub children: Vec<Child324>,
}

pub struct Slot324 {
    pub inner_c: Option<i32>,
    pub graph: Option<u32>,
    pub children: Vec<Child324>,
}

pub struct Owner324 {
    pub flag120: u8,
    /// None = no queue object (treated as empty).
    pub queue_empty: Option<bool>,
    pub state0c: i32,
    pub saved_id: i32,
    pub slots: Vec<Slot324>,
}

/// 0x00432460: without flag bit0, run the base update and return. With
/// an empty (or absent) queue and state 0, notify the manager and
/// return. Otherwise, under context 0x32, when state >= 4, the queue is
/// empty, state != 6 and the saved id differs from the player id: for
/// each of the 20 slots with an inner value, attach its graph; skip
/// slots whose node already has a flagged child; otherwise, for each
/// child with a source, when the owner has an NPC base, bind the
/// child's source holder, fill the element list, and rotate the child
/// by -1.5707964 unless the global flag is set and the graph apply
/// fails. Finally run the base update.
#[allow(clippy::too_many_arguments)]
pub fn attach_graphs(o: &Owner324, player_id: i32, global_flag: bool,
                     attach: &mut dyn FnMut(usize, Option<u32>, i32) -> Option<Node324>,
                     get_graph: &mut dyn FnMut(usize) -> Option<u32>,
                     has_npc_base: &mut dyn FnMut() -> bool,
                     source_get: &mut dyn FnMut(usize) -> u32,
                     graph_apply: &mut dyn FnMut(u32, usize) -> bool,
                     event: &mut dyn FnMut(&str)) {
    if o.flag120 & 1 == 0 {
        event("run_base");
        return;
    }
    let queue_empty = o.queue_empty.unwrap_or(true);
    if queue_empty && o.state0c == 0 {
        event("mgr_v44");
        return;
    }
    event("scope:50");
    if o.state0c >= 4 && queue_empty && o.state0c != 6 && o.saved_id != player_id {
        for i in 0..20 {
            let slot = &o.slots[i];
            let c = match slot.inner_c { Some(c) if c != 0 => c, _ => continue };
            let node = attach(i, slot.graph, c);
            event(&format!("attach:{i}:{c}"));
            let node = match node { Some(n) => n, None => continue };
            let found = node.children.iter().any(|ch| ch.present && ch.v18 && ch.flag_bc != 0);
            if found { continue; }
            let graph = match slot.graph.or_else(|| get_graph(i)) { Some(g) => g, None => continue };
            for (k, ch) in node.children.iter().enumerate() {
                if !ch.present || !ch.source_present { continue; }
                if !has_npc_base() { continue; }
                let holder = source_get(k);
                event(&format!("holder_assign:{holder}"));
                event(&format!("child_set_target:{holder}"));
                event("fill_list");
                if !global_flag || graph_apply(graph, k) {
                    event("rotate_child");
                }
            }
        }
    }
    event("run_base");
}

/// 0x0043c3c0: create a cell for (x, y) in a world space. Without a
/// world space, return none. Under context 0x1a: create the cell, set
/// its record when the manager lookup finds one, set the extra argument
/// when present, initialise, set field 0x24 to 2, build, place at
/// (x, y); when the world rejects it, flag it (slot 0x10 with 1) and
/// return none, else call slot 0x88 and return it.
pub fn create_cell(a_present: bool, x: i32, y: i32, ws_key: Option<i32>,
                   ctx: &mut i32,
                   make_cell: &mut dyn FnMut() -> u32,
                   mgr_lookup: &mut dyn FnMut(i32, i32, i32) -> Option<u32>,
                   ws_add: &mut dyn FnMut(u32) -> bool,
                   event: &mut dyn FnMut(&str)) -> Option<u32> {
    let key = ws_key?;
    let saved = *ctx;
    *ctx = 0x1a;
    let cell = make_cell();
    event("make_cell");
    if let Some(r) = mgr_lookup(key, x, y) {
        event(&format!("set_r:{r}:1"));
    }
    if a_present {
        event("set_a");
    }
    event("init0");
    event("field24:2");
    event("build");
    event(&format!("place:{x}:{y}"));
    let result = if !ws_add(cell) {
        event("flag1");
        None
    } else {
        event("slot88");
        Some(cell)
    };
    *ctx = saved;
    result
}

pub struct RefSubmit {
    pub pos: [f32; 3],
    pub matrix: [f32; 9],
    pub scale: f32,
}

pub struct ActorSubmit {
    pub pos: [f32; 3],
    pub matrix: [f32; 9],
    pub angle: f32,
    pub cell: i32,
}

/// 0x0042e3f0: copy the actor's position and matrix into the ref and
/// store the absolute angle. On the main thread, apply the ref, submit
/// it to the manager and notify with 1. Otherwise create a task
/// (incrementing the ref), assign it to the queue and enqueue the
/// queue's value through the sink.
pub fn submit_ref(r: &mut RefSubmit, a: &ActorSubmit, main_thread: bool,
                  queue_value: i32, event: &mut dyn FnMut(&str)) {
    r.pos = a.pos;
    r.matrix = a.matrix;
    r.scale = a.angle.abs();
    if main_thread {
        event("apply_ref");
        event(&format!("mgr_submit:{}", a.cell));
        event("notify:1");
    } else {
        event("make_task");
        event("incref_ref");
        event("queue_assign");
        event(&format!("enqueue:{queue_value}"));
    }
}
