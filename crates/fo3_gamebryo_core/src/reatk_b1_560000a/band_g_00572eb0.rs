// 0x00572eb0: process a leaving entry; returns the removal path taken.
pub fn process_leaving_entry(
    has_link: bool,
    has_other: bool,
    list_empty: bool,
    map_keys: &[u64],
    key: u64,
    gate: bool,
    events: &mut Vec<String>,
) -> &'static str {
    if has_link {
        events.push("link_update".into());
    }
    if has_other {
        events.push("splash".into());
        events.push("clear_bit_80".into());
    }
    if has_link {
        events.push("relink".into());
    }
    events.push("deactivate".into());
    let mut remove = true;
    if list_empty {
        for &k in map_keys {
            if key != 0 && k == key {
                remove = false;
                break;
            }
        }
    }
    if remove {
        if gate {
            events.push("remove_a".into());
            "a"
        } else {
            events.push("remove_b".into());
            "b"
        }
    } else {
        "kept"
    }
}
