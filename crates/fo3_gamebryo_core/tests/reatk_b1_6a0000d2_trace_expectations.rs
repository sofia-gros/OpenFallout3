//! テスト期待値（実装を書く前に、本体トレースだけから導出したもの）。
use fo3_gamebryo_core::reatk_b1_6a0000d2::m01::*;
use fo3_gamebryo_core::reatk_b1_6a0000d2::m02::*;
use fo3_gamebryo_core::reatk_b1_6a0000d2::m03::*;
use fo3_gamebryo_core::reatk_b1_6a0000d2::m04::*;
use fo3_gamebryo_core::reatk_b1_6a0000d2::m05::*;
use fo3_gamebryo_core::reatk_b1_6a0000d2::m06::*;

fn fog_inp() -> FogInput {
    FogInput {
        threshold: 10.0,
        flag_bits: 0,
        has_ac: false,
        height_value: 2.0,
        height_scale: 3.0,
        pos: [0.0, 0.0, 5.0],
        pos_after: [1.0, 0.0, 5.0],
        moved: true,
        fade_rate: 0.5,
        dist_limit: 100.0,
        speed_limit: 50.0,
        zero_point: [0.0, 0.0, 0.0],
        unk80: 2.0,
        age_limit: 10.0,
        has_fader: true,
        setting_active: true,
        half_factor: 0.5,
        step_divisor: 0.25,
    }
}

#[test]
fn fog_below_level_no_place_and_age_advances() {
    // 0x006b0180: pos.z=5 <= level=2*3=6 ではない(5<=6 は真) → place が出る。訂正: 5<=6 真なので place 出現。
    let mut st = FogState { age: 0.0, total: 0.0, fade: 0.0 };
    let mut ev: Vec<String> = Vec::new();
    fog_update(0.5, fog_inp(), &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e == "place:current"));
    assert!(ev.iter().any(|e| e == "move"));
    // dist=1, total=1 <= 100, speed=1/0.5=2 < 50 → place:zero
    assert!(ev.iter().any(|e| e == "place:zero"));
    assert_eq!(st.age, 0.5);
    // fade = 1 - 0.5*0.5 = 0.75
    assert_eq!(st.fade, 0.75);
}

#[test]
fn fog_delta_over_threshold_activates_first() {
    let mut st = FogState { age: 0.0, total: 0.0, fade: 0.0 };
    let mut ev: Vec<String> = Vec::new();
    fog_update(10.0, fog_inp(), &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev[0], "activate");
}

#[test]
fn fog_blocked_bit_returns_early() {
    // (unk08>>5)&1: unk08 = 0x20 → bits=1 → 即 return（age も進まない）
    let mut inp = fog_inp();
    inp.flag_bits = 0x20;
    let mut st = FogState { age: 3.0, total: 0.0, fade: 0.0 };
    let mut ev: Vec<String> = Vec::new();
    fog_update(0.5, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.is_empty());
    assert_eq!(st.age, 3.0);
}

#[test]
fn fog_age_over_limit_activates_and_returns() {
    let mut inp = fog_inp();
    inp.has_ac = true; // 内側ブロックを飛ばす
    let mut st = FogState { age: 9.9, total: 0.0, fade: 0.0 };
    let mut ev: Vec<String> = Vec::new();
    // limit は入力 age_limit=10.0 とする（FogInput 外の state 側ではなく inp 側に持たせる設計なら修正）
    fog_update(0.5, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(st.age, 10.4);
    assert!(ev.iter().any(|e| e == "activate"));
    assert!(!ev.iter().any(|e| e == "fader"));
}

#[test]
fn effect_permanent_no_clamp_and_finish() {
    // 0x006a27e0: type=1 は permanent。age は elapsed 加算のみ。
    let mut st = EffectState {
        flags: 0,
        unk44: false,
        done: false,
        started: true,
        finished: false,
        active: true,
        eff_type: 1,
        age: 5.0,
        duration: 6.0,
        magnitude: 0.0,
        has_hits: false,
        sound_active: true,
    };
    let inp = EffectInput {
        is_player_ref: false,
        player_check: false,
        setting_no_start: false,
        setting_query: false,
        setting_done: false,
        setting_dead_immune: false,
        item_kind: 0,
        is_food: false,
        global_registry: false,
        target_is_actor: false,
        actor_present: false,
        actor_dead: false,
    };
    let mut ev: Vec<String> = Vec::new();
    effect_update(2.0, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(st.age, 7.0); // permanent なので clamp なし、done 判定も permanent で飛ばす
    assert!(!st.done);
    assert!(ev.iter().any(|e| e == "update"));
}

#[test]
fn effect_nonpermanent_clamps_age_to_duration_and_done() {
    let mut st = EffectState {
        flags: 0,
        unk44: false,
        done: false,
        started: true,
        finished: false,
        active: true,
        eff_type: 0,
        age: 5.0,
        duration: 6.0,
        magnitude: 0.0,
        has_hits: false,
        sound_active: false,
    };
    let inp = EffectInput {
        is_player_ref: false,
        player_check: false,
        setting_no_start: false,
        setting_query: false,
        setting_done: false,
        setting_dead_immune: false,
        item_kind: 0,
        is_food: false,
        global_registry: false,
        target_is_actor: false,
        actor_present: false,
        actor_dead: false,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = effect_update(2.0, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(st.age, 6.0); // Duration に clamp
    assert_eq!(out.update_time, 1.0); // 6-5
    assert!(st.done); // age>=Duration
    assert!(st.finished); // started && done && !finished → Finish
    assert!(ev.iter().any(|e| e == "finish"));
}

#[test]
fn effect_start_path_adds_deferred_hit_flag() {
    // 未開始・player ref・player_check 真 → Add(0x40) ではなく… trace: 最初の分岐は Add(0x20)。
    // food でない通常経路で player_check 真なら Add(0x40)。
    let mut st = EffectState {
        flags: 0,
        unk44: false,
        done: false,
        started: false,
        finished: false,
        active: true,
        eff_type: 0,
        age: 0.0,
        duration: 10.0,
        magnitude: 0.0,
        has_hits: false,
        sound_active: false,
    };
    let inp = EffectInput {
        is_player_ref: true,
        player_check: true,
        setting_no_start: false,
        setting_query: false,
        setting_done: false,
        setting_dead_immune: false,
        item_kind: 0,
        is_food: false,
        global_registry: false,
        target_is_actor: false,
        actor_present: false,
        actor_dead: false,
    };
    let mut ev: Vec<String> = Vec::new();
    effect_update(1.0, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(st.started);
    assert_ne!(st.flags & 0x20, 0);
    assert_ne!(st.flags & 0x40, 0);
}

#[test]
fn load_v30_reads_pos_rot_extra() {
    // 0x006aa740: version>=0x30 で pos/rot/extra を読み、state>0 で ids を作る。
    let inp = LoadInput {
        version: 0x30,
        state_count: 3,
        player_pos: [9.0, 9.0, 9.0],
        default_rot: [7.0; 4],
        read_pos: [1.0, 2.0, 3.0],
        read_rot: [4.0; 4],
        read_count: 42,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = load_placement(1, 2, inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.pos, [1.0, 2.0, 3.0]);
    assert_eq!(out.count, 42);
    assert_eq!(out.ids.as_ref().map(|v| v.len()), Some(4));
    assert_eq!(out.ids.as_ref().map(|v| v[0]), Some(3));
    let _ = ev;
}

#[test]
fn load_old_version_uses_player_pos() {
    let inp = LoadInput {
        version: 0x20,
        state_count: 0,
        player_pos: [9.0, 8.0, 7.0],
        default_rot: [7.0; 4],
        read_pos: [1.0, 2.0, 3.0],
        read_rot: [4.0; 4],
        read_count: 0,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = load_placement(1, 2, inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.pos, [9.0, 8.0, 7.0]);
    assert_eq!(out.rot, [7.0; 4]);
    assert!(out.ids.is_none());
    assert!(!out.has_cc);
}

#[test]
fn addiction_no_item_is_false() {
    // 0x006b77c0
    let inp = AddictionInput {
        item: None,
        is_actor: true,
        is_player: true,
        resistance: 0.0,
        threshold: 0.0,
        roll_mod: 0,
        already_shown: false,
    };
    let mut ev: Vec<String> = Vec::new();
    assert!(!addiction_check(inp, &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.is_empty());
}

#[test]
fn addiction_roll_fail_clears_and_false() {
    let inp = AddictionInput {
        item: Some(AddictionItem { chance: 0.5, has_addiction: true, has_effect: false }),
        is_actor: true,
        is_player: true,
        resistance: 0.0,
        threshold: 0.0,
        roll_mod: 60,
        already_shown: false,
    };
    let mut ev: Vec<String> = Vec::new();
    // chance*100 = 50 <= roll 60 → clear して false
    assert!(!addiction_check(inp, &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.iter().any(|e| e == "clear_flag"));
}

#[test]
fn addiction_success_not_player_returns_false() {
    let inp = AddictionInput {
        item: Some(AddictionItem { chance: 0.5, has_addiction: true, has_effect: false }),
        is_actor: true,
        is_player: false,
        resistance: 0.0,
        threshold: 0.0,
        roll_mod: 10,
        already_shown: false,
    };
    let mut ev: Vec<String> = Vec::new();
    // roll 成功でも show=false（非プレイヤー）なら最後は false
    assert!(!addiction_check(inp, &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.iter().any(|e| e == "cast_addiction"));
}

#[test]
fn menu_no_target_no_events() {
    // 0x006a79c0
    let inp = MenuInput { has_target: false, actor: None, global_flag: true, amount: 1.0 };
    let mut ev: Vec<String> = Vec::new();
    menu_apply(inp, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.is_empty());
}

#[test]
fn menu_with_item_applies_and_logs() {
    let inp = MenuInput {
        has_target: true,
        actor: Some(MenuActor { has_item: true }),
        global_flag: true,
        amount: 2.0,
    };
    let mut ev: Vec<String> = Vec::new();
    menu_apply(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev, vec!["apply".to_string(), "log".to_string()]);
}

#[test]
fn broadcast_skips_when_unk4c_nonzero() {
    // 0x006a7e40: clear_self は常時、その後は unk4c==0 のときだけ。
    let inp = BroadcastInput {
        unk4c: 1,
        has_ref: true,
        target: Some(BroadcastTarget { has_f8: true }),
        objects: vec![],
    };
    let mut ev: Vec<String> = Vec::new();
    broadcast_unregister(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev, vec!["clear_self".to_string()]);
}

#[test]
fn broadcast_attaches_matching_objects() {
    let inp = BroadcastInput {
        unk4c: 0,
        has_ref: true,
        target: Some(BroadcastTarget { has_f8: true }),
        objects: vec![
            BroadcastObject { is_target: false, present: true, vf100: 1, has_f8: true },
            BroadcastObject { is_target: true, present: true, vf100: 1, has_f8: true },
            BroadcastObject { is_target: false, present: true, vf100: 0, has_f8: true },
        ],
    };
    let mut ev: Vec<String> = Vec::new();
    broadcast_unregister(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(
        ev,
        vec![
            "clear_self".to_string(),
            "target_clear".to_string(),
            "attach".to_string(),
            "obj_clear".to_string()
        ]
    );
}

#[test]
fn emitter_no_emitter_still_sets_property_flag() {
    // 0x006aa9b0
    let inp = EmitterInput {
        position: [1.0, 2.0, 3.0],
        angles: [0.1, 0.2, 0.3],
        property_present: false,
        emitter_created: false,
        values: [0.0; 15],
    };
    let mut ev: Vec<String> = Vec::new();
    let out = emitter_setup(inp, &mut |s: &str| ev.push(s.to_string()));
    assert!(out.property_created);
    assert!(out.emitter.is_none());
    assert!(ev.iter().any(|e| e == "property_create"));
}

#[test]
fn cast_notified_item_gets_no_flags() {
    // 0x006af9e0: notified と同一の item は AddFlags を受けない。
    let inp = CastInput {
        spell_type: 1,
        effectiveness: 2.0,
        magnitude: 3.0,
        caster_effectiveness: 9.0,
        items: vec![CastItem { is_type2: true }, CastItem { is_type2: false }],
        notified_idx: Some(0),
        target: None,
        source: CastSource { caster_ref_present: false, stats_primary: true },
        source_present: true,
        allows: false,
        apply_added: false,
        secondary_present: false,
        notified_present: true,
        notified_setting: false,
        gate2: false,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = cast_spell(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.entry_factor, 2.0); // spell_type!=0 → 1.0 * effectiveness
    assert!(!ev.iter().any(|e| e == "add_flags"));
    assert!(ev.iter().any(|e| e == "create_effect"));
}

#[test]
fn cast_type0_uses_caster_effectiveness() {
    let inp = CastInput {
        spell_type: 0,
        effectiveness: 2.0,
        magnitude: 0.0,
        caster_effectiveness: 3.0,
        items: vec![],
        notified_idx: None,
        target: None,
        source: CastSource { caster_ref_present: false, stats_primary: true },
        source_present: true,
        allows: false,
        apply_added: false,
        secondary_present: false,
        notified_present: false,
        notified_setting: false,
        gate2: false,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = cast_spell(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(out.entry_factor, 6.0);
    let _ = ev;
}

#[test]
fn equip_starts_when_elapsed_reaches_delay() {
    // 0x006a5510
    let mut st = EquipState { started: false, pending: true, elapsed: 5.0, delay: 5.0 };
    let inp = EquipInput { actor: None, is_armor: false, entry_present: false };
    let mut ev: Vec<String> = Vec::new();
    equip_update(inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(st.started);
    assert_eq!(ev, vec!["begin".to_string()]);
}

#[test]
fn equip_pending_armor_clears_on_entry() {
    let mut st = EquipState { started: true, pending: true, elapsed: 0.0, delay: 0.0 };
    let inp = EquipInput { actor: None, is_armor: true, entry_present: true };
    let mut ev: Vec<String> = Vec::new();
    equip_update(inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(!st.pending);
    assert!(ev.iter().any(|e| e == "mark_entry"));
}

#[test]
fn target_engage_other_type12() {
    // 0x006a6180
    let inp = EngageInput {
        has_context: true,
        ctx_target_is_target: false,
        blocked: false,
        target_is_player: false,
        other: Some(EngageObject { obj_type: 0x12 }),
        self_present: false,
        self_check: false,
    };
    let mut ev: Vec<String> = Vec::new();
    set_combat_target(inp, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev, vec!["set_target".to_string(), "engage".to_string()]);
}

#[test]
fn target_blocked_no_engage() {
    let inp = EngageInput {
        has_context: true,
        ctx_target_is_target: true,
        blocked: true,
        target_is_player: false,
        other: None,
        self_present: false,
        self_check: false,
    };
    let mut ev: Vec<String> = Vec::new();
    set_combat_target(inp, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.is_empty());
}

#[test]
fn camera_missing_target_returns_true() {
    // 0x006aaef0
    let inp = CameraInput {
        source_actor: None,
        target_present: false,
        node_present: true,
        distance: 1.0,
        actor_is_player: false,
        player_flag: false,
        actor_pos: [0.0; 3],
        node_world: [0.0; 3],
        target_point: [1.0, 0.0, 0.0],
    };
    let mut ev: Vec<String> = Vec::new();
    assert!(camera_update(inp, &mut |s: &str| ev.push(s.to_string())));
}

#[test]
fn camera_close_player_snaps_position() {
    let inp = CameraInput {
        source_actor: Some(CameraActor { alive: true, has_node: true }),
        target_present: true,
        node_present: true,
        distance: 0.4,
        actor_is_player: true,
        player_flag: false,
        actor_pos: [5.0, 6.0, 7.0],
        node_world: [0.0, 0.0, 0.0],
        target_point: [0.0, 0.0, 0.0],
    };
    let mut ev: Vec<String> = Vec::new();
    assert!(!camera_update(inp, &mut |s: &str| ev.push(s.to_string())));
    assert!(ev.iter().any(|e| e == "set_pos"));
}

#[test]
fn handle_counter_wraps_to_10() {
    // 0x006a9ca0: フォールバック経路で counter が 0 に巻いたら 10 にする。
    let mut st = HandleState { counter: 65535, accum: 0.0 };
    let inp = HandleInput {
        has_node: true,
        node_target: false,
        target_inner: false,
        owner: None,
        owner_obj_v100: false,
        owner_bits0: 0,
        lookup_holder: false,
        holder_bits0: 0,
        inner_bits: 0,
        fallback_value: 0,
        b_after: 0,
        increment: 1.5,
        owner_is_player: true,
    };
    let mut ev: Vec<String> = Vec::new();
    let out = assign_handle(1, 0, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(st.counter, 10);
    assert_eq!(out.hi_written, None); // target 無し
    assert_eq!(st.accum, 1.5); // owner 無し → プレイヤーではないため加算される
    let _ = ev;
}

#[test]
fn telekinesis_both_buttons_release_check() {
    // 0x006bbea0: btn6&&btn4 で velocity > base + rate*dc なら released。
    let mut st = TeleState { velocity: 100.0, strength: 0.0, skip_cost: true, released: false };
    let inp = TeleInput {
        node_present: true,
        node_object: true,
        grab_present: true,
        target_is_player: true,
        field63c: 3,
        worlds_equal: true,
        btn6: true,
        btn4: true,
        s_base: 1.0,
        s_rate: 2.0,
        dc_factor: 3.0,
        s_max: 50.0,
        s_min_strength: 0.5,
        s_cap_a: 10.0,
        s_cap_b: 2.0,
        offset1c: 4.0,
        base_strength: 1.0,
    };
    let mut ev: Vec<String> = Vec::new();
    telekinesis_update(0.25, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(st.released); // 100 > 1 + 2*3 = 7
    // strength = 100*0.25 + 1 = 26, cap = 10*(2*4)=80 を下回る
    assert_eq!(st.strength, 26.0);
    assert!(!st.skip_cost);
    assert!(ev.iter().any(|e| e == "notify_false"));
}

#[test]
fn telekinesis_no_node_falls_to_notify() {
    let mut st = TeleState { velocity: 0.0, strength: 0.0, skip_cost: false, released: false };
    let inp = TeleInput {
        node_present: false,
        node_object: false,
        grab_present: false,
        target_is_player: false,
        field63c: 0,
        worlds_equal: false,
        btn6: false,
        btn4: false,
        s_base: 0.0,
        s_rate: 0.0,
        dc_factor: 0.0,
        s_max: 0.0,
        s_min_strength: 0.0,
        s_cap_a: 0.0,
        s_cap_b: 0.0,
        offset1c: 0.0,
        base_strength: 0.0,
    };
    let mut ev: Vec<String> = Vec::new();
    telekinesis_update(0.1, inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert_eq!(ev, vec!["base_update".to_string(), "notify_false".to_string()]);
}

#[test]
fn audio_muted_returns_after_children() {
    // 0x006bde30: ミュートフラグが真なら子更新の直後に return（時刻設定なし）。
    let mut st = AudioState::default();
    st.muted = true;
    let inp = AudioInput {
        submerged: false,
        player_present: true,
        cell_present: true,
        cell_region: false,
        nothing_created: true,
        has_region_data: false,
        sky_present: false,
        time: 0.0,
        tick_now: 0,
        env: 0,
        sounds: vec![],
        region_sounds: vec![],
        loop_entries: vec![],
        loop_vol: 0.0,
        fade_vol: 0.0,
        listener_present: false,
        listener_pos: [0.0; 3],
        player_pos: [0.0; 3],
    };
    let mut ev: Vec<String> = Vec::new();
    region_audio_update(inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    assert!(ev.iter().any(|e| e == "update_children"));
    assert!(!ev.iter().any(|e| e.starts_with("set_time")));
}

#[test]
fn audio_nonlooping_plays_with_random_offset() {
    let mut st = AudioState::default();
    st.has_nothing = true;
    st.has_region = true;
    let inp = AudioInput {
        submerged: false,
        player_present: true,
        cell_present: true,
        cell_region: false,
        nothing_created: true,
        has_region_data: false,
        sky_present: false,
        time: 12.0,
        tick_now: 1000,
        env: 0,
        sounds: vec![SoundEntry {
            id: 7,
            begin: 0,
            end: 0,
            data_flags: 0,
            weather_flags: 0,
            chance: 10_000_000,
            has_sound: true,
            looping: false,
            weather_present: false,
            weather_value: 0,
            chance_roll: true,
            rand_a: 700,
            rand_b: 60,
            sign_a: false,
            sign_b: true,
            loop_found: false,
            handle_playing: false,
            handle_started: false,
        }],
        region_sounds: vec![],
        loop_entries: vec![],
        loop_vol: 1.0,
        fade_vol: 1.0,
        listener_present: false,
        listener_pos: [0.0; 3],
        player_pos: [10.0, 20.0, 30.0],
    };
    let mut ev: Vec<String> = Vec::new();
    region_audio_update(inp, &mut st, &mut |s: &str| ev.push(s.to_string()));
    // x = 700%650+100 = 150, sign_a=false → +150; y = 60%650+100=160, sign_b=true → -160; z=30+256=286
    assert!(ev.iter().any(|e| e == "play_at:160,-140,286"));
    assert_eq!(st.last_tick, 1000);
}
