use fo3_gamebryo_core::reatk_b1_e0000c::m04::*;

// 0x004edba0
#[test]
fn edba0_helper_register_then_slots() {
    let mut log = Vec::new();
    register_helper(true, &mut log);
    assert_eq!(log, vec!["register", "vfc4:1", "vfc8:1", "vf1cc:0:0"]);
    let mut log2 = Vec::new();
    register_helper(false, &mut log2);
    assert_eq!(log2, vec!["vfc4:1", "vfc8:1", "vf1cc:0:0"]);
}

// 0x004ef9b0
fn owner(id: i32, res: Option<ResInfo>, kind: i32, sub_val: Option<i32>) -> MapOwner {
    MapOwner { id, res, kind, sub_lookup: sub_val }
}

#[test]
fn ef9b0_matching_inner_skips() {
    let entries = vec![Some((
        owner(1, Some(ResInfo { unk18: 5, y_inner: Some(5) }), 0, None),
        owner(2, None, 0, None),
    ))];
    let mut log = Vec::new();
    sweep_map(&entries, 100, 200, &mut log);
    assert_eq!(log, vec!["map_clear"]);
}

#[test]
fn ef9b0_links_and_calls() {
    let entries = vec![Some((
        owner(1, Some(ResInfo { unk18: 5, y_inner: Some(9) }), 0, Some(77)),
        owner(2, None, 100, None),
    ))];
    let mut log = Vec::new();
    sweep_map(&entries, 100, 200, &mut log);
    assert_eq!(log, vec!["call_e8:5", "call_dc:77:1", "link", "map_clear"]);
}

#[test]
fn ef9b0_no_link_when_same_or_kind_other() {
    let entries = vec![Some((
        owner(1, None, 0, Some(77)),
        owner(2, None, 300, None),
    ))];
    let mut log = Vec::new();
    sweep_map(&entries, 100, 200, &mut log);
    // no res: o1 token is 0 via null res? canon derefs res; model uses res token 0
    assert_eq!(log, vec!["call_e8:0", "call_dc:77:1", "map_clear"]);
}

// 0x004ff3e0
#[test]
fn ff3e0_weather_defaults() {
    let w = weather_defaults();
    assert_eq!(w.cloud_count, 3);
    assert!(w.weather_colors.iter().all(|c| *c == 0));
    assert!(w.flags.iter().all(|f| *f == 0));
    assert_eq!(w.fog, [0.0, 0.0, 0.0, 0.0, 1.0, 1.0]);
    assert!(w.speeds.iter().all(|s| *s == 0));
    assert!(w.cloud_colors.iter().all(|c| *c == 0));
}

// 0x004ff060
#[test]
fn ff060_copy_water_form() {
    let src = WaterFormState {
        f71: 1, f70: 2, data: [3.0; 49], f7c: 4, f178: 5, f148: 6, f14c: 7, f150: 8,
        material: Some("mat".to_string()),
    };
    let mut dst = WaterFormState::default();
    let mut log = Vec::new();
    copy_water_form(&mut dst, Some(&src), &mut log);
    assert_eq!(dst.f71, 1);
    assert_eq!(dst.f70, 2);
    assert_eq!(dst.data[48], 3.0);
    assert_eq!(dst.f7c, 4);
    assert_eq!(dst.f178, 5);
    assert_eq!(dst.f148, 6);
    assert_eq!(dst.material, Some("mat".to_string()));
    assert_eq!(log, vec!["base_copy", "tex_copy", "set_name:mat"]);
    let mut log2 = Vec::new();
    copy_water_form(&mut dst, None, &mut log2);
    assert!(log2.is_empty());
    let src2 = WaterFormState { material: None, ..src };
    let mut log3 = Vec::new();
    copy_water_form(&mut dst, Some(&src2), &mut log3);
    assert_eq!(log3[2], "set_name:");
}

// 0x004e7940
#[test]
fn e7940_result_or_slot() {
    assert_eq!(value_source(Some(42), 7), ValueSource::FromResult(42));
    assert_eq!(value_source(None, 7), ValueSource::FromSlot(7));
}

// 0x004ec740
#[test]
fn ec740_emittance_paths() {
    let mut log = Vec::new();
    assert!(supports_emittance(Some(0x1e), true, None, "ed", 0xab, &mut log));
    let mut log2 = Vec::new();
    assert!(supports_emittance(Some(0x10), false, Some(true), "ed", 0xab, &mut log2));
    let mut log3 = Vec::new();
    assert!(!supports_emittance(Some(0x10), true, Some(false), "MyRef", 0x123, &mut log3));
    assert_eq!(log3, vec!["debug:3D for Ref 'MyRef' (00000123) does not support external emittance but ref has explicit emittance data"]);
    let mut log4 = Vec::new();
    assert!(!supports_emittance(Some(0x10), false, None, "x", 0, &mut log4));
    assert!(log4.is_empty());
}

// 0x004ef680
fn snd(mapped: i32, extra: bool) -> SoundNode {
    SoundNode {
        culled: false, is_sound: true,
        record: Some(SoundRecord { has_sound: true, mapped_flags: mapped, form_id: 77 }),
        extra_present: extra, world: (1.0, 2.0, 3.0), is_node: false, children: vec![],
    }
}

#[test]
fn ef680_creates_extra_when_running() {
    let n = snd(0, false);
    let mut log = Vec::new();
    walk_sounds(&n, false, &mut log);
    assert_eq!(log, vec!["audio_create:77:258", "handle_attach", "handle_pos:1:2:3", "handle_flag:false", "add_extra"]);
    let n2 = snd(5, false);
    let mut log2 = Vec::new();
    walk_sounds(&n2, false, &mut log2);
    assert_eq!(log2[0], "audio_create:77:7");
}

#[test]
fn ef680_stops_extra_when_stopped() {
    let n = snd(0, true);
    let mut log = Vec::new();
    walk_sounds(&n, true, &mut log);
    assert_eq!(log, vec!["remove_extra", "handle_stop1", "handle_stop2"]);
}

#[test]
fn ef680_culled_parent_stops_children() {
    let mut parent = snd(0, true);
    parent.is_sound = false;
    parent.record = None;
    parent.culled = true;
    parent.is_node = true;
    parent.children = vec![snd(0, true)];
    let mut log = Vec::new();
    walk_sounds(&parent, false, &mut log);
    assert_eq!(log, vec!["remove_extra", "handle_stop1", "handle_stop2"]);
}

// 0x004e6d80
#[test]
fn e6d80_scaled_value() {
    assert_eq!(scaled_value(2.0, None), 2.0);
    assert_eq!(scaled_value(2.0, Some(&ScaleForm { type_id: 0x2a, scale13c: 3.0, scale1d4: 4.0 })), 8.0);
    assert_eq!(scaled_value(2.0, Some(&ScaleForm { type_id: 0x2b, scale13c: 3.0, scale1d4: 4.0 })), 6.0);
    assert_eq!(scaled_value(2.0, Some(&ScaleForm { type_id: 0x10, scale13c: 3.0, scale1d4: 4.0 })), 2.0);
}
