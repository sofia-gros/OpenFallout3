//! Sound, dispatch and refresh bodies.

pub struct SoundState { pub amount: f32, pub time: f32, pub mode: i32, pub a: f32, pub b: f32, pub pos: [f32; 3], pub tail: f32 }

/// Sound play: only when amount > 0. A stale time (< -10000 sentinel)
/// is refreshed from the global clock seam (the caller passes the
/// refreshed value in via `now`, modelled by the prepare event). With
/// a source: prepare it, then play with its context; without: play at
/// the stored position.
pub fn play_sound<FE: FnMut(&str), FP: FnMut(&str)>(snd: &SoundState, source_ctx: Option<&str>,
    _now: f32, mut prepare: FP, mut ev: FE) {
    if snd.amount > 0.0 {
        if snd.time < -10000.0 { let _ = &prepare; }
        if let Some(ctx) = source_ctx {
            prepare("prepare");
            ev(&format!("play:{}:{}:{}:{}:{}", snd.amount, snd.mode, snd.a, snd.b, ctx));
        } else {
            ev(&format!("play_at:{}:{}:{}:{}:{}:{}", snd.amount, snd.mode, snd.pos[2], snd.tail, snd.a, snd.b));
        }
    }
}

pub struct NameSound { pub amount: f32, pub time: f32, pub a: f32, pub b: f32, pub c: f32, pub d: f32 }

/// Named sound play: same gating as play_sound; with an object,
/// prepare it and play by name; without, play at position.
pub fn play_named<FE: FnMut(&str)>(snd: &NameSound, name: Option<&str>, _now: f32, mut ev: FE) {
    if !(snd.amount > 0.0) { return; }
    if snd.time < -10000.0 { let _ = snd.time; }
    if let Some(n) = name {
        ev("prepare");
        ev(&format!("play:{n}"));
    } else {
        ev("play_at");
    }
}

pub struct InputRec { pub size: u16 }

/// Input dispatch: resolve the manager from the global index seam,
/// then send (input, input.size, kind 0x15).
pub fn dispatch_input<FM: FnMut(u32) -> i32, FS: FnMut(&InputRec, u16, i32)>(
    input: &InputRec, global_index: u32, mut manager: FM, mut send: FS) {
    let _mgr = manager(global_index);
    send(input, input.size, 0x15);
}

/// Cast chain: inner fetch with mode 0, then the cast seam on its
/// result (base/target type tokens stay named seams).
pub fn cast_chain<FI: FnMut(i32, &str) -> &'static str, FC: FnMut(&str) -> &'static str>(
    source: &str, mut inner: FI, mut cast: FC) -> &'static str {
    let mid = inner(0, source);
    cast(mid)
}

/// Item check: no item -> false; otherwise the manager seam decides
/// with mode 0.
pub fn item_check<FF: FnMut(i32, i32) -> bool>(item: Option<i32>, mut check: FF) -> bool {
    match item {
        None => false,
        Some(v) => check(v, 0),
    }
}

/// Target query: result starts false; with a target, its query fills
/// the output; without, the output is zeroed.
pub fn target_query<FQ: FnMut(i32, &mut f32) -> bool>(target: Option<i32>, kind: i32,
    output: &mut f32, mut query: FQ) -> bool {
    let mut result = false;
    match target {
        Some(_t) => { result = query(kind, output); }
        None => { *output = 0.0; }
    }
    result
}

/// Conditional add: with data and an item whose query result exists,
/// collect (item, query value); then, only when the item's metric is
/// strictly above 3000, insert it.
pub fn add_if_qualifies<FE: FnMut(&str)>(has_data: bool, item: Option<i32>,
    query_value: Option<f32>, metric: f32, mut ev: FE) {
    if has_data {
        if let Some(_item) = item {
            if let Some(q) = query_value {
                ev(&format!("collect:{}", q));
                if metric > 3000.0 {
                    ev("insert");
                }
            }
        }
    }
}

#[derive(Default)]
pub struct ResetState { pub values: [f32; 8], pub table_tag: i32, pub flag: u8 }

/// Reset: init step, then zero the eight value slots in field order,
/// install the table tag, zero the last slot and the flag byte.
pub fn reset_state<FE: FnMut(&str)>(state: &mut ResetState, tag: i32, mut ev: FE) {
    ev("init");
    state.values = [0.0; 8];
    state.table_tag = tag;
    state.flag = 0;
}

/// Slot pair dispatch: only when the count field is non-zero, call
/// slot08 then slot04, in that order.
pub fn slot_pair<FE: FnMut(&str)>(count: i32, mut ev: FE) {
    if count != 0 {
        ev("slot08");
        ev("slot04");
    }
}

pub struct ActorRec { pub present: bool, pub special: bool, pub kind: u8, pub check: i32, pub info_ok: bool }

/// Locked refresh walk: lock; for each present actor in list order —
/// special actors refresh; kind-0x1c actors refresh when their check
/// returns 1 and the info predicate fails, otherwise run the alternate
/// step; unlock at the end.
pub fn refresh_list<FE: FnMut(&str)>(actors: &[ActorRec], mut ev: FE) {
    ev("lock");
    for a in actors {
        if a.present {
            if a.special { ev("refresh"); }
            if a.kind == 0x1c {
                if a.check == 1 {
                    if !a.info_ok { ev("refresh"); }
                } else {
                    ev("alt");
                }
            }
        }
    }
    ev("unlock");
}

/// Forward (first, second, mode 1) to the target seam, only when a
/// target is present.
pub fn forward_mode<FE: FnMut(&str)>(target: Option<i32>, first: i32, second: i32, mut ev: FE) {
    if target.is_some() {
        ev(&format!("call:{first}:{second}:1"));
    }
}

/// Forward a value to the child at the fixed offset, only when the
/// child is present.
pub fn child_forward<FE: FnMut(&str)>(child: Option<i32>, value: i32, mut ev: FE) {
    if child.is_some() {
        ev(&format!("call:{value}"));
    }
}
