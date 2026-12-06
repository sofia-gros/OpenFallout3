use crate::common::*;
use crate::g1a::*;
use crate::g1b::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1e::*;

fn step(tag: u32) -> Step { Step { chunk: Chunk { tag, ..Default::default() }, has_next: true } }
fn last_step(tag: u32) -> Step { Step { chunk: Chunk { tag, ..Default::default() }, has_next: false } }

#[test]
fn swap_families() {
    let mut w = vec![0x01020304u32, 0xA0B0C0D0];
    swap_a1220(&mut w);
    assert_eq!(w, vec![0x04030201, 0xD0C0B0A0]);
    swap_a1220(&mut w); // involution
    assert_eq!(w, vec![0x01020304, 0xA0B0C0D0]);

    let mut w = vec![0x11223344u32; 10];
    swap_bfe50(&mut w);
    assert!(w.iter().all(|&x| x == 0x44332211));
    let mut w = vec![0x11223344u32; 13];
    swap_a4b50(&mut w);
    assert!(w.iter().all(|&x| x == 0x44332211));
}

#[test]
fn swap_skips_and_order() {
    // ab230: all 21 swapped (order quirk is value-invisible but count-checked)
    let mut w = vec![0x01020304u32; 21];
    swap_ab230(&mut w);
    assert!(w.iter().all(|&x| x == 0x04030201));
    // bbcf0: indices 0,3,8,9,10 stay; index 1 swaps
    let mut w = vec![0x01020304u32; 34];
    swap_bbcf0(&mut w);
    for i in [0usize, 3, 8, 9, 10] { assert_eq!(w[i], 0x01020304, "idx {i}"); }
    for i in [1usize, 2, 4, 11, 33] { assert_eq!(w[i], 0x04030201, "idx {i}"); }
    // abb60: index 0 and 61 (offset 244) stay; 1 and 76 swap
    let mut w = vec![0x01020304u32; 77];
    swap_abb60(&mut w);
    assert_eq!(w[0], 0x01020304);
    assert_eq!(w[61], 0x01020304);
    assert_eq!(w[1], 0x04030201);
    assert_eq!(w[76], 0x04030201);
}

#[test]
fn bf8b0_traces() {
    let mut ev = Vec::new();
    let mut f = 0xDEADu32;
    save_node_field(&mut f, Some((0xAAAA, 0xBBBB)), false, &mut ev);
    assert_eq!(f, 0xAAAA);
    assert_eq!(ev.len(), 3);
    // absent node: field overwritten with 0 at the end
    let mut f = 0x1234u32;
    save_node_field(&mut f, None, true, &mut ev);
    assert_eq!(f, 0);
}

#[test]
fn bc040_boundaries() {
    let mut ev = Vec::new();
    let mut w = Weapon { flags08: 0x08, form_id: 7, refs: [1; 13], value0f8: 5.0, value130: 5.0, flags12c: 0 };
    weapon_init(&mut w, &[true; 13], &[9; 13], true, &mut ev);
    assert!(ev.is_empty()); // initialized bit set: immediate return
    let mut w = Weapon { flags08: 0, form_id: 7, refs: [0; 13], value0f8: 0.0, value130: -1.0, flags12c: 0 };
    weapon_init(&mut w, &[true; 13], &[9; 13], true, &mut ev);
    assert_eq!(w.value0f8, 1.0);
    assert_eq!(w.value130, 1.0);
    assert_eq!(w.flags12c, 2);
    // NaN and positive stay
    let mut w = Weapon { flags08: 0, form_id: 7, refs: [0; 13], value0f8: f32::NAN, value130: 1e-30, flags12c: 0 };
    weapon_init(&mut w, &[true; 13], &[9; 13], false, &mut ev);
    assert!(w.value0f8.is_nan());
    assert_eq!(w.value130, 1e-30);
    // failed lookup zeroes the slot and logs an error
    let mut refs = [0u32; 13]; refs[0] = 0x1234;
    let mut w = Weapon { flags08: 0, form_id: 7, refs, value0f8: 1.0, value130: 1.0, flags12c: 0 };
    let mut ev2 = Vec::new();
    weapon_init(&mut w, &[false; 13], &[9; 13], false, &mut ev2);
    assert_eq!(w.refs[0], 0);
    assert!(ev2.iter().any(|e| e.contains("projectile")));
}

#[test]
fn b5010_type_and_data() {
    let mut a = Armor::default();
    let mut ev = Vec::new();
    assert!(!load_armor(&mut a, 0x17, 20, false, &[], &mut ev));
    assert!(!load_armor(&mut a, 0x19, 20, false, &[], &mut ev));
    assert!(load_armor(&mut a, 0x18, 20, false, &[], &mut ev));
    // DATA size test boundaries: diff 1 / 2 / 3
    for (diff, expect_read) in [(1u32, false), (2, true), (3, false)] {
        let mut a = Armor::default();
        let mut ev = Vec::new();
        let s = Step { chunk: Chunk { tag: 0x41544144, chunk_size: 10 + diff, consumed: 10, value16: 0x1234, ..Default::default() }, has_next: false };
        load_armor(&mut a, 0x18, 20, false, &[s], &mut ev);
        assert_eq!(ev.iter().any(|e| e == "read:data-rating"), expect_read, "diff {diff}");
    }
    // DATA + swap: in-case swap then post-loop swap = net identity on rating
    let mut a = Armor::default();
    let mut ev = Vec::new();
    let s = Step { chunk: Chunk { tag: 0x41544144, chunk_size: 2, consumed: 0, value16: 0x1234, ..Default::default() }, has_next: false };
    load_armor(&mut a, 0x18, 20, true, &[s], &mut ev);
    assert_eq!(a.rating, 0x1234);
    // DATA size-fail + swap: only the post-loop swap applies (pre-run cross-check #1)
    let mut a = Armor::default();
    let mut ev = Vec::new();
    a.rating = 0x1234;
    let s = last_step(0x41544144);
    load_armor(&mut a, 0x18, 20, true, &[s], &mut ev);
    assert_eq!(a.rating, 0x3412);
}

#[test]
fn b5010_bmdt_versions() {
    for (ver, legacy) in [(10u16, true), (11, false), (12, false)] {
        let mut a = Armor::default();
        let mut ev = Vec::new();
        let s = Step { chunk: Chunk { tag: 0x54444d42, value: 0x00FF_1234, block_hi: 0x77, ..Default::default() }, has_next: false };
        load_armor(&mut a, 0x18, ver, false, &[s], &mut ev);
        if legacy {
            assert_eq!(a.part_mask, 0x1234);
            assert_eq!(a.biped_byte, 0xFF & 0xEF);
        } else {
            assert_eq!(a.part_mask, 0x00FF_1234);
        }
    }
    // has_next=false stops the loop
    let mut a = Armor::default();
    let mut ev = Vec::new();
    load_armor(&mut a, 0x18, 20, false, &[last_step(0x444e424f), step(0x444e424f)], &mut ev);
    assert_eq!(ev.iter().filter(|e| *e == "read-bounds").count(), 1);
}

#[test]
fn b4780_type_and_end() {
    let mut a = ArmorB::default();
    let mut ev = Vec::new();
    assert!(!load_armor_b(&mut a, 0x5f, 20, false, &[], &mut ev));
    assert!(!load_armor_b(&mut a, 0x61, 20, false, &[], &mut ev));
    assert!(load_armor_b(&mut a, 0x60, 20, false, &[], &mut ev));
    assert_eq!(a.type_byte, 0x18);
    // DATA has no case here but the post-loop swap still fires
    let mut a = ArmorB::default();
    a.rating = 0x1234;
    let mut ev = Vec::new();
    load_armor_b(&mut a, 0x60, 20, true, &[last_step(0x41544144)], &mut ev);
    assert_eq!(a.rating, 0x3412);
}

#[test]
fn b6740_type_equip_and_bmdt() {
    let mut a = Clothing::default();
    let mut ev = Vec::new();
    assert!(!load_clothing(&mut a, 0x19, 20, false, &[], &mut ev));
    assert!(!load_clothing(&mut a, 0x1b, 20, false, &[], &mut ev));
    // equip cast: 0x8000_0000 -> i32::MIN (canon static_cast<int>)
    let s = Step { chunk: Chunk { tag: 0x50595445, value: 0x8000_0000, ..Default::default() }, has_next: false };
    assert!(load_clothing(&mut a, 0x1a, 20, false, &[s], &mut ev));
    assert_eq!(a.equip_type, i32::MIN);
    // BMDT version boundary
    let mut a = Clothing::default();
    let mut ev = Vec::new();
    let s = Step { chunk: Chunk { tag: 0x54444d42, value: 0x0010_00AA, ..Default::default() }, has_next: false };
    load_clothing(&mut a, 0x1a, 10, false, &[s], &mut ev);
    assert_eq!(a.part_mask, 0x00AA);
    assert_eq!(a.biped_flags, 0x10 & !0x10u8);
}
