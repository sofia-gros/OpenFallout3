//! VV-101 batch 3: parameter forwarding, save/load bodies, chunk loaders
//! and misc 9-17 line bodies. Same wv-f4a seam style as m1/m2.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004ace40 / 004aced0 / 004acf50: three owners building a five-float
// parameter block from their fields (each in its own field order) and
// forwarding it REVERSED (p4, p3, p2, p1, p0) after the four head args.
pub fn forward_params_reversed(log: &mut SeamLog, head: (f32, f32, f32, i32), params: [f32; 5]) {
    note(
        log,
        format!(
            "call_004abfa0({},{},{},{},{},{},{},{},{})",
            head.0, head.1, head.2, head.3, params[4], params[3], params[2], params[1], params[0]
        ),
    );
}

// 004a5150: cast seam; on success base copy, a 0x34-byte block copy from
// source+0x74, then field 0x70.
pub fn copy_block_and_field(dst_block: &mut [u8; 0x34], dst70: &mut u32, src: Option<([u8; 0x34], u32)>, log: &mut SeamLog) {
    if let Some((block, f70)) = src {
        note(log, "copy_base".into());
        note(log, "memcpy(0x74,0x34)".into());
        *dst_block = block;
        *dst70 = f70;
    }
}

// 004b4550: cast seam returns nonzero handle; on success field 0x178 is
// copied BEFORE the base copy call.
pub fn copy_field_before_base(dst178: &mut u32, cast_ok: bool, src178: u32, log: &mut SeamLog) {
    if cast_ok {
        *dst178 = src178;
        note(log, "copy_base".into());
    }
}

// 004aa870: cast seam; on success base copy, fields 0x9c, 0xa0, 0x04, then
// the text assign from the source text with length flag 0.
pub fn copy_record_with_text(dst: &mut (u32, u32, u32), dst_text: &mut String, src: Option<(u32, u32, u32, String)>, log: &mut SeamLog) {
    if let Some((f9c, fa0, f04, text)) = src {
        note(log, "copy_base".into());
        dst.0 = f9c;
        dst.1 = fa0;
        dst.2 = f04;
        note(log, format!("text_assign({text},0)"));
        *dst_text = text;
    }
}

// 004a6d90: two cast seams; only with both present: if the actor's first
// base entry exists, is not disabled, and Apply succeeds -> true; else if
// the second base entry exists -> delegate with all five arguments.
pub fn actor_apply_or_delegate(
    target_cast: bool,
    actor_cast: bool,
    first_entry: bool,
    actor_disabled: bool,
    apply_result: bool,
    second_entry: bool,
    args: (i32, i32, i32, i32, i32),
    log: &mut SeamLog,
) -> bool {
    if target_cast && actor_cast {
        if first_entry && !actor_disabled && apply_result {
            return true;
        }
        if second_entry {
            note(log, format!("call_004b2430({},{},{},{},{})", args.0, args.1, args.2, args.3, args.4));
            return true;
        }
    }
    false
}

// 004adc60: shader init: CRT call, four sub-part inits in canon order,
// the MANM tag call, then InitPasses whose result is returned.
pub fn init_shader(init_passes_result: bool, field84: u32, log: &mut SeamLog) -> bool {
    note(log, "call_00b874f0".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_init".into());
    note(log, "sub68_init".into());
    note(log, format!("call_00455710(0x4d414e4d,{field84})"));
    note(log, "init_passes".into());
    init_passes_result
}

// 004b3db0: forward the target, then if bit 2 of the target flags byte at
// +0x17 is set, pass this record's text to the target with 0.
pub fn forward_target_maybe_text(flags17: u32, text: &str, log: &mut SeamLog) {
    note(log, "call_00454370(target)".into());
    let mut flags = flags17;
    flags >>= 2;
    if (flags as u8) & 1 != 0 {
        note(log, format!("target_text({text},0)"));
    }
}

// 004b3df0: base stream load; if bit 2 of the stream flags is set, read a
// 0x104 buffer from the stream and assign it to field 0x34 with flag 0.
pub fn load_stream_maybe_name(stream_flags: u32, buffer_text: &str, field34: &mut String, log: &mut SeamLog) {
    note(log, "call_00454390(stream)".into());
    if ((stream_flags >> 2) as u8) & 1 != 0 {
        note(log, "stream_read_buffer".into());
        note(log, format!("field34_assign({buffer_text},0)"));
        *field34 = buffer_text.to_string();
    }
}

// 004bfc70: base stream load; bit 1 reads one byte (discarded); the top
// bit reads either 0x10 bytes into field 0x20 (kind >= 8) or 8 bytes into
// a scratch buffer.
pub fn load_stream_timed(stream_flags: u32, kind: u32, field20: &mut [u8; 16], data16: [u8; 16], data8: [u8; 8], log: &mut SeamLog) {
    note(log, "call_00454390(reader)".into());
    if ((stream_flags >> 1) as u8) & 1 != 0 {
        note(log, "reader_read(tmp,1)".into());
    }
    if stream_flags & 0x8000_0000 != 0 {
        if kind >= 8 {
            note(log, "reader_read(field20,0x10)".into());
            *field20 = data16;
        } else {
            let _ = data8;
            note(log, "reader_read(buf,8)".into());
        }
    }
}

// 004b7d60: resolve the reference; only a base form of type 0x1c whose
// bit 23 is clear proceeds; then the global player's high process must
// exist with process-mode != 4 for the SetRef call.
pub fn maybe_set_player_ref(ref_present: bool, base_type: u8, bit23: bool, process_mode: Option<i32>, log: &mut SeamLog) {
    if ref_present && base_type == 0x1c && !bit23 {
        if let Some(mode) = process_mode {
            if mode != 4 {
                note(log, "player_set_ref".into());
            }
        }
    }
}

// 004a52b0: kind switch selecting among three global string constants
// (seam-supplied, in canon case order 0, 1, 2); other kinds yield null.
pub fn settings_string_for_kind(kind: i32, constants: [Option<&'static str>; 3]) -> Option<&'static str> {
    match kind {
        0 => constants[0],
        1 => constants[1],
        2 => constants[2],
        _ => None,
    }
}

// 004a6250: constructor: two base vtable pointers are reseated (seam
// tokens), typeID = 0x23, flags Reset, then four Set calls in order.
pub fn construct_type23(type_id: &mut u32, log: &mut SeamLog) {
    note(log, "reseat_vptr_base1".into());
    note(log, "reseat_vptr_base2".into());
    *type_id = 0x23;
    note(log, "flags_reset".into());
    note(log, "flags_set(0xa4d,true)".into());
    note(log, "flags_set(0x60000000,false)".into());
    note(log, "flags_set(0x10000000,true)".into());
    note(log, "flags_set(0x80000000,false)".into());
}

// 004a66c0: cast seam; base copy, sub-record copy from source+0xa4, field
// 0xbc, then a 0x44-byte memcpy from source+0x60.
pub fn copy_form_with_block(dst_block: &mut [u8; 0x44], dst_bc: &mut u32, src: Option<([u8; 0x44], u32)>, log: &mut SeamLog) {
    if let Some((block, bc)) = src {
        note(log, "copy_base".into());
        note(log, "sub_a4_copy_from".into());
        *dst_bc = bc;
        note(log, "memcpy(0x60,0x44)".into());
        *dst_block = block;
    }
}

// 004aa330: if bit 3 of flags08 is clear: three component inits in order
// (0x88, 0x3c, 0x90), then the flag call with true.
pub fn init_components_if_bit3_clear(flags08: u32, log: &mut SeamLog) {
    let mut flags = flags08;
    flags >>= 3;
    if (flags as u8) & 1 == 0 {
        note(log, "comp88_init(this)".into());
        note(log, "comp3c_init(this)".into());
        note(log, "comp90_init(this)".into());
        note(log, "call_00454240(true)".into());
    }
}

// 004ba440: same bit-3 gate on a volatile-read flags word at +0x08, with
// a single component init at +0x54 and the flag call with 1.
pub fn init_component54_if_bit3_clear(flags08: u32, log: &mut SeamLog) {
    let shifted = flags08 >> 3;
    if shifted & 1 == 0 {
        note(log, "sub54_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004ab750: if not disabled: with a debris pointer, resolve it through
// the id pair (register id, then look the pointer back up); the flag call
// with true runs regardless inside the outer gate.
pub fn resolve_debris(disabled: bool, debris: &mut u32, resolved: u32, log: &mut SeamLog) {
    if !disabled {
        if *debris != 0 {
            note(log, "register_id(debris,-1)".into());
            note(log, "lookup_ptr(debris)".into());
            *debris = resolved;
        }
        note(log, "call_00454240(true)".into());
    }
}

// 004a5c80: if not resolved: with a nonzero water id, register and look
// it back up; if the water is still null, fall back to the global
// default water; then the flag call with 1.
pub fn resolve_water(resolved_flag: bool, water: &mut u32, looked_up: u32, default_water: u32, log: &mut SeamLog) {
    if !resolved_flag {
        if *water != 0 {
            note(log, "register_id(water,-1)".into());
            note(log, "lookup_ptr(water)".into());
            *water = looked_up;
        }
        if *water == 0 {
            *water = default_water;
        }
        note(log, "call_00454240(1)".into());
    }
}

// 004ae080: point from the global table: default result first; indices
// 1..=0x28 read entry x/y through the setting-value seam and compute
// z = (scale - 1.0) * setting(entry.z), all f32.
pub fn table_point(index: u32, scale: f32, default: [f32; 3], entry: Option<[f32; 3]>) -> [f32; 3] {
    let mut result = default;
    if index.wrapping_sub(1) <= 0x27 {
        if let Some(e) = entry {
            result[0] = e[0];
            result[1] = e[1];
            result[2] = (scale - 1.0) * e[2];
        }
    }
    result
}

// 004ae130: scalar from the global table: 0 default; indices 1..=0x28
// read the entry pointer; a null pointer reads the shared scratch global
// (which the canon first stores 0.0 into), else the pointee field at +4.
pub fn table_scalar(index: u32, entry: Option<Option<f32>>, scratch: &mut f32) -> f32 {
    let mut result = 0.0f32;
    if index.wrapping_sub(1) <= 0x27 {
        if let Some(e) = entry {
            match e {
                Some(v) => result = v,
                None => {
                    *scratch = result;
                    result = *scratch;
                }
            }
        }
    }
    result
}

// 004b4480 / 004b65e0 / 004b4d10 family: editor init gated on flag bit 3;
// when the biped-slot field (+0x70 subfield +0x04) is zero, emit the
// MASTERFILE warning naming the record, then init the parts in canon
// order and finish with the flag call.
// 004b4480 (armor, 2 parts):
pub fn init_armor(flag3: bool, biped_zero: bool, name: &str, log: &mut SeamLog) {
    if !flag3 {
        if biped_zero {
            note(log, format!("warn(MASTERFILE: Armor '{name}' needs to have biped slots selected in the editor.)"));
        }
        note(log, "part14c_init(this)".into());
        note(log, "part70_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004b65e0 (clothing, 4 parts):
pub fn init_clothing(flag3: bool, biped_zero: bool, name: &str, log: &mut SeamLog) {
    if !flag3 {
        if biped_zero {
            note(log, format!("warn(MASTERFILE: Clothing '{name}' needs to have biped slots selected in the editor.)"));
        }
        note(log, "part3c_init(this)".into());
        note(log, "part48_init(this)".into());
        note(log, "part144_init(this)".into());
        note(log, "part68_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004b99a0: flag-3 gate, four part inits in order 0x68, 0x84, 0x3c, 0x9c.
pub fn init_four_parts(flag3: bool, log: &mut SeamLog) {
    if !flag3 {
        note(log, "part68_init(this)".into());
        note(log, "part84_init(this)".into());
        note(log, "part3c_init(this)".into());
        note(log, "part9c_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004bfec0: save: begin; with the global big-endian flag, swap the data
// record before and after the raw write; finish returns the seam result.
pub fn save_form_data(big_endian: bool, data_swapped: &mut bool, finish_result: bool, log: &mut SeamLog) -> bool {
    note(log, "save_begin".into());
    if big_endian {
        *data_swapped = !*data_swapped;
        note(log, "data_swap".into());
    }
    note(log, "write_raw(data)".into());
    if big_endian {
        *data_swapped = !*data_swapped;
        note(log, "data_swap".into());
    }
    note(log, "save_finish".into());
    finish_result
}

// 004a4830: create a debris-data entry: null text, zero type, or empty
// text yields null; otherwise allocate, set type, set text, set flag,
// register, and return the entry token (allocator seam).
pub fn create_data_entry(entry_type: u8, text: Option<&str>, flag: u8, created: u32, log: &mut SeamLog) -> Option<u32> {
    if text.is_none() || entry_type == 0 || text.map(|t| t.is_empty()).unwrap_or(true) {
        return None;
    }
    note(log, "alloc_entry".into());
    note(log, format!("entry_type={entry_type}"));
    note(log, format!("entry_set_text({})", text.unwrap()));
    note(log, format!("entry_flag={flag}"));
    note(log, "register_entry".into());
    Some(created)
}

// 004a51a0: inequality: cast failure or the emptiness query -> true; a
// 0x34-block memcmp difference -> true; else field 0x70 inequality.
pub fn block_record_differs(cast: Option<(bool, bool, bool)>) -> bool {
    // (empty_query, block_differs, field70_differs)
    match cast {
        None => true,
        Some((empty, block_diff, f70_diff)) => {
            if empty {
                return true;
            }
            if block_diff {
                return true;
            }
            f70_diff
        }
    }
}

// 004a6730: inequality over a 0x44 block, a sub-record Differs query and
// field 0xbc, in order.
pub fn form_record_differs(cast: Option<(bool, bool, bool, bool)>) -> bool {
    match cast {
        None => true,
        Some((empty, block_diff, sub_differs, bc_diff)) => {
            if empty {
                return true;
            }
            if block_diff {
                return true;
            }
            if sub_differs {
                return true;
            }
            bc_diff
        }
    }
}

// 004b0930: inequality: value 0xb8 first, then a 24-byte block at 0x9c,
// then value 0xb4.
pub fn owner_record_differs(cast: Option<(bool, bool, bool, bool)>) -> bool {
    match cast {
        None => true,
        Some((empty, b8_diff, block_diff, b4_diff)) => {
            if empty {
                return true;
            }
            if b8_diff {
                return true;
            }
            if block_diff {
                return true;
            }
            b4_diff
        }
    }
}

// 004a5320: three conditional forwards to the global registrar: own path
// (tag query with `this`), the holder notification, and the global
// object's texture path (tag query still with `this`).
pub fn forward_path_updates(path_len: usize, holder: bool, global_texture_len: Option<usize>, a: i32, b: i32, tag_result: u32, log: &mut SeamLog) {
    if path_len > 0 {
        note(log, format!("register(this,{a},{b},{tag_result},1,0,0)"));
    }
    if holder {
        note(log, format!("holder_notify({a},{b})"));
    }
    if let Some(len) = global_texture_len {
        if len > 0 {
            note(log, format!("register(texture,{a},{b},{tag_result},1,0,0)"));
        }
    }
}

// 004bd190: like 004a5320 but the own-name call passes 0 as the tag, the
// text call is gated on flag bit 2 and uses the this-0xcc base, and two
// holders are notified in order.
pub fn forward_name_updates(name_len: usize, flags34: u32, text_len: usize, holder1: bool, holder2: bool, a: i32, b: i32, tag_result: u32, log: &mut SeamLog) {
    if name_len > 0 {
        note(log, format!("register(name,{a},{b},0,1,0,0)"));
    }
    if flags34 & 4 != 0 {
        if text_len > 0 {
            note(log, format!("register(text,{a},{b},{tag_result},1,0,0)"));
        }
    }
    if holder1 {
        note(log, format!("holder_notify({a},{b})"));
    }
    if holder2 {
        note(log, format!("holder2_notify({a},{b})"));
    }
}

// 004b74c0: lock check: null/not-actor -> false; no lock or lock flag
// bit 0 clear -> true; the player interacting or holding the key (or,
// with fallback, the global key) -> true; else false.
pub fn can_actor_unlock(actor: Option<bool>, lock: Option<(u8, bool)>, is_player_interacting: bool, has_key: bool, fallback: bool, has_global_key: bool, found: &mut u32, log: &mut SeamLog) -> bool {
    match actor {
        None => return false,
        Some(false) => return false,
        Some(true) => {}
    }
    let (flags, has_key_obj) = match lock {
        None => return true,
        Some(v) => v,
    };
    if flags & 1 == 0 {
        return true;
    }
    if is_player_interacting {
        return true;
    }
    if has_key_obj {
        note(log, "actor_find_item(key,0,1,0,&found)".into());
        if has_key {
            return true;
        }
    }
    if fallback {
        note(log, "actor_find_item(global_key,0,1,0,&found)".into());
        if has_global_key {
            return true;
        }
    }
    let _ = found;
    false
}

// 004ba570: constructor storing four ints and the count, then allocating
// and copying count 12-byte elements and count 4-byte elements.
pub fn construct_array_record(fields: &mut [i32; 4], count_out: &mut u32, count: u32, src12: &[[u8; 12]], src4: &[[u8; 4]], dst12: &mut Vec<[u8; 12]>, dst4: &mut Vec<[u8; 4]>, values: [i32; 4]) {
    *fields = values;
    *count_out = count;
    *dst12 = src12[..count as usize].to_vec();
    *dst4 = src4[..count as usize].to_vec();
}

// 004bd400: destroy three sub-objects in order, free the data pointer if
// present, then zero pointer, capacity (u16 at +0x206) and count (+0x204)
// in canon order: pointer, capacity, count.
pub fn destroy_buffer_record(data: &mut u32, capacity: &mut u16, count: &mut u32, log: &mut SeamLog) {
    note(log, "sub18c_fn1".into());
    note(log, "sub1a4_fn1".into());
    note(log, "sub1bc_fn1".into());
    if *data != 0 {
        note(log, format!("heap_free({})", *data));
    }
    *data = 0;
    *capacity = 0;
    *count = 0;
}

// 004bfcf0: load from source; if the source flag word has the top bit,
// zero the four fields 0x20..0x2c.
pub fn load_target_clear_if_flagged(fields: &mut [u32; 4], source_flags: u32, log: &mut SeamLog) {
    note(log, "load_0078c030(src)".into());
    if source_flags & 0x8000_0000 != 0 {
        *fields = [0; 4];
    }
}

// 004a3080: drain the list: while count > 0, remove the head, decrement,
// and free it when present and owned; then count = 0 and the bounds are
// reset to (+FLT_MAX, +FLT_MAX, -FLT_MAX, -FLT_MAX) in field order
// minX, minY, maxX, maxY.
pub fn drain_owned_list(count: &mut i32, heads: &[u32], owns: bool, bounds: &mut [f32; 4], log: &mut SeamLog) {
    let mut i = 0usize;
    while *count > 0 {
        let item = heads.get(i).copied().unwrap_or(0);
        i += 1;
        note(log, "remove_head".into());
        *count -= 1;
        if item != 0 && owns {
            note(log, format!("heap_free({item})"));
        }
    }
    *count = 0;
    bounds[0] = f32::MAX;
    bounds[1] = f32::MAX;
    bounds[2] = -f32::MAX;
    bounds[3] = -f32::MAX;
}

// 004a62e0: byte-swap the ten u32 header fields at offsets
// 00,04,08,0c,18,1c,20,2c,30,34 (array index = offset/4, length 14).
pub fn swap_header32(fields: &mut [u32; 14]) {
    for idx in [0usize, 1, 2, 3, 6, 7, 8, 11, 12, 13] {
        fields[idx] = fields[idx].swap_bytes();
    }
}

// 004a7e20: float list push-head semantics: a zero value does nothing; a
// nonzero current item is first moved into a new node linked at head;
// then the item becomes the new value.
pub fn float_list_add(item: &mut f32, head: &mut Vec<f32>, value: f32) {
    if value != 0.0 {
        if *item != 0.0 {
            head.insert(0, *item);
        }
        *item = value;
    }
}

// 004a8460: counter byte increment-or-zero through the counter's get/set
// pair, then mark the form changed. Null form does nothing.
pub fn bump_counter(form_present: bool, current: u8, increment: bool, log: &mut SeamLog) -> Option<u8> {
    if !form_present {
        return None;
    }
    note(log, "counter_get".into());
    let v = if increment { current.wrapping_add(1) } else { 0 };
    note(log, format!("counter_set({v})"));
    note(log, "set_flags(0x80000000)".into());
    Some(v)
}

// 004bfbd0: timed-form expiry: the global singleton itself or a zero
// count -> true; flag bit 0 -> false; a zero timestamp or an age not
// exceeding the global threshold -> false; otherwise true.
pub fn timed_form_expired(is_global_singleton: bool, count: u32, flags: u32, timestamp: u32, now: u32, threshold: u32, log: &mut SeamLog) -> bool {
    let mut result = true;
    if is_global_singleton || count == 0 {
    } else if flags & 1 != 0 {
        result = false;
    } else {
        if timestamp == 0 {
            result = false;
        } else {
            note(log, "global_time_query".into());
            if now.wrapping_sub(timestamp) <= threshold {
                result = false;
            }
        }
    }
    result
}

// 004b27e0: destroy a linked node list: repeatedly take the head node,
// call its slot-4 destroy with 1 when the head is still set, advance to
// the node's next; afterwards zero the three head fields in order
// 0x00, 0x04, 0x08.
pub fn destroy_node_list(nodes: &[(u32, usize)], fields: &mut [u32; 3], log: &mut SeamLog) {
    // nodes: (node_id, next_index) with usize::MAX as null link, head = index 0 chain via fields[2] count modelled by caller
    let mut current: Option<usize> = if nodes.is_empty() { None } else { Some(0) };
    while let Some(i) = current {
        let (id, next) = nodes[i];
        note(log, format!("node_slot4_destroy({id},1)"));
        current = if next == usize::MAX { None } else { Some(next) };
    }
    fields[0] = 0;
    fields[1] = 0;
    fields[2] = 0;
}
