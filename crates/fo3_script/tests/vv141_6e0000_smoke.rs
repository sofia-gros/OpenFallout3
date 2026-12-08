use fo3_script::vv141_6e0000::part01::*;
use fo3_script::vv141_6e0000::part02::*;
use fo3_script::vv141_6e0000::part03::*;
use fo3_script::vv141_6e0000::part04::*;

#[test]
fn floor_and_mask() {
    assert_eq!(floor_float(7), 7);
    assert_eq!(floor_float(-3), -3);
    assert!(mask_fully_set(0b1010, 0b0010));
    assert!(!mask_fully_set(0b1010, 0b0100));
    let mut flags = 0u32;
    assert_eq!(set_flag_mask(&mut flags, true, 0x10), 0x10);
    assert_eq!(set_flag_mask(&mut flags, false, 0x10), 0);
}

#[test]
fn ratio_and_bounds() {
    let mut max = |_: u32| 4i32;
    let mut cur = |_: u32| 2.0f32;
    assert_eq!(value_ratio(&mut max, &mut cur), 0.5);
    let mut nodes = [ValueNode { value: 0.0, flags: 0 }];
    let data = ValueData { node: Some(0) };
    set_node_value(&mut nodes, Some(&data), 3.5);
    assert_eq!(nodes[0].value, 3.5);
    assert_eq!(nodes[0].flags, 0x1000);
}

#[test]
fn reset_damage_order() {
    let mut seen: Vec<(i32, f32)> = Vec::new();
    let mut temp = |i: i32| if i == 0x10 { -2.0 } else { 5.0 };
    {
        let mut apply = |i: i32, v: f32| seen.push((i, v));
        reset_damage_values(&mut temp, &mut apply);
    }
    assert_eq!(seen[0], (0x10, 3.0));
    assert_eq!(seen.len(), 8);
    assert_eq!(seen[1].0, 0x1f);
}

#[test]
fn stand_and_field() {
    let mut v = [0.0; 4];
    reset_stand_values(&mut v);
    assert_eq!(v, [-1.0; 4]);
    let mut f = 0u32;
    let mut calls = 0;
    {
        let mut upd = || calls += 1;
        set_field_and_update(&mut f, 42, &mut upd);
    }
    assert_eq!(f, 42);
    assert_eq!(calls, 1);
}
