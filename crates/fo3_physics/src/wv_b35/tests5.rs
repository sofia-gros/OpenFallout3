use crate::wv_b35::m5::*;

fn bounds(min: u32, max: u32, key: u32) -> SweepBounds {
    SweepBounds { min: [min, 0, 0], key, max: [max, 10, 10] }
}

#[test]
fn sweep_pairs_and_skip() {
    let a = vec![bounds(0, 100, 1), bounds(200, 300, 2)];
    let b = vec![
        bounds(10, 50, 7), bounds(20, 60, 8), bounds(30, 70, 9), bounds(40, 80, 10),
        bounds(500, 600, 11),
    ];
    let mut skipped = 0;
    let (pairs, written) = sweep_prune(&a, &b, 16, &mut skipped);
    assert_eq!(written as usize, pairs.len());
    assert!(pairs.contains(&(1, 7)));
    assert_eq!(skipped, 0);
    let mut skipped2 = 0;
    let (pairs2, _) = sweep_prune(&a, &b, 1, &mut skipped2);
    assert_eq!(pairs2.len(), 1);
    assert!(skipped2 >= 1);
}

#[test]
fn keys_built() {
    let (starts, keys, built, mode) = build_keys(&[2, 3], 30, 4, 5, &|key, _a, flag| {
        assert!(!flag);
        (key & 0xffff) as u16
    });
    assert_eq!(starts, vec![0, 2]);
    assert_eq!(keys.len(), 5);
    assert!(built);
    assert_eq!(mode, 5);
}

#[test]
fn element_push_fixup() {
    let mut data = Vec::new();
    let mut events = Vec::new();
    push_element(&mut data, 0, FixupElement::default(), 0x777, &mut events);
    assert_eq!(events, vec![0x38]);
    assert_eq!(data[0].field20, 0x777);
    assert_eq!(data[0].field30, 1);
}

#[test]
fn construct_and_fallback() {
    let mut materials = vec![0u8, 2, 0];
    assert_eq!(collection_construct(&mut materials, true), 0x16);
    assert_eq!(materials, vec![1, 2, 1]);
    let find = |key: i32, hint: i32| key + hint + 100;
    assert_eq!(hash_or_fallback(Some((5, &find)), &|| 9), 105);
    assert_eq!(hash_or_fallback(None, &|| 9), 9);
}

#[test]
fn fixup_legacy_path() {
    let sections = vec![SectionGeom { local_fixups_offset: 16, virtual_fixups_offset: 0, exports_offset: 0 }];
    let words = vec![3, 40, -1, 0, 9, 9, 9, 9];
    let data: Vec<Option<&[i32]>> = vec![Some(&words)];
    let bases = vec![0usize];
    let out = collect_fixups(3, true, 0, &sections, &data, &bases, &|s, o| Some((s * 1000 + o) as usize), &|_, _| None, "x");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].section, 3);
}

#[test]
fn fixup_modern_path() {
    let sections = vec![SectionGeom { local_fixups_offset: 0, virtual_fixups_offset: 0, exports_offset: 12 }];
    let words = vec![16, 2, 24, -1, 0, 0, 8, 3, 30, 0, 0, 0];
    let data: Vec<Option<&[i32]>> = vec![Some(&words)];
    let bases = vec![0x5000usize];
    let out = collect_fixups(
        5, false, -1, &sections, &data, &bases,
        &|_, _| None,
        &|s, _| if s == 2 { Some("target".to_string()) } else { Some("other".to_string()) },
        "target",
    );
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].object, 0x5010);
}
