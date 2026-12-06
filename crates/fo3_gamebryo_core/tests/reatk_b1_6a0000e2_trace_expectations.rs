//! テスト期待値: 実装を書く前に、各原典本体の計算トレースだけから作成した。
use fo3_gamebryo_core::reatk_b1_6a0000e2::f01::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f02::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f03::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f04::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f05::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f06::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f07::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f08::*;
use fo3_gamebryo_core::reatk_b1_6a0000e2::f09::*;

fn collect() -> (std::rc::Rc<std::cell::RefCell<Vec<String>>>, impl FnMut(String)) {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l2 = log.clone();
    (log, move |s: String| l2.borrow_mut().push(s))
}

// ---- 0x006a81a0 ----
#[test]
fn t6a81a0_no_target() {
    let (log, ev) = collect();
    dispel_tick(&DispelInput { has_target: false, ..Default::default() }, ev);
    assert_eq!(*log.borrow(), vec!["clear_effect"]);
}

#[test]
fn t6a81a0_value_nonzero() {
    let (log, ev) = collect();
    let inp = DispelInput { has_target: true, actor: Some(7), actor_value: 1.0, ..Default::default() };
    dispel_tick(&inp, ev);
    assert_eq!(*log.borrow(), vec!["clear_effect"]);
}

#[test]
fn t6a81a0_player_path() {
    let (log, ev) = collect();
    let inp = DispelInput {
        has_target: true, actor: Some(7), actor_value: 0.0,
        runtime_present: true, is_player_actor: true, ..Default::default()
    };
    dispel_tick(&inp, ev);
    assert_eq!(*log.borrow(), vec!["clear_effect", "player:set_float:1,0", "actor:after:7"]);
}

#[test]
fn t6a81a0_process_paths() {
    for (state, expect_notify) in [(Some(2), true), (Some(4), false), (None, false)] {
        let (log, ev) = collect();
        let inp = DispelInput {
            has_target: true, actor: Some(7), actor_value: 0.0,
            runtime_present: true, is_player_actor: false, process_state: state,
            ..Default::default()
        };
        dispel_tick(&inp, ev);
        let l = log.borrow();
        assert_eq!(l[0], "clear_effect");
        assert_eq!(l.iter().any(|s| s == "process:notify:7,0"), expect_notify, "state={state:?}");
        assert_eq!(l[l.len() - 1], "actor:after:7");
    }
    let (log, ev) = collect();
    let inp = DispelInput {
        has_target: true, actor: Some(7), actor_value: 0.0,
        runtime_present: false, process_state: Some(1), ..Default::default()
    };
    dispel_tick(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "process:notify:7,0"));
}

#[test]
fn t6a81a0_effect_create() {
    let (log, ev) = collect();
    let inp = DispelInput {
        has_target: true, actor: Some(7), actor_value: 0.0,
        setting_len: 3, effect_valid: true, ..Default::default()
    };
    dispel_tick(&inp, ev);
    assert_eq!(*log.borrow(), vec!["clear_effect", "actor:after:7", "effect:create:7", "manager:add_effect"]);
    let (log, ev) = collect();
    let inp = DispelInput {
        has_target: true, actor: Some(7), actor_value: 0.0,
        setting_len: 3, effect_valid: false, ..Default::default()
    };
    dispel_tick(&inp, ev);
    assert_eq!(*log.borrow(), vec!["clear_effect", "actor:after:7", "effect:create:7", "effect:delete"]);
}

// ---- 0x006b4390 ----
fn ray_base() -> RayInput {
    RayInput {
        shooter_actor: None, has_effect: true,
        my_pos: [10.0, 0.0, 5.0], player_pos: [0.0, 0.0, 0.0],
        player_eye_height: 100.0, player_eye_scale: 0.5,
        has_owner: false, cell_has_world: true,
        hits: vec![], player_id: 1, self_id: 2,
    }
}

#[test]
fn t6b4390_early_returns() {
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.shooter_actor = Some(9);
    raycast_on_hit(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.has_effect = false;
    raycast_on_hit(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.shooter_actor = Some(1);
    raycast_on_hit(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "filter:player"));
}

#[test]
fn t6b4390_hit_search() {
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.hits = vec![
        RayHit { has_object: false, form: Some(50), actor: Some(8), actor_dead: false, fraction: 0.25 },
        RayHit { has_object: true, form: Some(50), actor: Some(1), actor_dead: false, fraction: 0.25 },
        RayHit { has_object: true, form: Some(50), actor: Some(8), actor_dead: false, fraction: 0.5 },
        RayHit { has_object: true, form: Some(51), actor: Some(9), actor_dead: false, fraction: 0.75 },
    ];
    raycast_on_hit(&inp, ev);
    assert_eq!(*log.borrow(), vec![
        "filter:player", "pick:from:0,0,50", "pick:to:10,0,5", "cast", "hit:5,0,27.5:50:8",
    ]);
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.hits = vec![
        RayHit { has_object: true, form: Some(50), actor: Some(8), actor_dead: true, fraction: 0.5 },
        RayHit { has_object: true, form: Some(50), actor: Some(2), actor_dead: false, fraction: 0.5 },
        RayHit { has_object: true, form: None, actor: Some(8), actor_dead: false, fraction: 0.5 },
    ];
    raycast_on_hit(&inp, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("hit:")));
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.cell_has_world = false;
    raycast_on_hit(&inp, ev);
    assert_eq!(*log.borrow(), vec!["filter:player", "pick:from:0,0,50", "pick:to:10,0,5"]);
    let (log, ev) = collect();
    let mut inp = ray_base();
    inp.has_owner = true;
    raycast_on_hit(&inp, ev);
    assert_eq!(log.borrow()[0], "filter:owner");
}

// ---- 0x006ab8b0 ----
fn beam_base() -> BeamInput {
    BeamInput {
        a: 3, b: 4, has_visual: true, visual_flags: 0,
        source: None, self_lookup: None, counter: 0, generic_id: 0,
        who_is_player: true, timer_global: 0.0, timer: 0.0,
        unk_a4: 0, packet: None,
    }
}

#[test]
fn t6ab8b0_counter_fallback() {
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.counter = 0xffff;
    let out = beam_update(&inp, ev);
    assert_eq!(out.counter, 10);
    assert_eq!(*log.borrow(), vec!["base:3,4", "visual:set_packed:655367"]);
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.counter = 41;
    let out = beam_update(&inp, ev);
    assert_eq!(out.counter, 42);
    assert_eq!(log.borrow()[1], "visual:set_packed:2752519");
}

#[test]
fn t6ab8b0_id_paths() {
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.self_lookup = Some(LookupRes { packed_high: 9 });
    inp.visual_flags = 0xff;
    beam_update(&inp, ev);
    assert_eq!(log.borrow()[1], "visual:set_packed:589959");
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.source = Some(BeamSource::Actor { picked: Some(11), picked_high: 5, lookup: None });
    beam_update(&inp, ev);
    assert_eq!(log.borrow()[1], "visual:set_packed:327687");
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.source = Some(BeamSource::Actor { picked: None, picked_high: 0, lookup: Some(LookupRes { packed_high: 6 }) });
    beam_update(&inp, ev);
    assert_eq!(log.borrow()[1], "visual:set_packed:393223");
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.source = Some(BeamSource::Actor { picked: None, picked_high: 0, lookup: None });
    inp.generic_id = 77;
    beam_update(&inp, ev);
    assert_eq!(log.borrow()[1], "visual:set_packed:5046279");
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.has_visual = false;
    inp.who_is_player = false;
    inp.timer_global = 2.5;
    inp.timer = 1.5;
    let out = beam_update(&inp, ev);
    assert_eq!(out.timer, 4.0);
    assert_eq!(*log.borrow(), vec!["base:3,4", "timer:update"]);
}

#[test]
fn t6ab8b0_packet_target() {
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.has_visual = false;
    inp.packet = Some(BeamPacket {
        pos: [0.0, 0.0, 0.0], unk1c: 21, has_node: true,
        target: Some([3.0, 4.0, 12.0]), self_pos: [0.0, 0.0, 0.0],
        ctrl_flag: false, unk80: 33, list: vec![],
    });
    inp.unk_a4 = 1;
    let out = beam_update(&inp, ev);
    let l = log.borrow();
    assert_eq!(l[0], "base:3,4");
    assert!(l.iter().any(|s| s == "node:pos"));
    assert!(l.iter().any(|s| s == "node:rot_from_packet"));
    assert!(l.iter().any(|s| s == "ctrl:range:21,13,33,1"), "{l:?}");
    assert!(l.iter().any(|s| s.starts_with("node:aim_rot:")), "{l:?}");
    assert_eq!(l[l.len() - 1], "queue:free_packet");
    assert_eq!(out.state_a4, 1);
}

#[test]
fn t6ab8b0_packet_no_target() {
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.visual_flags = 0x10;
    inp.packet = Some(BeamPacket {
        pos: [6.0, 8.0, 0.0], unk1c: 22, has_node: true,
        target: None, self_pos: [0.0, 0.0, 0.0],
        ctrl_flag: true, unk80: 34, list: vec![(100, true), (101, false)],
    });
    inp.unk_a4 = 0;
    let out = beam_update(&inp, ev);
    let l = log.borrow();
    assert!(l.iter().any(|s| s == "ctrl:range:22,10,34,0"), "{l:?}");
    assert!(l.iter().any(|s| s == "visual:set_packed:16400"), "{l:?}");
    assert!(l.iter().any(|s| s == "list:notify:100"));
    assert!(!l.iter().any(|s| s == "list:notify:101"));
    assert_eq!(out.state_a4, 2);
    let (log, ev) = collect();
    let mut inp = beam_base();
    inp.has_visual = false;
    beam_update(&inp, ev);
    assert_eq!(*log.borrow(), vec!["base:3,4"]);
}

// ---- 0x006b9320 ----
fn lift_base() -> LiftInput {
    LiftInput {
        has_target_link: true, target: Some(7),
        has_caster_link: true, caster: Some(8),
        has_body: true, target_dying: false,
        state: 0, state_time: 0.0, elapsed: 0.0,
        process_flag28: true, seconds: 0.5,
        body_pos: [0.0, 0.0, 0.0], caster_pos: [10.0, 0.0, 0.0], anchor_pos: [1.0, 2.0, 3.0],
        caster_key: 55, has_anim: true, has_node: true,
        is_npc: false, has_facegen: false, global_depth: 0.25,
    }
}

#[test]
fn t6b9320_no_caster_dispel() {
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.caster = None;
    lift_update(&inp, ev);
    assert_eq!(*log.borrow(), vec!["dispel:true"]);
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.has_body = false;
    lift_update(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.target_dying = true;
    lift_update(&inp, ev);
    assert_eq!(*log.borrow(), vec!["dispel:false"]);
}

#[test]
fn t6b9320_state10() {
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.elapsed = 1.0;
    inp.process_flag28 = false;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 10);
    assert_eq!(out.state_time, 0.0);
    let l = log.borrow();
    assert_eq!(l[0], "process:set_flag:true");
    assert!(l.iter().any(|s| s == "body:move:lerp=0.25:fx=-0"), "{l:?}");
    assert_eq!(l[l.len() - 1], "target:set_key:55");
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 10;
    inp.elapsed = 6.0;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 20);
    assert!(log.borrow().iter().any(|s| s.starts_with("body:move:")));
}

#[test]
fn t6b9320_states_20_to_50() {
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 20;
    inp.elapsed = 3.0;
    inp.process_flag28 = false;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 30);
    assert_eq!(out.state_time, 3.0);
    assert_eq!(*log.borrow(), vec![
        "target:anim_on", "anim:reset:0,0,-1,-1", "node:fade:0",
        "process:set_flag:false", "extras:clear:0",
    ]);
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 20;
    inp.has_node = false;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 20);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 30;
    inp.state_time = 1.0;
    inp.elapsed = 3.5;
    inp.is_npc = true;
    inp.has_facegen = true;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 40);
    assert_eq!(out.state_time, 3.5);
    assert_eq!(*log.borrow(), vec![
        "node:flags:6,1,0,1", "npc:apply_race", "facegen:off",
    ]);
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 40;
    inp.state_time = 0.0;
    inp.elapsed = 1.5;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 50);
    assert_eq!(*log.borrow(), vec!["target:posture:4", "target:face_off", "spell:apply_a"]);
    let (log, ev) = collect();
    let mut inp = lift_base();
    inp.state = 50;
    let out = lift_update(&inp, ev);
    assert_eq!(out.state, 50);
    assert_eq!(*log.borrow(), vec!["process:clear_flag", "spell:apply_b"]);
    assert_eq!(seam_lerp_factor(1.0, 0.25), 0.25);
    assert_eq!(seam_lerp_factor(1.0, 2.0), 1.0);
    assert_eq!(seam_lerp_factor(1.0, -1.0), 0.0);
}

// ---- 0x006a95d0 ----
fn launch_base() -> LaunchInput {
    LaunchInput {
        busy: false, base_value: 2.0, factor: 3.0, cap: 5.0, floor: 1.0,
        pos: [1.0, 2.0, 3.0], arg: 9, has_node: true, node_dir: [0.0, 1.0, 0.0],
        dir_factor: 2.0, skip: false, named_node: true,
        timer_ready: true, actor_present: true, actor_flags: 0x8000,
        holder_present: true, holder_info: true,
        v3c: 31, v90: 32, self_pos: [4.0, 5.0, 6.0],
        ctrl_present: true, ctrl_kind_match: true, seq_present: true,
        side_node: true, seq_scale: 0.75,
        sound_present: true, sound_id: 77,
    }
}

#[test]
fn t6a95d0_scale_clamp() {
    let (_log, ev) = collect();
    let out = launch(&launch_base(), ev);
    assert_eq!(out.scale, 5.0);
    assert_eq!(out.state_a4, 2);
    let (_log, ev) = collect();
    let mut inp = launch_base();
    inp.base_value = 0.1;
    let out = launch(&inp, ev);
    assert_eq!(out.scale, 1.0);
    let (log, ev) = collect();
    let mut inp = launch_base();
    inp.busy = true;
    launch(&inp, ev);
    assert!(log.borrow().is_empty());
}

#[test]
fn t6a95d0_full_sequence() {
    let (log, ev) = collect();
    launch(&launch_base(), ev);
    assert_eq!(*log.borrow(), vec![
        "adjust_pos",
        "launch:1,2,3:0,2,0:9",
        "node:store_pos",
        "named:set_scale:5",
        "timer:reset",
        "self:flag310",
        "info:set_flags:49152", // 0x8000 | 0x4000
        "holder:notify",
        "track:fire:32,31:4,5,6",
        "ctrl:reset_time:0",
        "seq:start:0,0,1,0,0,0",
        "ctrl:flag8",
        "seq:set_time:min",
        "side:update:0,0.75",
        "sound:play:77:258:4,5,6",
        "sound:finish:0",
    ]);
}

#[test]
fn t6a95d0_skip_sequence() {
    let (log, ev) = collect();
    let mut inp = launch_base();
    inp.skip = true;
    launch(&inp, ev);
    assert_eq!(*log.borrow(), vec![
        "adjust_pos",
        "launch:1,2,3:0,2,0:9",
        "timer:reset",
        "ctrl:reset_time:0",
        "seq:start:0,0,1,0,0,0",
        "ctrl:flag8",
        "seq:set_time:min",
        "side:update:0,0.75",
    ]);
}

// ---- 0x006b99a0 ----
fn apply_base() -> ApplyInput {
    ApplyInput {
        has_ctrl: true, actor: Some(ApplyActor {
            checks_pass: true, has_f8: true, sub_flag: 0,
            node_present: true, held_found: true, record_present: true,
            vf00: 12.5, vf0c: 2.5,
        }),
        ctrl_value: 44,
    }
}

#[test]
fn t6b99a0_dispels() {
    let (log, ev) = collect();
    let mut inp = apply_base();
    inp.has_ctrl = false;
    apply_effect(&inp, ev);
    assert_eq!(*log.borrow(), vec!["dispel:1"]);
    let (log, ev) = collect();
    let mut inp = apply_base();
    inp.actor = None;
    apply_effect(&inp, ev);
    assert_eq!(*log.borrow(), vec!["dispel:0"]);
    let (log, ev) = collect();
    let mut inp = apply_base();
    inp.actor.as_mut().unwrap().checks_pass = false;
    apply_effect(&inp, ev);
    assert_eq!(*log.borrow(), vec!["dispel:0"]);
}

#[test]
fn t6b99a0_apply_sequence() {
    let (log, ev) = collect();
    apply_effect(&apply_base(), ev);
    assert_eq!(*log.borrow(), vec![
        "actor:clear_d4:0",
        "actor:posture:4",
        "actor:clear428:0",
        "sub:enable:1",
        "actor:face:1",
        "actor:set_ctrl:44",
        "node:adjust",
        "actor:activate",
        "sub:disable:0",
        "actor:reset_fe:0",
        "actor:move:16:10:0",
        "actor:posture_reset",
        "actor:attach_node",
        "flag:create:27",
        "flag:init:27",
        "flag:set_bits:0x1006",
        "flag:set_18:25",
        "actor:add_flag",
        "held:update:1,1,0,1",
        "held:lookup_name",
        "rec:assign",
        "rec:set_dc:6",
        "rec:read_pos",
        "rec:read_rot",
    ]);
    let (log, ev) = collect();
    let mut inp = apply_base();
    let a = inp.actor.as_mut().unwrap();
    a.node_present = false;
    a.sub_flag = 3;
    a.has_f8 = false;
    apply_effect(&inp, ev);
    let l = log.borrow();
    assert!(!l.iter().any(|s| s.starts_with("node:")));
    assert!(!l.iter().any(|s| s.starts_with("held:")));
    assert!(!l.iter().any(|s| s == "sub:enable:1"));
    assert!(!l.iter().any(|s| s == "actor:clear428:0"));
    assert!(l.iter().any(|s| s == "actor:add_flag"));
}

// ---- 0x006ab0c0 ----
fn impact_base() -> ImpactInput {
    ImpactInput {
        target: None, process_present: true, process_flags: 0x8000, process_flag8000: true,
        node_present: true, node_dir: [0.0, 0.0, 1.0], node_translate: [0.0, 0.0, 13.0],
        target_node: false, silent: false, cell_id: 61, track_a: 71,
        self_pos: [1.0, 1.0, 1.0], area_value: 0, clip_present: false, clip_path: 0,
    }
}

#[test]
fn t6ab0c0_blocked_actor() {
    let (log, ev) = collect();
    let mut inp = impact_base();
    inp.target = Some(ImpactTarget { is_actor: true, actor_blocks: true, is_player: false, player_can_hear: false });
    impact(&inp, [0.0, 0.0, 0.0], 2, ev);
    assert!(log.borrow().is_empty());
}

#[test]
fn t6ab0c0_full_sequence() {
    let (log, ev) = collect();
    let mut inp = impact_base();
    inp.target = Some(ImpactTarget { is_actor: false, actor_blocks: false, is_player: false, player_can_hear: false });
    inp.target_node = true;
    inp.area_value = 4;
    inp.clip_present = true;
    inp.clip_path = 88;
    impact(&inp, [0.0, 0.0, 0.0], 2, ev);
    assert_eq!(*log.borrow(), vec![
        "store_cc",
        "self:v196",
        "process:set_handle:49152",
        "state:1",
        "launch:0,0,0:0,0,1:2",
        "source:set",
        "spine:attach",
        "ctrl:range:0.01:13",
        "track:fire:71,61:1,1,1",
        "source:clear",
        "area:spawn:4",
        "area:name",
        "sound:play:88:258:1,1,1",
        "sound:finish:0",
    ]);
}

#[test]
fn t6ab0c0_player_and_silent() {
    let (log, ev) = collect();
    let mut inp = impact_base();
    inp.target = Some(ImpactTarget { is_actor: false, actor_blocks: false, is_player: true, player_can_hear: false });
    inp.silent = true;
    inp.area_value = 4;
    inp.clip_present = true;
    impact(&inp, [0.0, 0.0, 0.0], 2, ev);
    let l = log.borrow();
    assert!(!l.iter().any(|s| s == "source:set"));
    assert!(!l.iter().any(|s| s.starts_with("track:")));
    assert!(!l.iter().any(|s| s.starts_with("sound:")));
    assert!(l.iter().any(|s| s == "area:spawn:4"));
    assert!(l.iter().any(|s| s == "source:clear"));
}

// ---- 0x006a9e40 / 0x006ac670 ----
fn attach_base() -> AttachInput {
    AttachInput {
        process_present: true, process_level: 0,
        controller_present: false,
        cell: Some(AttachCell { interior: false, has_world: true, gravity: 2.0 }),
        world_id: 5, pos: [1.0, 2.0, 3.0], unit_scale: 0.5,
        filter_disabled: false, link: None, self_node_filter: 0x30007,
        player_flag: true, default_gravity: 9.0,
        current_world: None, world_enabled: true,
        node_matches: false, filter_group: 12,
    }
}

#[test]
fn t6a9e40_early_return() {
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.process_level = 1;
    attach_controller_a(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.process_present = false;
    attach_controller_b(&inp, ev);
    assert!(log.borrow().is_empty());
}

#[test]
fn t6a9e40_create_a() {
    let (log, ev) = collect();
    attach_controller_a(&attach_base(), ev);
    assert_eq!(*log.borrow(), vec![
        "cinfo:init:1",
        "cinfo:radius:1",
        "cinfo:node",
        "cinfo:pos:0.5,1,1.5",
        "cinfo:world:5",
        "cinfo:shape:capsule:1,1",
        "cinfo:filter:196615",
        "cinfo:mode:6",
        "ctrl:create",
        "ctrl:flag:0x100000:true",
        "ctrl:flag:0x80000:true",
        "process:set_controller",
        "ctrl:register:1000",
        "ctrl:gravity:1",
        "ctrl:set_world:5",
        "ctrl:set_node",
        "ctrl:disable",
        "ctrl:pose_reset:1",
        "node:refresh",
        "node:update:6,1,0,1",
        "ctrl:set_pos_raw:1,2,11",
        "world:add:12",
    ]);
}

#[test]
fn t6ac670_create_b() {
    let (log, ev) = collect();
    attach_controller_b(&attach_base(), ev);
    let l = log.borrow();
    let i1 = l.iter().position(|s| s == "ctrl:flag:0x80000:true").unwrap();
    let i2 = l.iter().position(|s| s == "ctrl:flag:0x100000:true").unwrap();
    assert!(i1 < i2, "{l:?}");
    assert!(l.iter().any(|s| s == "node:update_flags:6,1,0,1"));
    assert!(l.iter().any(|s| s == "ctrl:set_pos:1,2,11"));
    assert!(!l.iter().any(|s| s == "node:update:6,1,0,1"));
}

#[test]
fn t6a9e40_existing_controller_and_filters() {
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.controller_present = true;
    inp.cell = None;
    inp.node_matches = true;
    attach_controller_a(&inp, ev);
    assert_eq!(*log.borrow(), vec!["ctrl:gravity:9", "ctrl:set_world:null"]);
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.filter_disabled = true;
    attach_controller_a(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "cinfo:filter:7"));
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.link = Some(AttachLink { ref_present: true, ref_is_actor: true, ref_group: 3, ref_node_filter: 0 });
    attach_controller_a(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "cinfo:filter:196615"));
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.link = Some(AttachLink { ref_present: true, ref_is_actor: false, ref_group: 3, ref_node_filter: 0x50007 });
    attach_controller_a(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "cinfo:filter:327687"));
    assert_eq!(node_filter(Some(Some(3)), 9), 0x30007);
    assert_eq!(node_filter(Some(None), 9), 0x90007);
    assert_eq!(node_filter(None, 9), 0x90007);
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.controller_present = true;
    inp.current_world = Some(9);
    inp.node_matches = true;
    attach_controller_a(&inp, ev);
    let l = log.borrow();
    assert!(l.iter().any(|s| s == "node:detach:1,0"), "{l:?}");
    assert!(l.iter().any(|s| s == "ctrl:set_pos_raw:1,2,11"), "{l:?}");
    // B 側の detach は別 seam 名。
    let (log, ev) = collect();
    let mut inp = attach_base();
    inp.controller_present = true;
    inp.current_world = Some(9);
    inp.node_matches = true;
    attach_controller_b(&inp, ev);
    assert!(log.borrow().iter().any(|s| s == "node:detach_flags:1,0"));
}

// ---- 0x006a3250 ----
fn listener_base() -> ListenerInput {
    ListenerInput {
        proj_from_a: Some(3), stored_proj: Some(4),
        proj_active: true, hit: Some(ListenerHit {
            is_actor: true, in_state0: false,
            process_state: None, life_state: 0,
            is_player_ref: false, state_active: false,
            has_phantom_entry: false, user_data: Some(21),
        }),
        debug_enabled: false, debug_node_a: false, debug_node_b: false,
        pos: [1.0, 2.0, 3.0], caster_effect: Some(31),
    }
}

#[test]
fn t6a3250_fallback_and_inactive() {
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.proj_from_a = None;
    on_contact(&inp, ev);
    assert_eq!(*log.borrow(), vec!["caster:effect", "projectile:hit:1,2,3:21"]);
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.proj_active = false;
    on_contact(&inp, ev);
    assert!(log.borrow().is_empty());
}

#[test]
fn t6a3250_guards() {
    for case in 0..5 {
        let (log, ev) = collect();
        let mut inp = listener_base();
        let h = inp.hit.as_mut().unwrap();
        h.has_phantom_entry = true;
        match case {
            0 => h.is_actor = false,
            1 => h.in_state0 = true,
            2 => h.process_state = Some(3),
            3 => h.life_state = 4,
            _ => h.life_state = 9,
        }
        on_contact(&inp, ev);
        assert!(log.borrow().is_empty(), "case {case}");
    }
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.hit.as_mut().unwrap().has_phantom_entry = true;
    inp.hit.as_mut().unwrap().process_state = Some(6);
    on_contact(&inp, ev);
    assert_eq!(*log.borrow(), vec!["caster:effect", "projectile:hit:1,2,3:21"]);
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.hit.as_mut().unwrap().is_player_ref = true;
    on_contact(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.hit.as_mut().unwrap().state_active = true;
    on_contact(&inp, ev);
    assert!(log.borrow().is_empty());
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.hit = None;
    on_contact(&inp, ev);
    assert_eq!(*log.borrow(), vec!["caster:effect", "projectile:hit:1,2,3:null"]);
}

#[test]
fn t6a3250_debug_paths() {
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.debug_enabled = true;
    inp.debug_node_a = true;
    inp.debug_node_b = false;
    on_contact(&inp, ev);
    assert_eq!(*log.borrow(), vec![
        "debug:line_a", "debug:marker:1,2,3", "caster:effect", "projectile:hit:1,2,3:21",
    ]);
    // caster 無し → caster:effect は出ない。
    let (log, ev) = collect();
    let mut inp = listener_base();
    inp.caster_effect = None;
    on_contact(&inp, ev);
    assert_eq!(*log.borrow(), vec!["projectile:hit:1,2,3:21"]);
}
