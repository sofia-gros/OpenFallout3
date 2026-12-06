// 0057dd70: reset an animated value holder.
pub struct ResetHolder {
    pub value: i32, pub state: i32, pub first: i32, pub second: i32,
    pub initial: f32, pub current: f32, pub scale: f32, pub elapsed: f32,
    pub flags: u32, pub has_a: bool, pub has_b: bool,
}
pub fn reset_0057dd70(h: &mut ResetHolder, v: i32, choice: bool, player_state: &mut i32,
                      calls: &mut Vec<&'static str>) {
    h.value = v;
    if choice { h.second = v; h.first = 0; } else { h.first = v; h.second = 0; }
    h.flags &= !8u32;
    h.elapsed = 0.0;
    h.state = 0;
    h.scale = 1.0;
    h.current = h.initial;
    *player_state = 0;
    h.flags = (h.flags & !1u32) | 2;
    calls.push("self_update_0057d5c0");
    if h.has_a { calls.push("a_reset_00576050"); }
    if h.has_b { calls.push("b_reset_00578190"); }
}
// 00568690: owner -> child -> result -> detail -> value. Canon dereferences a
// null result when owner/child is null (undefined behaviour, not reproduced);
// the model returns None on that path (see MAPPING.md).
pub fn chain_value_00568690(owner_present: bool, child: Option<Option<Option<u32>>>) -> Option<u32> {
    if !owner_present { return None; }
    let result = child.flatten();
    match result { Some(detail) => detail, None => None }
}
// 0057fea0: scoped TLS-like flag set to 33, restored on exit (modelled by the
// caller-visible log); body runs only when data, enabled and sink are present.
pub fn apply_0057fea0(data_scale: Option<f32>, enabled: bool, sink_present: bool,
                      divisor: f64, log: &mut Vec<String>) -> Option<f32> {
    log.push("scope_set_33".into());
    let out = if let (Some(mut scale), true, true) = (data_scale, enabled, sink_present) {
        log.push("transform_apply".into());
        scale = (scale as f64 / divisor) as f32;
        log.push(format!("sink_call_scale_{scale}"));
        scale = (scale as f64 * divisor) as f32;
        Some(scale)
    } else { None };
    log.push("scope_restore".into());
    out
}
// 00569670: update all children when the first child's owner state is nonzero.
pub fn update_group_00569670(count: u16, children: &[Option<bool>], first_owner_state: Option<i32>,
                             updated: &mut Vec<usize>) {
    if count == 0 { return; }
    let first = match children.first() { Some(Some(_)) => true, _ => return };
    let _ = first;
    let st = first_owner_state.unwrap_or(0);
    if st == 0 { return; }
    for i in 0..(count as usize) {
        if children.get(i).copied().flatten().is_some() { updated.push(i); }
    }
}
// 0057a400: kind-selected constant, discarded for a table lookup when the
// signed count at +0x2F0 is positive. Table base +0x60, row stride 16 bytes
// (4 dwords), kind scaled by 4 bytes.
pub fn lookup_0057a400(kind: i32, category: i32, count: i32, table: &dyn Fn(i32, i32) -> u32) -> u32 {
    let addend: u32 = if kind == 1 { 0x009B_9B9B } else if kind == 3 { 0x001C_140F }
        else { 0x005B_4B46u32.wrapping_add(if kind != 0 { 0xFFFF_FFFFu32 & 0x0011_0E0D } else { 0 }) };
    if count <= 0 { return addend; }
    let mut slot = category;
    if slot >= count { slot = 0; }
    table(slot, kind)
}
// 0057a490: when flag 0x200 set and the source pointer is non-null, publish
// source_byte / divisor into the shared float and clear the flag.
pub fn fade_value_0057a490(flag_bits: &mut u32, source_byte: Option<u8>, divisor: f32,
                           shared: &mut f32) -> f32 {
    if (*flag_bits & 0x200) != 0 {
        if let Some(b) = source_byte {
            *shared = (b as f32) / divisor;
            *flag_bits &= !0x200u32;
        }
    }
    *shared
}
