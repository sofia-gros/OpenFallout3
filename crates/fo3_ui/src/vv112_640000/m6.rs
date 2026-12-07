//! VV-112 batch F: one-line and short bodies read from the canon files
//! (several are single-line definitions inside their canon blocks).

use crate::vv112_640000::common::{note, set_trait, Log};

// 00653770: clear the global selection, then zero trait 0xfa3 on the
// primary (update true), secondary (update false) and linked tiles,
// then the sibling refresh seam.
pub fn reset_menu_tiles(log: &mut Log) {
    note(log, "global_selection=0".to_string());
    set_trait(log, "primary", 0xfa3, 0.0, true);
    set_trait(log, "secondary", 0xfa3, 0.0, false);
    set_trait(log, "link.node.tile", 0xfa3, 0.0, true);
    note(log, "call_00653620()".to_string());
}

// 00654d10: map lookup with (key, 0, &key, 0).
pub fn owner_map_touch(key: u32, log: &mut Log) {
    note(log, format!("map.lookup({key},0,&key,0)"));
}

// 006569b0: shuffle the state by value, then the layout seam.
pub fn owner_shuffle_and_layout(value: u32, log: &mut Log) {
    note(log, format!("state.shuffle({value})"));
    note(log, "call_006565c0()".to_string());
}

// 0065a020: dialog get-or-close: existing dialog -> close seam; else
// create only when requested; afterwards an existing dialog gets the
// (0,0) update.
pub fn dialog_ensure(create: bool, present_before: bool, present_after: bool, log: &mut Log) {
    if present_before {
        note(log, "call_00657ab0()".to_string());
    } else {
        if !create {
            return;
        }
        note(log, "call_00659eb0(0,0)".to_string());
    }
    if present_after {
        note(log, "dialog.update(0,0)".to_string());
    }
}

// 0065d5d0: when the source global exists, forward (source.unk70 - 28,
// value) to the UI handler seam.
pub fn forward_adjusted_value(source: Option<i32>, value: i32, log: &mut Log) {
    if let Some(unk70) = source {
        note(log, format!("handler.dispatch({}, {value})", unk70 - 28));
    }
}

// 0065d280: on event 4, snapshot tile traits 0xfa1 / 0xfa2 into the two
// fields.
pub fn menu_snapshot_position(event: u32, traits: (f32, f32), fields: &mut (f32, f32)) {
    if event == 4 {
        fields.0 = traits.0;
        fields.1 = traits.1;
    }
}

// 0065d2c0: when the global and its payload exist: allocate and
// construct the event, attach the payload, dispatch it, clear payload.
pub fn dispatch_payload_event(global: bool, payload: bool, alloc_ok: bool, log: &mut Log) {
    if global && payload {
        note(log, "event=heap_alloc(event);event=event.construct()".to_string());
        let _ = alloc_ok; // canon dereferences the result unconditionally after the ternary
        note(log, "event.payload=global.payload;player.dispatch(event);global.payload=0".to_string());
    }
}

// 00655870: allocation size is count * 20 through the heap seam.
pub fn alloc_entries(count: usize, log: &mut Log) -> usize {
    note(log, format!("heap_alloc({})", count * 20));
    count * 20
}

// 006542a0: item activation. When count != 0: drop the entry when its
// count check fails (< count), run the two player seams, then append
// the selected item to the menu list and refresh.
pub fn activate_item(count: i32, entry: Option<i32>, menu_present: bool, log: &mut Log) {
    if count != 0 {
        let entry_kept = matches!(entry, Some(c) if c >= count);
        note(log, format!("player.prepare(item,point,1,1);player.act(item,{},count,point,0)", if entry_kept { "entry" } else { "0" }));
        if menu_present {
            note(log, "menu.list.append(&selected)".to_string());
            note(log, "call_00653d40()".to_string());
        }
    }
}

// 00657f40: worker stop, first half: guards, then state.active = 0 and
// the two lock seams.
pub fn worker_request_stop(present: bool, state: Option<bool>, log: &mut Log) {
    if !present {
        return;
    }
    if let Some(ready) = state {
        if ready {
            note(log, "state.active=0;event_set(lock.handle,1,0);lock_release(lock)".to_string());
        }
    }
}

// 00657f80: worker stop, second half: stopping = 1 unconditionally on
// the global state; when signalled, waiting = 0 and counter signal.
pub fn worker_mark_stopping(signalled: bool, log: &mut Log) {
    note(log, "state.stopping=1".to_string());
    if signalled {
        note(log, "state.waiting=0;counter.signal()".to_string());
    }
}

// 00648310: set the target resource from a text object. Guards first,
// the clear seam, then the build/resolve/set sequence, flags |= 1 and
// the zeroed update notify.
pub fn set_target_resource(menu_present: bool, target_present: bool, text: Option<bool>, log: &mut Log) {
    if !menu_present || !target_present {
        return;
    }
    note(log, "call_006482c0()".to_string());
    if let Some(nonempty) = text {
        if nonempty {
            note(log, "raw=text.build();resource=service.resolve(raw);table.set(target,resource);target.flags|=1;target.notify(update0)".to_string());
        }
    }
}

// 00648830: enqueue an XP-style entry when rank < seam limit and the
// UI is not busy.
pub fn enqueue_ranked_entry(argument: i32, rank: i32, limit: i32, busy: bool, value24: i32, log: &mut Log) {
    if rank < limit && !busy {
        note(log, format!("item=heap_alloc(12);item.argument={argument};item.rank={rank};item.value={value24};list.append(&item)"));
    }
}

// 0065d4a0: comparator. Canon reads the FIRST entry's tile trait in
// both halves of both conditions (the second entry is never read
// there), so both conditions are always false and the result is the
// name comparison. The trait reads are kept in canon order/count.
pub fn compare_entries(first_trait: f32, first_name: &str, second_name: &str, log: &mut Log) -> i32 {
    let read = |log: &mut Log| {
        note(log, "first.tile.trait(global_b94)".to_string());
        first_trait
    };
    if read(log) == 255.0 && read(log) != 255.0 {
        return -1;
    }
    if read(log) != 255.0 && read(log) == 255.0 {
        return 1;
    }
    match first_name.cmp(second_name) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Equal => 0,
    }
}

// 0065d260: return field * seam_const / seam_divisor (float arithmetic
// in canon order).
pub fn scaled_field(field: f32, seam_const: f32, seam_divisor: f32) -> f32 {
    field * seam_const / seam_divisor
}

// 00657ec0: name-uniqueness check. result starts as the type check;
// while result: stop at a null node/item; result = (form name != node
// name) with the empty-string global substituted for null names.
pub fn form_name_unique(is_type: bool, form_name: Option<&str>, node_names: &[Option<Option<&str>>], log: &mut Log) -> bool {
    let mut result = is_type;
    let mut iter = node_names.iter();
    while result {
        match iter.next() {
            None => break,          // node null
            Some(None) => break,     // node->item null
            Some(Some(left)) => {
                let l = left.unwrap_or("");
                let r = form_name.unwrap_or("");
                result = r != l;
                let _ = log;
            }
        }
    }
    result
}

// 00658200: recursive alpha propagation. Clamp: !(alpha<1) -> 1, else
// !(alpha>0) -> 0. Type 0x388 tiles take the seam exit. The inverted
// tile flips alpha. scaled = (float)(alpha * 255.0) into trait 0xfa9,
// the global flag is set, then children recurse with the same alpha.
pub struct AlphaTile {
    pub ty: i32,
    pub value: i32,
    pub children: Vec<AlphaTile>,
}
pub fn propagate_alpha_tree(tile: &AlphaTile, inverted: &AlphaTile, mut alpha: f32, log: &mut Log) {
    if !(alpha < 1.0) {
        alpha = 1.0;
    } else if !(alpha > 0.0) {
        alpha = 0.0;
    }
    if tile.ty == 0x388 {
        note(log, format!("apply_by_value({},{alpha})", tile.value));
        return;
    }
    if std::ptr::eq(tile, inverted) {
        alpha = 1.0 - alpha;
    }
    let scaled = (alpha as f64 * 255.0) as f32;
    set_trait(log, "tile", 0xfa9, scaled, true);
    note(log, "global_flag=true".to_string());
    for child in &tile.children {
        propagate_alpha_tree(child, inverted, alpha, log);
    }
}

// 0065f200: clear the current dialog icon: early return when the seam
// predicate (0x3ff) holds and mode == 0x1d; otherwise, when the global
// exists and the first list object resolves to a result with a
// resource: release it, set the tile text trait 0xfcc to the empty
// global, and set the global bool.
pub fn clear_dialog_icon(predicate: bool, mode: i32, present: bool, has_result_resource: bool, log: &mut Log) {
    if predicate && mode == 0x1d {
        return;
    }
    if present && has_result_resource {
        note(log, "result.release(0);tile.set_text(0xfcc,empty_global,true);global_bool=true".to_string());
    }
}

// 0064dd30: zero trait 0xfa3 on every control tile; when mode != 5,
// drain the allocation list (free data, pop) and clear it.
pub fn reset_controls_and_allocs(tiles: usize, mode: i32, alloc_count: usize, log: &mut Log) {
    for _ in 0..tiles {
        set_trait(log, "control_tile", 0xfa3, 0.0, true);
    }
    if mode != 5 {
        for _ in 0..alloc_count {
            note(log, "heap_free(list.data);list.pop()".to_string());
        }
        note(log, "list.clear()".to_string());
    }
}

// 00641d00: hacking menu constructor (field order from the canon body):
// unk1b4=0, unk1b8=30, words zeroed, the nine int fields zeroed in
// canon order, unk1bc=(unsigned)-1, unk1c8/unk1c0=0, five bools zeroed,
// five sounds resolved by (name, length), then 0xb8 bytes at unk28
// zeroed.
pub fn construct_hacking_menu(log: &mut Log) -> ([i32; 9], u32) {
    note(log, "unk1b4=0;unk1b8=30;memset(words,0)".to_string());
    note(log, "unk19c=0;unk1a4=0;unk1a0=0;unk1ac=0;unk1a8=0;unk1cc=0;unk1b0=0;unk1c4=0".to_string());
    note(log, "unk1bc=-1;unk1c8=0;unk1c0=0;unk1da=0;unk1d9=0;unk1d8=0;unk1d0=0;unk1d4=0".to_string());
    for (name, len) in [
        ("UIHackingFanHumLP", 49),
        ("UIHackingPassGood", 33),
        ("UIHackingPassBad", 33),
        ("UIHackingCharScroll", 33),
        ("UIHackingCharEnter", 33),
    ] {
        note(log, format!("sound=audio.get({name},{len})"));
    }
    note(log, "memset(unk28,0,0xb8)".to_string());
    ([0; 9], u32::MAX)
}

// 00646cc0: compass fade (full body read from the canon source).
// Globals are seam inputs: three squared ints for the scale points,
// six int curve points, the float span global and the frame delta.
#[derive(Clone, Copy)]
pub struct FadeGlobals {
    pub sq_src: [i32; 3],   // three seam int globals (squared inside)
    pub curve: [i32; 6],    // six seam int curve globals
    pub span: f32,          // seam float span global
    pub delta: f32,         // frame delta
    pub now: u32,           // seam frame tick global
}
fn lerp(a: f32, b: f32, x0: f32, x1: f32, x: f32) -> f32 {
    a + (b - a) * ((x - x0) / (x1 - x0))
}
pub fn compass_fade(tile_alpha_trait: f32, current4009: f32, trait4110: f32, value_in: f32, limit: f32, g: FadeGlobals, log: &mut Log) -> f32 {
    let actual = g.sq_src[0] * g.sq_src[0];
    let lower = g.sq_src[1] * g.sq_src[1];
    let low = g.sq_src[2] * g.sq_src[2];
    let mut value = value_in;
    if value > actual as f32 {
        value = actual as f32;
    } else if value < lower as f32 {
        value = lower as f32;
    }
    let rate = value < low as f32;
    let alpha = tile_alpha_trait;
    let state = if rate {
        lerp(g.curve[2] as f32, g.curve[1] as f32, low as f32, lower as f32, value)
    } else {
        lerp(g.curve[0] as f32, g.curve[2] as f32, actual as f32, low as f32, value)
    };
    let mut middle = 0.0f32;
    if alpha == 0.0 {
        middle = if g.span != 0.0 { current4009 + state * limit / g.span * g.delta } else { 0.0 };
    } else if alpha == 1.0 {
        middle = if g.span != 0.0 { current4009 - state * limit / g.span * g.delta } else { 0.0 };
    } else if alpha == 3.0 {
        middle = g.span;
    }
    set_trait(log, "tile", 4009, middle, true);
    let high = middle; // canon re-reads trait 4009; the value just written
    if high > limit {
        set_trait(log, "tile", 4009, limit, true);
        note(log, "tile.set_trait(alpha_down,3,1)".to_string());
    } else if high < 0.0 {
        let delay = if rate {
            lerp(g.curve[5] as f32, g.curve[4] as f32, low as f32, lower as f32, value)
        } else {
            lerp(g.curve[3] as f32, g.curve[5] as f32, actual as f32, low as f32, value)
        };
        set_trait(log, "tile", 4009, 0.0, true);
        note(log, "tile.set_trait(alpha_down,0,1)".to_string());
        // Canon: the 4110 value is the frame tick global + delay with
        // unsigned+float -> float arithmetic.
        set_trait(log, "tile", 4110, g.now as f32 + delay, true);
    } else if trait4110 < g.now as f32 && alpha == 3.0 {
        note(log, "tile.set_trait(alpha_down,1,1)".to_string());
    }
    high
}

// 0065a070: constructor: vtable pointer (seam), two trait-id globals
// resolved from string addresses, u74 from the stats seam (0x24), then
// the field zero/one initialisations in canon order.
pub fn construct_dialog_menu(log: &mut Log) {
    note(log, "table=&global_e0658c".to_string());
    note(log, "global_adc=resolve_trait(str_e035d8,-1)".to_string());
    note(log, "global_ae0=resolve_trait(str_e03608,-1)".to_string());
    note(log, "u74=player.stats.get(0x24)".to_string());
    note(log, "u88=0;u28=0;u90=1;u94=false;u98=0;u9c=0;ua4=0;ua8=0;uac=0;u95=false;u7c=0".to_string());
}

// 00655f40: constructor: methods = the seam table pointer; fields
// zeroed in canon order (z, y, unk14, x, unk10, unk0c, unk18, state1c),
// mode = 1; then, when the global current exists, push a new node
// holding it onto the global list head; the global current becomes
// this.
pub fn construct_list_node(global_current: bool, log: &mut Log) {
    note(log, "methods=&table_e06098;z=0;y=0;unk14=0;x=0;unk10=0;unk0c=0;unk18=0;state1c=0;mode=1".to_string());
    if global_current {
        note(log, "node=new Node(global_current);node.next=global_list;global_list=node".to_string());
    }
    note(log, "global_current=this".to_string());
}

// 0065e350: note display by note type. Type 1: resolve the text and
// scrollbar child tiles, read the scrollbar delta trait, set the type
// trait to 1, write the source text, measure its height; the overflow
// (height minus the parent tile trait 0xfb0, floored at 0 when below
// the seam double threshold) divided by the delta and rounded up gives
// the scrollbar count trait (value + 1.0), then the position trait 0.0
// (update false) and the code trait 1.0. Type 2: write the texture
// text into the child tile text trait 0xfcc and set the type trait to
// 2. Types 0 and 3: set the type trait to 3, and only when the seam
// field is 0, write the formatted time text and zero the seam trait.
// Every path ends with the note tile trait 0xfa3 = 1 (as int).
#[allow(clippy::too_many_arguments)]
pub fn note_menu_show(
    note_type: i32,
    scroll_delta: f32,
    text_height: f32,
    parent_fb0: f32,
    overflow_threshold: f64,
    field_b8: u32,
    source_text: &str,
    texture_text: &str,
    time_text: &str,
    log: &mut Log,
) {
    match note_type {
        1 => {
            note(log, "text_tile=note_tile.child(str_e068a8)".to_string());
            note(log, "scrollbar=note_tile.child(str_e06894)".to_string());
            note(log, "scroll_delta=scrollbar.trait(resolve(str_e06884))".to_string());
            note(log, "note_tile.set_trait(resolve(str_e05f58),1,1)".to_string());
            note(log, format!("text_tile.set_text(0xfc4,{source_text},1)"));
            note(log, "measure_text(source_text,1,400.0,0)".to_string());
            let mut overflow = text_height - parent_fb0;
            if (overflow as f64) < overflow_threshold {
                overflow = 0.0;
            }
            let pages = (overflow / scroll_delta).ceil();
            note(log, format!("scrollbar.set_trait(resolve(str_e03f88),{},1)", (pages as f64 + 1.0) as f32));
            note(log, "scrollbar.set_trait(resolve(str_e04748),0,0)".to_string());
            note(log, "scrollbar.set_code_trait(resolve(str_e0473c),1)".to_string());
        }
        2 => {
            note(log, format!("note_tile.child(str_e06874).set_text(0xfcc,{texture_text},1)"));
            note(log, "note_tile.set_trait(resolve(str_e05f58),2,1)".to_string());
        }
        0 | 3 => {
            note(log, "note_tile.set_trait(resolve(str_e05f58),3,1)".to_string());
            if field_b8 == 0 {
                note(log, format!("note_tile.set_text(resolve(str_e06858),{time_text},1)"));
                note(log, "note_tile.set_trait(resolve(str_e06840),0,1)".to_string());
            }
        }
        _ => {}
    }
    set_trait(log, "note_tile", 0xfa3, 1.0, true);
}
