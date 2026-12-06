//! Behavioural functions of the 004a0000 block, second part: init,
//! polygon scan, handler gate, lookup, apply, pair insert, relation.
/// Event log for the one-time init body.
#[derive(Default)]
pub struct InitEvents {
    pub model_inited: bool,
    pub register_calls: Vec<(u32, i32)>,
    pub created_with: Vec<u32>,
    pub error_ids: Vec<u32>,
    pub flag_sets: Vec<bool>,
}

/// 0x004a34a0: one-time init. When the sound id is present it is
/// registered against the default handle seam, a sound object is created
/// through the resource seam (`created` is its result, None on failure),
/// and a failure logs an error carrying the id. The initialized flag is
/// set last, through the flag seam.
pub fn init_once(
    initialized: bool,
    sound: Option<u32>,
    default_handle: i32,
    created: Option<u32>,
    events: &mut InitEvents,
) -> Option<u32> {
    let mut sound = sound;
    if !initialized {
        events.model_inited = true;
        if let Some(id) = sound {
            events.register_calls.push((id, default_handle));
            events.created_with.push(id);
            sound = created;
            if sound.is_none() {
                events.error_ids.push(id);
            }
        }
        events.flag_sets.push(true);
    }
    sound
}

/// One polygon node for the quadruple scan.
pub struct PolyNode {
    pub value: u32,
    pub next: Option<usize>,
}

/// 0x004a29e0: scans consecutive quadruples of the polygon ring; returns
/// true on the first quadruple the segment predicate seam accepts. The
/// predicate callee is already ported elsewhere; it is a seam here.
pub fn polygon_has_crossing(
    nodes: &[PolyNode],
    head: usize,
    count: u32,
    closed: bool,
    predicate: &dyn Fn(u32, u32, u32, u32) -> bool,
) -> bool {
    if count < 4 {
        return false;
    }
    let mut a = head;
    let mut b = nodes[a].next.unwrap();
    let mut c = nodes[b].next;
    while let Some(c_idx) = c {
        let mut d = nodes[c_idx].next;
        let mut end = false;
        loop {
            if d.is_none() {
                if closed && a != head {
                    d = Some(head);
                }
                end = true;
            }
            if let Some(d_idx) = d {
                if predicate(
                    nodes[a].value,
                    nodes[b].value,
                    nodes[c_idx].value,
                    nodes[d_idx].value,
                ) {
                    return true;
                }
            }
            c = d;
            if let Some(d_idx) = d {
                d = nodes[d_idx].next;
            }
            if end {
                break;
            }
        }
        a = b;
        b = nodes[b].next.unwrap();
        c = nodes[b].next;
    }
    false
}

/// 0x004b7c70: gate for the handler. When the actor passes the low-level
/// check, belongs to the player token, and the context check passes —
/// or the actor is special — the result is true without the handler;
/// otherwise the handler seam decides.
pub fn handler_gate(
    actor_present: bool,
    handler_present: bool,
    low_check: &dyn Fn() -> bool,
    process_owner: &dyn Fn() -> u64,
    player_token: u64,
    context_check: &dyn Fn() -> bool,
    special: &dyn Fn() -> bool,
    handler: &dyn Fn(i32, i32) -> bool,
    arg4: i32,
    arg5: i32,
) -> bool {
    let mut result = false;
    if actor_present && handler_present {
        if (low_check() && process_owner() == player_token && context_check()) || special() {
            result = true;
        } else {
            result = handler(arg4, arg5);
        }
    }
    result
}

/// An item found by the lookup body.
pub struct LookupItem {
    pub data_value: Option<i32>,
}

/// 0x004b2490: type-37 objects look an item up through the manager seam,
/// store it through the set seam, and notify the target with the item's
/// data value when both exist. Other types return nothing at once.
pub fn lookup_item(
    form_type: u8,
    manager_present: bool,
    found: Option<LookupItem>,
    target_present: bool,
    set_log: &mut Vec<bool>,
    notify_log: &mut Vec<i32>,
) -> bool {
    if form_type != 37 {
        return false;
    }
    let result = if manager_present { found } else { None };
    set_log.push(result.is_some());
    if let Some(item) = &result {
        if let (Some(v), true) = (item.data_value, target_present) {
            notify_log.push(v);
        }
    }
    result.is_some()
}

/// 0x004ae270: resolves the input through the cast seam; on success it
/// registers the input, copies the field at offset 0x84 from the resolved
/// form, and refreshes. Events are recorded in order.
pub fn resolve_and_copy_field84(
    cast_result: Option<i32>,
    events: &mut Vec<&'static str>,
) -> Option<i32> {
    let typed = cast_result?;
    events.push("register_input");
    let copied = typed;
    events.push("refresh");
    Some(copied)
}

/// Event target for the apply body.
#[derive(Default)]
pub struct ApplyTarget {
    pub applied: Vec<(u64, i32, i32)>,
}

/// 0x004b2430: resolves the input through the cast seam; when a target
/// was resolved and the first argument is present, applies
/// (first, fifth, third) — in that argument order — and returns true.
pub fn cast_and_apply(
    cast_ok: bool,
    first: u64,
    third: i32,
    fifth: i32,
    target: &mut ApplyTarget,
) -> bool {
    if cast_ok && first != 0 {
        target.applied.push((first, fifth, third));
        return true;
    }
    false
}

/// 0x004bc8a0: resolves the object through the cast seam (result
/// discarded), then runs the apply body above with the same arguments.
pub fn cast_then_apply(
    cast_event: &mut Vec<&'static str>,
    inner_cast_ok: bool,
    first: u64,
    third: i32,
    fifth: i32,
    target: &mut ApplyTarget,
) -> bool {
    cast_event.push("resolve_object");
    cast_and_apply(inner_cast_ok, first, third, fifth, target)
}

/// A float pair inserted by the pair body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FloatPair {
    pub first: f32,
    pub second: f32,
}

/// 0x004a2050: default-initializes a local pair (seam event; that callee
/// is already ported elsewhere), copies the source pair's fields into
/// it, and inserts it under the key through the insert seam.
pub fn insert_pair_copy(
    key: i32,
    source: &FloatPair,
    extra: i32,
    events: &mut Vec<&'static str>,
    inserted: &mut Vec<(i32, FloatPair, i32)>,
) {
    events.push("pair_default_init");
    let pair = FloatPair {
        first: source.first,
        second: source.second,
    };
    inserted.push((key, pair, extra));
}

/// 0x004a3330: clears the active flag, stores the input as the context,
/// resolves the key through the lookup seam into a local slot, applies
/// the resolved value when present, and always finishes.
pub fn lookup_apply_finish(
    input: u64,
    key: u32,
    lookup: &dyn Fn(u32, &mut Option<u64>),
    apply: &dyn Fn(u64) -> bool,
    events: &mut Vec<&'static str>,
) -> (bool, u8, u64) {
    let mut result = false;
    let active: u8 = 0;
    let context = input;
    let mut slot: Option<u64> = None;
    lookup(key, &mut slot);
    if let Some(v) = slot {
        result = apply(v);
    }
    events.push("finish");
    (result, active, context)
}

/// A form reference for the relation-evaluation body.
#[derive(Clone, Copy, PartialEq)]
pub struct FormRef {
    pub id: u64,
    pub form_type: u8,
}

/// 0x004a9f60: evaluates whether the reference passes against the current
/// target. The base form is the reference's resolved base; actor-base
/// types (0x2a/0x2b) resolve through the cast seam (`actor_present`).
/// The relation seam returns the relation value compared with the limit.
pub fn evaluate_relation(
    target: Option<FormRef>,
    reference: Option<FormRef>,
    base: FormRef,
    actor_present: bool,
    state_value: Option<f32>,
    limit: i32,
    force: bool,
    reference_is_player: bool,
    relation: &dyn Fn(u64, bool) -> i32,
) -> bool {
    let mut result = false;
    if let (Some(t), Some(_r)) = (target, reference) {
        result = true;
        if t != base {
            let ammo = if t.form_type == 8 { Some(t) } else { None };
            if ammo.is_none() || !force {
                match state_value {
                    None => result = false,
                    Some(v) => {
                        if v == 0.0 {
                            result = false;
                        }
                    }
                }
            }
            if let (Some(a), true) = (ammo, actor_present) {
                if relation(a.id, reference_is_player) < limit {
                    return false;
                }
            }
        }
    }
    result
}

/// 0x004b2660: when the other object exists and passes its check, the
/// body returns at once; otherwise the pair seam runs, and on its
/// failure the fallback seam runs.
pub fn validate_or_fallback(
    other_present: bool,
    other_check: &dyn Fn() -> bool,
    pair_seam: &dyn Fn() -> bool,
    events: &mut Vec<&'static str>,
) {
    if other_present && other_check() {
        return;
    }
    if !pair_seam() {
        events.push("fallback");
    }
}

/// 0x004b6690: when the object resolves through the cast seam, it is
/// registered through the register seam.
pub fn cast_and_register(cast_ok: bool, events: &mut Vec<&'static str>) {
    if cast_ok {
        events.push("register_object");
    }
}

/// 0x004a0e30: construction: the base part initializes first (event),
/// the vtable seam is installed, then the member initializes (event).
pub fn construct_globe(events: &mut Vec<&'static str>) -> (&'static str, bool) {
    events.push("base_init");
    let vtable = "globe_vtable";
    events.push("member_init");
    (vtable, true)
}
