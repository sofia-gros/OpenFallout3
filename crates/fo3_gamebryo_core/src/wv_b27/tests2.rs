use crate::wv_b27::m2::*;

#[test]
fn appends() {
    let mut array = StrArray { size: 0, max_size: 0, grow_by: 4, values: vec![] };
    let mut ev = vec![];
    append_viewer(&mut array, &|| 42, &mut ev);
    assert_eq!(ev, vec!["base_reset", "grow", "insert"]);
    assert_eq!(array.values, vec![42]);
    assert_eq!(array.max_size, 4);
    let mut ev = vec![];
    append_clear(&mut array, &|| 43, &mut ev);
    assert_eq!(ev, vec!["base_clear", "insert"]);
    let mut ev = vec![];
    append_release(&mut array, &|| 44, &mut ev);
    assert_eq!(ev[0], "base_release");
}

#[test]
fn points_and_lookups() {
    let bp = box_points_init([1.0, 2.0, 3.0]);
    assert_eq!(bp.head, 0);
    assert_eq!(bp.a[7], [1.0, 2.0, 3.0]);
    assert_eq!(lookup_word(false, &|| panic!("acq"), &|_| panic!("lk")), 0);
    assert_eq!(lookup_byte(true, &|| 5, &|h| h + 1), 6);
}

#[test]
fn mesh_build() {
    let mut ev = vec![];
    let (verts, colors) = box_mesh_build([2.0, 4.0, 6.0], Some([1.0, 0.0, 0.0, 1.0]), &mut ev);
    assert_eq!(verts[0], [1.0, 2.0, 3.0]);
    assert_eq!(verts[7], [-1.0, -2.0, -3.0]);
    assert_eq!(colors.unwrap()[3], [1.0, 0.0, 0.0, 1.0]);
    let mut ev = vec![];
    let (_, colors) = box_mesh_build([1.0; 3], None, &mut ev);
    assert!(colors.is_none());
}

#[test]
fn worker_and_tick() {
    let mut ev = vec![];
    let state = worker_construct(true, &mut ev);
    assert_eq!(state.count, 10);
    assert!(state.data.iter().all(|d| *d == -1));
    assert_eq!(state.task, Some(0));
    let mut ev = vec![];
    let state = worker_construct(false, &mut ev);
    assert_eq!(state.task, None);
    let mut g = TickGlobals { field_a: 150, counter: 1, value: 9 };
    let mut ev = vec![];
    global_tick(&mut g, &mut ev);
    assert_eq!(g.field_a, 100);
    assert_eq!(g.counter, 0);
    assert_eq!(ev, vec!["object_method_zero", "object_update", "resize_100", "global_callback"]);
}

#[test]
fn pick() {
    let mut ev = vec![];
    random_pick(4, &[10, 11, 12, 13], false, 1, 2.0, 7, 8, &mut ev);
    // f = 0.5, index = 2
    assert_eq!(ev, vec![("dispatch_b", 12, 7, 8)]);
    let mut ev = vec![];
    random_pick(0, &[], true, 1, 2.0, 7, 8, &mut ev);
    assert_eq!(ev, vec![("dispatch_a", 0, 7, 8)]);
    // f*n == n clamps down
    let mut ev = vec![];
    random_pick(4, &[10, 11, 12, 13], true, 2, 2.0, 0, 0, &mut ev);
    assert_eq!(ev, vec![("dispatch_a", 13, 0, 0)]);
}
