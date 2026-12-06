// Tests for d10 (0x004348e0), written from the trace before implementation.
// A null reference returns at once. The v224 arm calls v308 and returns; the
// v220 arm calls v304 and returns. Then the clear call, the base type read,
// flag bit 5 and bit 11 early returns, and the prepare call unless skipped.
// The node comes from the object (attaching when not loaded) or from the
// fallback call; the object is then finished. Types 0x2c/0x2d hand the node
// to its owner. Other types run the cell/scene sequence in order, with the
// 0x23-with-bit-30 form skipping the cell attach pair, effect A preferred
// over effect B (cell state 5 or 6), and type 0x1e taking the base-activate
// arm instead of the scene place. The done call always follows. Without the
// settings bit, both animation calls run. Type 0x25 with a tree whose range
// bounds both exceed 200 (and the global function present) writes the cell
// height with the truncated scale product. The v100 arm runs the final call
// and, for a non-player reference, the sound call.
use super::*;

fn refr() -> RefAttach {
    RefAttach {
        id: 42,
        base_ty: 0x10,
        base_bit30: false,
        flags: 0,
        is_loaded: false,
        is_moving: false,
        byte_b: 0,
        has_3d: false,
        query2: false,
        v100: false,
        scale: 1.0,
        field0c: 7,
    }
}

fn seams() -> AttachSeams {
    AttachSeams {
        v224: Box::new(move |_r| false),
        v220: Box::new(move |_r| false),
        node_fallback: Box::new(move |_r| 0),
        node_owner: Box::new(move |_n| None),
        tree_cast: Box::new(move |_r| None),
        global_fn_present: false,
        is_player: false,
    }
}

fn cell() -> CellAttach {
    CellAttach {
        state: 0,
        count: 0,
    }
}

#[test]
fn v224_and_v220_early_arms() {
    let mut s = seams();
    s.v224 = Box::new(move |_r| true);
    let mut c = cell();
    let mut ev = Vec::new();
    attach_ref_to_cell(&mut ev, &mut s, Some(&refr()), &mut c, None, false, false);
    assert_eq!(ev, vec!["v308".to_string()]);

    let mut s = seams();
    s.v220 = Box::new(move |_r| true);
    let mut ev = Vec::new();
    attach_ref_to_cell(&mut ev, &mut s, Some(&refr()), &mut c, None, false, false);
    assert_eq!(ev, vec!["v304".to_string()]);
}

#[test]
fn flag_bits_return_after_clear() {
    let mut s = seams();
    let mut r = refr();
    r.flags = 1 << 5;
    let mut c = cell();
    let mut ev = Vec::new();
    attach_ref_to_cell(&mut ev, &mut s, Some(&r), &mut c, None, false, false);
    assert_eq!(ev, vec!["clear_ref".to_string()]);
    let mut r = refr();
    r.flags = 1 << 11;
    let mut ev = Vec::new();
    attach_ref_to_cell(&mut ev, &mut s, Some(&r), &mut c, None, false, false);
    assert_eq!(ev, vec!["clear_ref".to_string()]);
}

#[test]
fn main_path_full_sequence() {
    let mut s = seams();
    let mut r = refr();
    r.v100 = true;
    r.is_moving = true;
    let mut c = cell();
    let mut ev = Vec::new();
    attach_ref_to_cell(
        &mut ev,
        &mut s,
        Some(&r),
        &mut c,
        Some(ObjInfo { node: Some(55) }),
        false,
        false,
    );
    assert_eq!(
        ev,
        vec![
            "clear_ref",
            "prepare_ref",
            "attach_node:55",
            "obj_done",
            "cell_node",
            "scene_add:55",
            "scene_add2:55",
            "cell_attach",
            "ref_ready",
            "ref_post",
            "scene_place:55",
            "ref_done",
            "anim_a",
            "anim_b:4096",
            "ref_final",
            "sound:false:7",
        ]
    );
    assert_eq!(c.count, 1);
}

#[test]
fn owner_types_hand_node_to_owner() {
    let mut s = seams();
    s.node_owner = Box::new(move |_n| Some(99));
    let mut r = refr();
    r.base_ty = 0x2c;
    let mut c = cell();
    let mut ev = Vec::new();
    attach_ref_to_cell(
        &mut ev,
        &mut s,
        Some(&r),
        &mut c,
        Some(ObjInfo { node: Some(55) }),
        true,
        true,
    );
    assert_eq!(
        ev,
        vec![
            "clear_ref",
            "attach_node:55",
            "obj_done",
            "owner_attach:55",
            "ref_done",
        ]
    );
}

#[test]
fn tree_height_write() {
    let mut s = seams();
    s.global_fn_present = true;
    s.tree_cast = Box::new(move |_r| {
        Some(TreeInfo {
            lo: 250.0,
            hi: 300.0,
            scale: 2.0,
        })
    });
    let mut r = refr();
    r.base_ty = 0x25;
    r.scale = 10.0;
    let mut c = cell();
    let mut ev = Vec::new();
    attach_ref_to_cell(
        &mut ev,
        &mut s,
        Some(&r),
        &mut c,
        Some(ObjInfo { node: None }),
        true,
        true,
    );
    assert!(ev.contains(&"cell_height:20".to_string()));
}
