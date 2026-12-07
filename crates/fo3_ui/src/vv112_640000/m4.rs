//! VV-112 batch D: medium bodies, fourth group.

use crate::vv112_640000::common::{note, set_trait, Log};

// 006441a0: hover-name update. Guards: menu null returns; an item with
// x108 whose id equals the stored id returns; x108 stores the id. same =
// tile x64 trait 0xfa9 == 0.0 OR name equals x64 text trait 0xfc4. When
// the name is non-empty and x68 trait 0xfa9 == 0.0 and x68 has trait
// 0xfa9: set the "_Hold" trait 0.0 and the name text on x64; when not
// same, fade x64 trait 0xfa9 from 0.0 to setting*255.0 over 2.0 and run
// the timed seam.
pub fn hover_name_update(
    menu_present: bool,
    item: (bool, i32, &str), // (x108, id, name)
    stored_id: &mut i32,
    x64_alpha: f32,
    x64_text: &str,
    x68_alpha: f32,
    x68_has_alpha: bool,
    setting: f32,
    now: u32,
    log: &mut Log,
) {
    if !menu_present {
        return;
    }
    let (x108, id, name) = item;
    if x108 && id == *stored_id {
        return;
    }
    if x108 {
        *stored_id = id;
    }
    let same = x64_alpha == 0.0 || name == x64_text;
    if !name.is_empty() && x68_alpha == 0.0 && x68_has_alpha {
        note(log, "x64.set_trait(resolve(_Hold),0,1)".to_string());
        note(log, format!("x64.set_text(0xfc4,{name},1)"));
        if !same {
            note(log, format!("x64.fade(0xfa9,0,{},2.0,0)", setting * 255.0));
            note(log, format!("x64.timed(0x1004,{now})"));
        }
    }
}

// 00644570: fetch tile 0x3ec; when it and its menu exist: zero the menu
// fields in canon order, clear tileF0 and the six global tiles, set the
// global byte and menu flag.
pub fn reset_menu_by_tile(tile_found: bool, menu_found: bool, log: &mut Log) {
    note(log, "tile=find_tile(0x3ec)".to_string());
    if tile_found && menu_found {
        note(log, "menu.unk1ec=0;menu.unk214=0;menu.unk1d5=false".to_string());
        set_trait(log, "menu.tileF0", 0xfa3, 0.0, true);
        note(log, "menu.unk1d4=false".to_string());
        for t in ["tileD8", "tileDC", "tileE0", "tileE4", "tileE8", "tileEC"] {
            set_trait(log, t, 0xfa3, 0.0, true);
        }
        note(log, "global_ac94=1;menu.unk218=true".to_string());
    }
}

// 00652d30: gated by the seam predicate (0x3ea): key 0xa -> HandleKey
// (0xa, 0); key 0x10 -> tile reset seam, and the sound trait when the
// button is active. Both set handled.
pub fn menu_key_handler(gate: bool, key: i32, button_active: bool, log: &mut Log) -> bool {
    let mut handled = false;
    if gate {
        match key {
            0xa => {
                note(log, "handle_key(0xa,0)".to_string());
                handled = true;
            }
            0x10 => {
                note(log, "tile.reset(0)".to_string());
                if button_active {
                    set_trait(log, "sound", 0xfa3, 1.0, true);
                }
                handled = true;
            }
            _ => {}
        }
    }
    handled
}

// 00655aa0: same count shape as the scroll-progress family, driven by
// tile0c trait 0xfb0 against `height`, with the extent seam.
pub fn host_scroll_count(
    tile0c: Option<f32>,
    tile14_present: bool,
    height: f32,
    extent: f32,
    rounded: f32,
    log: &mut Log,
) {
    if let Some(v) = tile0c {
        let mut count: i32 = 1;
        if height > 0.0 && v > 0.0 && v < height {
            let n = rounded as i32 + 1;
            count = if n > 2 { n } else { 2 };
            if count > 1 {
                note(log, format!("tile0c.set(resolve(nameAA),{},1)", (height - v) / (count - 1) as f32));
            }
        }
        let _ = extent;
        if tile14_present {
            note(log, format!("tile14.set(resolve(nameBB),{count},1)"));
        }
    }
}

// 00658db0: fade-in timer. s_duration is a static seam input (tile04
// trait 0xfc1 * 1000.0). First call sets endTime (two branches); then
// alpha = 1 - (end-now)/duration while now < end, else final 1.0 and
// clear flag 0x10. Tick values are seam inputs in call order.
pub fn menu_fade_timer(
    duration: f32,
    end_time: &mut u32,
    ticks: (u32, u32, u32), // (tick for branch, tick for compare, tick recomputed)
    busy: bool,
    global_flag: bool,
    flags: &mut u32,
    log: &mut Log,
) {
    if *end_time == 0 {
        if !busy && !global_flag {
            *end_time = ticks.0;
        } else {
            note(log, format!("tile58.notify({busy})"));
            // Canon: (unsigned)(GetTickCount() + s_duration) — the
            // unsigned+float addition runs in float, then casts.
            *end_time = (ticks.0 as f32 + duration) as u32;
        }
    }
    if ticks.1 < *end_time {
        let alpha = 1.0 - (*end_time - ticks.2) as f32 / duration;
        note(log, format!("apply_alpha(tile04,{alpha})"));
    } else {
        note(log, "apply_alpha(tile04,1)".to_string());
        *flags &= !0x10;
    }
}

// 00644b30: when the menu exists: sum = a+b; sum > 0 -> maybe start the
// sound (only when not playing and b > 0), then forward to the timer
// function; sum <= 0 and sound playing -> stop with 500.
pub fn meter_sound_update(menu_present: bool, a: f32, b: f32, playing: bool, log: &mut Log) {
    if !menu_present {
        return;
    }
    let sum = a + b;
    if sum > 0.0 {
        if !playing && b > 0.0 {
            note(log, "sound=create(str_e054f0,0x11)".to_string());
            note(log, "sound.refresh(0)".to_string());
        }
        note(log, format!("timer_update({a},{b})"));
    } else if playing {
        note(log, "sound.stop(500)".to_string());
    }
}

// 00644a30 (full text in classification): total = value+change;
// value > 0 -> end = (float)now + 2000.0 written to 0x100a, total to
// 0x1009, 1.0 to 0x100b; else change > 0 and trait 0x100a <= now ->
// total to 0x1009 only.
pub fn meter_timer_traits(value: f32, change: f32, now: u32, trait100a: f32, log: &mut Log) {
    let total = value + change;
    if value > 0.0 {
        let end = now as f32 + 2000.0;
        set_trait(log, "tile", 0x100a, end, true);
        set_trait(log, "tile", 0x1009, total, true);
        set_trait(log, "tile", 0x100b, 1.0, true);
    } else if change > 0.0 && trait100a <= now as f32 {
        set_trait(log, "tile", 0x1009, total, true);
    }
}

// 00645c90: ratio = current > 0 ? base/current : 0 (float ops). The
// static last-ratio starts at the first call's ratio (canon static
// initialiser); on change, unk210 = unk204. Then the meter seam with
// justify 2 and the flag from bit 23 / the unk8b check; finally the
// actor name into the menu tile text.
pub fn actor_value_meter(
    current: f32,
    base: f32,
    last_ratio: &mut f32,
    unk204: i32,
    unk210: &mut i32,
    flag_bit23: bool,
    is_unk8b: bool,
    name: &str,
    log: &mut Log,
) {
    let ratio = if current > 0.0 { base / current } else { 0.0 };
    if *last_ratio != ratio {
        *last_ratio = ratio;
        *unk210 = unk204;
    }
    if flag_bit23 {
        note(log, "meter(tile080,0,2,false)".to_string());
    } else if !is_unk8b {
        note(log, format!("meter(tile080,{ratio},2,true)"));
    } else {
        note(log, format!("meter(tile080,{ratio},2,false)"));
    }
    note(log, format!("menu_tile.set_text(0xfc4,{name},true)"));
}

// 00649e40: enqueue a subtitle record. duration = sound length / 1000.0
// (double division, float result); zero duration falls back to
// strlen(text) * seam global rate. category: persistent -> i32::MAX,
// actor == player -> 0, else (actor != null) + 1.
pub fn enqueue_subtitle(
    text: Option<&str>,
    queue_present: bool,
    sound_ms: f64,
    rate: f32,
    persistent: bool,
    actor: usize,
    player: usize,
    values: i64,
    stamp: u32,
    log: &mut Log,
) -> bool {
    let text = match text {
        Some(t) if queue_present => t,
        _ => return false,
    };
    note(log, "record=heap_alloc(record)".to_string());
    note(log, format!("strcpy_s(record.text,260,{text})"));
    // Canon order: record.values is stored right after the text copy;
    // record.stamp is stored after the category, just before append.
    note(log, format!("record.values={values}"));
    let mut duration = (sound_ms / 1000.0) as f32;
    if duration == 0.0 {
        duration = text.len() as f32 * rate;
    }
    let category = if persistent {
        i32::MAX
    } else if actor == player {
        0
    } else {
        (actor != 0) as i32 + 1
    };
    note(log, format!("record.duration={duration};record.category={category}"));
    note(log, format!("record.stamp={stamp}"));
    note(log, "queue.append(record)".to_string());
    true
}

// 0065e050: scan the global list; stop at a null data node; for objects
// whose name is non-empty and does not START with "test" (canon checks
// strstr(name,"test") != name, so names merely containing "test" later
// pass), and whose check seam reports the canon check returned false:
// convert the point, build the box, and keep the object when the box
// test passes (later matches overwrite). Fall back to the head data
// when nothing matched. The `passes` field below therefore means
// "the canon check returned false".
pub fn find_object_at(
    nodes: &[Option<(String, bool, bool)>], // (name, check-is-false, box test passes); None = null data (break)
    head_data: usize,
    log: &mut Log,
) -> usize {
    let mut found = 0usize;
    for (i, node) in nodes.iter().enumerate() {
        let (name, passes, box_ok) = match node {
            None => break,
            Some(x) => x,
        };
        if !name.is_empty() && !name.starts_with("test") && *passes {
            note(log, "obj.convert(&pt,1);box.build(pt,obj)".to_string());
            if *box_ok {
                found = i + 1; // arena-style handle
            }
        }
    }
    if found != 0 {
        found
    } else {
        head_data
    }
}

// 006537d0: constructor resolving five trait ids (seam, canon order),
// six id fields to -1, six value fields and state60 to 0.
pub fn construct_menu_traits(log: &mut Log) -> ([i64; 5], [i32; 6], [i32; 6], i32) {
    for a in [0x00e035d8u32, 0x00e05f58, 0x00e05f4c, 0x00e05f3c, 0x00e05f2c] {
        note(log, format!("global=resolve_trait(str_{a:x})"));
    }
    ([0; 5], [-1; 6], [0; 6], 0)
}

// 00655950: selection action switch. Guards first. action 0: select
// when not selected; 1: deselect when selected; 2: toggle via the seam.
pub fn selection_action(gate: bool, tile_present: bool, tile_valid: bool, selected: bool, action: i32, log: &mut Log) -> bool {
    if !gate || !tile_present || !tile_valid {
        return false;
    }
    match action {
        0 => {
            if selected {
                return false;
            }
            note(log, "tile.set_trait(_selected,1,1)".to_string());
            true
        }
        1 => {
            if !selected {
                return false;
            }
            note(log, "tile.set_trait(_selected,0,1)".to_string());
            true
        }
        2 => {
            note(log, format!("tile.toggle(_selected,{})", !selected));
            true
        }
        _ => false,
    }
}

// 00645870: heading angle between two points. vector = a-b (float);
// length via the seam (vector length); result = (float)(length as
// double - seam offset); the two seam thresholds select add/subtract of
// the seam constant; then two float multiplications in order (seam
// constant, then the global double cast to float at each step as canon
// writes through float result).
pub fn heading_angle(
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    length: f32,
    offset: f64,
    threshold_lo: f64,
    threshold_hi: f64,
    adjust: f64,
    mult1: f64,
    mult2: f64,
) -> f32 {
    let _vec = (a.0 - b.0, a.1 - b.1, a.2 - b.2);
    let distance = length as f64;
    let mut result = (distance - offset) as f32;
    if (result as f64) <= threshold_lo {
        result = (result as f64 + adjust) as f32;
    } else if threshold_hi < result as f64 {
        result = (adjust - result as f64) as f32;
    }
    result = (result as f64 * mult1) as f32;
    result = (result as f64 * mult2) as f32;
    result
}

// 00653620: container menu label refresh, both branches in canon order.
pub fn container_menu_refresh(
    item: Option<(i32, bool, Option<&str>, bool)>, // (type, check(0), global name, enabled seam)
    mode: i32,
    tile04_trait: f32,
    log: &mut Log,
) {
    match item {
        Some((ty, check, global_name, enabled)) => {
            if ty == 0x19 {
                note(log, format!("tile40.set_text(0xfc4,{:?},1)", global_name));
            } else if check {
                note(log, "tile40.set_text(0xfc4,global_f63690,1)".to_string());
            }
            set_trait(log, "tile40", 0xfaf, tile04_trait, true);
            set_trait(log, "tile44", 0xfaf, 1.0, true);
            set_trait(log, "tile4c", 0xfaf, 1.0, true);
            set_trait(log, "tile48", 0xfaf, enabled as i32 as f32, true);
        }
        None => {
            if mode + 15 == 17 {
                note(log, "tile40.set_text(0xfc4,global_f636a8,1)".to_string());
            } else {
                note(log, "tile40.set_text(0xfc4,global_f6369c,1)".to_string());
            }
            set_trait(log, "tile40", 0xfaf, 0.0, true);
            set_trait(log, "tile44", 0xfaf, 0.0, true);
            set_trait(log, "tile4c", 0xfaf, 0.0, true);
            set_trait(log, "tile48", 0xfaf, 0.0, true);
        }
    }
}

// 00658360: constructor: zero the tile array and fields in canon order,
// stats[26] all 26, background colour seam, flags from the global byte,
// alternate sound seam only when the global byte is 0.
pub fn construct_screen_menu(global_byte: bool, log: &mut Log) -> ([i32; 26], u32) {
    note(log, "memset(tiles,0);unkfc=0;unkf8=0;unkf4=0;flags=0;unk128=0;unk100=0".to_string());
    let stats = [26i32; 26];
    note(log, "get_background(&color);unk108=0;unk104=0;current=&screens".to_string());
    let mut flags: u32 = 0;
    if !global_byte {
        flags |= 1;
    }
    flags |= 16;
    if !global_byte {
        note(log, "alternate=audio.get(UILoadScreenMicroFiche01,0x20021)".to_string());
    }
    (stats, flags)
}

// 0065a680: camera orbit. neg = -pos; p = neg + (0, 0, seam double);
// angle = (float)((value / tile trait 0xfb1 * seam1 + seam2) * seam3);
// rotation matrix about Y from sin/cos of angle; camera.pos = (p+pos)
// - m*p; camera.rot = m * rot; notify with the zeroed update record.
pub fn camera_orbit(
    pos: (f32, f32, f32),
    value: f32,
    tile_fb1: f64,
    seam1: f64,
    seam2: f64,
    seam3: f64,
    z_add: f64,
    log: &mut Log,
) -> ((f32, f32, f32), [[f32; 3]; 3]) {
    let neg = (-pos.0, -pos.1, -pos.2);
    let p = (neg.0 + 0.0, neg.1 + 0.0, (neg.2 as f64 + z_add) as f32);
    // Canon: the tile trait getter returns double here, so the whole
    // angle expression runs in double and is rounded to float once.
    let angle = ((value as f64 / tile_fb1 * seam1 + seam2) * seam3) as f32;
    let (s, c) = angle.sin_cos();
    let m = [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]];
    let r = (
        m[0][0] * p.0 + m[0][1] * p.1 + m[0][2] * p.2,
        m[1][0] * p.0 + m[1][1] * p.1 + m[1][2] * p.2,
        m[2][0] * p.0 + m[2][1] * p.1 + m[2][2] * p.2,
    );
    let cam_pos = (p.0 + pos.0 - r.0, p.1 + pos.1 - r.1, p.2 + pos.2 - r.2);
    note(log, "camera.pos=cam_pos;camera.rot=m*rot;camera.notify(update0)".to_string());
    (cam_pos, m)
}

// 0065f300: list item height. Write total into the resolved trait;
// height = tile trait 0xfb0; when 0, find the first child of type
// 0x387; wrap = its 0xfba trait or f32::MAX when <= 0; height = text
// measure y + the resolved-trait value. Write height (update 0), then
// total += height.
pub fn list_item_height(
    total: &mut f32,
    tile_fb0: f32,
    child: Option<(f32, f32, f32)>, // (wrap 0xfba, measured y, extra trait)
    log: &mut Log,
) -> f32 {
    note(log, format!("tile.set_trait(resolve(str_e03f74),{total},1)"));
    let mut height = tile_fb0;
    if height == 0.0 {
        if let Some((wrap, measured_y, extra)) = child {
            let w2 = if wrap > 0.0 { wrap } else { 3.402823466e+38f32 };
            let _ = w2;
            height = measured_y;
            height += extra;
        }
    }
    set_trait(log, "tile", 0xfb0, height, false);
    *total += height;
    height
}

// 006446a0: target-ref update with the three early returns in order.
// The stored target is an Option: in mode != 4 canon stores `ref`
// unconditionally (null included), and the name/timer/copy side
// effects run only when the stored pointer is non-null. In mode 4 the
// stored value is the alt pointer when present and its check passes,
// else null (represented here as None; Some(0) is the alt marker).
pub fn update_target_ref(
    global_block: bool,
    ref_blocked: bool,
    menu_present: bool,
    mode: i32,
    alt_present: bool,
    alt_vf: bool,
    ref_id: Option<usize>,
    log: &mut Log,
) -> Option<usize> {
    if global_block {
        return None;
    }
    if ref_blocked {
        return None;
    }
    if !menu_present {
        return None;
    }
    let target = if mode == 4 {
        if alt_present && alt_vf { Some(0usize) } else { None }
    } else {
        ref_id
    };
    if target.is_some() {
        note(log, "tile84.set_text(0xfc4,target.name(1))".to_string());
        note(log, "timer.reset(now)".to_string());
        note(log, "unk210=unk204".to_string());
    }
    target
}

// 00645a90: menu shake. Statics baseX/baseY are seam inputs (read once
// in canon). movement > 0 (double compare) computes the random offset;
// the write-back happens when the static flag is set; movement is
// zeroed in both branches of the final if/else (identical writes).
pub fn menu_shake(
    base: (f32, f32),
    movement: &mut f32,
    flag: &mut bool,
    rng_value: i32,
    angle_scale: f64,
    log: &mut Log,
) {
    let (mut x, mut y) = (0.0f32, 0.0f32);
    if *movement as f64 > 0.0 {
        *flag = true;
        let angle = (rng_value as f32 as f64 * angle_scale) as f32;
        let (s, c) = angle.sin_cos();
        x = *movement * s;
        y = *movement * c;
    }
    if *flag {
        set_trait(log, "tile", 4001, base.0 + x, true);
        set_trait(log, "tile", 4002, base.1 + y, true);
    }
    if *movement == 0.0 {
        *movement = 0.0;
        *flag = false;
    } else {
        *movement = 0.0;
    }
}

// 00648130 / 0065a340 share the render-frame seam sequence; 00648130
// has two extra early returns and the vfdc call. Implemented as one
// sequence with the guards supplied.
pub fn render_frame_sequence(kind: u8, guard_a: bool, guard_b: bool, wa8_zero: bool, shared: (i32, bool), cam_alt: bool, log: &mut Log) {
    if kind == 0 {
        if !guard_a {
            return;
        }
        if guard_b {
            return;
        }
        if wa8_zero {
            note(log, "scene.vfdc(target,1)".to_string());
        }
    } else if !guard_a {
        return;
    }
    if (shared.0 == 1 || shared.0 == 2) && shared.1 {
        note(log, "shared.v188(0,4)".to_string());
    }
    note(log, "culler.begin(true)".to_string());
    note(log, "culler.attach(accum)".to_string());
    note(log, format!("camera={}", if cam_alt { "alt" } else { "renderer" }));
    note(log, "render(camera,scene,culler)".to_string());
    note(log, "render2(camera,accum,false)".to_string());
    note(log, "culler.unkc4=0;accum=0;culler.end()".to_string());
}

// 00654360: container take/put dispatch. Order: optional timeline scan
// when props has the global trait; append the item to items; the
// full-stack branch (current == seam(0) and count == max) shows the
// message and returns early; otherwise dispatch put/take by check(0).
pub fn container_transfer(
    props_has_trait: bool,
    current_is_special: bool,
    count: i32,
    max: i32,
    check0: bool,
    log: &mut Log,
) {
    if props_has_trait {
        note(log, "timeline.scan(00653590,0,2147483647)".to_string());
    }
    note(log, "items.append(&selected)".to_string());
    if current_is_special && count == max {
        note(log, "show_message(global_f632dc,0,0,0,2.0)".to_string());
        note(log, "call_00653d40()".to_string());
        return;
    }
    if !check0 {
        note(log, "player.take(item,count,entry,0,0,1)".to_string());
    } else {
        note(log, "player.put(item,count,entry,0,0,1)".to_string());
    }
    note(log, "call_00653d40()".to_string());
}

// 00656640: category select. requested = (float)index; when (double)
// requested > tile trait (resolved string trait), run the close seam
// and return. Otherwise store selection and the three traits, refresh
// the count label, and dispatch on selection (1 / 0) in canon order.
pub fn category_select(
    index: i32,
    tile_trait: f32,
    first: &[i32],
    second: &[i32],
    selection: &mut i32,
    log: &mut Log,
) {
    let requested = index as f32;
    if (requested as f64) > tile_trait as f64 {
        note(log, "call_00655bc0()".to_string());
        return;
    }
    *selection = index;
    set_trait(log, "tile", -8, requested, true); // seam id slot
    set_trait(log, "tile", -7, first[index as usize] as f32, true);
    set_trait(log, "tile", -6, second[index as usize] as f32, true);
    note(log, "call_00654d30()".to_string());
    match *selection {
        1 => {
            note(log, "second_list.scan(00655040,0,2147483647)".to_string());
            note(log, "second_list.sort(006550f0)".to_string());
            note(log, "first_list.reset()".to_string());
            note(log, "second_list.select(1)".to_string());
        }
        0 => {
            note(log, "first_list.scan(006557a0,0,2147483647)".to_string());
            note(log, "second_list.reset()".to_string());
            note(log, "first_list.select(1)".to_string());
        }
        _ => {}
    }
}

// 00657d50: stream load. Resolve the form from the stream id seam;
// read index; global player = form ? form.get(index) : 0; read the two
// globals; when rank >= seam limit, the float global is zeroed; read
// the flag byte into the global; menu fixups last.
pub fn stream_load(
    form_present: bool,
    stream_float: f32,
    rank: u32,
    rank_limit: u32,
    menu_present: bool,
    log: &mut Log,
) -> (f32, bool) {
    note(log, "form=resolve(stream_id)".to_string());
    note(log, "stream.read(&index,4)".to_string());
    note(log, if form_present { "global_player=form.get(index)" } else { "global_player=0" }.to_string());
    note(log, "stream.read(&global_float,4);stream.read(&rank,4)".to_string());
    // Canon reads the float global from the stream (supplied here as a
    // seam input); it is zeroed only when rank >= limit, compared as
    // unsigned values.
    let mut global_b = stream_float;
    if rank >= rank_limit {
        global_b = 0.0;
    }
    note(log, "stream.read(&flag,1);global_flag=flag".to_string());
    if menu_present {
        set_trait(log, "menu.tile054", 0xfa3, 1.0, true);
        note(log, "menu.flags&=!0x100;menu.flags|=8".to_string());
    }
    (global_b, menu_present)
}

// 00652b70: menu key handling for the tab-style menu. Gate: the menu-id
// check and the info object's active flag. The first branch requires
// all four seam conditions (the key range 1..=4 is a pure function of
// the key). Otherwise, under the same gate, the switch runs: 13/14 run
// the two seam calls, 16 forwards to the event list when tile4c trait
// 0xfaf is non-zero, 3/4 cycle the selection (the cycled index is a
// local: canon never writes it back to the index field), 15 is a
// handled no-op.
pub fn menu_cycle_key(
    gate: bool,
    info_active: bool,
    check_a: bool,
    events_present: bool,
    check_b: bool,
    key: i32,
    tile4c_faf: f32,
    index: i32,
    log: &mut Log,
) -> bool {
    if !gate || !info_active {
        return false;
    }
    let mut result = false;
    let in_range = (1..=4).contains(&key);
    if check_a && events_present && in_range && check_b {
        result = true;
    } else if gate {
        match key {
            13 => {
                note(log, "call_a(0x24)".to_string());
                note(log, "call_b(1,0)".to_string());
                result = true;
            }
            14 => {
                note(log, "call_a(0x24)".to_string());
                note(log, "call_c(1,0)".to_string());
                result = true;
            }
            16 => {
                if tile4c_faf != 0.0 {
                    note(log, "events.set_mode(1)".to_string());
                    set_trait(log, "tile54", 0xfa3, 0.0, true);
                }
                result = true;
            }
            3 | 4 => {
                let mut i = index;
                let had = events_present;
                note(log, "play(0x14,0)".to_string());
                i += if key != 4 { 1 } else { -1 };
                if i > 4 {
                    i = 0;
                }
                if i < 0 {
                    i = 4;
                }
                note(log, format!("set_selected({},0)", i + 0xf));
                if had {
                    note(log, "events.set_mode(1)".to_string());
                }
                result = true;
            }
            15 => {
                result = true;
            }
            _ => {}
        }
    }
    result
}

// 00654490: selection watcher. Gate: menu-id check and menu visible.
// First branch (global flag set, second global clear): when the event
// list is non-empty, a non-negative first index sets the seam flag;
// otherwise, with the flag set, the selection state decides between
// the two messages and the take-selection sequence, each clearing the
// flag. Else branch: scan eight inputs while the props trait is clear;
// a pressed input ensures the event list, selects that index, and
// stops; with no press and a non-empty list, reset it and maybe raise
// the tile. Finally, the four-part final condition dispatches event 7.
// (Canon dereferences the selection in the take branch; a null
// selection there is undefined in canon, so the seam logs a null item
// marker for that input combination.)
#[allow(clippy::too_many_arguments)]
pub fn handler_selection_watch(
    gate: bool,
    visible: bool,
    global_set: bool,
    global_clear: bool,
    events_present: bool,
    first_index: i32,
    flag: &mut bool,
    selection: Option<(f32, i32)>, // (selection value check, item type)
    props_has_take_trait: bool,
    props_has_scan_trait: bool,
    inputs: &[(bool, bool); 8], // per index: (pressed mode 1, pressed mode 0)
    watcher_mid: bool,
    final_gate: bool,
    final_input: bool,
    watcher_final: bool,
    final_blocked: bool,
    log: &mut Log,
) {
    if !gate || !visible {
        return;
    }
    if global_set && global_clear {
        if events_present {
            if first_index >= 0 {
                *flag = true;
            } else if *flag {
                if let Some((value, _)) = selection {
                    if value == 0.0 {
                        note(log, "show_message(msg_a,0,empty,empty2,2.0)".to_string());
                        *flag = false;
                        return finish_selection_watch(final_gate, final_input, watcher_final, final_blocked, log);
                    }
                }
                if props_has_take_trait && (selection.is_none() || selection.unwrap().1 != 0x19) {
                    note(log, "events.take_selection(selection)".to_string());
                    note(log, format!("items.add(item={})", if selection.is_some() { "selection.item" } else { "null" }));
                    note(log, "call_refresh()".to_string());
                    note(log, "events.set_mode(1)".to_string());
                    set_trait(log, "tile", 0xfa3, 0.0, true);
                    *flag = false;
                } else {
                    note(log, "show_message(msg_b,0,empty,empty2,2.0)".to_string());
                    *flag = false;
                }
            }
        }
    } else {
        let mut done = false;
        let mut i = 0usize;
        while !done && !props_has_scan_trait && i < 8 {
            let (p1, p0) = inputs[i];
            if p1 || p0 {
                if !events_present {
                    note(log, "events.set_mode(1)".to_string());
                    set_trait(log, "tile", 0xfa3, 0.0, true);
                }
                note(log, format!("events.select({i})"));
                done = true;
            }
            i += 1;
        }
        if !done && events_present {
            note(log, "events.set_mode(0)".to_string());
            if watcher_mid {
                set_trait(log, "tile", 0xfa3, 1.0, true);
            }
        }
    }
    finish_selection_watch(final_gate, final_input, watcher_final, final_blocked, log);
}

fn finish_selection_watch(final_gate: bool, final_input: bool, watcher_final: bool, final_blocked: bool, log: &mut Log) {
    if final_gate && final_input && watcher_final && !final_blocked {
        note(log, "handle_event(7,0)".to_string());
    }
}
