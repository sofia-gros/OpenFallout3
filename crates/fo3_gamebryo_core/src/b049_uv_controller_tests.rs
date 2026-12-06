use super::*;

#[test]
fn member_data_offsets() {
    let mut bytes = vec![0u8; 0x50];
    bytes[0x08..0x0c].copy_from_slice(&11i32.to_le_bytes());
    bytes[0x10..0x14].copy_from_slice(&22i32.to_le_bytes());
    bytes[0x48] = 7;
    bytes[0x0c..0x10].copy_from_slice(&33i32.to_le_bytes());
    let v = get_member_data_a(Some(&bytes));
    assert_eq!(v, MemberDataValues { value1: 11, value2: 22, byte: 7, result: 33 });
    assert_eq!(get_member_data_a(None).result, 0);
}

#[test]
fn time_range_uses_first_and_last() {
    let channels = [
        Some(KeyChannel { samples: vec![2.0, 9.0, 4.0], stride: 1 }),
        Some(KeyChannel { samples: vec![1.0, 0.0, 8.0], stride: 1 }),
        None,
        None,
    ];
    assert_eq!(compute_time_range(&channels), (1.0, 8.0));
}

#[test]
fn uv_transform_math() {
    let input = UvTransformInput {
        changed: true,
        value_index: 0,
        texture_sets: 1,
        offset_u: Some(0.25),
        offset_v: None,
        tiling_u: Some(2.0),
        tiling_v: None,
        current_tiling_u: 1.0,
        current_tiling_v: 1.0,
        current_offset_u: 0.0,
        current_offset_v: 0.0,
    };
    let out = update_uv_transform(&input, &[(0.5, 0.5)]).unwrap();
    // scaleU=2, deltaU=0.25, tx=0.5*(1-2)-0.25=-0.75 → 0.5*2-0.75=0.25
    assert_eq!(out.points, vec![(0.25, 0.5)]);
    assert_eq!(out.geometry_flag, 8);
    let mut unchanged = input;
    unchanged.changed = false;
    assert!(update_uv_transform(&unchanged, &[]).is_none());
}

#[test]
fn node_equality_recurses() {
    let a = EqNode { node_type: 3, child: Some(Box::new(EqNode { node_type: 1, child: None })) };
    let b = a.clone();
    assert!(node_is_equal(true, &a, &b));
    assert!(!node_is_equal(false, &a, &b));
}
