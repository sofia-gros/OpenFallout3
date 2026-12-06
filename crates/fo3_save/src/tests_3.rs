use crate::holds_b::*;
use crate::holds_g::*;
use crate::Rec;
use std::collections::HashMap;

// ---------- 006d08a0 / 006cf930 ----------
#[test]
fn b_check930_masking() {
    let mut rec = Rec::new();
    let f = FormIn { id: 7, ty: 1, is_ref: true, parent_none: false, is_global_current: false,
                     in_handler: true, ref_flag0: false, v100: false, never_unload: false };
    // flags 6 & 14, in handler -> masked to 0 -> keep, no unload60 (v100 false)
    assert_eq!(check_form_930(&mut rec, &f, 6, false), (true, false));
    let f2 = FormIn { is_ref: false, ..f };
    assert_eq!(check_form_930(&mut rec, &f2, 6, false), (false, false)); // non-ref: flags != 0
    let f3 = FormIn { is_global_current: true, ..f };
    assert_eq!(check_form_930(&mut rec, &f3, 6, false), (true, false));
}
struct SB { forms: HashMap<u32, FormIn> }
impl SeamB08 for SB {
    fn restore_check(&mut self, _r: &mut Rec) -> bool { true }
    fn lookup_form(&mut self, _r: &mut Rec, id: u32) -> Option<FormIn> { self.forms.get(&id).copied() }
    fn in_handler(&mut self, _r: &mut Rec, _id: u32) -> bool { false }
    fn combine(&mut self, _r: &mut Rec, _o: u32, _n: u32, _t: u32) -> u32 { 0 }
}
#[test]
fn b_load_one_valid_form() {
    let form = FormIn { id: 42, ty: 5, is_ref: false, parent_none: false, is_global_current: false,
                        in_handler: false, ref_flag0: false, v100: false, never_unload: false };
    let mut s = SB { forms: [(42, form)].into_iter().collect() };
    let buf = BufIn { form_id: 42, change_flags: 3, ty_x: 5, form: Some(form), combined: 0, pos3: 777, sub_target: 0 };
    let hdr = HeaderIn { form_offset: 100, unk14: 200, tail_offset: 300, first_block_offset: 400, form_count: 1 };
    let mut rec = Rec::new();
    let ok = load_game(&mut s, &mut rec, false, &hdr, &[buf], HashMap::new(), HashMap::new());
    assert!(ok);
    assert!(rec.log.iter().any(|l| l == "seek(777)"));
    assert!(rec.log.iter().any(|l| l == "form_load(42)"));
    assert!(rec.log.iter().any(|l| l == "load_flags&=~3"));
}
#[test]
fn b_load_restore_fail() {
    struct SB2;
    impl SeamB08 for SB2 {
        fn restore_check(&mut self, _r: &mut Rec) -> bool { false }
        fn lookup_form(&mut self, _r: &mut Rec, _id: u32) -> Option<FormIn> { None }
        fn in_handler(&mut self, _r: &mut Rec, _id: u32) -> bool { false }
        fn combine(&mut self, _r: &mut Rec, _o: u32, _n: u32, _t: u32) -> u32 { 0 }
    }
    let hdr = HeaderIn { form_offset: 0, unk14: 0, tail_offset: 0, first_block_offset: 0, form_count: 0 };
    let mut rec = Rec::new();
    let ok = load_game(&mut SB2, &mut rec, false, &hdr, &[], HashMap::new(), HashMap::new());
    assert!(!ok);
    assert!(!rec.log.iter().any(|l| l.starts_with("read_header")));
}

// ---------- 006c2180 ----------
struct SG { }
impl Seam2180 for SG {
    fn now(&mut self, _r: &mut Rec) -> u32 { 1000 }
    fn light_pos(&mut self, _r: &mut Rec) -> V3 { V3 { x: 0.0, y: 0.0, z: 0.0 } }
    fn conv_sound_duration(&mut self, _r: &mut Rec) -> u32 { 0 }
    fn get_signal(&mut self, _r: &mut Rec) -> u8 { 50 }
    fn clamp_fn(&mut self, _r: &mut Rec, x: f64, _y: f32) -> f32 { x as f32 }
    fn player_world(&mut self, _r: &mut Rec) -> Option<u32> { None }
    fn player_cell(&mut self, _r: &mut Rec) -> (u32, bool) { (0, false) }
    fn global_bound_field(&mut self, _r: &mut Rec) -> Option<f32> { None }
    fn npc_setting(&mut self, _r: &mut Rec) -> f32 { 100.0 }
    fn range_settings(&mut self, _r: &mut Rec) -> (f32, f32) { (1.0, 2.0) }
    fn conv_end_check(&mut self, _r: &mut Rec) -> bool { false }
}
fn base_radio() -> Radio {
    Radio { disabled: false, global_bits: 0, is_current: false, global_off: false, duration: 0, start: 1000,
            conv_actor: None, conv_present: false, flag1: false, flag20: false, flag80: false, list_flag: false,
            items: vec![], current_global_flag8: false, global_snd_b0: None, signal_target: 0 }
}
#[test]
fn g_disabled_branch() {
    let mut radio = base_radio();
    radio.disabled = true;
    radio.items = vec![Item { active: true, snd4: Sound { present: true, duration: 5 }, snd10: Sound::default(), ref_: None, b1d: false, node_flag: false }];
    let mut rec = Rec::new();
    radio_tick(&mut SG {}, &mut rec, &mut radio);
    assert_eq!(rec.log, vec!["lock", "snd4_stop(0)", "snd4_reset(0)", "snd10_stop(0)", "snd10_reset(0)", "unlock"]);
}
#[test]
fn g_static_created_when_signal_found() {
    let mut radio = base_radio();
    radio.items = vec![Item { active: true, snd4: Sound { present: true, duration: 5 }, snd10: Sound::default(),
        ref_: Some(RefInfo { world: None, cell: 1, pos: V3::default(), is_actor_ref: false, base_cmp: 0, is_npc: false }), b1d: false, node_flag: false }];
    let mut rec = Rec::new();
    radio_tick(&mut SG {}, &mut rec, &mut radio);
    // signal 50 -> found; static absent -> create with volume clamp((100-50)/100)=0.5
    assert!(rec.log.iter().any(|l| l == "snd10_create_static(0)"));
    assert!(rec.log.iter().any(|l| l == "snd10_volume(0,0.5)"));
    assert_eq!(rec.log.last().unwrap(), "unlock");
}
#[test]
fn g_global_off_no_unlock() {
    let mut radio = base_radio();
    radio.global_off = true;
    let mut rec = Rec::new();
    radio_tick(&mut SG {}, &mut rec, &mut radio);
    assert_eq!(rec.log, vec!["lock"]); // canon returns without unlocking
}
