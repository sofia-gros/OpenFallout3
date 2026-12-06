//! Trait registration and id allocation over the name map, plus the
//! trait accessors and the numeric-trait tile search. Map and table
//! operations are named seams; the allocation rules are the behaviour.

use crate::b114::tile_values::is_special_name;

/// Registers a trait name/value pair: non-empty names go into the name map;
/// special names with values of at least 10000 raise the next-free counter
/// to value + 1 when it was not already above, and register the resolved
/// entry in the entity table when one exists.
pub struct RegistrationSeams<'a> {
    pub map_insert: &'a mut dyn FnMut(&str, i32),
    pub resolve_entry: &'a mut dyn FnMut(&str) -> Option<usize>,
    pub table_insert: &'a mut dyn FnMut(i32, usize),
}

pub fn register_trait(
    name: Option<&str>,
    value: i32,
    next_free: &mut i32,
    seams: &mut RegistrationSeams,
) {
    if let Some(name) = name {
        if !name.is_empty() {
            (seams.map_insert)(name, value);
            if is_special_name(Some(name.as_bytes())) == 1 && value >= 10000 {
                if *next_free <= value {
                    *next_free = value + 1;
                }
                if let Some(entry) = (seams.resolve_entry)(name) {
                    (seams.table_insert)(value, entry);
                }
            }
        }
    }
}

/// Allocates or finds a trait id: an existing map entry wins; otherwise a
/// requested id of -1 takes the next-free counter (post-increment); ids of
/// at least 10000 with special names register and return the id; anything
/// else yields i32::MIN.
pub fn allocate_trait_id(
    name: &str,
    mut id: i32,
    lookup: &mut dyn FnMut(&str, &mut i32) -> bool,
    next_free: &mut i32,
    register: &mut dyn FnMut(&str, i32),
) -> i32 {
    let mut found = 0i32;
    if lookup(name, &mut found) {
        return found;
    }
    if id == -1 {
        id = *next_free;
        *next_free += 1;
    }
    if id >= 10000 && is_special_name(Some(name.as_bytes())) == 1 {
        register(name, id);
        return id;
    }
    i32::MIN
}

/// Trait float/text/bool accessors over a lookup seam.
pub fn trait_float(lookup: &mut dyn FnMut(i32) -> Option<f32>, id: i32) -> f32 {
    lookup(id).unwrap_or(0.0)
}

pub fn trait_text<'a>(lookup: &mut dyn FnMut(i32) -> Option<&'a str>, id: i32) -> Option<&'a str> {
    lookup(id)
}

pub fn trait_bool(lookup: &mut dyn FnMut(i32) -> Option<f32>, id: i32) -> bool {
    match lookup(id) {
        Some(f) => f != 0.0,
        None => false,
    }
}

/// Finds the tile whose trait 0xfaa float equals the key converted to
/// float, scanning the linked tiles in order.
pub fn find_tile_by_numeric_trait(
    tiles: &[usize],
    nexts: &[Option<usize>],
    first: Option<usize>,
    trait_of: &mut dyn FnMut(usize, i32) -> Option<f32>,
    key: i32,
) -> Option<usize> {
    let mut current = first;
    if current.is_none() {
        return None;
    }
    let desired = key as f32;
    loop {
        let tile = current.unwrap();
        let _ = tiles;
        let field = trait_of(tile, 0xfaa);
        let value = field.unwrap_or(0.0);
        if value == desired {
            return Some(tile);
        }
        current = nexts[tile];
        if current.is_none() {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b114::tile_values::*;

    #[test]
    fn special_names() {
        assert_eq!(is_special_name(None), 0);
        assert_eq!(is_special_name(Some(b"")), 0);
        assert_eq!(is_special_name(Some(b"_x")), 1);
        assert_eq!(is_special_name(Some(b"&_x")), 1);
        assert_eq!(is_special_name(Some(b"&x")), 0);
        assert_eq!(is_special_name(Some(b"abc")), 0);
    }

    #[test]
    fn comparator_and_preferred() {
        assert_eq!(compare_pointed_ints(1, 2), -1);
        assert_eq!(compare_pointed_ints(2, 2), 0);
        assert_eq!(compare_pointed_ints(3, 2), 1);
        assert_eq!(preferred_field(5, 0), 5);
        assert_eq!(preferred_field(5, 9), 9);
        assert_eq!(optional_float(None), 0.0);
        assert_eq!(optional_float(Some(1.5)), 1.5);
    }

    #[test]
    fn resolve_numeric() {
        assert_eq!(resolve_numeric_value(1, &mut |_, _| None, &mut |_| 7), 0);
        assert_eq!(
            resolve_numeric_value(1, &mut |_, _| Some(vec![b'x']), &mut |_| 7),
            u32::MAX
        );
        assert_eq!(
            resolve_numeric_value(1, &mut |_, _| Some(b"x42".to_vec()), &mut |t| {
                assert_eq!(t, b"42");
                42
            }),
            42
        );
    }

    #[test]
    fn root_and_children() {
        let parents = vec![Some(1), Some(2), None, None];
        assert_eq!(effective_root(Some(0), &parents), Some(0 + 1));
        let flags = vec![0u8, 2, 1];
        let nexts = vec![Some(1), Some(2), None];
        assert!(!no_flagged_child(&flags, &nexts, Some(1)));
        assert!(!no_flagged_child(&flags, &nexts, Some(0)));
        let flags2 = vec![0u8, 2, 0];
        assert!(no_flagged_child(&flags2, &nexts, Some(0)));
    }

    #[test]
    fn fade_rules() {
        let entries = vec![ListEntry {
            id: 7,
            owner: 3,
            value: 55,
            from: 0.0,
            to: 1.0,
            start: 100,
            duration: 50.0,
            mode: 0,
            marker: (),
        }];
        assert!(list_has_entry(&entries, 3, 7));
        assert!(!list_has_entry(&entries, 4, 7));
        assert!(!fade_complete(&entries, 3, 7, 120));
        assert!(fade_complete(&entries, 3, 7, 150));
        assert!(fade_complete(&entries, 9, 9, 0));
        assert_eq!(list_value_for_key(&entries, 3, 7), 55);
        assert_eq!(list_value_for_key(&entries, 3, 8), 0);
    }

    #[test]
    fn menu_index_bounds() {
        let base = vec![10, 20, 30];
        assert_eq!(menu_at(&base, 3, 1000), None);
        assert_eq!(menu_at(&base, 3, 1002), Some(&20));
        assert_eq!(menu_at(&base, 2, 1003), None);
        assert_eq!(menu_at(&base, 60, 1060), None); // slot 59 out of base
    }

    #[test]
    fn allocate_id_rules() {
        let mut next_free = 10000;
        assert_eq!(
            allocate_trait_id("_a", -1, &mut |_, _| false, &mut next_free, &mut |_, _| {}),
            10000
        );
        assert_eq!(next_free, 10001);
        assert_eq!(
            allocate_trait_id("plain", -1, &mut |_, _| false, &mut next_free, &mut |_, _| {}),
            i32::MIN
        );
        assert_eq!(
            allocate_trait_id("x", 5, &mut |_, out| {
                *out = 777;
                true
            }, &mut next_free, &mut |_, _| {}),
            777
        );
    }
}
