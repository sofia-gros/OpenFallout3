//! VV-112 batch E: medium bodies, fifth group.

use crate::vv112_640000::common::{note, set_trait, Log};

// 00644330: request show/hide state machine against the stored form.
pub fn request_show_update(
    menu_present: bool,
    show: bool,
    keep: bool,
    form: usize,
    stored: &mut usize,
    form_name: Option<&str>,
    unk68_has: bool,
    unk68_alpha: f32,
    setting: f32,
    now: u32,
    log: &mut Log,
) {
    if !menu_present {
        return;
    }
    if show && form != *stored {
        *stored = form;
        if let Some(name) = form_name {
            if unk68_has && unk68_alpha == 0.0 {
                note(log, format!("unk68.set_text(0xfc4,{name},1)"));
                note(log, format!("unk68.fade(0xfa9,0,{},2.0,0)", setting * 255.0));
                note(log, format!("unk68.timed(0x1004,{now})"));
            }
            note(log, "unk64.hide(0xfa9)".to_string());
            set_trait(log, "unk64", 0xfa9, 0.0, true);
        }
        return;
    }
    if !show && form == *stored {
        *stored = 0;
        return;
    }
    if keep {
        *stored = form;
    }
}

// 006533d0: stackability check. result starts false; the item gate is
// type 0x28, or type 0x18 with health > 0; inside, value < 100 and
// (count > 1 or a distinct other stack exists in the container list).
pub fn selection_stackable(
    sel: Option<(i32, f32, f32, i32, usize)>, // (type, health, value, count, owner)
    others: &[(bool, f32, usize)],           // (is other item, value, owner)
    log: &mut Log,
) -> bool {
    let (ty, health, value, count, owner) = match sel {
        None => return false,
        Some(s) => s,
    };
    // item null in canon collapses to the same false result via sel gate
    if !(ty == 0x28 || (ty == 0x18 && health > 0.0)) {
        return false;
    }
    if value >= 100.0 {
        return false;
    }
    if count > 1 {
        return true;
    }
    let mut result = false;
    for &(is_other, v, o) in others {
        if is_other || (v < 100.0 && o != owner) {
            result = true;
        }
    }
    note(log, "list.clear()".to_string());
    result
}

// 00658b60: form filter fill. out size reset when a buffer exists; the
// goto structure is: bit5 && IsBit10 -> add; bit5 -> next; trait set &&
// trait match -> add; trait clear && check -> add; else next.
pub fn form_filter_fill(
    has_buffer: bool,
    bit5: bool,
    trait_set: bool,
    items: &[(bool, bool, bool)], // (is_bit10, trait match, plain check)
    log: &mut Log,
) -> usize {
    if has_buffer {
        note(log, "out.size=0".to_string());
    }
    let mut added = 0;
    for &(bit10, tm, plain) in items {
        let add = if bit5 && bit10 {
            true
        } else if bit5 {
            false
        } else if trait_set {
            tm
        } else {
            plain
        };
        if add {
            added += 1;
            note(log, "out.append(item)".to_string());
        }
    }
    added
}

// 00658bf0: random permutation of 26 indices (rejection sampling with
// seam-supplied rng results), three row fills, deadline computation,
// the conditional global snapshot, and the label writes.
pub fn loading_screen_setup(rng_values: &[usize], tick: u32, t_scale: f32, scale_const: f64, save_present: bool, loading: bool, player_name: Option<Option<&str>>, log: &mut Log) -> [usize; 26] {
    let mut indices = [26usize; 26];
    let mut i = 0usize;
    let mut picks = rng_values.iter();
    while i != 26 {
        let mut index = *picks.next().unwrap_or(&0) % 26;
        while indices[index] != 26 {
            index = *picks.next().unwrap_or(&0) % 26;
        }
        indices[index] = i;
        i += 1;
    }
    for r in 0..3 {
        note(log, format!("fill_row({r})"));
    }
    // Canon: the deadline product is float global * const double,
    // computed in double before the unsigned cast.
    let d = (t_scale as f64 * scale_const) as u32;
    note(log, format!("unkf4={}", tick.wrapping_sub(d)));
    // Canon snapshot runs when the save object is absent OR it is not
    // loading.
    if !save_present || !loading {
        note(log, "snapshot_globals()".to_string());
    }
    note(log, "unk50.set_trait(0x1004,global_b,1)".to_string());
    note(log, "unk50.set_trait(0x1005,global_c,1)".to_string());
    // Canon text: player present -> its name, or the empty-string
    // global when the name is null; no player -> the other global.
    let text = match player_name {
        Some(Some(n)) => n,
        Some(None) => "",
        None => "global_f62d48",
    };
    note(log, format!("unk34.set_text(0xfc4,{text},1)"));
    note(log, "unk60.set_text(0xfc4,global_f62f4c,1)".to_string());
    note(log, "unk64.set_text(0xfc4,global_f62f58,1)".to_string());
    indices
}

// 00659780: loading menu activation sequence (flag 3 gate first).
pub fn loading_menu_activate(flag3: bool, save_loading: bool, global_a07: bool, start_menu: Option<bool>, game_reset: bool, tile54_active: bool, log: &mut Log) {
    if !flag3 {
        return;
    }
    note(log, "call_00657ab0()".to_string());
    if global_a07 || save_loading {
        if let Some(flag1_set) = start_menu {
            if !flag1_set {
                note(log, "delete_start_menu()".to_string());
            }
        }
    }
    if global_a07 || game_reset {
        note(log, "set_enabled_eight(false)".to_string());
    } else {
        note(log, "set_enabled_eight(true)".to_string());
        note(log, "call_00658bf0()".to_string());
    }
    note(log, "unk100=location;call_00659400();unkf8=now".to_string());
    if !tile54_active {
        set_trait(log, "tile54", 0xfa3, 1.0, true);
        note(log, "update_wheel()".to_string());
    }
    note(log, "set_flag(3,false);global_flag=true;cursor_alpha(0);resume_thread()".to_string());
}

// 00659eb0: get-or-create the loading menu (type 0x3ef), with the
// creation branch building from the XML path under the global guard.
pub fn get_or_create_loading_menu(existing: bool, created_type: i32, has_tile: bool, worker: Option<bool>, arg_b: bool, log: &mut Log) -> i32 {
    if existing {
        note(log, "loading_menu.activate(a)".to_string());
        return 1; // the menu
    }
    note(log, "global_b4=1;tile=load_xml(Data\\Menus\\loading_menu.xml);global_b4=0".to_string());
    if has_tile {
        if created_type == 0x3ef {
            note(log, "call_00621100(0);menu.attach(tile,0);global_menu=menu".to_string());
            note(log, "menu.init(a)".to_string());
            match worker {
                None => note(log, "worker=new".to_string()),
                Some(_) if arg_b => note(log, "call_00657f40()".to_string()),
                _ => {}
            }
            return 2; // the tile
        }
        note(log, "if(menu.unk04)menu.destroy(1)".to_string());
    }
    0
}

// 0065d750: copy the target's three values into the global object at
// +0xec, then its computed value at +0xe8, falling back to unk3c when 0.
pub fn copy_target_values(present: bool, target: Option<([i32; 3], i32, i32)>, dest: &mut [i32; 4], log: &mut Log) {
    if !present {
        return;
    }
    if let Some((values, computed, unk3c)) = target {
        dest[1] = values[0];
        dest[2] = values[1];
        dest[3] = values[2];
        let mut result = computed;
        if result == 0 {
            result = unk3c;
        }
        dest[0] = result;
        note(log, "values copied to +0xec; result to +0xe8".to_string());
    }
}

// 00645dc0: meter dispatch for actor values 0xc and 0x10. Clip is the
// seam-supplied clamped getter result; division only when cur != 0.
pub fn menu_meter_dispatch(av: i32, cur: f32, base_clipped: f32, vf22c: bool, log: &mut Log) {
    match av {
        0xc => {
            let mut r = cur;
            if r != 0.0 {
                r = base_clipped / r;
            }
            let v = if r < 1.0 { r } else { 1.0 };
            note(log, format!("meter(meter,{v},1,0)"));
        }
        0x10 => {
            let mut r = cur;
            if r != 0.0 {
                r = base_clipped / r;
            }
            if r > 1.0 {
                r = 1.0;
            }
            if !vf22c {
                note(log, format!("meter(bar,{r},0,1)"));
            } else {
                note(log, format!("meter(bar,{r},0,0)"));
            }
        }
        _ => {}
    }
}

// 00649f60: advance the message queue when the head title matches the
// tile text; the matching node is removed and freed, then either the
// next message is shown (with optional sound) or the three tiles fade.
pub fn message_queue_advance(
    empty: bool,
    messages: &[(&str, &str, bool)], // (title, text, has sound) in list order
    tile_text: &str,
    head_after: Option<(&str, &str, bool)>, // (title, text, has sound) of the list head after the removal call; None = list empty after
    timer204: i32,
    unk164: &mut i32,
    log: &mut Log,
) {
    if empty {
        return;
    }
    for &(title, _text, _) in messages.iter() {
        if title == tile_text {
            // Canon: the removal call runs on the whole list first,
            // the matched message is freed, and only then is the
            // (new) head item read — independent of the match index.
            note(log, "messages.remove_call(message);heap_free(message)".to_string());
            match head_after {
                Some((head_title, head_text, head_sound)) => {
                    if head_sound {
                        note(log, "play_sound(head.sound,0x121)".to_string());
                    }
                    note(log, format!("unk90.set_text(0xfc4,{head_title},1)"));
                    note(log, format!("unk8c.set_text(0xfcc,{head_text},1)"));
                    *unk164 = timer204;
                }
                None => {
                    for t in ["unk90", "unk8c", "unk94"] {
                        note(log, format!("{t}.fade(0xfa9,span,0,global_dc1e3c,0)"));
                    }
                    *unk164 = 0;
                }
            }
            return;
        }
    }
}

// 00655c60: menu event switch (10, 11, 12/13 fallthrough shared).
pub fn menu_event(event: i32, x38_text_len: usize, log: &mut Log) {
    match event {
        10 => {
            note(log, "x38.set_text(0xfcc,name_of(data),1)".to_string());
            note(log, "x3c.set_text(0xfc4,desc_of(data),1)".to_string());
            set_trait(log, "x38", 0xfa3, 1.0, true);
            set_trait(log, "x3c", 0xfa3, 1.0, true);
            note(log, "set_mode(4)".to_string());
        }
        11 => {
            note(log, "x38.set_text(0xfcc,item.name,1)".to_string());
            note(log, "x3c.set_text(0xfc4,item.desc_buffer,1)".to_string());
            set_trait(log, "x38", 0xfa3, if x38_text_len > 1 { 1.0 } else { 0.0 }, true);
            set_trait(log, "x3c", 0xfa3, 1.0, true);
            note(log, "set_mode(4)".to_string());
        }
        12 | 13 => {
            note(log, "x60.set(data.x28);handle(10,data.x28)".to_string());
        }
        _ => {}
    }
}

// 006567e0: create a list tile. Guards: root null, or both template
// name and context null -> null. The two insertion branches and the
// first-item animation block follow canon order.
pub fn create_list_tile(
    root_present: bool,
    template: Option<&str>,
    context: Option<&str>,
    label: Option<&str>,
    has_child_faa: bool,
    before: bool,
    flags: u32,
    list_count_after: usize,
    root_trait: f32,
    next_index: &mut i32,
    log: &mut Log,
) -> bool {
    if !root_present || (template.is_none() && context.is_none()) {
        return false;
    }
    let name = context.or(template).unwrap();
    note(log, format!("tile=create_tile(root,{name},0)"));
    if !has_child_faa {
        set_trait(log, "tile", 0xfaa, -1.0, true);
    }
    if let Some(l) = label {
        note(log, format!("tile.set_text(0xfc4,{l},true)"));
    }
    if before {
        note(log, "list.insert_before(entry,before)".to_string());
        if flags & 1 != 0 {
            note(log, "call_006565c0()".to_string());
        }
    } else {
        note(log, "list.enqueue(entry)".to_string());
        if flags & 1 != 0 {
            note(log, "call_0065f300(tile);call_00655aa0()".to_string());
        }
        let index = *next_index;
        *next_index += 1;
        set_trait(log, "tile", 0xfac, index as f32, true);
    }
    if list_count_after == 1 && root_trait > 0.0 {
        note(log, "root.value.animate_sequence(0x7d0,0x7d3)".to_string());
    }
    true
}

// 00646ab0: nearest-element scan with the canon goto structure:
// first candidate requires magSq <= seam_radius^2; later candidates
// require magSq < bestDist and flag not less than best flag; an
// element with flag == i32::MAX always updates. bestDist starts at
// the seam-supplied float global.
pub fn nearest_element(
    reference: (f32, f32, f32),
    items: &[((f32, f32, f32), i32)],
    initial_best: f32,
    radius: f64,
) -> i32 {
    let mut best_dist = initial_best;
    let mut best: i32 = 0;
    let mut best_flag: i32 = 0;
    for (i, &((x, y, z), flag)) in items.iter().enumerate() {
        let dx = x - reference.0;
        let dy = y - reference.1;
        let dz = z - reference.2;
        let mag_sq = dx * dx + dy * dy + dz * dz;
        let mut update = false;
        if best == 0 {
            if (mag_sq as f64) <= radius.powf(2.0) {
                update = true;
            }
        } else if mag_sq < best_dist && !(flag < best_flag) {
            update = true;
        }
        if flag == i32::MAX {
            update = true;
        }
        if update {
            best = (i + 1) as i32; // arena handle; canon returns the pointer as int
            best_flag = flag;
            best_dist = mag_sq;
        }
    }
    best
}

// 00652e00: sort comparator. Null selections order first/second; equal
// names compare the double value (descending), then the check flag;
// otherwise plain strcmp of the names (names fetched twice in canon,
// same result).
pub fn sort_entry_compare(
    first: Option<(&str, f64, bool)>,
    second: Option<(&str, f64, bool)>,
) -> i32 {
    match (first, second) {
        (None, _) => 1,
        (_, None) => -1,
        (Some((fn_, fv, fc)), Some((sn, sv, sc))) => {
            if fn_ == sn {
                let mut r = if fv > sv {
                    -1
                } else if fv < sv {
                    1
                } else {
                    0
                };
                if r == 0 {
                    if fc {
                        r = -1;
                    } else if sc {
                        r = 1;
                    }
                }
                r
            } else {
                // strcmp: sign follows byte order; magnitude is strcmp's own
                match fn_.cmp(sn) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Greater => 1,
                    std::cmp::Ordering::Equal => 0,
                }
            }
        }
    }
}

// 006447b0: action-prompt label state machine. The seam global factor
// (a float global in canon, supplied here promoted to f64) scales
// 255.0 for the fades.
pub fn action_prompt_label(
    query: (bool, bool), // (call result, out flag)
    unk584: bool,
    count: i32,
    factor: f64,
    tile_has_1004: bool,
    fade_kind_0xfa9: i32,
    tile_has_0xfa9: bool,
    tile_alpha: f32,
    log: &mut Log,
) {
    let mut selected = false;
    if query.0 || query.1 {
        set_trait(log, "tile88", 0xff4, 2.0, true);
        if query.1 {
            note(log, "tile88.set_text(0xfc4,global_f634e0,1)".to_string());
        } else {
            selected = true;
            note(log, "tile88.set_text(0xfc4,global_f634ec,1)".to_string());
        }
    } else if unk584 {
        set_trait(log, "tile88", 0xff4, 2.0, true);
        note(log, "tile88.set_text(0xfc4,global_f634e0,1)".to_string());
    } else {
        set_trait(log, "tile88", 0xff4, 1.0, true);
        selected = false;
        if count > 0 {
            if !unk584 {
                note(log, "tile88.set_text(0xfc4,global_f634d4,1)".to_string());
            }
        } else {
            note(log, "tile88.set_text(0xfc4,global_f634c8,1)".to_string());
        }
    }
    // Canon: the comparison against the tile alpha uses the unrounded
    // double product factor*255.0; the fade target argument is rounded
    // to float only when passed.
    let target = (factor * 255.0) as f32;
    if selected && !tile_has_1004 {
        note(log, format!("tile88.fade(0xfa9,0,{target},0.5,2)"));
    } else if (!selected && fade_kind_0xfa9 == 2) || (tile_has_0xfa9 && (tile_alpha as f64) != factor * 255.0) {
        note(log, format!("tile88.fade(0xfa9,{tile_alpha},{target},0.5,0)"));
    }
    set_trait(log, "tile88", 0x1004, selected as i32 as f32, true);
}

// Shared camera construction of 00647f30 / 0065a4a0 (identical except
// the bound source): frustum from the seam globals, aspect from the
// conditional width source, angle = fov * 0.017453292 * seam, tan in
// double, ortho false, look-at with two (0,0,1) points, LOD 1.0.
pub fn build_camera(
    far: f32,
    near: f32,
    width_flag: bool,
    width_alt: i32,
    width_default: i32,
    height: i32,
    fov: f32,
    angle_factor: f64,
    log: &mut Log,
) -> [f32; 4] {
    let ratio = far / near;
    note(log, format!("bound set; max_far_near_ratio={ratio}"));
    let n = if width_flag { width_alt } else { width_default };
    let aspect = n as f32 / height as f32;
    // Canon: the degree constant is the float 0.017453292 promoted to
    // double; tan is computed in double, then narrowed to float.
    let angle = fov as f64 * (0.017453292f32 as f64) * angle_factor;
    let tan = angle.tan() as f32;
    let neg = -tan;
    // Canon order: left/right are float (tan*0.75) stored as float;
    // bottom/top first form the float product (neg*aspect), then
    // multiply by 0.75 in double, then store as float.
    let frustum = [
        (neg as f64 * 0.75) as f32,
        (tan as f64 * 0.75) as f32,
        ((neg * aspect) as f64 * 0.75) as f32,
        ((tan * aspect) as f64 * 0.75) as f32,
    ];
    note(log, format!("frustum(left={},right={},bottom={},top={})", frustum[0], frustum[1], frustum[2], frustum[3]));
    note(log, "update_view_frustum;set_look_at((0,0,1),(0,0,1));lod=1;quad_update(0,false)".to_string());
    frustum
}

// 00652f30: item filter predicate. filter = menu.filter + 15; the
// early returns and the switch follow canon exactly (no default case:
// falling out of the switch returns true via the tail).
pub fn item_filter(
    menu_present: bool,
    form: Option<(u32, bool, bool, bool)>, // (type, test fails-closed, check2, methods check)
    filter_base: i32,
    override_flag: bool,
) -> bool {
    if !menu_present {
        return true;
    }
    let filter = filter_base + 15;
    let (ty, test_bad, check2, methods_check) = match form {
        None => return filter != 18,
        Some(f) => f,
    };
    if test_bad {
        return true;
    }
    if check2 {
        return true;
    }
    if methods_check && !override_flag {
        return true;
    }
    if ty == 0x2e {
        return true;
    }
    match filter {
        15 => ty != 0x28,
        16 => ty != 0x18 && ty != 0x1a,
        17 => ty != 0x1d && ty != 0x2f && ty != 0x19,
        18 => matches!(ty, 0x28 | 0x18 | 0x1a | 0x1d | 0x2f | 0x29 | 0x19),
        19 => ty != 0x29,
        _ => true,
    }
}

// 0065e9f0: quick-menu icon cycle. f78 is the state float; the middle
// block advances the seam float global by 0.1 (each store rounds the
// double sum back to float, wrapping past 1.0) every >= 10 ticks;
// after >= 750 ticks the label cycles by rng % 3.
pub fn quick_menu_cycle(
    first_present: bool,
    prop_present: bool,
    f78: &mut f32,
    ticks: (u32, u32, u32, u32), // (now1, now2, last_advance, now3)
    global_advance: &mut f32,
    rng_mod: u32,
    log: &mut Log,
) {
    if !first_present || !prop_present {
        return;
    }
    if *f78 == 0.0 {
        note(log, "tile.set_text(0xfcc,format(global_f638dc,tile_text_0xfd2),true)".to_string());
        *f78 = ticks.0 as f32;
        set_trait(log, "tile", 0xfa3, 1.0, true);
    }
    if ticks.1.wrapping_sub(ticks.2) >= 10 {
        let v = *global_advance;
        note(log, format!("prop.f7c={};prop.f80=0", v));
        // Canon adds the float literal 0.1f, promoted to double; the
        // sum is rounded to float on store, and the > 1.0 check and
        // the -1.0 act on that stored float value.
        *global_advance = ((v as f64) + (0.1f32 as f64)) as f32;
        if *global_advance > 1.0 {
            *global_advance -= 1.0;
        }
        note(log, "global_advance_tick=now".to_string());
    }
    // Canon: now - f78 >= 750.0 is evaluated in float (the unsigned
    // tick is converted to float, not promoted to double).
    if (ticks.3 as f32 - *f78) >= 750.0 {
        let label = match rng_mod % 3 {
            0 => "global_de2fa4",
            1 => "global_de2f98",
            _ => "Left",
        };
        note(log, format!("tile.set_text(0xfd2,{label},true)"));
        *f78 = 0.0;
    }
}

// 00645440: meter tile width computation (pure arithmetic core).
pub fn meter_tile_width(
    tile_present: bool,
    menu_present: bool,
    mut percent: f32,
    justify: i32,
    min_ticks: i32,
    total_width: i32,
    image_width: i32,
    original_x: i32,
    log: &mut Log,
) {
    if !(tile_present && menu_present) {
        return;
    }
    if percent > 1.0 {
        percent = 1.0;
    } else if percent < 0.0 {
        percent = 0.0;
    }
    let clamped = if percent >= 0.0 { percent } else { 0.0 };
    // canon multiplies in float: (imeterWidth * percent) cast to int first
    let mut new_width = if justify == 2 {
        (((total_width as f32 * clamped) as i32) / (image_width * 2)) * (image_width * 2)
    } else {
        (((total_width as f32 * clamped) as i32) / image_width) * image_width
    };
    if new_width < image_width * min_ticks {
        new_width = image_width * min_ticks;
    }
    let mut new_x = original_x;
    if justify == 1 {
        new_x -= new_width;
    } else if justify == 2 {
        new_x -= new_width / 2;
    }
    set_trait(log, "tile", 0xfb1, new_width as f32, true);
    set_trait(log, "tile", 0xfa1, new_x as f32, true);
}

// 00656280: clear the menu list: per node, delete value (unless the
// global flag), conditionally destroy+free data, free the item, detach
// and delete the node; then the same for the single entry; finally the
// zeroing and the two sibling seams in both tile branches.
pub fn menu_clear_list(
    nodes: &[(bool, bool)], // (value present handled by caller log, data present)
    global_flag: bool,
    own_bit: bool,
    entry: Option<bool>, // data present
    tile_present: bool,
    log: &mut Log,
) {
    for &(data_present, _) in nodes {
        if !global_flag {
            note(log, "delete(node.item.value)".to_string());
        }
        if own_bit && data_present {
            note(log, "data.destroy();heap_free(data)".to_string());
        }
        note(log, "heap_free(node.item);node.next=0;delete(node)".to_string());
    }
    if let Some(data_present) = entry {
        if !global_flag {
            note(log, "delete(entry.value)".to_string());
        }
        if own_bit && data_present {
            note(log, "entry.data.destroy();heap_free(entry.data)".to_string());
        }
        note(log, "heap_free(entry)".to_string());
    }
    note(log, "unk20=0;entry=0;count=0".to_string());
    if tile_present {
        note(log, "tile.set_trait(resolve(str_e03f78),0,true)".to_string());
    }
    note(log, "call_00655aa0();unk10=0;call_00655390()".to_string());
}

// 00641fc0: hacking intro tile constructor. Capacity from the counts
// table by kind: count > 1 -> round seam (1000.0 / count, 1.0) else
// 1000.0. Tile creation, binding, the kind-1 label, and the value
// placement follow canon order.
pub fn hacking_intro_construct(
    manager_present: bool,
    counts: [u32; 3],
    kind: u8,
    rounded: f32,
    tile_present: bool,
    value: i32,
    menu_width: i32,
    log: &mut Log,
) {
    note(log, "base_construct(name);label=0;tile=0".to_string());
    if !manager_present {
        return;
    }
    let capacity = if counts[kind as usize] > 1 { rounded } else { 1000.0 };
    note(log, format!("set_capacity({capacity})"));
    note(log, "tile=create(parent,path,0)".to_string());
    if !tile_present {
        return;
    }
    note(log, "bind(tile.child(0xfc4),tile.value(0xfa3))".to_string());
    let mut label = false;
    if kind == 1 {
        label = true;
        note(log, "label=create(root,hacking_intro_template,0)".to_string());
        note(log, "label.set_text(0xfc4,>,true)".to_string());
    }
    if value >= 0 {
        note(log, format!("tile.set(0xfa2,{value})"));
        if label {
            note(log, format!("label.set(0xfa1,{menu_width});label.set(0xfa2,{value})"));
            note(log, format!("tile.timed(0xfa1,{})", menu_width + 1 * 17));
        } else {
            note(log, format!("tile.set(0xfa1,{menu_width})"));
        }
    }
}
