//! Linked-list counting bodies and the count-minus-filtered family.
//! Lists are modelled as slices of optional payloads in walk order; the
//! head element itself is part of the walk, exactly as in canon where
//! the walk starts at the embedded head node.

/// Canon: return 1 when the item exists and its form's type byte equals
/// 0x28, otherwise 0.
pub fn item_form_type_is_0x28(item: Option<u8>) -> i32 {
    if let Some(t) = item {
        if t == 0x28 {
            return 1;
        }
    }
    0
}

/// Canon: count the list nodes whose value is present, walking from the
/// head node to the end.
pub fn count_present_values<T>(nodes: &[Option<T>]) -> i32 {
    let mut result = 0i32;
    for node in nodes {
        if node.is_some() {
            result += 1;
        }
    }
    result
}

/// Shared canon shape of the filtered-count family: resolve the trait
/// id once (cache slot; the resolver is called with the trait name and
/// the default -1), count present nodes, then subtract the tile's trait
/// value truncated to unsigned.
pub fn count_minus_filtered<T, R: FnMut(&str, i32) -> i32, G: FnMut(i32) -> f32>(
    cache: &mut Option<i32>,
    trait_name: &str,
    nodes: &[Option<T>],
    mut resolve: R,
    mut tile_value: G,
) -> u32 {
    let id = match *cache {
        Some(v) => v,
        None => {
            let v = resolve(trait_name, -1);
            *cache = Some(v);
            v
        }
    };
    let mut count = 0u32;
    for node in nodes {
        if node.is_some() {
            count += 1;
        }
    }
    count.wrapping_sub(tile_value(id) as u32)
}

/// Canon (trait name is the literal "_num_filtered"): filtered count of
/// the first list owner.
pub fn filtered_count_a<T, R: FnMut(&str, i32) -> i32, G: FnMut(i32) -> f32>(
    cache: &mut Option<i32>,
    nodes: &[Option<T>],
    resolve: R,
    tile_value: G,
) -> u32 {
    count_minus_filtered(cache, "_num_filtered", nodes, resolve, tile_value)
}

/// Canon (trait name comes from a shared string constant): filtered
/// count of the second list owner.
pub fn filtered_count_b<T, R: FnMut(&str, i32) -> i32, G: FnMut(i32) -> f32>(
    cache: &mut Option<i32>,
    trait_name: &str,
    nodes: &[Option<T>],
    resolve: R,
    tile_value: G,
) -> u32 {
    count_minus_filtered(cache, trait_name, nodes, resolve, tile_value)
}

/// Canon (trait name is the literal "_num_filtered", signed result):
/// filtered count of the third list owner.
pub fn filtered_count_c<T, R: FnMut(&str, i32) -> i32, G: FnMut(i32) -> f32>(
    cache: &mut Option<i32>,
    nodes: &[Option<T>],
    resolve: R,
    tile_value: G,
) -> i32 {
    count_minus_filtered(cache, "_num_filtered", nodes, resolve, tile_value) as i32
}

/// Canon (trait name is the literal "_num_filtered"): filtered count of
/// the fourth list owner.
pub fn filtered_count_d<T, R: FnMut(&str, i32) -> i32, G: FnMut(i32) -> f32>(
    cache: &mut Option<i32>,
    nodes: &[Option<T>],
    resolve: R,
    tile_value: G,
) -> i32 {
    count_minus_filtered(cache, "_num_filtered", nodes, resolve, tile_value) as i32
}

/// Canon: all seventeen slots must be present for the owner to be
/// ready.
pub fn all_seventeen_slots_present(slots: &[bool; 17]) -> bool {
    for i in 0..17 {
        if !slots[i] {
            return false;
        }
    }
    true
}

/// Canon: scan sixteen slots writing the running index into the out
/// parameter; the first empty slot returns false with the index left
/// at that slot, a full array returns true with the index at 16.
pub fn first_empty_slot(slots: &[bool; 16], index: &mut i32) -> bool {
    *index = 0;
    while *index < 16 {
        if !slots[*index as usize] {
            return false;
        }
        *index += 1;
    }
    true
}

/// Canon: histogram the bytes below 32 into thirty-two counters, then
/// return the largest counter (later counters win ties, which does not
/// change the maximum value).
pub fn max_low_byte_count(data: &[u8]) -> u32 {
    let mut maximum: u8 = 0;
    let mut counts = [0u8; 32];
    for &b in data {
        if b < 32 {
            counts[b as usize] = counts[b as usize].wrapping_add(1);
        }
    }
    for i in 0..32 {
        if maximum <= counts[i] {
            maximum = counts[i];
        }
    }
    maximum as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn predicate_and_count() {
        assert_eq!(item_form_type_is_0x28(Some(0x28)), 1);
        assert_eq!(item_form_type_is_0x28(Some(0x10)), 0);
        assert_eq!(item_form_type_is_0x28(None), 0);
        let nodes = vec![Some(1), None, Some(2), Some(3)];
        assert_eq!(count_present_values(&nodes), 3);
    }

    #[test]
    fn filtered_count_resolves_once() {
        let calls = Cell::new(0);
        let mut cache = None;
        let nodes = vec![Some(1), None, Some(2), Some(3), Some(4)];
        let v = filtered_count_a(&mut cache, &nodes, |name, dflt| {
            calls.set(calls.get() + 1);
            assert_eq!(name, "_num_filtered");
            assert_eq!(dflt, -1);
            77
        }, |id| { assert_eq!(id, 77); 1.9 });
        assert_eq!(v, 3);
        let v2 = filtered_count_a(&mut cache, &nodes, |_, _| panic!("must be cached"), |_| 0.0);
        assert_eq!(v2, 4);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn slots_and_histogram() {
        let mut s = [true; 17];
        assert!(all_seventeen_slots_present(&s));
        s[16] = false;
        assert!(!all_seventeen_slots_present(&s));
        let mut idx = -1;
        let full = [true; 16];
        assert!(first_empty_slot(&full, &mut idx));
        assert_eq!(idx, 16);
        let mut part = [true; 16];
        part[5] = false;
        assert!(!first_empty_slot(&part, &mut idx));
        assert_eq!(idx, 5);
        assert_eq!(max_low_byte_count(&[1, 1, 1, 2, 2, 65, 0]), 3);
        assert_eq!(max_low_byte_count(&[]), 0);
    }
}
