// Trace-expectation tests for lane S2-REATK-B1-11B.
// Every expected value is derived in MAPPING.md's derivation table before
// any test run.
use fo3_gamebryo_core::reatk_b1_7e0000b::b01::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b02::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b03::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b04::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b05::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b06::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b07::*;
use fo3_gamebryo_core::reatk_b1_7e0000b::b08::*;

// ---------- b01 ----------
#[test]
fn f2470_attach() {
    let mut log = Vec::new();
    v007f2470(true, 2, Some(true), &mut log);
    assert_eq!(log, vec!["attach"]);
}
#[test]
fn f2470_fallback() {
    let mut log = Vec::new();
    v007f2470(false, 2, Some(true), &mut log);
    assert_eq!(log, vec!["set_flag1"]);
}
#[test]
fn ef220_kind_gate() {
    let mut log = Vec::new();
    assert!(!v007ef220(0, 12, None, false, None, &mut log));
    assert_eq!(log, vec!["kind"]);
}
#[test]
fn ef220_inner_null() {
    let mut log = Vec::new();
    assert!(v007ef220(0, 5, None, false, None, &mut log));
}
#[test]
fn ef220_inner_reject() {
    let mut log = Vec::new();
    assert!(!v007ef220(4, 5, Some(false), false, None, &mut log));
}
#[test]
fn ef220_register() {
    let mut log = Vec::new();
    assert!(v007ef220(0, 5, Some(true), true, Some(1), &mut log));
    assert_eq!(log, vec!["kind", "register"]);
}
#[test]
fn e03c0_idx0() {
    let mut c = Ctl03c0::default();
    let mut log = Vec::new();
    let r = v007e03c0(&mut c, 0, true, true, None, 0, &mut log);
    assert_eq!(r, 2);
    assert_eq!(c.state, 7);
    assert!(c.mark72);
}
#[test]
fn e03c0_idx0_to6() {
    let mut c = Ctl03c0::default();
    let mut log = Vec::new();
    let r = v007e03c0(&mut c, 0, true, false, None, 0, &mut log);
    assert_eq!(r, 2);
    assert_eq!(c.state, 6);
    assert!(c.mark72);
}
#[test]
fn e03c0_pop() {
    let mut c = Ctl03c0::default();
    let mut log = Vec::new();
    let r = v007e03c0(&mut c, 2, false, false, Some((3, true, false)), 5, &mut log);
    assert_eq!(r, 1);
    assert_eq!(log, vec!["pop"]);
}
#[test]
fn e03c0_reset2() {
    let mut c = Ctl03c0::default();
    let mut log = Vec::new();
    let r = v007e03c0(&mut c, 2, false, false, Some((3, false, false)), 5, &mut log);
    assert_eq!(r, 2);
    assert_eq!(c.state, 7);
    assert_eq!(log, vec!["reset1", "aux"]);
}
#[test]
fn e03c0_tail() {
    let mut c = Ctl03c0::default();
    let mut log = Vec::new();
    let r = v007e03c0(&mut c, 5, false, false, None, 3, &mut log);
    assert_eq!(r, 0);
    assert_eq!(log, vec!["aux"]);
}

// ---------- b02 ----------
fn seams1aa0<'a>(
    wrap: &'a dyn Fn(f32) -> f32,
    between: &'a dyn Fn(f32, f32) -> (f32, f32),
    ofvec: &'a dyn Fn([f32; 3]) -> f32,
) -> Seams1aa0<'a> {
    Seams1aa0 {
        immobile: false,
        mover70: false,
        mover71: false,
        mover73: false,
        mover_mode: 0,
        heading_step: 0.0,
        zero_point: [0.0; 3],
        look_target: None,
        look_blocked: false,
        current_angle: 0.0,
        firing_pos: [0.0; 3],
        actor_pos: [0.0; 3],
        range: 10.0,
        rotation: [0.0; 3],
        turn_speed: 90.0,
        is_player: false,
        combat: false,
        settings: [1.0; 4],
        rotate_setting: 1.0,
        wrap_angle: wrap,
        angle_between: between,
        angle_of_vec: ofvec,
    }
}
#[test]
fn e1aa0_state3() {
    let wrap = |v: f32| v;
    let between = |a: f32, _b: f32| (0.0f32, a);
    let ofvec = |_v: [f32; 3]| 0.0f32;
    let s = seams1aa0(&wrap, &between, &ofvec);
    let mut h = Handler1aa0 { state: 3, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(v007e1aa0(&mut h, 0.1, &s, &mut log), 0);
    assert_eq!(log[0], "update");
}
#[test]
fn e1aa0_state7() {
    let wrap = |v: f32| v;
    let between = |a: f32, _b: f32| (0.0f32, a);
    let ofvec = |_v: [f32; 3]| 0.0f32;
    let s = seams1aa0(&wrap, &between, &ofvec);
    let mut h = Handler1aa0 { state: 7, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(v007e1aa0(&mut h, 0.1, &s, &mut log), 5);
    assert_eq!(h.state, 5);
}
#[test]
fn e1aa0_state5() {
    let wrap = |v: f32| v;
    let between = |a: f32, _b: f32| (0.0f32, a);
    let ofvec = |_v: [f32; 3]| 0.0f32;
    let mut s = seams1aa0(&wrap, &between, &ofvec);
    s.mover_mode = 0x1234;
    let mut h = Handler1aa0 { state: 5, ..Default::default() };
    let mut log = Vec::new();
    assert_eq!(v007e1aa0(&mut h, 0.1, &s, &mut log), 5);
    assert_eq!(h.move_mode, 0x1200);
}
#[test]
fn e1aa0_ignore() {
    let wrap = |v: f32| v;
    let between = |a: f32, _b: f32| (0.0f32, a);
    let ofvec = |_v: [f32; 3]| 0.0f32;
    let mut s = seams1aa0(&wrap, &between, &ofvec);
    s.immobile = true;
    let mut h = Handler1aa0 {
        ignore_look: true,
        ignore_timer: 0.5,
        ..Default::default()
    };
    let mut log = Vec::new();
    assert_eq!(v007e1aa0(&mut h, 1.0, &s, &mut log), 0);
    assert!(!h.ignore_look);
}
#[test]
fn e1aa0_nolook() {
    let wrap = |v: f32| v;
    let between = |a: f32, _b: f32| (0.0f32, a);
    let ofvec = |_v: [f32; 3]| 0.0f32;
    let mut s = seams1aa0(&wrap, &between, &ofvec);
    s.immobile = true;
    let mut h = Handler1aa0::default();
    let mut log = Vec::new();
    assert_eq!(v007e1aa0(&mut h, 0.1, &s, &mut log), 0);
    assert!(log.is_empty());
}

// ---------- b03 ----------
fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}
#[test]
fn e3f20_group() {
    let mut r = 9.0;
    let ok = v007e3f20(
        Some((4, true)), [1.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0], 0.0, 10.0, 0.0, false,
        false, None, 0.0, 0.0, false, &clampf, &mut r,
    );
    assert!(!ok);
    assert_eq!(r, 0.0);
}
#[test]
fn e3f20_range() {
    let mut r = 0.0;
    let ok = v007e3f20(
        None, [100.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0], 0.0, 1.0, 0.0, false, false, None,
        0.0, 0.0, false, &clampf, &mut r,
    );
    assert!(!ok);
}
#[test]
fn e3f20_power1() {
    let mut r = 0.0;
    let ok = v007e3f20(
        None, [4.0, 0.0, 0.0], [0.0; 3], [0.5, 0.0, 0.0], 0.0, 16.0, 0.0, false, false, None,
        0.0, 0.4, false, &clampf, &mut r,
    );
    assert!(ok);
    assert!((r - 0.25).abs() < 1e-6);
}
#[test]
fn e3f20_power2() {
    let mut r = 0.0;
    let ok = v007e3f20(
        None, [4.0, 0.0, 0.0], [0.0; 3], [0.5, 0.0, 0.0], 0.0, 8.0, 0.0, false, false, None,
        0.0, 0.4, false, &clampf, &mut r,
    );
    assert!(ok);
    assert!((r - 0.0625).abs() < 1e-6);
}
#[test]
fn e3f20_power3() {
    let mut r = 0.0;
    let ok = v007e3f20(
        None, [3.0, 0.0, 0.0], [0.0; 3], [0.5, 0.0, 0.0], 0.0, 4.0, 0.0, false, false, None,
        0.0, 0.4, false, &clampf, &mut r,
    );
    assert!(ok);
    assert!((r - 0.00390625).abs() < 1e-6);
}
#[test]
fn e3f20_checkonly() {
    let mut r = 0.0;
    let ok = v007e3f20(
        None, [4.0, 0.0, 0.0], [0.0; 3], [0.5, 0.0, 0.0], 0.0, 16.0, 0.0, false, false, None,
        0.0, 0.4, true, &clampf, &mut r,
    );
    assert!(ok);
    assert_eq!(r, 0.0);
}

fn seams8950() -> Seams8950 {
    Seams8950 {
        third_person: true,
        anim_normal_group: Some(1),
        anim_first_group: 1,
        self_move: false,
        anim_delta: [0.0; 3],
        collision_disabled: false,
        has_controller: false,
        listener_stuck: false,
        dying: false,
        side: [0.0; 3],
        speed_factor: 0.0,
        anim_action: 0,
        pos: [0.0; 3],
        cell_interior: None,
        ground_height: None,
    }
}
#[test]
fn e8950_animsel() {
    let mut s = seams8950();
    s.third_person = false;
    s.anim_normal_group = Some(7);
    s.anim_first_group = 7;
    s.anim_delta = [1.0, 2.0, 3.0];
    let mut log = Vec::new();
    let (delta, _) = v007e8950(0, 0.1, &s, &mut log);
    assert_eq!(delta, [1.0, 2.0, 3.0]);
}
#[test]
fn e8950_stuck() {
    let mut s = seams8950();
    s.has_controller = true;
    s.listener_stuck = true;
    s.anim_delta = [5.0; 3];
    let mut log = Vec::new();
    let (delta, _) = v007e8950(0, 0.1, &s, &mut log);
    assert_eq!(delta, [0.0; 3]);
}
#[test]
fn e8950_side() {
    let mut s = seams8950();
    s.side = [3.0, 4.0, 0.0];
    s.anim_delta = [0.0, 2.0, 0.0];
    let mut log = Vec::new();
    let (delta, _) = v007e8950(1, 0.1, &s, &mut log);
    assert!((delta[0] - 1.2).abs() < 1e-6);
    assert!((delta[1] - 1.6).abs() < 1e-6);
}
#[test]
fn e8950_height() {
    let mut s = seams8950();
    s.pos = [0.0, 0.0, 10.0];
    s.cell_interior = Some(false);
    s.ground_height = Some(50.0);
    let mut log = Vec::new();
    let (_, new_pos) = v007e8950(0, 0.1, &s, &mut log);
    assert_eq!(new_pos, Some([0.0, 0.0, 82.0]));
    assert!(log.contains(&"set_pos_ground".to_string()));
}
#[test]
fn e8950_coldis() {
    let mut s = seams8950();
    s.collision_disabled = true;
    s.anim_delta = [1.0, 0.0, 0.0];
    s.pos = [10.0; 3];
    let mut log = Vec::new();
    let (_, new_pos) = v007e8950(0, 0.1, &s, &mut log);
    assert_eq!(new_pos, Some([11.0, 10.0, 10.0]));
    assert!(log.contains(&"set_pos".to_string()));
    assert!(!log.contains(&"move".to_string()));
}

// ---------- b04 ----------
fn proc_ok() -> Proc0d40 {
    Proc0d40 {
        state_is_4: false,
        state_matches: true,
        check_b8_nonzero: false,
        actor_check: false,
        check_08_nonzero: false,
        flag_f0: false,
    }
}
fn seams0d40() -> Seams0d40 {
    Seams0d40 {
        actor_busy: false,
        has_handler: false,
        process: None,
        queue_msg: None,
        request_flag: false,
        handler_result: 0,
    }
}
#[test]
fn e0d40_m72() {
    let mut m = Mover0d40 { flag72: true, ..Default::default() };
    let s = seams0d40();
    let mut log = Vec::new();
    v007e0d40(&mut m, &s, &mut log);
    assert_eq!(log, vec!["seam780:1", "end_seam"]);
    assert!(m.flag78);
    assert!(!m.flag72);
}
#[test]
fn e0d40_busy() {
    let mut m = Mover0d40::default();
    let mut s = seams0d40();
    s.actor_busy = true;
    s.has_handler = true;
    let mut log = Vec::new();
    v007e0d40(&mut m, &s, &mut log);
    assert_eq!(log, vec!["handler_v70", "end_seam"]);
}
#[test]
fn e0d40_msg0() {
    let mut m = Mover0d40 { waiting: true, ..Default::default() };
    let mut s = seams0d40();
    s.process = Some(proc_ok());
    s.queue_msg = Some((0, Some(Sol0d40 { valid: true, index: 0, count: 1, has_node: true })));
    let mut log = Vec::new();
    v007e0d40(&mut m, &s, &mut log);
    assert_eq!(m.content_count, 3);
    assert!(!m.waiting);
    assert!(log.contains(&"seam0ae0".to_string()));
}
#[test]
fn e0d40_msg1_fallback() {
    let mut m = Mover0d40 { waiting: true, ..Default::default() };
    let mut s = seams0d40();
    s.process = Some(proc_ok());
    s.request_flag = true;
    s.queue_msg = Some((1, Some(Sol0d40 { valid: false, index: -1, count: 0, has_node: false })));
    let mut log = Vec::new();
    v007e0d40(&mut m, &s, &mut log);
    assert_eq!(m.content_count, 7);
    assert!(log.contains(&"reset1".to_string()));
    assert!(log.contains(&"seam_f400".to_string()));
}
#[test]
fn e0d40_secb() {
    let mut m = Mover0d40::default();
    let mut s = seams0d40();
    s.process = Some(proc_ok());
    s.has_handler = true;
    s.handler_result = 5;
    let mut log = Vec::new();
    v007e0d40(&mut m, &s, &mut log);
    assert_eq!(m.content_count, 6);
}

#[test]
fn e7090_state3() {
    let mut log = Vec::new();
    let mut adds = Vec::new();
    let mut out = None;
    v007e7090(Some(3), &[], false, 1.0, 1.0, &|_h, v| v, &mut log, &mut adds, &mut out);
    assert!(log.is_empty());
    assert!(adds.is_empty());
}
#[test]
fn e7090_kind4() {
    let c = Contact7090 {
        kind: 4,
        radius: 10.0,
        heading: 0.0,
        velocity: [100.0, 0.0, 0.0],
        pos: [0.0; 3],
        controller: None,
    };
    let mut log = Vec::new();
    let mut adds = Vec::new();
    let mut out = None;
    v007e7090(Some(0), &[c], true, 2.0, 1.0, &|_h, v| v, &mut log, &mut adds, &mut out);
    assert_eq!(adds.len(), 2);
    assert!((adds[0].1 - 10.0).abs() < 1e-6);
    assert_eq!(adds[0].3, 0);
    assert_eq!(out, Some(3));
}
#[test]
fn e7090_small_vel() {
    let c = Contact7090 {
        kind: 5,
        radius: 10.0,
        heading: 0.0,
        velocity: [1.0, 0.0, 0.0],
        pos: [0.0; 3],
        controller: None,
    };
    let mut log = Vec::new();
    let mut adds = Vec::new();
    let mut out = None;
    v007e7090(None, &[c], true, 2.0, 1.0, &|_h, v| v, &mut log, &mut adds, &mut out);
    assert_eq!(adds.len(), 1);
    assert!((adds[0].1 - 20.0).abs() < 1e-6);
    assert_eq!(adds[0].3, 2);
}

// ---------- b05 ----------
fn watch_target(id: u32) -> WatchTarget {
    WatchTarget { id, disabled: false, flag5: false, dead: false, deleted: false }
}
#[test]
fn f2f90_changed() {
    let mut entries = vec![WatchEntry {
        has_actor: true,
        target: Some(watch_target(7)),
        current: Some(9),
        watcher_combat: false,
        time: 0,
    }];
    let mut log = Vec::new();
    v007f2f90(&mut entries, 0, 0, 10.0, false, None, &mut log);
    assert_eq!(log, vec!["on_target_changed", "on_entries_changed"]);
}
#[test]
fn f2f90_timeout() {
    let mut entries = vec![WatchEntry {
        has_actor: true,
        target: Some(watch_target(7)),
        current: Some(7),
        watcher_combat: false,
        time: 0,
    }];
    let mut log = Vec::new();
    v007f2f90(&mut entries, 100000, 100000, 10.0, false, None, &mut log);
    assert!(entries.is_empty());
    assert!(log.contains(&"on_entries_changed".to_string()));
}
#[test]
fn f2f90_target_invalid() {
    let mut t = watch_target(7);
    t.flag5 = true;
    let mut entries = vec![WatchEntry {
        has_actor: true,
        target: Some(t),
        current: Some(7),
        watcher_combat: false,
        time: 0,
    }];
    let mut log = Vec::new();
    v007f2f90(&mut entries, 5000, 5000, 100.0, false, None, &mut log);
    assert!(entries[0].target.is_none());
    assert!(!log.iter().any(|l| l.starts_with("reset")));
}
#[test]
fn f2f90_reset() {
    let mut entries = vec![WatchEntry {
        has_actor: true,
        target: Some(watch_target(7)),
        current: Some(7),
        watcher_combat: false,
        time: 0,
    }];
    let mut log = Vec::new();
    v007f2f90(&mut entries, 5000, 5000, 100.0, false, None, &mut log);
    assert!(log.contains(&"reset:0".to_string()));
}
#[test]
fn fa0a0_verts() {
    let mut log = Vec::new();
    let v = v007fa0a0(10.0, 20.0, 2.0, 3.0, 100, 50, &mut log);
    assert_eq!((v[0].x, v[0].y, v[0].u, v[0].v), (10.0, 20.0, 0.0, 0.0));
    assert_eq!((v[1].x, v[1].y, v[1].u, v[1].v), (10.0, 170.0, 0.0, 1.0));
    assert_eq!((v[2].x, v[2].y, v[2].u, v[2].v), (210.0, 20.0, 1.0, 0.0));
    assert_eq!((v[3].x, v[3].y, v[3].u, v[3].v), (210.0, 170.0, 1.0, 1.0));
    assert_eq!(v[0].rhw, 1.0);
}
#[test]
fn fa0a0_order() {
    let mut log = Vec::new();
    v007fa0a0(0.0, 0.0, 1.0, 1.0, 1, 1, &mut log);
    assert_eq!(
        log,
        vec![
            "set_stage:0:1",
            "set_texture:0:0",
            "get_decl",
            "set_fvf:0x104",
            "draw:5:2:24",
            "set_fvf:0",
            "set_decl",
            "commit"
        ]
    );
}

// ---------- b06 ----------
#[test]
fn ec020_early() {
    let mut d = Dialogue { current: Some(1), current_active: false, ..Default::default() };
    let mut log = Vec::new();
    v007ec020(&mut d, true, &mut log);
    assert!(log.is_empty());
}
#[test]
fn ec020_noroot() {
    let mut d = Dialogue { speaker_id: 1, partner_id: 2, ..Default::default() };
    let mut log = Vec::new();
    v007ec020(&mut d, true, &mut log);
    assert_eq!(log, vec!["speaker_finish:1", "partner_finish:1"]);
}
#[test]
fn ec020_queue() {
    let mut topic = TopicState::default();
    topic.actor = Some(ActorInfo { id: 3, is_actor: true, ..Default::default() });
    let mut d = Dialogue {
        speaker_id: 1,
        partner_id: 2,
        talking: true,
        topic: Some(topic),
        response: Some(ResponseState { object: Some(5), ..Default::default() }),
        pending: true,
        speaker_has_process: true,
        ..Default::default()
    };
    let mut log = Vec::new();
    v007ec020(&mut d, true, &mut log);
    assert_eq!(log, vec!["queue", "schedule:queued", "speaker_update"]);
    assert!(!d.pending);
}
#[test]
fn ec020_delay() {
    let mut topic = TopicState::default();
    topic.actor = Some(ActorInfo { id: 9, is_actor: false, ..Default::default() });
    let mut d = Dialogue {
        speaker_id: 1,
        partner_id: 2,
        talking: true,
        topic: Some(topic),
        response: Some(ResponseState::default()),
        ..Default::default()
    };
    let mut log = Vec::new();
    v007ec020(&mut d, true, &mut log);
    assert_eq!(d.delay, 10.0);
}

// ---------- b07 ----------
fn seams8080() -> Seams8080 {
    Seams8080 {
        can_move: true,
        sub_result: 0,
        has_controller: true,
        sleeping: false,
        sleeping_result: 0,
        mode: 1,
        controller_fall: 0.0,
        can_repath: false,
        heading_step: 0.0,
        step_result: 0,
        follow_ok: true,
        avoid_enabled: false,
        avoid_result: 0,
        avoid_timer_setting: 0.0,
        path_is_final: false,
        path_count: 0,
        dest_valid: false,
        mover_state6: false,
        heading_extra: 0.0,
        delta_len: 0.0,
        delta_len_after: 0.0,
        tether_dot: 1.0,
        remaining: 0.0,
    }
}
#[test]
fn e8080_state5() {
    let mut u = Upd8080 { state: 5, ..Default::default() };
    let s = seams8080();
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 5);
    assert!(log.is_empty());
}
#[test]
fn e8080_path5() {
    let mut u = Upd8080 { has_path: true, ..Default::default() };
    let mut s = seams8080();
    s.can_move = false;
    s.sub_result = 5;
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 5);
    assert_eq!(u.state, 5);
    assert_eq!(log, vec!["sub_path", "seam16d0"]);
}
#[test]
fn e8080_dt0() {
    let mut u = Upd8080::default();
    let s = seams8080();
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.0, &s, &mut log), 0);
    assert_eq!(log, vec!["seam16d0"]);
}
#[test]
fn e8080_fall() {
    let mut u = Upd8080 { fall_time: 0.7, ..Default::default() };
    let s = seams8080();
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 4);
}
#[test]
fn e8080_rotate() {
    let mut u = Upd8080 { rotate_mode: true, ..Default::default() };
    let s = seams8080();
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 0);
    for want in ["seam3780", "seam1290", "delta_zero", "mover_reset"] {
        assert!(log.contains(&want.to_string()), "missing {}", want);
    }
}
#[test]
fn e8080_avoid3() {
    let mut u = Upd8080 { avoid_state: 2, wait_time: 5.0, ..Default::default() };
    let mut s = seams8080();
    s.avoid_result = 3;
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 1.0, &s, &mut log), 1);
}
#[test]
fn e8080_step2() {
    let mut u = Upd8080::default();
    let mut s = seams8080();
    s.step_result = 2;
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 3);
}
#[test]
fn e8080_blocked() {
    let mut u = Upd8080::default();
    let mut s = seams8080();
    s.follow_ok = false;
    let mut log = Vec::new();
    assert_eq!(v007e8080(&mut u, 0.1, &s, &mut log), 1);
    assert_eq!(u.avoid_state, 5);
}

// ---------- b08 ----------
fn seams74<'a>(pick: &'a dyn Fn(f32, f32) -> f32) -> Seams74f0<'a> {
    Seams74f0 {
        target: Some(Target74 { visible: true, flag20: false }),
        fall_value: 0.0,
        fall_threshold: 0.0,
        dest_present: false,
        player_is_destination: false,
        path_end_near_player: false,
        request_hard: false,
        threshold: 1.5,
        wait_setting: 3.0,
        avoid_timer_setting: 4.0,
        timer_setting_bc: 0.0,
        timer_setting_834: 0.0,
        radius68: 1.0,
        node_height: 2.5,
        actor_pos: [0.0; 3],
        time_scale: 1.0,
        timer_pick: pick,
    }
}
fn contact74() -> Contact74 {
    Contact74 {
        is_player: false,
        weight: 1.0,
        moving_type: false,
        stationary_check: false,
        loc_known: false,
        loc_near: false,
        is_destination: false,
        mode_flag_200: false,
        can_pass: true,
        end_near: false,
        kind: 1,
        radius: 5.0,
        pos: [10.0, 0.0, 0.0],
        velocity_point: [0.0; 3],
        controller_pos: None,
    }
}
#[test]
fn e74f0_gate() {
    let pick = |a: f32, b: f32| a.max(b);
    let mut s = seams74(&pick);
    s.target = None;
    let mut a = Avoid74f0 { move_delta: [1.0, 0.0, 0.0], ..Default::default() };
    let mut log = Vec::new();
    let mut nodes = Vec::new();
    assert_eq!(v007e74f0(&mut a, 0.1, &[], &s, &mut log, &mut nodes), 0);
}
#[test]
fn e74f0_delta_gate() {
    let pick = |a: f32, b: f32| a.max(b);
    let s = seams74(&pick);
    let mut a = Avoid74f0 {
        avoid_state: 1,
        move_delta: [0.3, 0.0, 0.0],
        ..Default::default()
    };
    let mut log = Vec::new();
    let mut nodes = Vec::new();
    assert_eq!(v007e74f0(&mut a, 0.1, &[], &s, &mut log, &mut nodes), 0);
}
#[test]
fn e74f0_decay() {
    let pick = |a: f32, b: f32| a.max(b);
    let s = seams74(&pick);
    let mut a = Avoid74f0 {
        avoid_state: 1,
        move_delta: [1.0, 0.0, 0.0],
        detection: 0.5,
        ..Default::default()
    };
    let mut log = Vec::new();
    let mut nodes = Vec::new();
    assert_eq!(v007e74f0(&mut a, 0.2, &[], &s, &mut log, &mut nodes), 0);
    assert!((a.detection - 0.3).abs() < 1e-6);
}
#[test]
fn e74f0_blocked() {
    let pick = |a: f32, b: f32| a.max(b);
    let s = seams74(&pick);
    let mut c = contact74();
    c.moving_type = true;
    c.can_pass = false;
    c.weight = 2.0;
    let mut a = Avoid74f0 {
        avoid_state: 1,
        move_delta: [1.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut log = Vec::new();
    let mut nodes = Vec::new();
    assert_eq!(v007e74f0(&mut a, 1.0, &[c], &s, &mut log, &mut nodes), 1);
    assert_eq!(a.wait_time, 3.0);
    assert_eq!(a.avoid_timer, 4.0);
}
#[test]
fn e74f0_nodes() {
    let pick = |a: f32, b: f32| a.max(b);
    let s = seams74(&pick);
    let c = contact74();
    let mut a = Avoid74f0 {
        avoid_state: 1,
        move_delta: [1.0, 0.0, 0.0],
        ..Default::default()
    };
    let mut log = Vec::new();
    let mut nodes = Vec::new();
    assert_eq!(v007e74f0(&mut a, 1.0, &[c], &s, &mut log, &mut nodes), 2);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].0, [10.0, 0.0, 0.0]);
    assert!((nodes[0].1 - 7.5).abs() < 1e-6);
    assert_eq!(nodes[0].2, 2.5);
    assert_eq!(nodes[0].3, 2);
}
