//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c04.rs
use crate::reatk_b1_420000c::chain::Chain;

#[cfg(test)]
#[path = "c04_tests.rs"]
mod tests;

/// 0x0043cc40: walk the list; at an empty node (no next and no item,
/// supplied per node in `empty`) return at once; otherwise, when the
/// item's check passes, run its action.
pub fn process_list(chain: &Chain, empty: &[bool],
                    check: &mut dyn FnMut(u32) -> bool,
                    act: &mut dyn FnMut(u32)) {
    for (idx, &item) in chain.items.iter().enumerate() {
        if empty.get(idx).copied().unwrap_or(false) { return; }
        if check(item) { act(item); }
    }
}

/// 0x0042cd20: look the key (read from the source at +0x2b0, modelled as
/// the `key` argument) up in the map. When missing, create the task from
/// (source id 0 in this model, a3, a5), re-read the key, and insert; on
/// successful insert apply a4 and start the task, on failure clear the
/// result to 0. Returns the resulting task id (0 = none).
pub fn get_or_create_task(key: i32, a3: i32, a4: i32, a5: i32,
                          find: &mut dyn FnMut(i32) -> Option<u32>,
                          create: &mut dyn FnMut(i32, i32, i32) -> u32,
                          insert: &mut dyn FnMut(i32, u32) -> bool,
                          event: &mut dyn FnMut(&str)) -> u32 {
    let mut result = find(key);
    if result.is_none() {
        let created = create(0, a3, a5);
        if insert(key, created) {
            event(&format!("apply:{a4}"));
            event("start");
            result = Some(created);
        } else {
            result = Some(0);
        }
    }
    result.unwrap_or(0)
}

/// 0x0043ea90: return the `occurrence`-th (0-based) list item whose key
/// (per-item key array, aligned with the chain) equals `key`; the walk
/// stops at the first null item.
pub fn find_nth(chain: &Chain, keys: &[i32], key: i32, mut occurrence: u32) -> Option<u32> {
    for (idx, &item) in chain.items.iter().enumerate() {
        if item == 0 { break; }
        if keys[idx] == key {
            if occurrence == 0 { return Some(item); }
            occurrence -= 1;
        }
    }
    None
}

/// 0x0043cc80: when the object is null, return none. Otherwise walk the
/// list: stop at the first node whose value is null; compare the object
/// against value+0x20 with the compare seam; on equality (compare == 0 in
/// the original, modelled as `equal` returning true) return the value.
pub fn find_by_compare(object: Option<u32>, chain: &Chain,
                       equal: &mut dyn FnMut(u32, u32) -> bool) -> Option<u32> {
    let obj = object?;
    for &value in &chain.items {
        if value == 0 { break; }
        if equal(obj, value + 0x20) { return Some(value); }
    }
    None
}
