//! Expectations derived from the ledger traces alone, written before the
//! m04 implementations.
use fo3_gamebryo_core::b109_m04::*;
use fo3_gamebryo_core::b109_prelude::Mem;

// Line 655 linear interpolation: factor*(end-start)+start.
#[test]
fn lerp_cases() {
    assert_eq!(lerp(0.5, 2.0, 6.0), 4.0);
    assert_eq!(lerp(0.0, 2.0, 6.0), 2.0);
    assert_eq!(lerp(1.0, 2.0, 6.0), 6.0);
}

// Line 654 quintic with seam constants 6 and 15: at x=1 the value is
// 6-15+10 = 1; at x=0 it is 0; at x=2 it is 192-240+80 = 32.
#[test]
fn quintic_cases() {
    assert_eq!(evaluate_quintic(1.0, 6.0, 15.0), 1.0);
    assert_eq!(evaluate_quintic(0.0, 6.0, 15.0), 0.0);
    assert_eq!(evaluate_quintic(2.0, 6.0, 15.0), 32.0);
}

// Line 663 state result mapping: kind 0 -> 3, kind 6 -> 1, anything
// else -> 4.
#[test]
fn state_result_cases() {
    let params = [0i32, 0, 7, 0];
    assert_eq!(get_state_result(&params, &|_| 0), 3);
    assert_eq!(get_state_result(&params, &|_| 6), 1);
    assert_eq!(get_state_result(&params, &|_| 2), 4);
}

// Line 624: the ushort at +0x48 zero-extends.
#[test]
fn get_ushort_field_case() {
    let mut o = Mem::new(0x50);
    o.set_u16(0x48, 0xbeef);
    assert_eq!(get_ushort_field(&o), 0xbeef);
}

// Line 668 statistics: two present meshes accumulate; a missing mesh is
// skipped; materials/other/meshes copy from the owner fields.
#[test]
fn accumulate_statistics_case() {
    let meshes = vec![
        Some(MeshInfo { triangles: 10, vertices: 20, bytes: 100 }),
        None,
        Some(MeshInfo { triangles: 1, vertices: 2, bytes: 3 }),
    ];
    let mut stats = Statistics::default();
    accumulate_statistics(&meshes, 3, 7, 9, &mut stats);
    assert_eq!(stats.triangles, 11);
    assert_eq!(stats.vertices, 22);
    assert_eq!(stats.bytes, 103);
    assert_eq!(stats.materials, 7);
    assert_eq!(stats.other, 9);
    assert_eq!(stats.meshes, 3);
}

// Line 642 pop front node: returns the head node's value at +8, the
// head advances to the next node; when the list empties the head is
// restored from the field at +0xac.
#[test]
fn pop_front_node_case() {
    // arena nodes are handles 1 and 2 (index+1); node layout: next at
    // +0 (handle), value at +8.
    let mut n1 = Mem::new(0x10);
    n1.set_ptr(0, 2);
    n1.set_i32(8, 111);
    let mut n2 = Mem::new(0x10);
    n2.set_ptr(0, 0);
    n2.set_i32(8, 222);
    let mut arena = vec![Mem::new(0x10), n1, n2];
    let mut o = Mem::new(0x100);
    o.set_ptr(0xc0, 1);
    o.set_ptr(0xac, 9);
    assert_eq!(pop_front_node(&mut o, &mut arena), 111);
    assert_eq!(o.ptr_at(0xc0), 2);
    assert_eq!(pop_front_node(&mut o, &mut arena), 222);
    assert_eq!(o.ptr_at(0xc0), 9);
}
