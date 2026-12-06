use crate::holds_c::*;
use crate::holds_e::*;
use crate::holds_f::*;
use crate::Rec;
use std::collections::HashMap;

// ---------- 006d85d0 ----------
struct SE { sizes: HashMap<u32, i32> }
impl SeamE for SE {
    fn adjust_flags(&mut self, r: &mut Rec, f: u32) -> u32 { r.push(format!("adjust({})", f)); f }
    fn save_size(&mut self, r: &mut Rec, form: bool, flag: u32) -> i32 { r.push(format!("size(form={},flag={:#x})", form, flag)); if form { *self.sizes.get(&flag).unwrap_or(&0) } else { 0 } }
    fn alt_size(&mut self, r: &mut Rec, _form: bool, flag: u32) -> i32 { r.push(format!("alt_size({:#x})", flag)); 7 }
    fn cast_refr(&mut self, _r: &mut Rec, _f: bool) -> (bool, Option<u8>) { (false, None) }
    fn cast_mobile(&mut self, _r: &mut Rec, _f: bool) -> Option<Option<i32>> { None }
    fn quest_has_script(&mut self, _r: &mut Rec, _f: bool) -> Option<bool> { Some(true) }
}
#[test]
fn e_faction_and_form_flags() {
    let mut s = SE { sizes: [(0, 10), (1, 14), (2, 12)].into_iter().collect() };
    let mut rec = Rec::new();
    let out = format_change_summary(&mut s, &mut rec, true, 0x3, 8, false);
    let f1 = format!("Form Flags(4){}", " ".repeat(13));
    let f2 = format!("Faction Flags(2){}", " ".repeat(10));
    let fb = format!("Base(10){}", " ".repeat(18)); assert_eq!(out, format!("{}{}{}", fb, f1, f2));
    assert_eq!(f1.len(), 26); assert_eq!(f2.len(), 26);
}
#[test]
fn e_stale_text_quest_stages() {
    let mut s = SE { sizes: [(0, 10), (1, 14)].into_iter().collect() };
    let mut rec = Rec::new();
    let out = format_change_summary(&mut s, &mut rec, true, 0x1 | 0x8000_0000, 71, false);
    let f1 = format!("Form Flags(4){}", " ".repeat(13));
    let fb = format!("Base(10){}", " ".repeat(18)); assert_eq!(out, format!("{}{}{}", fb, f1, f1)); // stale text repeated verbatim
}
#[test]
fn e_details_names() {
    let mut s = SE { sizes: HashMap::new() };
    let mut rec = Rec::new();
    let out = format_change_summary(&mut s, &mut rec, false, 0x1 | 0x2, 57, true);
    assert_eq!(out, "CHANGE_FORM_FLAGS\r\nCHANGE_CELL_FLAGS\r\n");
}
#[test]
fn e_life_state() {
    let mut s = SE { sizes: [(0, 10), (1024, 33)].into_iter().collect() };
    let mut rec = Rec::new();
    let out = format_change_summary(&mut s, &mut rec, true, 0x400, 59, false);
    assert_eq!(out, format!("{}Life State(23){}", format!("Base(10){}", " ".repeat(18)), " ".repeat(12)));
}

// ---------- holds_f ----------
struct S6030 { stage: u8 }
impl Seam6030 for S6030 {
    fn actor_process(&mut self, _r: &mut Rec) -> Option<Option<Option<bool>>> { Some(Some(Some(true))) }
    fn weapon_models(&mut self, _r: &mut Rec) -> (Option<u32>, Option<u32>) { (Some(11), Some(12)) }
    fn can_render(&mut self, r: &mut Rec, m: u32, _p: V3) -> bool { r.push(format!("can_render({})", m)); self.stage = 1; true }
    fn reduced(&mut self, _r: &mut Rec) -> bool { false }
    fn model_path(&mut self, _r: &mut Rec, _m: u32) -> Option<String> { Some("weap.nif".into()) }
    fn load_preview(&mut self, r: &mut Rec, p: &str, _m: u32) { r.push(format!("load({})", p)); }
}
#[test]
fn f_preview_primary() {
    let mut rec = Rec::new();
    preview_weapon(&mut S6030 { stage: 0 }, &mut rec, V3 { x: 1.0, y: 2.0, z: 3.0 }, 9);
    assert_eq!(rec.log, vec!["ctx_begin(11)", "can_render(11)", "load(weap.nif)", "preview_set_pos(1,2,3)", "preview_attach", "preview_scale(1)", "preview_set_zero(0)"]);
}
struct S5 { }
impl Seam5b70 for S5 {
    fn world_cell(&mut self, _r: &mut Rec) -> Option<CellInfo5> { Some(CellInfo5 { interior: false, flags: 0, has_terrain: false, terrain_type: None, ground_height: None }) }
    fn lookup_cell(&mut self, _r: &mut Rec, _a: f32, _b: f32) -> Option<CellInfo5> { None }
    fn sound_table_index(&mut self, _r: &mut Rec, ty: i32) -> usize { ty as usize }
    fn sound_at(&mut self, _r: &mut Rec, idx: usize) -> Option<u32> { Some(100 + idx as u32) }
    fn player_sound(&mut self, _r: &mut Rec) -> Option<u32> { None }
    fn can_hear(&mut self, _r: &mut Rec, _snd: Option<u32>, _p: V3) -> bool { true }
    fn sound_name(&mut self, _r: &mut Rec, snd: u32) -> String { format!("snd{}", snd) }
    fn rand_range(&mut self, _r: &mut Rec, _lo: f32, _hi: f32) -> f32 { 0.25 }
}
#[test]
fn f_surface_wet_reclass() {
    let mut rec = Rec::new();
    surface_sound(&mut S5 {}, &mut rec, true, false, false, false, 50.0, V3 { x: 0.0, y: 0.0, z: 10.0 }, 1.0, 0.5, 3);
    // height 50 > z 10, exterior -> type 8 -> sound 108, volume 1.0-0.25=0.75
    assert!(rec.log.iter().any(|l| l == "create_by_name(snd108,0x410a)"));
    assert!(rec.log.iter().any(|l| l == "snd_volume(0.75)"));
}
struct S53 { }
impl Seam53a0 for S53 {
    fn global_blocked(&mut self, _r: &mut Rec) -> bool { false }
    fn camera_pos(&mut self, _r: &mut Rec) -> Option<V3> { Some(V3 { x: 3.0, y: 4.0, z: 0.0 }) } // dist 5
    fn actor_blocked(&mut self, _r: &mut Rec) -> Option<bool> { Some(false) }
    fn creature_sound(&mut self, _r: &mut Rec, _f: i32) -> Option<SoundDesc> { None }
    fn is_creature(&mut self, _r: &mut Rec) -> bool { false }
    fn world_cell(&mut self, _r: &mut Rec) -> Option<CellInfo5> { None }
    fn lookup_cell(&mut self, _r: &mut Rec, _a: f32, _b: f32) -> Option<CellInfo5> { None }
    fn mounted(&mut self, _r: &mut Rec) -> Option<(u8, i32)> { Some((0, 5)) }
    fn pack_index(&mut self, _r: &mut Rec, m: i32) -> usize { m as usize }
    fn table_sound(&mut self, _r: &mut Rec, _i: usize) -> Option<SoundDesc> { Some(SoundDesc { id: 9, range_factor: 1.0, name: Some(77) }) }
    fn sneak_pair(&mut self, _r: &mut Rec, _g: u8) -> (Option<SoundDesc>, Option<SoundDesc>, bool) { (None, None, true) }
    fn load_named_sound(&mut self, _r: &mut Rec, n: u32) -> SoundDesc { SoundDesc { id: n, range_factor: 1.0, name: Some(n) } }
    fn can_hear(&mut self, _r: &mut Rec, _snd: Option<SoundDesc>, _p: V3) -> bool { true }
    fn rand_range(&mut self, _r: &mut Rec, _lo: f32, hi: f32) -> f32 { hi }
    fn player_setting(&mut self, _r: &mut Rec) -> f32 { 0.9 }
}
#[test]
fn f_footstep_order() {
    let mut rec = Rec::new();
    footstep_sound(&mut S53 {}, &mut rec, V3::default(), false, false, true, true, true, false, false, false,
                   false, 0.0, false, 1000.0, false, 0.8, 2.0, 0.25, 3);
    // foot 3 -> 1; reduced -> category 4; material = mounted type 5; index 5*9+4=49
    let pos_sec = rec.log.iter().position(|l| l == "secondary_play(0)").unwrap();
    let pos_pri = rec.log.iter().position(|l| l == "primary_play(0)").unwrap();
    assert!(pos_sec < pos_pri); // canon: secondary plays before primary
    assert!(rec.log.iter().any(|l| l.starts_with("primary_volume(1)"))); // rand hi = 1.0
}

// ---------- holds_c ----------
struct SC { }
impl SeamB4f0 for SC {
    fn place(&mut self, r: &mut Rec, c: Option<u32>, w: Option<u32>) { r.push(format!("place({:?},{:?})", c, w)); }
    fn mounted_move(&mut self, r: &mut Rec, p: P3) { r.push(format!("mounted_move({})", p.x)); }
}
#[test]
fn c_move_persistent() {
    let mut rec = Rec::new();
    let r = RefIn { persistent: true, has_cell: true, cell: Some(7), world: None, extra_has_type_f: false,
        extra_base: None, is_cached_ref: false, owner_proc: Some(3), cached_proc: None,
        mobile_mounted_state: None, pos: P3 { x: 1.0, y: 2.0, z: 3.0 }, rot_z: 0.5, rot_full: P3::default() };
    let (res, restored) = move_ref(&mut SC {}, &mut rec, true, &r);
    assert!(res && restored);
    assert_eq!(rec.log.iter().filter(|l| l.starts_with("place")).count(), 1);
}
struct SE4 { }
impl SeamE4e0 for SE4 {
    fn is_ref_type(&mut self, _r: &mut Rec, ty: i32) -> bool { ty == 0x3a }
    fn remap(&mut self, _r: &mut Rec, id: u32) -> u32 { id }
    fn erase_change(&mut self, r: &mut Rec, k: u32) { r.push(format!("erase({})", k)); }
    fn clear_flag4(&mut self, r: &mut Rec, k: u32) { r.push(format!("clear4({})", k)); }
    fn reset_ref(&mut self, r: &mut Rec, k: u32) { r.push(format!("reset_ref({})", k)); }
    fn form_disable(&mut self, r: &mut Rec, k: u32) { r.push(format!("disable({})", k)); }
    fn in_handler(&mut self, _r: &mut Rec, _k: u32) -> bool { false }
}
#[test]
fn c_expire_and_reset() {
    let cell_change = ChangeIn { key: 42, flags: 0x4000_0000, data: None,
        form: Some(FormIn { ty: 0x39, stamp: 10, interior: false, world_id: 900, grid_x: 3, grid_y: 4, parent: None, is_ref_type: false }) };
    let ref_change = ChangeIn { key: 55, flags: 4, data: None,
        form: Some(FormIn { ty: 0x3a, stamp: 0, interior: false, world_id: 0, grid_x: 0, grid_y: 0,
            parent: Some(ParentIn { interior: false, id: 0, world_id: 900, grid_x: 3, grid_y: 4 }), is_ref_type: true }) };
    let mut rec = Rec::new();
    let (restored, remaining) = expire_cells(&mut SE4 {}, &mut rec, true, 1000, 100, &[cell_change, ref_change]);
    assert!(restored);
    assert_eq!(remaining, vec![(900, Some(1))]);
    assert!(rec.log.iter().any(|l| l == "erase(55)"));
    assert!(rec.log.iter().any(|l| l == "reset_ref(55)"));
}
