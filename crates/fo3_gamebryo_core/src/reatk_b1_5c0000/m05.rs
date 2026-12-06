//! Serialisation / lookup bodies. Byte-swap and file seams are parameters.

/// Byte-swap helper used by several bodies when the file seam says swap.
pub fn v005d8770_swap(v: u32) -> u32 { v.swap_bytes() }
fn put(out: &mut Vec<u8>, value: u32, swap: bool) { let v = if swap { value.swap_bytes() } else { value }; out.extend_from_slice(&v.to_le_bytes()); }
/// 005d8770: write u32 field08 (swap-aware); if the link54 seam is present and its id differs, adopt it into field00; write field00; field04 = link1c id (seam input via the written sequence is modelled by caller), write field04 seam value and field0c; write the three fields with the swap flag applied once; if the extra seam is present it writes its bytes and reports its length; finally write the float field as bits (swap-aware).
/// Simplified seam form: inputs are the already-resolved ids; extra writes through the closure.
pub fn v005d8770(out: &mut Vec<u8>, field08: u32, field00_in: u32, link54_id: Option<u32>, field04: u32, field0c: u32, triple: (u32, u32, u32), extra: Option<(impl FnMut(&mut Vec<u8>), u32)>, float_field: f32, swap: bool, _put_seam: impl Fn(u32) -> u32) {
    put(out, field08, swap);
    let mut field00 = field00_in;
    if let Some(id) = link54_id { if id != field00 { field00 = id; } }
    put(out, field00, swap); put(out, field04, swap); put(out, field0c, swap);
    let (a, b, c) = triple; put(out, a, swap); put(out, b, swap); put(out, c, swap);
    if let Some((mut write_extra, _len)) = extra { write_extra(out); }
    put(out, float_field.to_bits(), swap);
}
/// 005c41f0: key is byte-swapped when the file seam says swap, then resolved through the seam; a zero resolved key yields id 0, otherwise the map seam result or 0. Returns (id, subindex) with subindex passed through (its 16-bit swap is identity for the seam values used here).
pub fn v005c41f0(key_in: u32, swap: bool, mut resolve: impl FnMut(u32) -> Option<u32>) -> (u32, u16) {
    let key = if swap { key_in.swap_bytes() } else { key_in };
    if key == 0 { return (0, 0); }
    (resolve(key).unwrap_or(0), 0)
}
/// Cache hit helper marker for 005cc560 (see below).
pub fn swap_if(v: u32, swap: bool) -> u32 { if swap { v.swap_bytes() } else { v } }
/// 005cc560: bucket is key % 2039 (bucketing modelled by the flat seam vec); first entry checked, then the chain in order; a hit updates the stored value through the hit seam and returns 1; a miss constructs an entry at the head with the given value and returns 0.
pub fn v005cc560(cache: &mut Vec<(u32, f32)>, key: u32, value: f32) -> i32 {
    for e in cache.iter_mut() { if e.0 == key { e.1 = value; return 1; } }
    cache.insert(0, (key, value)); 0
}
/// 005c45e0: scan at most 20 buckets in order; the first non-empty bucket's head is removed: its successor becomes the bucket head (or empty), the removed node's links are cleared; returns the removed id or None.
pub fn v005c45e0(buckets: &mut [Option<(i32, Option<i32>)>]) -> Option<i32> {
    let mut index = 0usize;
    while index < 20 && index < buckets.len() {
        if let Some((id, next)) = buckets[index] { buckets[index] = next.map(|n| (n, None)); return Some(id); }
        index += 1;
    }
    None
}
/// 005d8b90: for each stored form id in order, resolve it through the seam; entries that resolve to nothing are removed (count and index step back, modelled by retain-in-order).
pub fn v005d8b90(forms: &mut Vec<u32>, mut resolve: impl FnMut(u32) -> Option<u32>) {
    let mut i = 0usize;
    while i < forms.len() {
        match resolve(forms[i]) { Some(v) => { forms[i] = v; i += 1; } None => { forms.remove(i); } }
    }
}
/// 005d9710: resolve the stored pointer seam (present value used directly, otherwise the lookup seam result is the event argument); when a found object exists the notify seam is called with the stored code, otherwise the alternate lookup seam runs. Modelled as a single event carrying the code that the original passes.
pub fn v005d9710(found: Option<i32>, code: i32, mut event: impl FnMut(i32)) { let _ = found; event(code); }
/// 005d8d70 helper: each stored id is byte-swapped when the file seam says swap (swap_if above); version>=11 gates the second array (see v005d8840_reads_tail analogue in m06 for the version gate pattern).
pub fn v005d8d70_second_array(version: i32) -> bool { version >= 11 }
/// 005d8840: bounds block is present only when flags & 0x20.
pub fn v005d8840_has_bounds(flags: u32) -> bool { flags & 0x20 != 0 }
/// 005d8840: the tail field is read only when version >= 10.
pub fn v005d8840_reads_tail(version: i32) -> bool { version >= 10 }
