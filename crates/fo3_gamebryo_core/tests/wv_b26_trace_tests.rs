use std::cell::RefCell;
use fo3_gamebryo_core::wv_b26::m01::*;
use fo3_gamebryo_core::wv_b26::m02::*;
use fo3_gamebryo_core::wv_b26::m03::*;
use fo3_gamebryo_core::wv_b26::m04::*;
use fo3_gamebryo_core::wv_b26::m05::*;
use fo3_gamebryo_core::wv_b26::m06::*;
use fo3_gamebryo_core::wv_b26::m07::*;
use fo3_gamebryo_core::wv_b26::m08::*;

#[test]
fn record_size_kinds() {
    assert_eq!(record_size(0), 28);
    assert_eq!(record_size(0x5c), 28);
    assert_eq!(record_size(0x5d), 32);
    assert_eq!(record_size(0x68), 32);
    assert_eq!(record_size(0x69), 40);
}

#[test]
fn sky_factor_bands() {
    let mut sky = SkyAngles {
        fields: [0; 22],
        f58: 90.0,
        f5c: 0.0,
        tail: [0; 5],
        f74: 45.0,
    };
    assert!((sky.factor() - 0.5).abs() < 1e-6);
    sky.f74 = 200.0;
    assert_eq!(sky.factor(), 0.0);
    sky.f74 = 135.0;
    assert!((sky.factor() - 0.5).abs() < 1e-6);
    sky.f74 = 100.0;
    assert!((sky.factor() - (80.0 / 90.0)).abs() < 1e-6);
}

#[test]
fn mask_write_combines() {
    let mut owner = MaskOwner {
        fields: [0; 27],
        value: 0,
        zero: 0.0,
    };
    let mut table = [0u64; 64];
    owner.write_mask(0x05, 3, &mut table);
    assert_eq!(table[0x27], 0x22757 | 8);
    assert_eq!(owner.value, 3);
    owner.write_mask(0x30, 0, &mut table);
    assert_eq!(table[0x30], 0x22757 | 1);
}

#[test]
fn constant_at_cases() {
    let g: [f32; 12] = [
        10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0,
    ];
    assert_eq!(constant_at(3, &g), 13.0);
    assert_eq!(constant_at(24, &g), 20.0);
    assert_eq!(constant_at(25, &g), 21.0);
    assert_eq!(constant_at(11, &g), 0.0);
    assert_eq!(constant_at(12, &g), 0.0);
}

#[test]
fn eval_entry_probe_order() {
    let entry = EvalEntry {
        fields_a: [0; 2],
        flags08: 0,
        fields_b: [0; 5],
        bytes: [0; 5],
        flags25: 0,
    };
    let calls = RefCell::new(Vec::new());
    let mut result = false;
    let mut probe_other = |_: u64, _: u64, _: &mut bool, _: i32| {
        calls.borrow_mut().push("other");
        true
    };
    let mut probe_self = |_: u64, _: u64, _: &mut bool, _: i32| {
        calls.borrow_mut().push("self");
        true
    };
    let r = entry.evaluate(
        &mut result,
        Some(7),
        1,
        2,
        &mut probe_other,
        &mut probe_self,
    );
    assert!(r);
    assert_eq!(*calls.borrow(), vec!["other", "self"]);
    // blocked by flags08 bit 5: no probes at all
    let blocked = EvalEntry {
        flags08: 1 << 5,
        ..entry
    };
    let mut result2 = false;
    let r2 = blocked.evaluate(
        &mut result2,
        Some(7),
        1,
        2,
        &mut probe_other,
        &mut probe_self,
    );
    assert!(!r2);
    assert_eq!(calls.borrow().len(), 2);
}

#[test]
fn try_pick_changes_only_on_difference() {
    let owner = PickOwner {
        fields: [0; 3],
        data: Some(PickData {
            fields: [0; 21],
            byte_54: 0,
            flags: 100,
        }),
    };
    let mut current = 0u32;
    // a = 36, random 36 -> b = 1 != 0 -> pick changes
    assert!(try_pick(&owner, &mut current, &mut || 36));
    assert_eq!(current, 1);
    // random 36 -> b = 1 == current -> no change
    assert!(!try_pick(&owner, &mut current, &mut || 36));
    assert_eq!(current, 1);
}

#[test]
fn gate_owner_or_semantics() {
    let nodes = [GateNode {
        fields: [0; 3],
        parent: None,
        fields2: [0; 3],
        field_1c: 0x0002_0000,
    }];
    let owner = GateOwner {
        fields: [0; 29],
        word: 0x0002_0000,
        threshold: 1.0,
    };
    let seen = RefCell::new(Vec::new());
    let mut process = |i: usize| seen.borrow_mut().push(i);
    // low halves equal but high halves equal too -> process
    owner.process_gated(&nodes, 0, 2.0, &mut process);
    assert_eq!(*seen.borrow(), vec![0]);
    // threshold not met -> no process
    owner.process_gated(&nodes, 0, 0.5, &mut process);
    assert_eq!(seen.borrow().len(), 1);
    // high halves differ and low 7 bits equal -> no process
    let nodes2 = [GateNode {
        field_1c: 0x0003_0000,
        ..nodes[0]
    }];
    owner.process_gated(&nodes2, 0, 2.0, &mut process);
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn node_value_paths() {
    let nodes = [
        QueryNode {
            ext_info: None,
            parent: None,
            kind: 0x11,
        },
        QueryNode {
            ext_info: None,
            parent: Some(0),
            kind: 0x10,
        },
        QueryNode {
            ext_info: Some(0x25),
            parent: None,
            kind: 0x10,
        },
    ];
    let mut manager = |a: i32| a + 100;
    let mut fallback = |_: usize| -7;
    // ext_info clamps to 0x1f field: 0x25 & 0x1f = 5
    assert_eq!(node_value(&nodes, 2, 1, &mut manager, &mut fallback), 5);
    // root kind 0x11 -> manager query
    assert_eq!(node_value(&nodes, 1, 5, &mut manager, &mut fallback), 105);
    // root kind other -> fallback
    let nodes2 = [QueryNode {
        ext_info: None,
        parent: None,
        kind: 0x10,
    }];
    assert_eq!(node_value(&nodes2, 0, 5, &mut manager, &mut fallback), -7);
}

#[test]
fn create_aligned_padding() {
    let stored = RefCell::new(Vec::new());
    let mut allocate = |size: u32| {
        assert_eq!(size, 0x60);
        0x1003u64
    };
    let mut store = |addr: u64, byte: u8| stored.borrow_mut().push((addr, byte));
    let mut construct = |aligned: u64, _: i32, _: i32| aligned;
    let out = create_aligned(7, 8, &mut allocate, &mut store, &mut construct);
    assert_eq!(out, 0x1010);
    assert_eq!(*stored.borrow(), vec![(0x100f, 13)]);
    // already-aligned raw still pads by the full 16
    let mut allocate2 = |_: u32| 0x1000u64;
    let out2 = create_aligned(0, 0, &mut allocate2, &mut store, &mut construct);
    assert_eq!(out2, 0x1010);
    assert_eq!(stored.borrow()[1], (0x100f, 16));
}

#[test]
fn compose_transform_identity() {
    let identity = Transform {
        rotate: Matrix3 {
            entry: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translate: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        scale: 1.0,
    };
    let shift = Transform {
        rotate: Matrix3 {
            entry: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translate: Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        scale: 2.0,
    };
    let out = compose_transform(&identity, &shift);
    assert_eq!(out.scale, 2.0);
    assert_eq!(out.translate.x, 1.0);
    assert_eq!(out.translate.y, 2.0);
    assert_eq!(out.translate.z, 3.0);
}

#[test]
fn cached_value_d_divides_by_six() {
    let mut owner = CacheOwnerD {
        fields: [0; 3],
        actor: Some(ActorByte {
            fields: [0; 20],
            value: 12,
        }),
        rest: [0; 68],
        flags: 0x100,
    };
    let mut cache = 0.0f32;
    let v = cached_value_d(&mut owner, &mut cache);
    assert!((v - 2.0).abs() < 1e-6);
    assert_eq!(owner.flags, 0);
    owner.actor.as_mut().unwrap().value = 60;
    let v2 = cached_value_d(&mut owner, &mut cache);
    assert!((v2 - 2.0).abs() < 1e-6);
}

#[test]
fn gather_samples_fallback() {
    let mut out = SampleSet {
        first: None,
        second: None,
        third: None,
        fourth: None,
    };
    let mut sample = |src: u64, _cat: i32, idx: i32| -> Option<u64> {
        match (src, idx) {
            (1, 10) => None,
            (1, 20) => Some(200),
            (2, 10) => Some(300),
            (2, 20) => None,
            _ => None,
        }
    };
    gather_samples(&mut out, Some(1), Some(2), 5, 10, 20, &mut sample);
    assert_eq!(out.first, Some(300));
    assert_eq!(out.second, Some(200));
    assert_eq!(out.third, Some(300));
    assert_eq!(out.fourth, Some(200));
}

#[test]
fn value_list_remove_head() {
    let mut list = ValueList {
        table: 0,
        nodes: vec![
            ValueNode {
                next: Some(1),
                previous: None,
                value: Some(1),
            },
            ValueNode {
                next: Some(2),
                previous: Some(0),
                value: Some(2),
            },
            ValueNode {
                next: None,
                previous: Some(1),
                value: Some(3),
            },
        ],
        first: Some(0),
        last: Some(2),
        count: 3,
    };
    let destroyed = RefCell::new(Vec::new());
    let mut destroy = |i: usize| destroyed.borrow_mut().push(i);
    let v = list.remove_head(&mut destroy);
    assert_eq!(v, Some(1));
    assert_eq!(list.first, Some(1));
    assert_eq!(list.nodes[1].previous, None);
    assert_eq!(list.count, 2);
    let v = list.remove_head(&mut destroy);
    assert_eq!(v, Some(2));
    assert_eq!(*destroyed.borrow(), vec![0, 1]);
}

#[test]
fn save_versioned_thresholds() {
    let record = VersionedRecord {
        fields: [0; 4],
        form_a: Some(11),
        form_b: None,
        form_c: Some(13),
        form_d: Some(14),
        rest: [0; 51],
        field_ec: 21,
        field_f0: 22,
        field_f4: 23,
        field_f8: 24,
        mid: [0; 5],
        field_110: 25,
        field_114: 0,
        field_118: 26,
    };
    let mut ints = Vec::new();
    let mut raws = Vec::new();
    save_versioned(
        &record,
        0x5c,
        &mut |v, _| ints.push(v),
        &mut |v, _| raws.push(v),
    );
    assert_eq!(ints, vec![11, 0, 13]);
    assert_eq!(raws, vec![21, 22, 23, 24]);
    ints.clear();
    raws.clear();
    save_versioned(
        &record,
        0x69,
        &mut |v, _| ints.push(v),
        &mut |v, _| raws.push(v),
    );
    assert_eq!(ints, vec![11, 0, 13, 14]);
    assert_eq!(raws, vec![21, 22, 23, 24, 26, 25]);
}

#[test]
fn fill_grid_maximum_and_origin() {
    let mut grid = HeightGrid {
        field_00: 0,
        field_04: 0,
        active: true,
        byte_09: 0,
        field_0a: 0,
        fields: [0; 5],
        values: vec![0.0; 4],
        maximum: 0.0,
        size: 2,
        origin_x: 0,
        origin_y: 0,
    };
    let mut cell_at = |x: i32, y: i32| -> Option<GridCell> {
        if x == 0 && y == 0 {
            Some(GridCell {
                fields: [0; 9],
                flags: 2,
                height: 3.0,
                origin_x: 7,
                origin_y: 8,
            })
        } else {
            None
        }
    };
    let mut check = || true;
    fill_grid(&mut grid, 0.5, &mut cell_at, &mut check);
    assert_eq!(grid.origin_x, 7);
    assert_eq!(grid.origin_y, 8);
    assert!((grid.maximum - 3.0).abs() < 1e-6);
    assert!((grid.values[0] - 1.5).abs() < 1e-6);
    assert!(grid.active);
}
