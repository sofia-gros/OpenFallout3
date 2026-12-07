//! VV-101 batch 2: copy-from-source bodies, flag helpers and save bodies.
//! Same wv-f4a style as m1: the dynamic-cast / RTTI result is a seam input
//! (`Option<&Source>`), seam call results are supplied by the caller, and
//! every seam call is recorded in order.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004b0f10: if the full name is non-empty, forward it to the global
// registrar with (text, 1, 1).
pub fn forward_full_name_if_present(name: &str, log: &mut SeamLog) {
    if !name.is_empty() {
        note(log, format!("register_name({name},1,1)"));
    }
}

// 004b2280: with the global big-endian flag set, swap the bounds before
// and after writing them with tag 'DNBO' (0x444e424f) and size 12.
pub fn save_bounds_with_swap(big_endian: bool, bounds_swapped: &mut bool, log: &mut SeamLog) {
    if big_endian {
        *bounds_swapped = !*bounds_swapped;
        note(log, "bounds_swap".into());
    }
    note(log, "save_tag_data(0x444e424f,bounds,12)".into());
    if big_endian {
        *bounds_swapped = !*bounds_swapped;
        note(log, "bounds_swap".into());
    }
}

// 004a52e0: if the argument flag at 0xd1 is clear, delegate and return;
// otherwise forward the global object's full name with (text, 1, 1).
pub fn dispatch_on_flag_d1(flag_d1: bool, global_name: &str, log: &mut SeamLog) {
    if !flag_d1 {
        note(log, "call_004b2830(arg)".into());
        return;
    }
    note(log, format!("register_name({global_name},1,1)"));
}

// ---- copy-from-source bodies (cast seam = Option) ----
// 004a5cf0: base copy, then fields 0x48 and 0x4c.
pub fn copy_placeable_water(dst48: &mut u32, dst4c: &mut u32, src: Option<(u32, u32)>, log: &mut SeamLog) {
    if let Some((s48, s4c)) = src {
        note(log, "copy_base".into());
        *dst48 = s48;
        *dst4c = s4c;
    }
}

// 004a79a0: base copy, then field 0x88.
pub fn copy_talking_activator(dst88: &mut u32, src: Option<u32>, log: &mut SeamLog) {
    if let Some(s88) = src {
        note(log, "copy_from_base".into());
        *dst88 = s88;
    }
}

// 004a59f0: field copies come BEFORE the base copy call in canon order.
pub fn copy_movable_static(dst_loop: &mut u32, dst68: &mut u32, src: Option<(u32, u32)>, log: &mut SeamLog) {
    if let Some((s_loop, s68)) = src {
        *dst_loop = s_loop;
        *dst68 = s68;
        note(log, "copy_base".into());
    }
}

// 004b4340: base copy, then the animation id.
pub fn copy_animation_object(dst_anim: &mut u32, src: Option<u32>, log: &mut SeamLog) {
    if let Some(a) = src {
        note(log, "copy_base".into());
        *dst_anim = a;
    }
}

// 004b4e60: base copy, then field 0x178.
pub fn copy_armor(dst178: &mut u32, src: Option<u32>, log: &mut SeamLog) {
    if let Some(v) = src {
        note(log, "copy_base".into());
        *dst178 = v;
    }
}

// 004a3790: base copy, then fields 0x50, 0x54, 0x58 in order.
pub fn copy_addon_node(dst: &mut [u32; 3], src: Option<[u32; 3]>, log: &mut SeamLog) {
    if let Some(s) = src {
        note(log, "copy_base".into());
        *dst = s;
    }
}

// 004a4010: derived base copy call, then fields 0xa8 and 0xac.
pub fn copy_constructible(dst_a8: &mut u32, dst_ac: &mut u32, src: Option<(u32, u32)>, log: &mut SeamLog) {
    if let Some((a8, ac)) = src {
        note(log, "copy_derived_base".into());
        *dst_a8 = a8;
        *dst_ac = ac;
    }
}

// 004b0890: base copy, then light record, fade amount, field 0xb8.
pub fn copy_light(dst: &mut (u64, f32, u32), src: Option<(u64, f32, u32)>, log: &mut SeamLog) {
    if let Some(s) = src {
        note(log, "copy_base".into());
        *dst = s;
    }
}

// 004b3960: fields 0x74, 0x78, virtual-query result into 0x7c, 0x80, and
// the base copy call LAST.
pub fn copy_activator(dst: &mut [u32; 4], src: Option<(u32, u32, u32, u32)>, log: &mut SeamLog) {
    if let Some((s74, s78, v140_result, s80)) = src {
        dst[0] = s74;
        dst[1] = s78;
        note(log, "other_v140".into());
        dst[2] = v140_result;
        dst[3] = s80;
        note(log, "copy_base".into());
    }
}

// 004b73f0: base copy, then fields in canon order 0x94, 0x8c, 0x90.
pub fn copy_container(dst: &mut [u32; 3], src: Option<[u32; 3]>, log: &mut SeamLog) {
    if let Some(s) = src {
        note(log, "copy_base".into());
        dst[0] = s[0];
        dst[1] = s[1];
        dst[2] = s[2];
    }
}

// 004bf990: base copy, then fields 0x18 and 0x1c.
pub fn copy_encounter_zone(dst18: &mut u32, dst1c: &mut u32, src: Option<(u32, u32)>, log: &mut SeamLog) {
    if let Some((a, b)) = src {
        note(log, "copy_base".into());
        *dst18 = a;
        *dst1c = b;
    }
}

// 004a7cd0: stream load, then if bit 23 of the stream flags word at +0x17
// is set, resolve the actor id through the lookup seam (0 stays 0).
pub fn load_stream_resolve_actor(stream_flags: u32, actor: &mut u32, lookup_result: u32, log: &mut SeamLog) {
    note(log, "call_0078c030(stream)".into());
    if (stream_flags >> 23) & 1 != 0 {
        if *actor != 0 {
            note(log, format!("lookup_form({})", *actor));
            *actor = lookup_result;
        } else {
            *actor = 0;
        }
    }
}

// 004a7e90: add the reference to the global list only when its base form
// exists, has type 0x16, and passes the flag-17 query.
pub fn maybe_add_reference(base: Option<(u8, bool)>, ref_id: u32, log: &mut SeamLog) {
    if let Some((type_id, flag17)) = base {
        if type_id == 0x16 && flag17 {
            note(log, format!("ref_list_add({ref_id})"));
        }
    }
}

// 004a8410: read state byte, set/clear bit 7 by `enabled`, write it back,
// then mark with 0x80000000. No-op for a null object.
pub fn set_object_state_bit7(object: Option<u8>, enabled: bool, log: &mut SeamLog) -> Option<u8> {
    let mut flags = object?;
    note(log, "state_query".into());
    if enabled {
        flags |= 0x80;
    } else {
        flags &= 0x7f;
    }
    note(log, format!("state_write({flags})"));
    note(log, "mark(0x80000000)".into());
    Some(flags)
}

// 004a85e0: with own flag bit 1 set the record receives -1, else -2.
pub fn apply_extra_value(own_flags: u32, record_present: bool, log: &mut SeamLog) {
    if record_present {
        if own_flags & 2 != 0 {
            note(log, "extras_apply(-1)".into());
        } else {
            note(log, "extras_apply(-2)".into());
        }
    }
}

// 004a8560: early return on null ref; equal value without flag bit 1
// receives -1, otherwise the value itself.
pub fn apply_extra_value_guarded(ref_present: bool, value: i32, own98: i32, flags99: u8, log: &mut SeamLog) {
    if !ref_present {
        return;
    }
    if value == own98 && (flags99 & 2) == 0 {
        note(log, "extra_apply(-1)".into());
    } else {
        note(log, format!("extra_apply({value})"));
    }
}

// 004aa020: evaluate only when both the owned form and the input exist.
pub fn evaluate_owned_form(own_present: bool, input_present: bool, evaluate_result: bool) -> bool {
    let mut result = false;
    if own_present && input_present {
        result = evaluate_result;
    }
    result
}

// 004aa8e0: inequality test: cast failure, the emptiness query, a data
// memcmp, or a text compare (nonzero = differs) each make it return true.
pub fn record_differs(cast: Option<(bool, bool, bool)>) -> bool {
    // (is_empty_query, data_differs, text_differs)
    match cast {
        None => true,
        Some((empty, data_diff, text_diff)) => empty || data_diff || text_diff,
    }
}

// 004aafb0: inequality test over three memory regions (0x5c, 0x54, 0x40);
// the final result is the last memcmp's truth value.
pub fn form_differs(cast: Option<(bool, [u8; 4], [u8; 4], [u8; 4], [u8; 4], [u8; 4], [u8; 4])>) -> bool {
    match cast {
        None => true,
        Some((empty, a58, b58, ab4, bb4, a18, b18)) => {
            if empty {
                return true;
            }
            if a58 != b58 {
                return true;
            }
            if ab4 != bb4 {
                return true;
            }
            a18 != b18
        }
    }
}

// 004b2130: byte-swap the six u16 header fields in canon order
// 0x06, 0x08, 0x0a, 0x00, 0x02, 0x04 (array index = offset/2).
pub fn swap_header16(fields: &mut [u16; 6]) {
    for idx in [3usize, 4, 5, 0, 1, 2] {
        fields[idx] = fields[idx].swap_bytes();
    }
}

// 004b2340: when the file's current chunk is 'DNBO' (0x444e424f), read 12
// bytes into the bounds and swap them if the file is big-endian (the swap
// is the 004b2130 field order over the six u16 halves).
pub fn read_bounds_chunk(chunk_type: u32, big_endian: bool, read_data: [u16; 6], bounds: &mut [u16; 6], log: &mut SeamLog) {
    if chunk_type == 0x444e424f {
        note(log, "read_chunk(bounds,12)".into());
        *bounds = read_data;
        if big_endian {
            swap_header16(bounds);
        }
    }
}

// 004bc720: nested query: result defaults to 0; with the sub-object, the
// key is transformed first, then the sub query runs on it.
pub fn nested_lookup(sub_present: bool, transformed_key: i32, sub_result: i32, log: &mut SeamLog) -> i32 {
    let mut result = 0;
    if sub_present {
        note(log, "transform_key".into());
        note(log, format!("sub_query({transformed_key})"));
        result = sub_result;
    }
    result
}

// 004bfba0: compute the index only while the cached field is still 0,
// then set the changed flag.
pub fn ensure_computed_index(field2c: &mut u32, computed: u32, log: &mut SeamLog) {
    if *field2c == 0 {
        note(log, "compute_index".into());
        *field2c = computed;
        note(log, "set_flags(0x80000000)".into());
    }
}

// 004bfac0: store the value; if the previous anchor is nonzero and the
// unsigned difference exceeds the global threshold, update the anchor;
// always set the changed flag at the end.
pub fn store_timed_value(field24: &mut u32, anchor20: u32, anchor28: &mut u32, value: u32, threshold: u32, log: &mut SeamLog) {
    *field24 = value;
    if anchor20 != 0 {
        if value.wrapping_sub(anchor20) > threshold {
            *anchor28 = value;
        }
    }
    note(log, "set_flags(0x80000000)".into());
}

// 004ba6e0: indexed access with the canon guard: index 0xff or an empty
// collection yields the default; an in-range position uses the index
// directly (the canon compares the widened index against count and only
// then reduces modulo count — note the reduced value is written back to
// the local index, but the canon returns items[index] with that reduced
// index).
pub fn indexed_item_or_default(index: u8, count: u16, items: &[u32], default: u32) -> u32 {
    if index != 0xff && count != 0 {
        let mut idx = index as u32;
        let position = index as u16;
        if position >= count {
            idx = (index as u32) % (count as u32);
        }
        return items[idx as usize];
    }
    default
}

// 004bfb20: level scaling: below the minimum, either keep (match-PC flag)
// or raise to the minimum; at/above, scale the excess by the global
// factor and add the minimum back, all in u16 after the float math.
pub fn scale_level(global_level: u16, min_level: u16, match_pc_below: bool, factor: f32) -> u16 {
    let mut level = global_level;
    if level < min_level {
        if !match_pc_below {
            level = min_level;
        }
    } else {
        level = ((level - min_level) as f32 * factor + min_level as f32) as u16;
    }
    level
}
