// Tests for d16 (0x0043ede0), written from the trace before implementation.
// The prologue zeroes the 23 listed slots in order, then runs the two init
// calls. Each slotted form is looked up through the cast (or plainly for
// 0xe / 0x1f4); a miss creates it: set id, set editor id, optional name,
// optional texture path, the sink (registry or list), and changed = false.
// The 0x3c form is special: changed is set before the list add and the name
// map add, and an existing form whose list head differs is removed and
// re-added. The id table 100..139 is created the same way with its editor
// strings. The six value forms (0x35..0x3a) prepend and map-add, with 0x39
// taking the literal 1.0. Later-name entries create unconditionally for the
// non-empty slots (ids 0x168 + index). The 0x160 guard creates both 0x160
// and 0x161. The run ends with the v14 call. String contents and float
// constants are seams addressed by their source addresses.
use super::*;
use std::collections::HashMap;

fn world() -> BuiltinWorld {
    BuiltinWorld {
        slots: HashMap::new(),
        forms: HashMap::new(),
        list00c_item: 0,
        events: Vec::new(),
    }
}

fn seams() -> BuiltinSeams {
    BuiltinSeams {
        lookup_cast: Box::new(move |_id| None),
        lookup_plain: Box::new(move |_id| None),
        string_at: Box::new(move |addr| format!("s{addr:x}")),
        value_at: Box::new(move |_addr| 2.5),
    }
}

#[test]
fn empty_world_creates_all() {
    let mut w = world();
    create_builtin_forms(&mut w, &mut seams());
    // Slotted forms land in their slots.
    assert_eq!(w.slots.get(&0x0107_16a0), Some(&0x1f5));
    assert_eq!(w.slots.get(&0x0107_1644), Some(&0x1));
    assert_eq!(w.slots.get(&0x0106_cddc), Some(&0x63));
    assert_eq!(w.slots.get(&0x0106_cde0), Some(&0xe));
    // Editor strings come from the seam by address.
    let f = w.forms.get(&0x1f5).expect("form 0x1f5");
    assert_eq!(f.editor, "sdba018");
    assert_eq!(f.name.as_deref(), Some("sdba008"));
    assert!(!f.changed);
    // Table forms.
    assert!(w.forms.contains_key(&100));
    assert!(w.forms.contains_key(&139));
    assert_eq!(w.forms.get(&100).unwrap().editor, "sdb9d30");
    assert_eq!(w.forms.get(&139).unwrap().editor, "sdb9a24");
    // Value forms.
    assert_eq!(w.forms.get(&0x39).unwrap().value, Some(1.0));
    assert_eq!(w.forms.get(&0x35).unwrap().value, Some(2.5));
    assert_eq!(w.forms.get(&0x63).unwrap().value, Some(0.0));
    // Later names: only non-empty slots create (index 5 -> 0x16d).
    assert!(w.forms.contains_key(&0x16d));
    assert!(!w.forms.contains_key(&0x168));
    assert!(w.forms.contains_key(&0x184));
    // The 0x160 guard creates both.
    assert!(w.forms.contains_key(&0x160));
    assert!(w.forms.contains_key(&0x161));
    // Texture seam for the 0x15 form is the shared empty-path address.
    assert_eq!(
        w.forms.get(&0x15).unwrap().texture.as_deref(),
        Some("sdb3438")
    );
    // Flag form 0x1f4.
    assert_eq!(w.forms.get(&0x1f4).unwrap().flag, Some(0));
    // Ends with the v14 call; prologue zeroes come first.
    assert_eq!(w.events.first().map(|s| s.as_str()), Some("zero:1071644"));
    assert_eq!(w.events.last().map(|s| s.as_str()), Some("call_v14"));
}

#[test]
fn existing_forms_are_reused() {
    let mut w = world();
    let mut s = seams();
    s.lookup_cast = Box::new(move |id| if id == 0x1f5 { Some(0x1f5) } else { None });
    create_builtin_forms(&mut w, &mut s);
    assert_eq!(w.slots.get(&0x0107_16a0), Some(&0x1f5));
    assert!(!w.events.iter().any(|e| e == "create:501"));
    assert!(!w.forms.contains_key(&0x1f5));
}

#[test]
fn form3c_existing_with_different_head_is_relisted() {
    let mut w = world();
    w.list00c_item = 1234;
    let mut s = seams();
    s.lookup_cast = Box::new(move |id| if id == 0x3c { Some(0x3c) } else { None });
    create_builtin_forms(&mut w, &mut s);
    let rm = w.events.iter().position(|e| e == "list_remove:00c").unwrap();
    let add = w.events.iter().position(|e| e == "list_add:00c:60").unwrap();
    assert!(rm < add);
    assert_eq!(w.list00c_item, 0x3c);
}

#[test]
fn form3c_existing_with_same_head_untouched() {
    let mut w = world();
    w.list00c_item = 0x3c;
    let mut s = seams();
    s.lookup_cast = Box::new(move |id| if id == 0x3c { Some(0x3c) } else { None });
    create_builtin_forms(&mut w, &mut s);
    assert!(!w.events.iter().any(|e| e == "list_remove:00c"));
    assert!(!w.events.iter().any(|e| e == "list_add:00c:60"));
}
