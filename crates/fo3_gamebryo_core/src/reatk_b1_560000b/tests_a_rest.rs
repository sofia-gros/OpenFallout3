use crate::reatk_b1_560000b::band_a_rest::*;
#[test]
fn lookup_rotation_zero_and_copy() {
    let mut log = Vec::new();
    let out = lookup_00568260(1, 2, 1, 2, true, true, true, [10, 11, 12, 13], 1,
        Some([1.0, 2.0, 3.0, 4.0]), true, -1, 99, 0x3f, &mut log).unwrap();
    assert_eq!(out.rotation, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(out.extra, 0x1f);
    let mut log2 = Vec::new();
    let out2 = lookup_00568260(1, 2, 9, 9, false, true, true, [0; 4], 0, None, false, 3, 77, 0, &mut log2).unwrap();
    assert_eq!(out2.rotation, [0.0; 4]);
}
#[test]
fn effects_symmetric() {
    let mut out = Vec::new();
    let t = RefInfo { live: true, flagged: false, handle: 100 };
    let o = RefInfo { live: true, flagged: false, handle: 200 };
    effects_0056a4d0(-2.5, 0.001, 0.0, 50.0, Some(11), Some(22), Some(t), Some(o), &|s, _a| s, &mut out);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], Entry56 { source: 11, value: 50.0, owner: 200 });
    assert_eq!(out[1], Entry56 { source: 22, value: 10000.0, owner: 100 });
    let mut out2 = Vec::new();
    effects_0056a4d0(0.0005, 0.001, 1.0, 1.0, None, None, Some(t), Some(o), &|s, _| s, &mut out2);
    assert!(out2.is_empty());
}
#[test]
fn purge_height_overwrite() {
    let items = vec![
        PurgeItem { has_3d: false, object: 0, item_target: 0, aabb_min_z: 0.0 },
        PurgeItem { has_3d: true, object: 5, item_target: 0, aabb_min_z: 10.0 },
        PurgeItem { has_3d: true, object: 5, item_target: 0, aabb_min_z: 1.0 },
    ];
    let mut log = Vec::new();
    // height = 2.0*2.0=4.0; item1 min 10>4 removed despite target match logic overwritten; item2 kept
    let kept = purge_005737a0(&items, Some(5), true, false, 2.0, 2.0, &mut log);
    assert_eq!(kept, vec![2]);
}
