//! VV-101 batch 8: remaining logic, math and save bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004a1450: region filter weight: owner null or cell null/interior ->
// 0.0; base = owner factor / 100; identity mismatch -> 0; the eight-way
// height-mode switch may reject; the slope range may reject; with
// `apply`, scale by the cell density query.
#[derive(Clone, Copy)]
pub struct FilterSeams {
    pub has_owner: bool,
    pub has_cell: bool,
    pub cell_interior: bool,
    pub owner_factor: f32,
    pub has_identity_filter: bool,
    pub identity_matches: bool,
    pub threshold: f32,
    pub reference: f32,
    pub height: f32,
    pub mode: i32,
    pub slope_hit: bool,
    pub slope: f32,
    pub slope_max: f64,
    pub slope_min: f64,
    pub density: f32,
}

pub fn region_filter_weight(s: &FilterSeams, apply: bool, log: &mut SeamLog) -> f32 {
    note(log, "point_zero".into());
    if !s.has_owner {
        return 0.0;
    }
    note(log, "cell_query(x,y,ctx,0)".into());
    if !s.has_cell || s.cell_interior {
        return 0.0;
    }
    let result_base = s.owner_factor / 100.0;
    if s.has_identity_filter {
        note(log, "cell_identity_query".into());
        if !s.identity_matches {
            return 0.0;
        }
    }
    let (h, r, t) = (s.height, s.reference, s.threshold);
    match s.mode {
        0 => if h < r + t { return 0.0; },
        1 => if h < r || h > r + t { return 0.0; },
        2 => if h > r - t { return 0.0; },
        3 => if h > r || h < r - t { return 0.0; },
        4 => if (r - h).abs() < t { return 0.0; },
        5 => if (r - h).abs() > t { return 0.0; },
        6 => if h > r + t { return 0.0; },
        7 => if h < r - t { return 0.0; },
        _ => return 0.0,
    }
    let mut result = result_base;
    if s.slope_hit {
        note(log, "slope_query(closest)".into());
        if (s.slope as f64) > s.slope_max {
            return 0.0;
        }
        if (s.slope as f64) < s.slope_min {
            return 0.0;
        }
    }
    if apply {
        result *= s.density;
    }
    result
}

// 004abfa0: fade envelope: the loop branch decays by the random seam
// factor; otherwise ramp-up / hold / ramp-down / end phases. The
// ramp-down computes its second argument in canon order and applies
// the seam as a function of (end, arg2); the seam's own semantics are
// supplied by the caller and are not verified here.
pub fn fade_envelope(
    mut current: f32,
    delta: f32,
    time: f32,
    looping: bool,
    ramp_up: f32,
    ramp_down: f32,
    hold: f32,
    peak: f32,
    end: f32,
    rng: f32,
    seam_fn: &dyn Fn(f32, f32) -> f32,
) -> f32 {
    if looping && !(ramp_up + hold > time) {
        let mut rate = 0.0f32;
        if ramp_down > 0.0 && peak - end != 0.0 {
            rate = (peak - end).abs() * (1.0 / ramp_down);
        }
        if rate < 0.33 {
            rate = 0.33;
        }
        let value = current - (rng * delta * rate);
        if 0.0 > value {
            current = 0.0;
        } else {
            current = value;
        }
    } else if time < ramp_up {
        let value = current + peak * (delta / ramp_up);
        if value > peak {
            current = peak;
        } else {
            current = value;
        }
    } else if time - ramp_up < hold {
        current = peak;
    } else if time - ramp_up - hold < ramp_down {
        let arg2 = current - (peak - end).abs() * (delta / ramp_down);
        current = seam_fn(end, arg2);
    } else {
        current = end;
    }
    current
}

// 004aa0f0: detection predicate: the else-if chain in canon order.
pub struct DetectorSeams {
    pub has_actor: bool,
    pub field08: bool,
    pub field08_bit0_clear: bool,
    pub flag: bool,
    pub is_player: bool,
    pub actor_sub_present: bool,
    pub actor_sub_a: bool,
    pub actor_sub_b: bool,
    pub field04_present: bool,
    pub field04_a: bool,
    pub field04_b: bool,
    pub global_check: bool,
    pub actor_is_actor: bool,
    pub actor_ready_query: bool,
    pub player_ready: bool,
    pub field08_unk00: u8,
    pub field04_flags: u8,
}

pub fn detector_test(s: &DetectorSeams) -> bool {
    let mut result = false;
    if s.has_actor {
        if !s.field08 && s.flag {
            result = true;
        } else if s.field08 && s.field08_bit0_clear && s.flag {
            result = true;
        } else if !s.is_player && s.actor_sub_present && s.actor_sub_a && s.actor_sub_b {
            if !s.field04_present || !s.field04_a {
                result = true;
            } else if s.field04_b {
                result = true;
            }
        } else if !s.is_player && s.global_check {
            result = true;
        } else if s.actor_is_actor && s.actor_ready_query {
            result = true;
        } else if s.is_player && s.player_ready && s.field04_present && s.field08 {
            if s.field08_unk00 != b'd' {
                let flags = s.field04_flags;
                if (flags & 1) == 0 || (flags & 0x20) != 0 {
                    result = true;
                }
            }
        }
    }
    result
}

// 004aa280: door access: the direct check, else the locked branch with
// the key search and the global-key fallback that sets needs-key.
pub struct DoorAccessSeams {
    pub has_actor_data: bool,
    pub direct: bool,
    pub locked: bool,
    pub has_key: bool,
    pub has_inventory: bool,
    pub key_found: bool,
    pub teleport_check: i32,
    pub global_key_found: bool,
}

pub fn door_access(s: &DoorAccessSeams, needs_key: &mut bool, log: &mut SeamLog) -> bool {
    *needs_key = false;
    let mut can_unlock = false;
    if s.has_actor_data {
        note(log, "direct_check(data,false)".into());
        if s.direct {
            can_unlock = true;
        } else if s.locked {
            if s.has_key && s.has_inventory {
                note(log, "inventory_find(key,0,1,&count,0,0)".into());
                if s.key_found {
                    can_unlock = true;
                }
            }
            if !can_unlock && s.teleport_check != 5 && s.has_inventory {
                note(log, "inventory_find(global_key,0,1,&count,0,0)".into());
                if s.global_key_found {
                    can_unlock = true;
                    *needs_key = true;
                }
            }
        } else {
            can_unlock = true;
        }
    }
    can_unlock
}

// 004a9bc0: terminal copy: cast failure returns; set password from the
// source, copy the data block, run the clear call, deep-copy each menu
// item (advancing the iterator BEFORE creating the copy), then the
// base-copy call with the source.
pub fn copy_terminal(cast: Option<(u32, u64, Vec<u32>)>, log: &mut SeamLog) {
    let (password, data, items) = match cast {
        None => return,
        Some(v) => v,
    };
    note(log, format!("set_password({password})"));
    note(log, format!("memcpy_data({data})"));
    note(log, "call_004a9b30".into());
    for item in items {
        note(log, format!("iter_advance({item})"));
        note(log, "alloc_menu_item".into());
        note(log, format!("init_item(copy,{item})"));
        note(log, "items_add(copy)".into());
    }
    note(log, "call_004b3960(src)".into());
}

// 004a9de0: teleport-data constructor: same conversion shape as
// 004a9ea0 but the record is created only when the source has one and
// is simply absent otherwise (no pre-existing record to delete).
#[derive(Default, Clone, PartialEq, Debug)]
pub struct TeleportState {
    pub source_cell: u32,
    pub dest_cell: u32,
    pub teleport: Option<[u32; 3]>,
    pub key_form: u32,
    pub lock_level: u32,
    pub lock_global: u32,
}

pub fn construct_teleport(
    src_field3c: u32,
    sub_cell: Option<u32>,
    src_record: Option<[u32; 3]>,
    queries: [u32; 3],
    log: &mut SeamLog,
) -> TeleportState {
    let mut out = TeleportState::default();
    out.source_cell = src_field3c;
    note(log, "src_sub_query".into());
    out.dest_cell = sub_cell.unwrap_or(0);
    note(log, "src_record_query".into());
    if let Some(r) = src_record {
        note(log, "alloc_record".into());
        out.teleport = Some(r);
    }
    out.key_form = queries[0];
    out.lock_level = queries[1];
    out.lock_global = queries[2];
    out
}

// 004a9960: terminal inequality: field, 4-byte block, list lengths, then
// per-node sub-comparisons in order s0, s8, s10, s64 and fields
// 6c/70/74; the tail result is the base inequality call.
pub fn terminal_differs(
    cast: Option<(bool, bool, Vec<[bool; 7]>, bool)>,
) -> bool {
    // (field94_differs, block98_differs, per-node [s0,s8,s10,s64,f6c,f70,f74], tail_result)
    match cast {
        None => true,
        Some((f94, b98, nodes, tail)) => {
            if f94 {
                return true;
            }
            if b98 {
                return true;
            }
            for node in &nodes {
                if node.iter().any(|&d| d) {
                    return true;
                }
            }
            tail
        }
    }
}

// 004a2770: region point list save: register the header tag; an empty
// list (no next and no item) returns; otherwise gather entries into a
// growing buffer (initial limit 0x400 entries, growing by 0x400 with an
// 8-byte-per-entry copy), then write i*2 records under the DLPT tag.
pub fn save_point_list(header_id: u32, entries: &[u32], has_next: bool, has_item: bool, log: &mut SeamLog) -> Vec<u32> {
    note(log, format!("save_tag(0x494c5052,{header_id})"));
    if !has_next && !has_item {
        return Vec::new();
    }
    let mut buffer: Vec<u32> = Vec::new();
    let mut limit = 0x400u32;
    let mut grow = 0x400u32;
    let mut count_bytes = 0x2000u32;
    for e in entries {
        buffer.push(*e);
        let i = buffer.len() as u32;
        if i >= limit {
            count_bytes += 0x2000;
            grow += 0x400;
            limit = grow;
            note(log, format!("buffer_grow({count_bytes})"));
            note(log, format!("memcpy_entries({})", i * 8));
        }
    }
    if !buffer.is_empty() {
        note(log, format!("save_tag_data(0x444c5052,buffer,{})", buffer.len() * 2));
    }
    note(log, "delete_buffer".into());
    buffer
}

// 004a2e30: DLPR point load: wrong/missing chunk -> false; a size not
// divisible by 8 warns and returns false; otherwise read the points,
// swap each pair when endian conversion is required, extend the bounds
// in field order minX, minY, maxX, maxY per point, and append.
pub fn load_region_points(
    file_present: bool,
    tag: u32,
    size: u32,
    points: &[[f32; 2]],
    endian: bool,
    bounds: &mut [f32; 4],
    out: &mut Vec<[f32; 2]>,
    log: &mut SeamLog,
) -> bool {
    if file_present && tag == 0x444c5052 {
        let n = size >> 3;
        if size & 7 != 0 {
            note(log, "warn_bad_point_data(filename)".into());
            return false;
        }
        if size != 0 && n != 0 {
            note(log, format!("read_points({size})"));
            out.clear();
            for p in points.iter().take(n as usize) {
                let mut pt = *p;
                if endian {
                    pt = [f32::from_bits(pt[0].to_bits().swap_bytes()), f32::from_bits(pt[1].to_bits().swap_bytes())];
                }
                if pt[0] < bounds[0] {
                    bounds[0] = pt[0];
                }
                if pt[1] < bounds[1] {
                    bounds[1] = pt[1];
                }
                if pt[0] > bounds[2] {
                    bounds[2] = pt[0];
                }
                if pt[1] > bounds[3] {
                    bounds[3] = pt[1];
                }
                out.push(pt);
                note(log, "append_point".into());
            }
            note(log, "delete_buffer".into());
            return true;
        }
    }
    false
}

// 004a21b0: recursive region containment: null -> false; already in
// this list -> true; with recurse or landOnly, walk child lists: the
// follow flag is recurse, or (landOnly and the item has an unk form
// whose cast succeeds).
pub struct RegionNode {
    pub contains_target: bool,
    pub children: Vec<RegionNode>,
    pub land_cast: Option<bool>,
}

pub fn region_contains(node: &RegionNode, target_present: bool, recurse: bool, land_only: bool) -> bool {
    if !target_present {
        return false;
    }
    if node.contains_target {
        return true;
    }
    if recurse || land_only {
        for child in &node.children {
            let mut follow = recurse;
            if !follow && land_only {
                if let Some(cast_ok) = child.land_cast {
                    if cast_ok {
                        follow = true;
                    }
                }
            }
            if follow {
                if region_contains(child, target_present, recurse, land_only) {
                    return true;
                }
            }
        }
    }
    false
}

// 004a4700: debris list destruction: while the head node has a next or
// an item: free the item's text, destroy its model, free the item; then
// shift the next node into the head (or clear the item).
pub fn destroy_debris_list(nodes: &mut Vec<Option<(u32, u32)>>, log: &mut SeamLog) {
    // nodes[0] is the embedded head; each entry is (text_id, model_id).
    while nodes.len() > 1 || nodes.first().map(|n| n.is_some()).unwrap_or(false) {
        if let Some(Some((text, model))) = nodes.first().copied() {
            note(log, format!("heap_free(text{text})"));
            note(log, format!("model_destroy({model})"));
            note(log, "heap_free(entry)".into());
        }
        if nodes.len() > 1 {
            let next = nodes.remove(1);
            nodes[0] = next;
            note(log, "node_dtor".into());
            note(log, "heap_free(node)".into());
        } else {
            nodes[0] = None;
        }
    }
}

// 004a4420: debris scatter: per node with a model and nonzero chance,
// spawn count = chance*total/100 (at least 1 while under the total);
// each spawn consumes a random direction (normalised by the seam),
// choosing the object-construction path when the flag is set.
pub fn scatter_debris(
    context_present: bool,
    nodes: &[Option<(u32, u32, bool)>],
    total: u32,
    scale: f32,
    random_dirs: &[[f32; 3]],
    log: &mut SeamLog,
) {
    if !context_present {
        return;
    }
    let mut spawned = 0u32;
    let mut dir_iter = random_dirs.iter();
    for node in nodes {
        if let Some((model, chance, flag)) = node {
            let mut n = chance * total / 100;
            if n == 0 && spawned < total {
                n = 1;
            }
            for _ in 0..n {
                let dir = dir_iter.next().copied().unwrap_or([0.0; 3]);
                note(log, format!("random_dir({},{},{})", dir[0], dir[1], dir[2]));
                note(log, "normalize_dir".into());
                if *flag {
                    note(log, format!("create_object(ctx,90.0,{model},0,pos,dir,global_dir,global_dir,{scale},0,0)"));
                } else {
                    note(log, format!("spawn(ctx,10.0,{model},dir,pos,{},7,0)", scale * 10.0));
                }
                spawned += 1;
            }
        }
    }
}

// 004a5040: save: parts, four pointer-to-id conversions in order
// 0c, 10, 20, 1c, swap-write-swap of the 0x34 block, restore the four
// pointers in the same order, conditional INAM tag, finish.
pub fn save_record_a5040(big_endian: bool, ptrs: &mut [u32; 4], ids: [u32; 4], linked70: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "name_init".into());
    note(log, "model_save(0x4c444f4d,0x54444f4d)".into());
    note(log, "p54_init".into());
    note(log, "p68_init".into());
    let saved = *ptrs;
    for i in 0..4 {
        ptrs[i] = ids[i];
        note(log, format!("to_id(field{i})"));
    }
    if big_endian {
        note(log, "data_swap".into());
    }
    note(log, "write_raw(data,0x34)".into());
    if big_endian {
        note(log, "data_swap".into());
    }
    *ptrs = saved;
    if let Some(v) = linked70 {
        note(log, format!("save_tag(0x4d414e49,{v})"));
    }
    note(log, "save_finish".into());
}

// 004ac3a0: save returning the finish result: three texture branches
// (empty path writes the text tag, otherwise the texture save call),
// then the link swap-write-swap.
pub fn save_record_ac3a0(big_endian: bool, paths: [&str; 3], link: &mut u32, link_id: u32, finish_result: bool, log: &mut SeamLog) -> bool {
    note(log, "save_begin".into());
    let tags = [0x4e4f4349u32, 0x324f4349, 0x374d414e];
    for (i, path) in paths.iter().enumerate() {
        if path.is_empty() {
            note(log, format!("save_tag_text({:#x},,1)", tags[i]));
        } else {
            note(log, format!("texture_save({:#x})", tags[i]));
        }
    }
    let saved = *link;
    *link = link_id;
    if big_endian {
        note(log, "data_swap_abb60".into());
    }
    note(log, "write_raw(data,0x134)".into());
    if big_endian {
        note(log, "data_swap_abb60".into());
    }
    *link = saved;
    note(log, "save_finish".into());
    finish_result
}

// 004a6e50: path forwarding on the parent at -0x54: own string with the
// tag query, the sub-text with constant tag 3, then the holder notify.
pub fn forward_parent_updates(str_len: usize, text_len: usize, holder: bool, a: i32, b: i32, tag_result: u32, log: &mut SeamLog) {
    if str_len > 0 {
        note(log, format!("register(parent,{a},{b},{tag_result},1,0,0)"));
    }
    if text_len > 0 {
        note(log, format!("register(text50,{a},{b},3,1,0,0)"));
    }
    if holder {
        note(log, format!("holder_notify({a},{b})"));
    }
}

// 004b0730: save with the data-flag branch: when data bit 1 is set the
// three model/icon parts run; otherwise bit 5 is cleared and the first
// data word becomes -1. Then swap-write-swap and the FNAM/sound tags.
pub fn save_record_b0730(big_endian: bool, data: &mut (u32, u32), fnam_value: u32, sound_id: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub78_init".into());
    note(log, "sub94_init".into());
    if data.1 & 2 != 0 {
        note(log, "sub30_init".into());
        note(log, "sub5c_save(0x4e4f4349)".into());
        note(log, "sub68_save(0x4f43494d)".into());
    } else {
        data.1 &= !0x20;
        data.0 = 0xffff_ffff;
    }
    if big_endian {
        note(log, "data_swap".into());
    }
    note(log, "write_raw(data)".into());
    if big_endian {
        note(log, "data_swap".into());
    }
    note(log, format!("save_tag_value(0x4d414e46,{fnam_value})"));
    if let Some(id) = sound_id {
        note(log, format!("save_tag(0x4d414e53,{id})"));
    }
    note(log, "save_finish".into());
}

// 004ba720: save: the id buffer (zeroed; only positive ids copied), the
// SNAM data write, the value14 clamp to 0x80 when negative, the swap-
// write-swap CNAM block, the BNAM 2-element write, finish.
pub fn save_record_ba720(big_endian: bool, ids: &[i32], value14: &mut i32, log: &mut SeamLog) -> Vec<i32> {
    note(log, "save_begin".into());
    note(log, "model_save(0x4c444f4d,0x54444f4d)".into());
    note(log, "icon_save(0x4e4f4349)".into());
    note(log, "sub54_init".into());
    let mut buffer = vec![0i32; ids.len()];
    if !ids.is_empty() {
        note(log, format!("memset_buffer({})", ids.len() * 4));
        for (i, id) in ids.iter().enumerate() {
            if *id > 0 {
                buffer[i] = *id;
            }
        }
        note(log, format!("save_tag_data(0x4d414e53,buffer,{})", ids.len()));
    }
    if *value14 < 0 {
        *value14 = 0x80;
    }
    if big_endian {
        note(log, "data_swap".into());
    }
    note(log, "save_tag_data(0x4d414e43,data)".into());
    if big_endian {
        note(log, "data_swap".into());
    }
    note(log, "save_tag_data(0x4d414e42,unk8c,2)".into());
    note(log, "save_finish".into());
    buffer
}
