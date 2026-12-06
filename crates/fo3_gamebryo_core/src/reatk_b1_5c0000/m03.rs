//! List / map traversal bodies. Callees are seam closures; call order matches the original.

/// 005c26e0: destroy each element in order, then if data present free it through the seam (log marker 100+count), then clear data/capacity/count.
pub fn v005c26e0(data: &mut Vec<i32>, count: &mut u32, capacity: &mut u32, mut destroy: impl FnMut(i32), mut free: impl FnMut(i32, i32)) {
    let items: Vec<i32> = data.clone();
    for v in &items { destroy(*v); }
    if !data.is_empty() { free(0, *count as i32); }
    data.clear(); *capacity = 0; *count = 0;
}
/// 005c26a0: slot item gets reset(0), then the element-destroy seam, then the remove seam (index,1). Events: (index,0),(index,999),(index,1) where 999 marks the destroy seam.
pub fn v005c26a0(index: i32, mut event: impl FnMut(i32, i32)) { event(index, 0); event(index, 999); event(index, 1); }
/// 005c2740: find seam first; only when index != -1: reset(0), destroy seam, remove seam (index,1), in that order.
pub fn v005c2740(value: i32, mut find: impl FnMut(i32) -> i32, mut event: impl FnMut(i32, i32)) { let index = find(value); if index != -1 { event(index, 0); event(index, 999); event(index, 1); } }
/// 005ccbc0: null head -> false with empty outputs. Otherwise count the chain, size both outputs (seam side effect), then fill records reversed and edges reversed for index>0.
pub fn v005ccbc0(nodes: Option<&[(i32, i32)]>) -> (bool, Vec<i32>, Vec<i32>) {
    let Some(nodes) = nodes else { return (false, Vec::new(), Vec::new()); };
    let count = nodes.len();
    let mut records = vec![0; count];
    let mut edges = vec![0; count.saturating_sub(1)];
    let mut index = count as i32 - 1;
    for (rec, edge) in nodes { records[index as usize] = *rec; if index > 0 { edges[(index - 1) as usize] = *edge; } index -= 1; }
    (true, records, edges)
}
/// 005c6180: same reversed fill as 005ccbc0 but the chain walk is a do-while (head already checked non-null).
pub fn v005c6180(nodes: Option<&[(i32, i32)]>) -> (bool, Vec<i32>, Vec<i32>) { v005ccbc0(nodes) }
/// 005dc150: null head -> false. Otherwise count, size a to count and b to count-1, then fill a reversed and b[j-1] for j>0 while walking.
pub fn v005dc150(nodes: Option<&[(i32, i32)]>) -> (bool, Vec<i32>, Vec<i32>) { v005ccbc0(nodes) }
/// 005d9910: base seam runs (not modelled); when disabled, iterate the container from its begin seam and clear each value through the seam, in iteration order.
pub fn v005d9910(enabled: bool, values_in_order: Vec<i32>, mut clear: impl FnMut(i32)) { if !enabled { for v in values_in_order { clear(v); } } }
/// 005da2c0: if the map seam finds the key: erase seam (event 700), then if enabled call the found-value seam (event = found value), then update seam (event 1). No find -> no events.
pub fn v005da2c0(key: u32, enabled: bool, mut find: impl FnMut(u32) -> Option<i32>, mut event: impl FnMut(i32)) {
    if let Some(found) = find(key) { event(700); if enabled { event(found); } event(1); }
}
/// 005d9b20: first lookup by the item id in the owner map; on miss return None. On hit, treat the found value as a map and look up key; return the item only when found.
pub fn v005d9b20(id: u32, key: u32, mut first: impl FnMut(u32) -> Option<i32>, mut second: impl FnMut(i32, u32) -> Option<i32>) -> Option<i32> {
    let map = first(id)?; second(map, key)
}
/// 005d9f10: null -> None. Flag bit0 set: group lookup seam maps the item to a new value (returned as (1, seam(original id))). Otherwise the direct seam result is returned unchanged.
pub fn v005d9f10(item: Option<(u32, i32)>, mut seam: impl FnMut(i32) -> i32) -> Option<(u32, i32)> {
    let (flags, id) = item?;
    if flags & 1 != 0 { Some((flags, seam(id))) } else { Some((flags, id)) }
}
