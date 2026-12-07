// B108 下書きのテスト。期待値は実装前に正典トレースだけから書いた
// (step2-scratch-nextwave-b108/test_expectations.md)。
use fo3_esm::nw_b108_list::*;
use fo3_esm::nw_b108_stats::*;

fn slots_with(ids: &[u32]) -> [Option<MiscStatSlot>; 26] {
    let mut s: [Option<MiscStatSlot>; 26] = [None; 26];
    for (i, id) in ids.iter().enumerate() {
        s[i] = Some(MiscStatSlot { value: 0, id: *id });
    }
    s
}

#[test]
fn stat_set_and_get() {
    let mut s = slots_with(&[0; 26]);
    let values: Vec<i32> = (0..26).collect();
    stat_set_all_values(&mut s, &values);
    for i in 0..26 {
        assert_eq!(s[i].unwrap().value, i as i32);
    }
    let full: [MiscStatSlot; 26] = core::array::from_fn(|i| MiscStatSlot { value: 0, id: (i * 3) as u32 });
    let mut out = [0u32; 26];
    stat_get_all_ids(&full, &mut out);
    for i in 0..26 {
        assert_eq!(out[i], (i * 3) as u32);
    }
}

#[test]
fn stat_clear_only_present() {
    let mut s = slots_with(&[7; 26]);
    s[3] = None;
    for sl in s.iter_mut().flatten() {
        sl.value = 9;
    }
    stat_clear_values(&mut s);
    assert_eq!(s[0].unwrap().value, 0);
    assert!(s[3].is_none());
}

#[test]
fn stat_find_index_cases() {
    let mut names: [Option<&str>; 26] = [None; 26];
    names[0] = Some("Kills");
    names[5] = Some("Quests Completed");
    let mut warned = 0;
    let idx = stat_find_index(&names, "quests completed", &mut |_| warned += 1);
    assert_eq!(idx, 5);
    assert_eq!(warned, 0);
    let idx = stat_find_index(&names, "nope", &mut |_| warned += 1);
    assert_eq!(idx, 26);
    assert_eq!(warned, 1);
}

#[test]
fn stat_set_and_add_notify() {
    let mut s = slots_with(&[0; 26]);
    let mut notes = Vec::new();
    stat_set_id(&mut s, 26, 5, &mut |i| notes.push(i));
    assert!(notes.is_empty());
    stat_set_id(&mut s, 2, 5, &mut |i| notes.push(i));
    assert_eq!(s[2].unwrap().id, 5);
    assert_eq!(notes, vec![2]);
    stat_add_value(&mut s, 2, 0, &mut |i| notes.push(i));
    assert_eq!(notes.len(), 1);
    stat_add_value(&mut s, 2, 3, &mut |i| notes.push(i));
    assert_eq!(s[2].unwrap().id, 8);
    assert_eq!(notes.len(), 2);
}

#[test]
fn stat_save_load_roundtrip() {
    let ids: [u32; 26] = core::array::from_fn(|i| i as u32);
    let s = slots_with(&ids);
    let mut written = Vec::new();
    stat_save(&s, &mut |v| written.push(v));
    assert_eq!(written[0], 26);
    assert_eq!(written.len(), 27);
    assert_eq!(written[1], 0);
    assert_eq!(written[26], 25);
    // version < 0xb: nothing is read
    let mut s2 = slots_with(&[0; 26]);
    let mut reads = 0;
    stat_load(&mut s2, 0xa, &mut || {
        reads += 1;
        99
    });
    assert_eq!(reads, 0);
    // version >= 0xb: count first, then values
    let mut data = vec![3u32, 10, 20, 30];
    stat_load(&mut s2, 0xb, &mut || data.remove(0));
    assert_eq!(s2[0].unwrap().id, 10);
    assert_eq!(s2[2].unwrap().id, 30);
}

#[test]
fn percent_and_settings() {
    let mut p = PercentValue::default();
    assert!(percent_set(&mut p, 100));
    assert_eq!(p.value, 100);
    assert!(!percent_set(&mut p, 101));
    assert_eq!(p.value, 100);
    let mut owner = PercentValue::default();
    assert!(!settings_apply(&mut owner, None));
    let ok = ByteSettings { flag: true, percent: 55 };
    assert!(settings_apply(&mut owner, Some(&ok)));
    assert!(owner.flag);
    assert_eq!(owner.value, 55);
    let bad = ByteSettings { flag: false, percent: 200 };
    assert!(!settings_apply(&mut owner, Some(&bad)));
    assert!(!owner.flag); // flag is copied before the percent check
    assert_eq!(owner.value, 55);
}

#[test]
fn typed_casts() {
    let obj = TypedObject { type_id: 4, payload: 1 };
    assert!(cast_type4(Some(&obj)).is_some());
    assert!(cast_type3(Some(&obj)).is_none());
    assert!(cast_type2(None).is_none());
}

#[test]
fn list_count_and_find() {
    let mut head = ListNode::new(Some(KeyedEntry { key: 1, value: 10 }));
    let mut mid = ListNode::new(None);
    mid.next = Some(Box::new(ListNode::new(Some(KeyedEntry { key: 3, value: 30 }))));
    head.next = Some(Box::new(mid));
    assert_eq!(list_count_items(&head), 2);
    assert_eq!(list_find_by_key(Some(&head), 3).unwrap().value, 30);
    assert!(list_find_by_key(Some(&head), 9).is_none());
}

#[test]
fn wrap_value_cases() {
    let mut v = 370.0f32;
    wrap_value(&mut v, 0.0, 360.0);
    assert!((v - 10.0).abs() < 1e-4);
    let mut v = -10.0f32;
    wrap_value(&mut v, 0.0, 360.0);
    assert!((v - 350.0).abs() < 1e-4);
    let mut v = 5.0f32;
    wrap_value(&mut v, 10.0, 0.0);
    assert_eq!(v, 5.0);
}

#[test]
fn versioned_and_scaled() {
    assert_eq!(versioned_size(0x70), 24);
    assert_eq!(versioned_size(0x71), 20);
    assert_eq!(negative_scaled(-4, 0.5), 2.0);
    assert_eq!(negative_scaled(4, 0.5), 0.0);
}

#[test]
fn gamma_cases() {
    let mut g = GammaState { gamma: 1.0, dirty: 0, mirror: 0.0 };
    gamma_set(&mut g, 1.0);
    assert_eq!(g.dirty, 0);
    gamma_set(&mut g, -1.0);
    assert_eq!(g.dirty, 0);
    gamma_set(&mut g, 2.0);
    assert_eq!(g.dirty, 1);
    assert_eq!(g.mirror, 2.0);
    let mut applied = Vec::new();
    gamma_rebuild_ramp(&mut g, &mut |r| applied = r.to_vec());
    assert_eq!(g.dirty, 0);
    assert_eq!(applied[0], 0);
    assert_eq!(applied[255], 65535);
}

#[test]
fn table_map_cases() {
    assert_eq!(table_code_for_index(0), 0);
    assert_eq!(table_code_for_index(1), 0x14);
    assert_eq!(table_code_for_index(11), 0x1e);
    assert_eq!(table_code_for_index(12), 0x6f);
    assert_eq!(table_code_for_index(14), 0x24);
    assert_eq!(table_code_for_index(15), 0x71);
    assert_eq!(table_code_for_index(18), 0x74);
    assert_eq!(table_code_for_index(99), 0);
}

#[test]
fn lip_and_rand() {
    assert_eq!(lip_path_rewrite("x/y.wav").unwrap(), "x/y.lip");
    assert!(lip_path_rewrite("noext").is_none());
    let mut seen = 0u32;
    let v = rand_unit(&mut |mask| {
        seen = mask;
        0
    });
    assert_eq!(seen, u32::MAX);
    assert_eq!(v, -1.0);
    assert_eq!(rand_fraction_le(&mut |_| 0, 0.0), 1);
    assert_eq!(rand_fraction_le(&mut |_| u32::MAX, 0.5), 0);
}

#[test]
fn rle_read_cases() {
    // byte stream: 9, then a zero-run marker
    let mut bytes = vec![9u8, 0, 0];
    let mut out = Vec::new();
    let ok = rle_read(
        &mut || {
            if bytes.is_empty() {
                None
            } else {
                Some(bytes.remove(0))
            }
        },
        &mut || 3,
        &mut out,
        10,
    );
    assert!(ok);
    assert_eq!(out, vec![9, 0, 0, 0]);
}

#[test]
fn chain_process_cases() {
    // The item field is re-read each iteration; Process drives advancement.
    let mut items = vec![Some(1i32), Some(2i32), None].into_iter();
    assert!(chain_process_all(&mut || items.next().unwrap(), &mut |_| true));
    let mut items = vec![Some(1i32), Some(2i32), None].into_iter();
    assert!(!chain_process_all(
        &mut || items.next().unwrap(),
        &mut |v| *v < 2
    ));
    assert!(chain_process_all(&mut || None::<i32>, &mut |_| false));
}
