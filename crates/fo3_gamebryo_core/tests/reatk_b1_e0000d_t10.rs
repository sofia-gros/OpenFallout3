use fo3_gamebryo_core::reatk_b1_e0000d::m10::*;

#[test]
fn fd4e0_disabled_returns() {
    let mut s = GrassState { disabled: true, ..Default::default() };
    let mut log = Vec::new();
    generate_grass(&mut s, [0.0; 3], [0.0; 3], 1, 500.0, 0.0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn fd4e0_mgr_invalid_returns() {
    let mut s = GrassState { mgr_present: false, step: 4, ..Default::default() };
    let mut log = Vec::new();
    generate_grass(&mut s, [0.0; 3], [0.0; 3], 1, 500.0, 0.0, &mut log);
    assert!(log.is_empty());
}

fn grass_cell(state: i32) -> GrassCell {
    GrassCell {
        present: true,
        bound_center: [0.0; 3],
        bound_radius: 0.0,
        state,
        in_frustum: false,
        samples: vec![
            Sample { x: 4, y: 4, pos: [10.0, 20.0, 30.0], packed: 111, entries: vec![
                Entry { matches_packed: false, base: Some(BaseInfo { w1a0: 12, count: 3, flag190: 1, flag188: 0 }) },
            ]},
            Sample { x: 12, y: 4, pos: [1.0, 2.0, 3.0], packed: 222, entries: vec![] },
            Sample { x: 4, y: 12, pos: [1.0, 2.0, 3.0], packed: 333, entries: vec![] },
            Sample { x: 12, y: 12, pos: [1.0, 2.0, 3.0], packed: 444, entries: vec![] },
        ],
    }
}

#[test]
fn fd4e0_visible_cell_generates() {
    let mut s = GrassState {
        mgr_present: true, has_other: true, has_data: true,
        step: 4, scale: 1.0, grid_x: 2, lod: 1,
        renderer_w: 100.0, renderer_h: 100.0, scene_fov: 90.0,
        cam_far: 1000.0, cam_near: 1.0, offset: 5.0,
        cells: [Some(grass_cell(1)), None, None, None],
        ..Default::default()
    };
    let mut log = Vec::new();
    generate_grass(&mut s, [0.0, 0.0, 7.0], [0.0; 3], 2, 500.0, 0.0, &mut log);
    // step=4, delta=8: x,y in {4,12}; sample at (4,4): pos z overridden to ak_pos.z=7, x-=5, y-=5
    assert!(log.contains(&"gen:2:1:0:111:5:15:7:12:3:1:0".to_string()));
    assert_eq!(log.last().map(|x| x.as_str()), Some("model_list_clear"));
}

#[test]
fn fd4e0_hidden_cell_clears_samples() {
    let mut s = GrassState {
        mgr_present: true, has_other: true, has_data: true,
        step: 4, renderer_w: 100.0, renderer_h: 100.0,
        cells: [Some(grass_cell(5)), None, None, None],
        ..Default::default()
    };
    let mut log = Vec::new();
    generate_grass(&mut s, [10000.0, 0.0, 0.0], [0.0; 3], 2, 10.0, 0.0, &mut log);
    // state 5, not in frustum, dist large -> else branch clears each sample
    assert!(log.contains(&"clear_sample:111".to_string()));
    assert!(!log.iter().any(|x| x.starts_with("gen:")));
}

#[test]
fn fe520_applies() {
    let mut s = StageApplyState { unk178: 5, object_present: true, target_present: true, v100: true, amount: 2.5 };
    let mut log = Vec::new();
    assert!(apply_stage_record(&mut s, &mut log));
    assert_eq!(log, vec!["calc_amount", "target_apply:2.5"]);
}

#[test]
fn fe520_no_target() {
    let mut s = StageApplyState { unk178: 5, object_present: true, target_present: false, ..Default::default() };
    let mut log = Vec::new();
    assert!(!apply_stage_record(&mut s, &mut log));
    assert!(log.is_empty());
}

#[test]
fn fe520_default_amount() {
    let mut s = StageApplyState { unk178: 1, object_present: true, target_present: true, ..Default::default() };
    let mut log = Vec::new();
    assert!(apply_stage_record(&mut s, &mut log));
    assert_eq!(log, vec!["target_apply:1"]);
}

#[test]
fn ff770_cast_fail_differs() {
    let w = WeatherState::default();
    let mut log = Vec::new();
    assert!(weather_differs(&w, None, &mut log));
}

#[test]
fn ff770_identical_no_diff() {
    let w = WeatherState {
        sound_counts: (2, 2),
        sound_pairs: vec![true, true],
        cloud_counts: (2, 2),
        cloud_cmps: vec![false, false],
        ..Default::default()
    };
    let o = WeatherOther::default();
    let mut log = Vec::new();
    assert!(!weather_differs(&w, Some(&o), &mut log));
}

#[test]
fn ff770_sound_count_diff() {
    let w = WeatherState { sound_counts: (1, 2), ..Default::default() };
    let o = WeatherOther::default();
    let mut log = Vec::new();
    assert!(weather_differs(&w, Some(&o), &mut log));
}

#[test]
fn ff770_param_diff() {
    let w = WeatherState { params_cmp: true, ..Default::default() };
    let o = WeatherOther::default();
    let mut log = Vec::new();
    assert!(weather_differs(&w, Some(&o), &mut log));
}
