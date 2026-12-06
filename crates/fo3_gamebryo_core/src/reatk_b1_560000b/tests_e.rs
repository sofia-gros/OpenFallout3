use crate::reatk_b1_560000b::band_e::*;
#[test]
fn pack_and_switch() {
    assert_eq!(pack_be(0xff, 0x10, 0x10, 0x19), 0xff10_1019);
    let mut log = Vec::new();
    assert_eq!(switch_target_00569e40(true, Some(1), Some(2), &mut log), Some(2));
    assert!(switch_target_00569e40(true, Some(2), Some(2), &mut Vec::new()).is_none());
    assert!(switch_target_00569e40(false, None, Some(2), &mut Vec::new()).is_none());
    // switch to null: switch logged, no notify
    let mut log2 = Vec::new();
    assert!(switch_target_00569e40(true, Some(1), None, &mut log2).is_none());
    assert_eq!(log2, vec!["switch".to_string()]);
}
#[test]
fn stars_load_flags() {
    let mut f = 0; let mut log = Vec::new();
    assert!(load_stars_0057ef20(Some("stars.dds"), true, 1, true, &mut f, &mut log));
    // canon: node flags |= 0x20; the |= 2 applies to the loaded object's own flags (separate word, logged as flags_or_2)
    assert_eq!(f, 0x20);
    assert!(log.iter().any(|s| s == "flags_or_2"));
    let mut f2 = 0xff; let mut log2 = Vec::new();
    assert!(!load_stars_0057ef20(Some(""), true, 1, true, &mut f2, &mut log2));
    assert_eq!(f2 & 0x20, 0);
}
#[test]
fn moon_state() {
    let mut log = Vec::new();
    assert_eq!(build_moon_00577490(3, true, &mut log), 2);
    assert_eq!(build_moon_00577490(0, true, &mut Vec::new()), 0);
}
#[test]
fn tracker_radius() {
    let mut timer = 10.0; let mut log = Vec::new();
    let r = track_00573ae0(true, 0.5, &mut timer, 2.0, 3.0, &[(true, 1, true), (false, 1, true)], 1, &mut log);
    assert_eq!(r, 12.0);
    assert_eq!(timer, 9.5);
    assert!(log.iter().any(|s| s == "begin_actor_0"));
}
#[test]
fn voice_paths() {
    let mut log = Vec::new();
    assert!(voice_path_005633f0(true, None, 0x16, Some(9), None, true, true, &mut log));
    assert!(!voice_path_005633f0(false, Some(1), 0, None, None, true, true, &mut Vec::new()));
    assert!(!voice_path_005633f0(true, None, 0x10, None, None, true, true, &mut Vec::new()));
}
#[test]
fn clouds_cap() {
    let mut log = Vec::new();
    assert_eq!(load_clouds_00575e80(true, &[true, true, true, true, true, false], &mut log), 4);
    assert_eq!(load_clouds_00575e80(false, &[true], &mut Vec::new()), 0);
}
#[test]
fn sky_textures_logs() {
    let mut log = Vec::new();
    sky_textures_0057d010(true, false, 2, &[true, false], [true, false], true, true, [true, true], false, false, true, &mut log);
    assert!(log.iter().any(|s| s == "cloud_tex_0"));
    assert!(log.iter().any(|s| s == "sun_fourth_visible_true"));
    assert!(log.iter().any(|s| s == "stars_by_name"));
}
