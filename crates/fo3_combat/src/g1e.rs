// Group g1e: A* search loop model, serialisation write traces, tree-dialogue
// insert traces, combat-group merge gates.

// 007aa400: the yield cadence inside the search loop (canon: ++iterations == 50).
pub fn yield_due(iterations_after_increment: u32) -> bool {
    iterations_after_increment == 50
}
// Open-list unlink fix-up order for one neighbour (canon): predecessor's next
// pointer is redirected first, then the successor's back pointer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UnlinkEv {
    PredNextToSucc,
    SuccPrevToPred,
    ClearLinks,
    ParentCycleAbort,
    SetParent,
    PushOpen,
    BestUpdated,
}
pub fn neighbour_events(parent_is_node: bool, improves_best: bool) -> Vec<UnlinkEv> {
    let mut v = vec![UnlinkEv::PredNextToSucc, UnlinkEv::SuccPrevToPred, UnlinkEv::ClearLinks];
    if parent_is_node {
        v.push(UnlinkEv::ParentCycleAbort);
        return v;
    }
    v.push(UnlinkEv::SetParent);
    v.push(UnlinkEv::PushOpen);
    if improves_best {
        v.push(UnlinkEv::BestUpdated);
    }
    v
}

// Serialisation events shared by 007a0e40 and 007bcb40.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SerEv {
    Count(u32),
    Write(u32),
    Call(&'static str),
    Sub(&'static str),
}
// 007a0e40: owner serialisation in canon write order.
pub fn serialize_owner_trace(n_p: u32, n_a: u32, n_b: u32, holder_byte: Option<u8>, _flag_byte: u8, gated_count: u32) -> Vec<SerEv> {
    let mut v = Vec::new();
    v.push(SerEv::Count(n_p));
    for _ in 0..n_p {
        v.push(SerEv::Write(0x10));
        v.push(SerEv::Write(4));
    }
    v.push(SerEv::Count(n_a));
    for _ in 0..n_a {
        v.push(SerEv::Sub("elem_a_serialize"));
    }
    v.push(SerEv::Count(n_b));
    for _ in 0..n_b {
        v.push(SerEv::Sub("elem_b_serialize"));
    }
    let _ = holder_byte;
    v.push(SerEv::Write(1)); // holder byte (0xff when absent)
    v.push(SerEv::Write(1)); // flag byte
    v.push(SerEv::Sub("sub_serialize"));
    v.push(SerEv::Sub("sub_serialize"));
    v.push(SerEv::Write(4));
    v.push(SerEv::Sub("sub_serialize_alt"));
    v.push(SerEv::Sub("sub_serialize"));
    v.push(SerEv::Sub("sub_serialize"));
    v.push(SerEv::Sub("sub_serialize"));
    for _ in 0..10 {
        v.push(SerEv::Sub("sub_serialize"));
    }
    v.push(SerEv::Write(4)); // gated field value itself
    if gated_count > 0 {
        v.push(SerEv::Call("write_form_id"));
        v.push(SerEv::Write(0xc));
        v.push(SerEv::Sub("sub_serialize"));
        v.push(SerEv::Sub("sub_serialize"));
        v.push(SerEv::Sub("sub_serialize_alt"));
        v.push(SerEv::Sub("sub_serialize_other"));
        v.push(SerEv::Write(4));
    }
    v
}
// 007bcb40: reference serialisation; base call first, then fields in canon order.
pub fn serialize_ref_trace() -> Vec<SerEv> {
    let sizes = [4u32, 4, 4, 4, 1, 4, 4, 4, 1];
    let mut v = vec![SerEv::Call("base_serialize")];
    for s in sizes {
        v.push(SerEv::Write(s));
    }
    v
}

// 007aaf60 / 007aaca0: tree-dialogue insert events (ordered trace model).
#[derive(Clone, PartialEq, Debug)]
pub enum TreeEv {
    Insert { parent: i32, text: String, image: i32, param_is_node: bool },
    ExpandNode,
    ShowWindow(i32),
    UpdateWindow,
}
pub const TREE_ROOT: i32 = -2;
pub const TREE_LAST: i32 = -3;
pub fn dialog_build_trace(has_plans: bool, plan_names: &[String], has_last: bool, generated: &[String]) -> Vec<TreeEv> {
    let mut v = Vec::new();
    v.push(TreeEv::Insert { parent: TREE_ROOT, text: "Initial World State".into(), image: 0, param_is_node: false });
    for g in generated.iter().take(20) {
        v.push(TreeEv::Insert { parent: 0, text: g.clone(), image: 0, param_is_node: false });
    }
    if has_plans {
        v.push(TreeEv::Insert { parent: TREE_ROOT, text: "Combat Plan".into(), image: 0, param_is_node: false });
        for n in plan_names {
            v.push(TreeEv::Insert { parent: 1, text: n.clone(), image: 0, param_is_node: false });
        }
    }
    if has_last {
        v.push(TreeEv::Insert { parent: TREE_ROOT, text: "Planner".into(), image: 0, param_is_node: true });
        v.push(TreeEv::ExpandNode);
        v.push(TreeEv::ShowWindow(10));
        v.push(TreeEv::UpdateWindow);
    }
    v
}
pub fn node_label(has_parent_weight: bool, desc: &str, cost: i32, delta: f32, marked: bool) -> String {
    if has_parent_weight {
        format!("{} [ {} ] ({:.2}) {}", desc, cost, delta, if marked { "***" } else { "" })
    } else {
        format!("Start [ {} ]", cost)
    }
}
pub fn node_cost_label(cost_value: f32, key: u32) -> String {
    format!("Node Cost: {:.02} Key: {:08X}", cost_value, key)
}

// 007a5620: state merge rule (other group's state wins unless it is -1).
pub fn merged_state(other_state: i8, own_state: i8) -> i8 {
    if other_state != -1 {
        other_state
    } else {
        own_state
    }
}
