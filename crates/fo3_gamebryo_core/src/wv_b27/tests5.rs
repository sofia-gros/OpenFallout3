use crate::wv_b27::m5::*;
use std::cell::Cell;

#[test]
fn noise() {
    let mut tables = NoiseTables::default();
    let seed = Cell::new(0i32);
    let mut rand = || {
        let n = seed.get();
        seed.set(n + 37);
        n % 1000
    };
    let v1 = noise_1d(&mut tables, 0.5, &mut rand, 0.25, 4096.0);
    assert!(tables.initialized);
    assert_eq!(tables.perm[256], tables.perm[0]);
    assert_eq!(tables.perm[513], tables.perm[257]);
    // deterministic with the same table state
    let v2 = noise_1d(&mut tables, 0.5, &mut rand, 0.25, 4096.0);
    assert_eq!(v1, v2);
    // at integer points f = 0 -> A = 0 and E = 0 -> 0
    let v3 = noise_1d(&mut tables, 3.0, &mut rand, 0.25, 4096.0);
    assert_eq!(v3, 0.0);
}

#[test]
fn holder() {
    let mut holder = Holder { thread: 11, handle10: 22, handle1c: 33, vtable: 0 };
    let mut ev = vec![];
    holder_destroy(&mut holder, 1, &mut ev);
    assert_eq!(holder.vtable, 0xE89A64);
    assert_eq!(ev, vec![("suspend_thread", 11), ("close_handle", 11), ("close_handle", 33), ("close_handle", 22), ("free_self", 0)]);
    let mut ev = vec![];
    holder_destroy(&mut holder, 2, &mut ev);
    assert_eq!(ev.len(), 4);
}

#[test]
fn reset_and_add() {
    let mut fields = ResetFields::default();
    let mut ev = vec![];
    field_reset(&mut fields, [0; 3], &mut ev);
    assert_eq!(fields.unk00, 0xE8B984);
    assert_eq!(fields.unk0c, 3000);
    let mut list = RefListState { capacity: 1, used: 0, grow: 4, slots: vec![None] };
    let mut ev = vec![];
    locked_list_add(&mut list, 9, &mut ev);
    assert_eq!(ev, vec!["lock_acquire", "inc_ref_temp", "inc_ref_store", "dec_ref_temp", "lock_release"]);
    assert_eq!(list.slots[0], Some(9));
    // displacing an existing slot emits dec_ref_old; resize when full
    let mut ev = vec![];
    locked_list_add(&mut list, 10, &mut ev);
    assert!(ev.contains(&"resize"));
    assert_eq!(list.used, 2);
}

#[test]
fn phases() {
    let mut state = PhaseState { field_d8: 5, count: 2, ..Default::default() };
    let mut ev = vec![];
    // no helper -> fallback
    assert!(three_phase(&mut state, false, &|| true, &|| panic!("g"), &|| 0, &|| 0, &|| panic!("b"), &[], &|_| 0, &|_| false, &|_| 0, &|| panic!("v"), &mut ev));
    // helper path: d8 >= threshold_a (3) -> b true; items dispatched via v19; helper lookup resolves item 2 in later loops
    let mut ev = vec![];
    assert!(three_phase(&mut state, true, &|| panic!("fb"), &|| true, &|| 3, &|| 10, &|| true, &[1, 2], &|_| 7, &|_| true, &|r| r, &|| panic!("v20"), &mut ev));
    assert!(ev.contains(&("item_v19", 1)));
    assert!(ev.contains(&("item_v19", 2)));
    // the helper lookup resolves both items in the later loops, so
    // neither receives the v20/v27 dispatch
    assert!(!ev.iter().any(|e| e.0 == "item_v20" || e.0 == "item_v27"));
    // state field 2 aborts
    let mut state2 = PhaseState { field_d8: 0, field_28c: 2, count: 1, ..Default::default() };
    let mut ev = vec![];
    assert!(!three_phase(&mut state2, true, &|| panic!("fb"), &|| true, &|| 3, &|| 10, &|| panic!("b"), &[1], &|_| 0, &|_| false, &|_| 0, &|| true, &mut ev));
}

#[test]
fn factories_and_material() {
    let mut ev = vec![];
    assert_eq!(factory_plain(&mut ev), 1);
    assert_eq!(factory_zeroed(&mut ev), (1, 0, 0));
    let seams = MaterialSeams {
        slot30: &|_| false,
        exact_a: &|_| panic!("a"),
        has_parent_world: &|_| panic!("w"),
        modifiers: &|_| panic!("m"),
        exact_b: &|_| panic!("b"),
        field3c: &|_| panic!("f"),
        root: &|_| panic!("r"),
        lookup: &|_| panic!("l"),
        slot0c: &|_| 0,
        child_count: &|_| panic!("c"),
        child_at: &|_, _| panic!("ca"),
    };
    let mut ev = vec![];
    assert!(!material_check(0, 0, &seams, &mut ev));
    assert!(material_check(5, 0, &seams, &mut ev));
    // slot30 + exact_a + world + matching modifier -> lookup decides
    let seams2 = MaterialSeams {
        slot30: &|_| true,
        exact_a: &|_| true,
        has_parent_world: &|_| true,
        modifiers: &|_| vec![8],
        exact_b: &|_| true,
        field3c: &|_| 3,
        root: &|_| 0,
        lookup: &|t| t == 3,
        slot0c: &|_| panic!("s"),
        child_count: &|_| panic!("c"),
        child_at: &|_, _| panic!("ca"),
    };
    let mut ev = vec![];
    assert!(material_check(5, 0, &seams2, &mut ev));
    // no world -> log + false
    let seams3 = MaterialSeams { has_parent_world: &|_| false, ..seams2 };
    let mut ev = vec![];
    assert!(!material_check(5, 0, &seams3, &mut ev));
    assert_eq!(ev, vec!["log_no_world"]);
}
