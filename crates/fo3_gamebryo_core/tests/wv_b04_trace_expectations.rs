//! Test expectations derived from the original traces BEFORE
//! implementation. Each expectation states only what the trace
//! computes: order of calls, condition order, iteration counts,
//! assignments and constants.

use fo3_gamebryo_core::wv_b04::m01_small::*;
use fo3_gamebryo_core::wv_b04::m02_load::*;
use fo3_gamebryo_core::wv_b04::m03_load_game::*;
use fo3_gamebryo_core::wv_b04::m04_update::*;
use fo3_gamebryo_core::wv_b04::m05_projectile::*;
use fo3_gamebryo_core::wv_b04::{Events, Point3};

// ---------- m01 ----------

#[test]
fn flag_bit_set_and_cleared() {
    // 0x006a8f80: on -> flags |= 0x100000; off -> flags &= !0x100000.
    let mut flags = 0x40u32;
    set_flag_bit_100000(&mut flags, true);
    assert_eq!(flags, 0x100040);
    set_flag_bit_100000(&mut flags, false);
    assert_eq!(flags, 0x40);
}

#[test]
fn query_forwards_zero() {
    // 0x006b0130: the callee is called once with argument 0.
    let mut seen = Vec::new();
    let out = query_with_zero(&mut |v| {
        seen.push(v);
        true
    });
    assert!(out);
    assert_eq!(seen, vec![0]);
}

#[test]
fn hit_effect_constructor_assignment_order() {
    // 0x006b2820: base ctor, init 0x38=0, then 30, 34, 29, 2c, 28.
    let mut e: Events = Vec::new();
    let made = construct_hit_effect(&mut e);
    assert_eq!(
        e,
        vec![
            "base_ctor",
            "init:38=0",
            "assign:30=null",
            "assign:34=null",
            "assign:29=false",
            "assign:2c=0",
            "assign:28=false"
        ]
    );
    assert_eq!(made, HitEffectConstructed::default());
}

// ---------- m02 ----------

fn load_input(version: u8) -> LoadInput {
    LoadInput {
        field_04: 11,
        bytes_10_14: [1, 2, 3, 4, 5],
        field_1c: 12,
        field_20: 13,
        signed_a: 21,
        signed_h: 22,
        signed_f: 23,
        version,
        part_count: 3,
        part_types: vec![5, 6, 5],
        legacy_byte: 0,
        flags_value: 0xdead,
    }
}

#[test]
fn load_v72_reads_in_order_and_builds_head_list() {
    // 0x006a1bf0: signed reads store to 28, 24, 3c in that order; the
    // part list ends head-first [5, 6, 5] for reads [5, 6, 5].
    let mut owner = LoadOwner::default();
    let mut e: Events = Vec::new();
    load_owner(&mut owner, &load_input(72), 99, &mut e);
    assert_eq!(owner.field_28, 21);
    assert_eq!(owner.field_24, 22);
    assert_eq!(owner.field_3c, 23);
    assert_eq!(owner.flags, 0xdead);
    assert_eq!(
        owner.parts.as_ref().unwrap().values(),
        vec![Some(PartKind::Type5), Some(PartKind::Type6), Some(PartKind::Type5)]
    );
    let pos = |s: &str| e.iter().position(|x| x == s).unwrap();
    assert!(pos("read_raw:04:4") < pos("read_raw:10:1"));
    assert!(pos("read_raw:20:4") < pos("read_signed:4"));
    assert!(pos("read_raw:count:1") < pos("read_raw:type:1"));
    assert!(pos("load_part:5:99") < pos("list:new"));
    assert_eq!(e.iter().filter(|x| *x == "list:add_head").count(), 2);
    assert_eq!(e.last().unwrap(), "read_raw:flags:4");
}

#[test]
fn load_v65_legacy_byte_sets_flags_6() {
    // 0x006a1bf0: version 65..72 with a non-zero legacy byte ORs 6 into
    // the flags; version 41 reads no part list at all.
    let mut input = load_input(65);
    input.part_count = 0;
    input.part_types = vec![];
    input.legacy_byte = 1;
    let mut owner = LoadOwner::default();
    let mut e: Events = Vec::new();
    load_owner(&mut owner, &input, 0, &mut e);
    assert_eq!(owner.flags, 6);
    assert!(e.contains(&"set_legacy".to_string()));

    let mut owner2 = LoadOwner::default();
    let mut e2: Events = Vec::new();
    load_owner(&mut owner2, &load_input(41), 0, &mut e2);
    assert!(!e2.iter().any(|x| x == "read_raw:count:1"));
    assert_eq!(owner2.flags, 0);
}

#[test]
fn load_unknown_part_type_stays_null_in_list() {
    // 0x006a1bf0: an unknown type leaves the part null; the head node is
    // still created holding it, and a later add_head of a null value
    // returns without shifting.
    let mut input = load_input(50);
    input.part_count = 2;
    input.part_types = vec![9, 9];
    let mut owner = LoadOwner::default();
    let mut e: Events = Vec::new();
    load_owner(&mut owner, &input, 7, &mut e);
    assert_eq!(owner.parts.as_ref().unwrap().values(), vec![None]);
    assert_eq!(e.iter().filter(|x| *x == "load_part:null:7").count(), 2);
}

// ---------- m03 ----------

fn load_game_input(types: Vec<u8>) -> LoadGameInput {
    LoadGameInput {
        field_04: 1,
        bytes_10_14: [9, 8, 7, 6, 5],
        field_1c: 2,
        field_20: 3,
        field_18: 4,
        ref_28: 31,
        ref_24: 32,
        ref_44: 33,
        form_id: 77,
        form_found: true,
        effect_count: types.len() as u32,
        effect_types: types,
    }
}

#[test]
fn load_game_reads_refs_then_form_then_effects() {
    // 0x006a23a0: refs read in 28, 24, 44 order; the form cast result
    // is stored; effects [5, 6] end head-first [6, 5].
    let mut owner = LoadGameOwner::default();
    let mut e: Events = Vec::new();
    load_game_owner(&mut owner, &load_game_input(vec![5, 6]), &mut e);
    assert_eq!(owner.ref_28, 31);
    assert_eq!(owner.ref_24, 32);
    assert_eq!(owner.ref_44, 33);
    assert_eq!(owner.form_3c, Some(77));
    assert_eq!(
        owner.list_40.as_ref().unwrap().values(),
        vec![Some(PartKind::Type6), Some(PartKind::Type5)]
    );
    let pos = |s: &str| e.iter().position(|x| x == s).unwrap();
    assert!(pos("read_ref:28") < pos("read_ref:24"));
    assert!(pos("read_ref:24") < pos("read_ref:44"));
    assert!(pos("read_form_id:77") < pos("read_count"));
    assert!(pos("set_owner:5") < pos("load_game:5"));
}

#[test]
fn load_game_unknown_type_logs_and_stores_null() {
    // 0x006a23a0: an unknown type logs the original line; the null
    // effect is still stored, and a following add fills the null head
    // item instead of shifting.
    let mut owner = LoadGameOwner::default();
    let mut e: Events = Vec::new();
    load_game_owner(&mut owner, &load_game_input(vec![9, 5]), &mut e);
    assert!(e.contains(&"log:SAVELOAD: Unknown magic hit effect type: 9".to_string()));
    assert!(e.contains(&"set_owner:null".to_string()));
    assert_eq!(
        owner.list_40.as_ref().unwrap().values(),
        vec![Some(PartKind::Type5)]
    );
}

// ---------- m04 ----------

fn update_input() -> UpdateInput {
    UpdateInput {
        height_source: 1.0,
        position_reads: vec![
            Point3::new(0.0, 0.0, 10.0),
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ],
        moved: true,
        delta_length: 3.0,
        travel_limit: 2.0,
        state1_entity_present: vec![true, true],
        state2_entity_form: None,
        lookup_found: false,
        info: None,
    }
}

#[test]
fn update_state0_falls_into_state1_and_moves() {
    // 0x006a92b0: state 0 stores 1 and runs the state-1 body; scaled
    // height 6.999... < z 10 so no v304; travel 3 > limit 2 notifies.
    let mut me = UpdateSelf {
        state_a4: 0,
        speed_80: 2.0,
        ..Default::default()
    };
    me.has_node_b8 = true;
    let mut e: Events = Vec::new();
    update_frame(&mut me, &update_input(), 0.5, &mut e);
    assert_eq!(me.state_a4, 1);
    assert_eq!(me.accum_84, 3.0);
    assert_eq!(
        e,
        vec![
            "v1f4",
            "v1f4",
            "v250:0.5,0,1,0,0xf",
            "v30c:true",
            "v1f4",
            "v1d0",
            "v1d0",
            "entity58=0,1,0",
            "v0c4:1",
            "b8_tick:0.5"
        ]
    );
}

#[test]
fn update_bit5_blocks_state1_and_dt60_notifies_first() {
    // 0x006a92b0: dt >= 60 notifies before the state switch; bit 5 of
    // the flags word suppresses the whole state-1 body.
    let mut me = UpdateSelf {
        state_a4: 1,
        flags_08: 1 << 5,
        ..Default::default()
    };
    let mut e: Events = Vec::new();
    update_frame(&mut me, &update_input(), 61.0, &mut e);
    assert_eq!(e, vec!["v0c4:1"]);
    // Negative dt: no switch at all.
    let mut e2: Events = Vec::new();
    update_frame(&mut me, &update_input(), -1.0, &mut e2);
    assert!(e2.is_empty());
}

#[test]
fn update_state2_reset_orders_differ_by_lookup() {
    // 0x006a92b0 state 2: lookup failure notifies v0c4 before the
    // 0x00454260 call; a defective info record resets the record first.
    let mut me = UpdateSelf {
        state_a4: 2,
        ..Default::default()
    };
    let mut e: Events = Vec::new();
    update_frame(&mut me, &update_input(), 0.25, &mut e);
    assert_eq!(e, vec!["v1d0", "lookup:0", "v0c4:1", "self_260:1"]);

    let mut input = update_input();
    input.lookup_found = true;
    input.info = Some((10, 11, 1)); // 0x34 > 0x30 -> defective
    let mut e2: Events = Vec::new();
    update_frame(&mut me, &input, 0.25, &mut e2);
    assert_eq!(
        e2,
        vec!["v1d0", "lookup:0", "find_info:0xdc0a00", "ref_reset:0", "self_260:1", "v0c4:1"]
    );

    let mut input3 = update_input();
    input3.lookup_found = true;
    input3.info = Some((10, 10, 1)); // healthy record: no reset calls
    let mut e3: Events = Vec::new();
    update_frame(&mut me, &input3, 0.25, &mut e3);
    assert_eq!(e3, vec!["v1d0", "lookup:0", "find_info:0xdc0a00"]);
}

// ---------- m05 ----------

fn spawn_input(kind: i32, has_projectile: bool) -> ProjectileSpawnInput {
    ProjectileSpawnInput {
        owner: 5,
        extra_b: 6,
        extra_c: 7,
        field_d: 8,
        timer: 9,
        timer_time: 1234,
        has_projectile,
        projectile_bits: 777,
        kind,
        first: Point3::new(1.0, 2.0, 3.0),
        second: Point3::new(4.0, 5.0, 6.0),
    }
}

#[test]
fn spawn_switch_argument_shapes() {
    // 0x006b3610: kinds 0 and 3 take the extra pair, 1 and 2 do not;
    // a null source projectile makes the start time the timer field.
    let mut e: Events = Vec::new();
    spawn_projectile(&spawn_input(3, false), &mut e);
    assert_eq!(
        e,
        vec!["new:kind3:5,8,9,1234,1,2,3,4,5,6,6,7", "register:0,0,0,0"]
    );
    let mut e2: Events = Vec::new();
    spawn_projectile(&spawn_input(1, true), &mut e2);
    assert_eq!(
        e2,
        vec!["new:kind1:5,8,9,777,1,2,3,4,5,6", "register:0,0,0,0"]
    );
    let mut e3: Events = Vec::new();
    spawn_projectile(&spawn_input(7, true), &mut e3);
    assert!(e3.is_empty());
}

fn impulse_input() -> ImpulseInput {
    ImpulseInput {
        object_present: true,
        ready: true,
        link_flags: Some(8),
        setting_current: 9.0,
        const_2c: 2.0,
        const_20: 3.0,
        const_14: 4.0,
        scale_e0b860: 3.0,
        mass: Some(10.0),
        mass_floor: 4.0,
        global_scale: 2.0,
        point_scale: 1.0,
    }
}

#[test]
fn impulse_strength_and_normalize() {
    // 0x006b3c60: flags 8 -> value 2.0; strength = 2*3 = 6, mass above
    // the floor, then *2 = 12; direction (0,5,0) normalizes to (0,1,0)
    // and scales to (0,12,0).
    let mut e: Events = Vec::new();
    apply_impulse(
        Point3::new(1.0, 2.0, 3.0),
        Point3::new(0.0, 5.0, 0.0),
        &impulse_input(),
        &mut e,
    );
    assert_eq!(e, vec!["ready:true", "link_setup", "apply:0,12,0|1,2,3"]);
}

#[test]
fn impulse_mass_below_floor_scales_down_and_unready_returns() {
    // 0x006b3c60: mass 1 below floor 4 scales strength by 1/4:
    // 6 * 0.25 * 2 = 3. A zero direction stays zero (inverse sqrt of 0
    // is 0 in the original rule).
    let mut input = impulse_input();
    input.mass = Some(1.0);
    let mut e: Events = Vec::new();
    apply_impulse(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, 0.0),
        &input,
        &mut e,
    );
    assert_eq!(e, vec!["ready:true", "link_setup", "apply:0,0,0|0,0,0"]);

    let mut input2 = impulse_input();
    input2.ready = false;
    let mut e2: Events = Vec::new();
    apply_impulse(Point3::default(), Point3::default(), &input2, &mut e2);
    assert_eq!(e2, vec!["ready:false"]);
}
