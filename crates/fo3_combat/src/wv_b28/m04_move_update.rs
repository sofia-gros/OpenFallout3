//! Movement and per-frame actor updates (00702a80, 00703100, 00704fd0,
//! 0070d300, 0070d7d0, 00711d60, 007152b0). Physics, audio and scene
//! objects are seams; timing, gates and value computations are the trace.

use crate::wv_b28::common::Vec3;

/// Events of 00702a80.
#[derive(Clone, Debug, PartialEq)]
pub enum ProcUpdateEv {
    ScopeBegin,
    ProcessUpdate(f32),
    PlayMoveSound(i32),
    AttachSound,
    SetSoundPos,
    StopSound,
    StopSoundFull,
    StoreHandle,
}

/// 00702a80: update the process and creature movement sound.
pub fn update_process(
    elapsed: f32,
    is_player: bool,
    process_state: bool,
    query_k: bool,
    global_mode: i32,
    is_special_actor: bool,
    global_delta: f32,
    time_scale: f32,
    is_creature: bool,
    creature_kind: i32,
    has_sound: bool,
    has_node: bool,
    moving_pred: bool,
    suppress: bool,
    handle_playing: bool,
    handle_exists: bool,
    sound_flags: i32,
) -> Vec<ProcUpdateEv> {
    let mut ev = Vec::new();
    ev.push(ProcUpdateEv::ScopeBegin);
    if !is_player {
        if process_state {
            let mut delta = elapsed;
            if delta == 0.0 && !query_k {
                if global_mode == 4 && is_special_actor {
                    delta = global_delta * time_scale;
                } else {
                    delta = global_delta;
                }
            }
            ev.push(ProcUpdateEv::ProcessUpdate(delta));
        }
        if is_creature && (creature_kind == 6 || creature_kind == 7) && has_sound && has_node {
            let moving = moving_pred && !suppress;
            if moving {
                if !handle_playing {
                    if !handle_exists {
                        ev.push(ProcUpdateEv::PlayMoveSound(sound_flags | 2));
                        ev.push(ProcUpdateEv::StoreHandle);
                        ev.push(ProcUpdateEv::AttachSound);
                    }
                    if !handle_playing {
                        ev.push(ProcUpdateEv::SetSoundPos);
                        ev.push(ProcUpdateEv::StoreHandle);
                    }
                }
            } else if handle_playing {
                ev.push(ProcUpdateEv::StopSound);
                ev.push(ProcUpdateEv::StoreHandle);
            }
            if suppress && handle_playing {
                ev.push(ProcUpdateEv::StopSoundFull);
                ev.push(ProcUpdateEv::StoreHandle);
            }
        }
    }
    ev
}

/// Result of 00703100.
#[derive(Clone, Debug, PartialEq)]
pub enum MoveTarget {
    Zero,
    FromMover(bool, bool),
    FromScene(bool),
}

/// 00703100: compute the movement target point.
pub fn compute_move_target(
    has_node: bool,
    field110: u32,
    player_loading: bool,
    query230: bool,
    query22c0: bool,
    sub_present: bool,
    sub_flag43c0: bool,
    mover_present: bool,
    flag4: bool,
    scene_point: Vec3,
) -> (bool, MoveTarget) {
    if !has_node || (field110 & 7) != 0 || player_loading {
        return (false, MoveTarget::Zero);
    }
    if !query230 && !query22c0 {
        if sub_present && sub_flag43c0 {
            return (true, MoveTarget::Zero);
        }
        if !mover_present {
            return (true, MoveTarget::Zero);
        }
        if flag4 {
            return (true, MoveTarget::FromMover(true, false));
        }
        return (true, MoveTarget::FromMover(false, true));
    }
    let _ = scene_point;
    (true, MoveTarget::FromScene(!query22c0))
}

/// Events of 00704fd0.
#[derive(Clone, Debug, PartialEq)]
pub enum FrameEv {
    UpdateFlag800,
    MoveTo(f32),
    MoveDirect,
    ControllerRefresh,
    LodUpdate(bool),
    CombatFar(bool),
    CombatSetFlag,
    HavokActivate,
    RagdollBind,
    ResetPoseFlag,
    ResetAnim,
    UprightPose,
    FallenPose,
    FacePass(u32),
    SetFlags4,
}

pub struct FrameInput {
    pub delta: f32,
    pub query_k: bool,
    pub global_mode: i32,
    pub is_special_actor: bool,
    pub global_delta: f32,
    pub time_scale: f32,
    pub is_player: bool,
    pub is_static: bool,
    pub fun6fb6c0_hit: bool,
    pub holder_flags: u32,
    pub holder_target_hit: bool,
    pub mover_present: bool,
    pub cell_state: Option<i32>,
    pub player_loading: bool,
    pub controller_dirty: bool,
    pub combat_present: bool,
    pub has_3d: bool,
    pub cam_pos: Vec3,
    pub bound_center: Vec3,
    pub bound_radius: f32,
    pub fade_present: bool,
    pub fade_ratio: f32,
    pub fade_limit: f32,
    pub lod_enabled: bool,
    pub global_f2: bool,
    pub reset_pose: bool,
    pub process_present: bool,
    pub root_present: bool,
    pub base_type_creature: bool,
    pub creature_upright: bool,
    pub havok_active: bool,
    pub base_flag_a910: bool,
    pub is_dead: bool,
    pub life_state: i32,
    pub face_passes: [bool; 2],
}

/// 00704fd0: per-frame actor update (movement, LOD fade, pose reset, face).
pub fn actor_frame_update(inp: &FrameInput) -> Vec<FrameEv> {
    let mut ev = Vec::new();
    let mut f_time = inp.delta;
    if f_time == 0.0 && !inp.query_k {
        if inp.global_mode == 4 && inp.is_special_actor {
            f_time = inp.global_delta * inp.time_scale;
        } else {
            f_time = inp.global_delta;
        }
    }
    ev.push(FrameEv::UpdateFlag800);
    if !inp.is_player {
        let mut target_flags = 0u32;
        let mut resolved = inp.fun6fb6c0_hit;
        if !inp.is_static && !resolved {
            target_flags = inp.holder_flags;
            if !inp.holder_target_hit {
                if inp.mover_present {
                    // mover writes the target point
                }
            }
            resolved = true;
        }
        let _ = resolved;
        let _ = target_flags;
        if inp.cell_state == Some(6) && !inp.player_loading {
            ev.push(FrameEv::MoveTo(f_time));
        } else {
            ev.push(FrameEv::MoveDirect);
        }
    }
    if inp.controller_dirty {
        ev.push(FrameEv::ControllerRefresh);
    }
    if !inp.is_player && inp.has_3d {
        let distance = inp.cam_pos.sub(inp.bound_center).length() - inp.bound_radius * 1.0;
        let mut far = false;
        if inp.fade_present {
            far = inp.fade_ratio > inp.fade_limit;
        }
        let _ = distance;
        if inp.lod_enabled {
            let visible = if far { false } else { distance > 0.0 };
            ev.push(FrameEv::LodUpdate(visible));
        }
        if inp.combat_present {
            ev.push(FrameEv::CombatFar(far));
        }
    }
    if inp.combat_present {
        ev.push(FrameEv::CombatSetFlag);
    }
    if inp.reset_pose && inp.process_present && inp.root_present {
        let mut upright = true;
        if inp.base_type_creature && !inp.creature_upright {
            upright = false;
        }
        if inp.havok_active {
            ev.push(FrameEv::HavokActivate);
        }
        ev.push(FrameEv::RagdollBind);
        ev.push(FrameEv::ResetPoseFlag);
        ev.push(FrameEv::ResetAnim);
        if upright {
            ev.push(FrameEv::UprightPose);
        } else {
            ev.push(FrameEv::FallenPose);
        }
    }
    if inp.base_flag_a910 && !inp.is_dead && inp.life_state != 3 {
        let mut changed = false;
        for (i, pass) in inp.face_passes.iter().enumerate() {
            if *pass {
                ev.push(FrameEv::FacePass(i as u32));
                changed = true;
            }
        }
        if changed {
            ev.push(FrameEv::SetFlags4);
        }
    }
    ev
}

/// Events of 0070d300.
#[derive(Clone, Debug, PartialEq)]
pub enum LowProcEv {
    Vfn140,
    CombatCheck(bool),
    ListenerToggle(bool),
    UpdateProcess(f32),
    Call23100,
    Call67a0,
    ExtraHourCheck,
    ActivateLink,
    ProcessCall0c(f32),
    ProcessCall10,
    ExtraDayStamp,
    ProcessCall28,
    VampireCheck,
    RemoveFromCell,
}

pub struct LowProcInput {
    pub is_disabled: bool,
    pub first_actor_flag: bool,
    pub can_combat: bool,
    pub global_mode: i32,
    pub is_special_actor: bool,
    pub time_scale: f32,
    pub global_delta: f32,
    pub field148: f32,
    pub process_present: bool,
    pub is_moving: bool,
    pub process_day: i32,
    pub clock_day: i32,
    pub form_flag: bool,
    pub clock_state: i32,
    pub setting_a: i32,
    pub setting_b: i32,
    pub listener_present: bool,
    pub listener_state: bool,
    pub process_level: i32,
    pub player_loading: bool,
    pub is_f8: bool,
    pub delta: f32,
    pub has_updated: bool,
    pub global_c3e4: bool,
    pub life_state: i32,
    pub setting_ptr: bool,
    pub process_flag358: bool,
    pub obj184_present: bool,
    pub obj184_flag: bool,
    pub old_hour: i32,
    pub query26c: bool,
    pub field13a: bool,
    pub query230: bool,
    pub global_c3f0: bool,
    pub target_present: bool,
    pub target_valid: bool,
    pub target_type: i32,
    pub is_player: bool,
    pub global_cd30: i32,
    pub menu_active: bool,
    pub base_present: bool,
    pub cell_present: bool,
    pub cell_interior: bool,
    pub cell_contains_pos: bool,
}

/// 0070d300: low-process actor update. Returns (events, field148, field144).
pub fn low_process_update(inp: &LowProcInput) -> (Vec<LowProcEv>, f32, i32) {
    let mut ev = Vec::new();
    let mut field148 = inp.field148;
    let mut field144 = -1;
    if inp.is_disabled || !inp.first_actor_flag {
        return (ev, field148, field144);
    }
    ev.push(LowProcEv::Vfn140);
    ev.push(LowProcEv::CombatCheck(inp.can_combat));
    let mut elapsed = inp.global_delta;
    if inp.global_mode == 4 && inp.is_special_actor {
        elapsed *= inp.time_scale;
    }
    if field148 > 0.0 {
        field148 -= elapsed;
    } else {
        field144 = 0;
    }
    let mut form_flag = inp.form_flag;
    if inp.process_present && !inp.is_moving {
        if inp.process_day != inp.clock_day {
            if !form_flag {
                if inp.clock_state == inp.setting_a || inp.clock_state == inp.setting_b {
                    if inp.listener_present {
                        ev.push(LowProcEv::ListenerToggle(!inp.listener_state));
                    }
                }
            }
            form_flag = true;
        } else {
            form_flag = false;
        }
    }
    let _ = form_flag;
    if inp.process_level != 0 || inp.player_loading {
        let current = if inp.player_loading {
            0.0
        } else if inp.is_f8 {
            0.0
        } else {
            inp.delta
        };
        ev.push(LowProcEv::UpdateProcess(current));
        ev.push(LowProcEv::Call23100);
    }
    if !inp.is_moving && !inp.has_updated && inp.global_c3e4 && inp.life_state != 6 {
        if inp.setting_ptr && !inp.process_flag358 && inp.obj184_present && inp.obj184_flag {
            ev.push(LowProcEv::Call67a0);
        }
        if inp.clock_day != inp.old_hour {
            ev.push(LowProcEv::ExtraHourCheck);
        }
        if inp.query26c {
            ev.push(LowProcEv::ActivateLink);
        }
        if !inp.query230 {
            if inp.global_c3f0 || (inp.target_present && inp.target_valid) {
                if !inp.target_present || inp.target_type != 27 {
                    if inp.delta != 0.0 && !inp.is_player {
                        ev.push(LowProcEv::ProcessCall0c(inp.delta));
                    } else {
                        ev.push(LowProcEv::ProcessCall10);
                    }
                }
            }
        }
        ev.push(LowProcEv::ExtraDayStamp);
    } else if inp.is_moving {
        if inp.life_state != 1 {
            ev.push(LowProcEv::ProcessCall28);
        } else if inp.setting_ptr && inp.can_combat {
            ev.push(LowProcEv::VampireCheck);
        } else {
            ev.push(LowProcEv::ProcessCall10);
        }
    }
    if inp.global_cd30 == 1 && inp.process_level == 0 && !inp.menu_active {
        ev.push(LowProcEv::Call23100);
    }
    if !inp.is_player && inp.base_present && inp.process_level != 0 {
        if inp.cell_present && !inp.cell_interior && !inp.cell_contains_pos {
            ev.push(LowProcEv::RemoveFromCell);
        }
    }
    (ev, field148, field144)
}

/// Events of 0070d7d0.
#[derive(Clone, Debug, PartialEq)]
pub enum FrameStepEv {
    CounterDelta(i32),
    ArgRegister,
    ProcessStep(f32),
    LosUpdate(bool),
    PostLos,
    ArgUnregister,
    ZAdjust(f32),
}

/// 0070d7d0: per-frame process step with line-of-sight update.
pub fn frame_step(
    is_player: bool,
    arg_present: bool,
    player_field5a8_zero: bool,
    global_cd30: i32,
    field_fc: i32,
    query22c0: bool,
    query2e8: bool,
    query230: bool,
    field_19c: i32,
    global_mode: i32,
    is_special_actor: bool,
    global_delta: f32,
    time_scale: f32,
    los_result: bool,
    mode214: i32,
    arg_is_player_anim: bool,
    radius_scale: f32,
    mover_z: f32,
    self_z: f32,
) -> Vec<FrameStepEv> {
    let mut ev = Vec::new();
    if is_player {
        ev.push(FrameStepEv::CounterDelta(1));
    }
    if arg_present {
        let b = is_player && player_field5a8_zero;
        if is_player || global_cd30 == 1 {
            ev.push(FrameStepEv::ArgRegister);
        }
        let ok = field_fc != 3 && !query22c0 && !query2e8 && !query230 && field_19c != 9 && !b;
        let mut f = global_delta;
        if global_mode == 4 && is_special_actor {
            f *= time_scale;
        }
        if ok {
            ev.push(FrameStepEv::ProcessStep(f));
        }
        if is_player || global_cd30 == 1 {
            if is_player {
                // global flag save/restore around the LOS update
            }
            if !b && los_result {
                ev.push(FrameStepEv::PostLos);
            }
            ev.push(FrameStepEv::LosUpdate(ok));
            if is_player {
                ev.push(FrameStepEv::PostLos);
            }
        } else {
            ev.push(FrameStepEv::LosUpdate(ok));
        }
        ev.push(FrameStepEv::ArgUnregister);
        if matches!(mode214, 3 | 5 | 8 | 10) && !arg_is_player_anim {
            if radius_scale != 1.0 && mover_z != 0.0 {
                let t = mover_z - mover_z * radius_scale;
                ev.push(FrameStepEv::ZAdjust(self_z - t));
            }
        }
    }
    if is_player {
        ev.push(FrameStepEv::CounterDelta(-1));
    }
    ev
}

/// Events of 00711d60.
#[derive(Clone, Debug, PartialEq)]
pub enum MegaEv {
    ClearUpdate,
    SetSkip,
    Prepare,
    CameraBind,
    SetInAir(bool),
    ProcessUpdate,
    FaceGenPause(bool),
    SitReset,
    SoundStop,
    ClearSeq4Both,
    ClearSeq4,
    SoundPlay(i32),
    SoundResume,
    StoreHandle,
    ClearTargetFalse,
    SetFlags(u32),
    ClearFlags(u32),
    SetTranslate,
    Player757e0,
    UpdateActorPos,
    ShadowBind,
    SetUpdating0,
    SetBreath(f32),
    DamageAV(f32),
    DrownSound,
    NotifyFf9e0(i32, i32),
    SwimSoundPlay,
    SwimSoundStop,
    SetGravity(f32),
    SetWaterZ(f32),
    SetCtrlState(i32),
    SetWeaponOutFalse,
    BobAdjust(f32),
    FallSound(f32),
    DustEffect,
    SetRads(f32),
    RadSound(bool),
    ModAVRad(f32),
    ClearIdle,
    FaceGenPauseIdle,
    ResetIdle,
    CallEd7a0,
    SetLighting(f32),
    UpdateProcess(f32),
    Call14f0,
}

pub struct MegaInput {
    pub time: f32,
    pub time_limit: f32,
    pub process_present: bool,
    pub sit_state: i32,
    pub node_present: bool,
    pub facegen_present: bool,
    pub facegen_paused: bool,
    pub facegen_talking: bool,
    pub anim_present: bool,
    pub is_ghost: bool,
    pub weapon_form_present: bool,
    pub cell_present: bool,
    pub cell_ready: bool,
    pub is_player: bool,
    pub first_person: bool,
    pub ctrl_present: bool,
    pub group4_special: bool,
    pub group4_value: i32,
    pub group2_special: bool,
    pub group2_value: i32,
    pub inactive: bool,
    pub is_dead: bool,
    pub sit_type: i32,
    pub sit_phase: i32,
    pub sit_time: f32,
    pub weapon_sound_present: bool,
    pub weapon_sound_path: bool,
    pub weapon_sound_kind: i32,
    pub query_f: bool,
    pub knocked: bool,
    pub anim_stage4: i32,
    pub handle_playing: bool,
    pub handle_exists: bool,
    pub weapon_automatic: bool,
    pub seq4_looping: bool,
    pub seq4_state: i32,
    pub seq4_present: bool,
    pub seq4_group_special: bool,
    pub sound_flags: i32,
    pub hardcore: bool,
    pub package_type: Option<i32>,
    pub query_g: bool,
    pub set_following: bool,
    pub package_combat: bool,
    pub is_teammate: bool,
    pub player_sneaking: bool,
    pub player_check860: bool,
    pub sneaking: bool,
    pub magic_flags: u32,
    pub light_present: bool,
    pub menu_check: bool,
    pub water_depth: f32,
    pub water_const: f32,
    pub breath_max: f32,
    pub can_swim: bool,
    pub query_m: bool,
    pub query_n: bool,
    pub breath: f32,
    pub movement_delta: f32,
    pub can_drown: bool,
    pub drown_av_value: f32,
    pub pos_z: f32,
    pub height_value: f64,
    pub query_e: f32,
    pub query_l: bool,
    pub query_d: bool,
    pub is_swimming: bool,
    pub underwater: bool,
    pub swim_sound_form: bool,
    pub swim_handle_playing: bool,
    pub swim_handle_exists: bool,
    pub ctrl_state: i32,
    pub water_z: f32,
    pub world_water_z: f32,
    pub vel_z: f32,
    pub last_pos_z: f32,
    pub extent_z: f32,
    pub glyph_extent: f32,
    pub ctrl_speed: f32,
    pub running: bool,
    pub move_flags: u32,
    pub on_ground: bool,
    pub in_air_fall: bool,
    pub fall_time: f32,
    pub cell_water_present: bool,
    pub water_is_damage: bool,
    pub water_damage: f32,
    pub water_rad_damage: f32,
    pub rad_factor_a: f32,
    pub rad_factor_b: f32,
    pub rad_resist: f32,
    pub is_idle: bool,
    pub idle_group1_is_a5: bool,
    pub idle_duration: f32,
    pub idle_clock: f32,
    pub idle_wrap_const: f64,
    pub idle_threshold: f32,
    pub idle_present: bool,
    pub idle_time_value: f32,
    pub talk_sound_exists: bool,
    pub idle_anim_flag: bool,
    pub idle_flags20: bool,
    pub detection_amount: f32,
}

/// 00711d60: the full per-frame actor update. Returns (events, breath,
/// in-water) state after the update.
pub fn mega_frame_update(inp: &MegaInput) -> (Vec<MegaEv>, f32, bool) {
    let mut ev = Vec::new();
    let mut breath = inp.breath;
    let mut in_water = false;
    ev.push(MegaEv::ClearUpdate);
    if !inp.node_present || !inp.cell_present || !inp.cell_ready {
        return (ev, breath, in_water);
    }
    if inp.time >= inp.time_limit {
        if inp.process_present {
            ev.push(MegaEv::SetSkip);
        }
        return (ev, breath, in_water);
    }
    ev.push(MegaEv::Prepare);
    let third_person = inp.is_player && !inp.first_person;
    if inp.ctrl_present {
        if !inp.is_player {
            ev.push(MegaEv::CameraBind);
        }
        let in_air = (inp.group4_special && inp.group4_value < 0x8a)
            || (inp.group2_special && inp.group2_value < 0x8a);
        ev.push(MegaEv::SetInAir(in_air));
    }
    if inp.process_present {
        ev.push(MegaEv::ProcessUpdate);
        if inp.sit_state == 9 || inp.inactive {
            if inp.facegen_present && !inp.facegen_paused {
                ev.push(MegaEv::FaceGenPause(true));
            }
        } else if inp.facegen_present && !inp.is_dead && inp.facegen_paused {
            ev.push(MegaEv::FaceGenPause(false));
        }
        if inp.sit_type == 6 && (inp.sit_phase == 3 || inp.sit_phase == 1) {
            ev.push(MegaEv::SitReset);
            if inp.sit_time <= 0.0 {
                ev.push(MegaEv::SoundStop);
            }
        }
    }
    if !inp.is_dead
        && inp.anim_present
        && inp.weapon_form_present
        && inp.weapon_sound_present
        && inp.weapon_sound_path
        && inp.weapon_sound_kind != 0x2d
    {
        if !inp.query_f || inp.knocked || (inp.query_f && inp.anim_stage4 > 1) {
            if inp.handle_playing {
                ev.push(MegaEv::SoundStop);
                if inp.weapon_automatic && inp.seq4_looping && inp.seq4_state == 1 {
                    if inp.is_player {
                        ev.push(MegaEv::ClearSeq4Both);
                    } else {
                        ev.push(MegaEv::ClearSeq4);
                    }
                }
            }
            ev.push(MegaEv::StoreHandle);
        } else if inp.query_f
            && inp.seq4_present
            && inp.seq4_group_special
            && inp.seq4_state == 1
            && inp.anim_stage4 < 1
        {
            if !inp.handle_exists {
                let mut flags = inp.sound_flags;
                flags |= if inp.is_player { 0x8000001 } else { 2 };
                if inp.is_player && !inp.hardcore {
                    flags |= 0x40000;
                }
                flags |= 0x40000000;
                ev.push(MegaEv::SoundPlay(flags));
            } else if !inp.handle_playing {
                ev.push(MegaEv::SoundResume);
            }
            ev.push(MegaEv::StoreHandle);
        }
    }
    if !inp.is_player {
        if !inp.is_ghost {
            if (inp.package_type.is_none()
                || (inp.package_type != Some(8) && inp.package_type != Some(16)))
                && inp.query_g
            {
                ev.push(MegaEv::ClearTargetFalse);
            }
            if inp.set_following
                || inp.package_combat
                || (inp.is_teammate && inp.player_sneaking && inp.player_check860)
            {
                if !inp.sneaking {
                    ev.push(MegaEv::SoundStop);
                }
                ev.push(MegaEv::SetFlags(inp.magic_flags | 0x400));
            } else if inp.sneaking {
                ev.push(MegaEv::SoundStop);
                ev.push(MegaEv::SetFlags(inp.magic_flags & !0x400));
            }
        }
    }
    if third_person {
        ev.push(MegaEv::SetTranslate);
        ev.push(MegaEv::Player757e0);
    } else {
        ev.push(MegaEv::UpdateActorPos);
    }
    if inp.light_present {
        ev.push(MegaEv::ShadowBind);
    }
    ev.push(MegaEv::SetUpdating0);
    if !third_person && inp.ctrl_present && !inp.menu_check && !inp.is_dead {
        let depth = inp.water_depth;
        let in_water_now = depth >= 0.01;
        let deep = depth >= 0.7;
        let very_deep = depth >= inp.water_const;
        let in_air2 = !in_water && in_water_now;
        in_water = in_water_now;
        let mut can_move = true;
        if depth <= 0.0 {
            can_move = inp.query_n;
        } else if very_deep && !inp.can_swim && !inp.query_m {
            can_move = false;
        }
        if can_move {
            breath = inp.breath_max;
            ev.push(MegaEv::SetBreath(breath));
        } else {
            breath -= inp.movement_delta;
            if breath < 0.0 {
                if inp.can_drown {
                    ev.push(MegaEv::DamageAV(inp.drown_av_value * inp.movement_delta));
                    ev.push(MegaEv::DrownSound);
                    ev.push(MegaEv::NotifyFf9e0(0, 1));
                }
                breath = 0.0;
            } else if !inp.is_player {
                if breath > inp.breath_max {
                    breath = inp.breath_max;
                }
                let threshold =
                    ((inp.height_value - inp.pos_z as f64) / inp.query_e as f64) as f32 * 1.5 + 1.0;
                if breath < threshold && !inp.query_l && !inp.query_d {
                    ev.push(MegaEv::NotifyFf9e0(1, 0));
                }
            }
            ev.push(MegaEv::SetBreath(breath));
        }
        let mut underwater = false;
        if inp.is_swimming {
            underwater = inp.underwater;
            if inp.swim_sound_form && inp.node_present {
                let active = !inp.inactive && !inp.is_dead;
                if active && !inp.swim_handle_playing {
                    if !inp.swim_handle_exists {
                        ev.push(MegaEv::SwimSoundPlay);
                    }
                    if !inp.swim_handle_playing {
                        ev.push(MegaEv::SoundResume);
                    }
                } else if inp.swim_handle_playing && (!active || inp.is_dead) {
                    ev.push(MegaEv::SwimSoundStop);
                }
            }
        }
        if underwater {
            ev.push(MegaEv::SetGravity(0.1));
        } else if inp.is_player && !inp.hardcore {
            ev.push(MegaEv::SetGravity(1.0));
        } else {
            ev.push(MegaEv::SetGravity(0.0));
        }
        if underwater {
            if inp.ctrl_state == 5 && inp.water_z == -3.4028235e38 {
                ev.push(MegaEv::SetWaterZ(inp.world_water_z));
            }
            if deep {
                ev.push(MegaEv::SetFlags(inp.magic_flags | 0x800));
            } else {
                ev.push(MegaEv::ClearFlags(0x800));
            }
            if inp.ctrl_state == 5 && !in_water_now {
                ev.push(MegaEv::SetCtrlState(0));
                ev.push(MegaEv::SetWaterZ(-3.4028235e38));
            } else if inp.ctrl_state != 5 && in_water_now && inp.vel_z < 1.0 {
                ev.push(MegaEv::SetCtrlState(5));
            }
            if inp.ctrl_state == 5 && inp.ctrl_speed < 0.01 && in_water_now && !deep {
                let base = inp.extent_z - inp.last_pos_z + inp.last_pos_z * 0.1 * 1.0;
                let x = base - (inp.glyph_extent - 5.0);
                if x < 0.1 {
                    ev.push(MegaEv::BobAdjust(5.0));
                } else if x > 0.1 {
                    ev.push(MegaEv::BobAdjust(-5.0));
                }
            }
        } else if deep {
            ev.push(MegaEv::SetFlags(inp.magic_flags | 0x800));
            ev.push(MegaEv::SetCtrlState(5));
            ev.push(MegaEv::SetWeaponOutFalse);
        } else if inp.running || (inp.move_flags & 0x800) != 0 || inp.ctrl_state == 5 {
            if inp.on_ground {
                ev.push(MegaEv::ClearFlags(0x800));
                ev.push(MegaEv::SetCtrlState(0));
            }
        } else if in_air_fall_check(inp) {
            let mut factor = 1.0f32;
            if inp.vel_z > -50.0 {
                factor = inp.vel_z * -1.0 / 50.0;
            }
            ev.push(MegaEv::FallSound(factor));
            ev.push(MegaEv::DustEffect);
        }
        if inp.is_player && inp.process_present {
            ev.push(MegaEv::SetRads(0.0));
        }
        if in_water_now && !underwater {
            if inp.cell_water_present && inp.water_is_damage {
                let dmg = inp.water_damage * inp.movement_delta;
                if dmg > 0.0 {
                    ev.push(MegaEv::DamageAV(dmg));
                    ev.push(MegaEv::NotifyFf9e0(1, 1));
                }
            }
            if inp.cell_water_present && inp.water_rad_damage > 0.0 && (inp.can_drown || inp.is_swimming) {
                let mut rad = inp.water_rad_damage;
                rad *= if !deep && (inp.move_flags & 0x800) == 0 {
                    inp.rad_factor_a
                } else {
                    inp.rad_factor_b
                };
                rad *= inp.rad_resist;
                if inp.is_player && inp.process_present {
                    ev.push(MegaEv::SetRads(rad));
                }
                let amount = rad * inp.movement_delta;
                if inp.is_player {
                    ev.push(MegaEv::RadSound(amount > 0.0));
                }
                ev.push(MegaEv::ModAVRad(amount));
            }
        } else {
            ev.push(MegaEv::RadSound(false));
        }
        if inp.is_idle && inp.anim_present {
            let mut near = true;
            if !inp.idle_group1_is_a5 {
                let diff = if inp.idle_clock < inp.idle_duration {
                    inp.idle_duration + inp.idle_wrap_const as f32 - inp.idle_clock
                } else {
                    inp.idle_clock - inp.idle_duration
                };
                near = diff < inp.idle_threshold;
            }
            if inp.idle_present && !inp.idle_group1_is_a5 && inp.idle_time_value <= 0.0 {
                ev.push(MegaEv::ClearIdle);
                ev.push(MegaEv::ClearTargetFalse);
            }
            if inp.facegen_present && !inp.facegen_paused && !inp.talk_sound_exists {
                ev.push(MegaEv::FaceGenPauseIdle);
            }
            if !inp.idle_group1_is_a5 && (!near || !inp.facegen_present || !inp.facegen_talking) {
                let proceed = !(inp.idle_anim_flag && inp.idle_flags20);
                ev.push(MegaEv::ResetIdle);
                if proceed {
                    ev.push(MegaEv::CallEd7a0);
                }
            }
        } else if inp.is_dead {
            let mut amount = inp.detection_amount;
            if amount == 3.4028235e38 {
                ev.push(MegaEv::SetLighting(0.0));
                amount = 0.0;
            }
            ev.push(MegaEv::SetLighting(amount - inp.movement_delta));
        }
    }
    ev.push(MegaEv::UpdateProcess(inp.time));
    ev.push(MegaEv::Call14f0);
    (ev, breath, in_water)
}

fn in_air_fall_check(inp: &MegaInput) -> bool {
    inp.in_air_fall && inp.fall_time > 0.5 && inp.vel_z < -1.0
}

/// Events of 007152b0.
#[derive(Clone, Debug, PartialEq)]
pub enum VoiceEv {
    EnsureAux,
    TargetRefresh,
    Retarget,
    FaceTarget,
    AuxOn(f32),
    AuxOff,
}

pub struct VoiceInput {
    pub is_player: bool,
    pub process_present: bool,
    pub state_present: bool,
    pub state_flag20: bool,
    pub health_present: bool,
    pub health_value: f32,
    pub health_limit: f32,
    pub target_present: bool,
    pub target_is_player: bool,
    pub query_present: bool,
    pub query_value: i32,
    pub query_flag2d4: bool,
    pub type2: bool,
    pub query_flag308: bool,
    pub global_counter_over: bool,
    pub process_unk28: bool,
    pub world_present: bool,
    pub field150: bool,
    pub field110: u32,
    pub facegen_present: bool,
    pub distance: f64,
    pub distance_limit: f64,
    pub target_node_present: bool,
    pub target_slot1d0: bool,
    pub timer6c: f32,
    pub dt: f32,
    pub slot660: bool,
    pub next_is_target: bool,
    pub field151: bool,
    pub state_ready: bool,
    pub angle: f32,
    pub angle_limit: f32,
    pub forced: bool,
    pub aux_present: bool,
    pub target_is_self: bool,
    pub base_type_1c: bool,
    pub self_pos: Vec3,
    pub target_pos: Vec3,
    pub near_limit: f32,
    pub far_limit: f32,
}

/// 007152b0: periodic voice/face-target update.
pub fn voice_update(inp: &VoiceInput) -> Vec<VoiceEv> {
    let mut ev = Vec::new();
    if inp.is_player || !inp.process_present {
        return ev;
    }
    if inp.state_present && inp.state_flag20 {
        ev.push(VoiceEv::EnsureAux);
        return ev;
    }
    if inp.health_present && (inp.health_value < 0.0 || inp.health_value > inp.health_limit) {
        return ev;
    }
    let mut target_present = inp.target_present;
    if inp.target_is_player {
        if inp.query_present && inp.query_value <= 0 && !inp.query_flag2d4 && !inp.type2 && !inp.query_flag308 {
            ev.push(VoiceEv::TargetRefresh);
            target_present = false;
        }
    }
    if inp.global_counter_over || inp.process_unk28 || !inp.world_present {
        return ev;
    }
    if inp.facegen_present && inp.distance_limit < inp.distance {
        return ev;
    }
    if target_present && inp.target_node_present && !inp.target_slot1d0 {
        ev.push(VoiceEv::TargetRefresh);
        target_present = false;
    }
    if inp.timer6c <= 0.0 && inp.slot660 {
        if !inp.next_is_target {
            ev.push(VoiceEv::Retarget);
        }
    }
    if target_present && inp.field151 && inp.state_ready {
        if inp.angle.abs() > inp.angle_limit {
            ev.push(VoiceEv::FaceTarget);
        }
    }
    if inp.aux_present && !inp.forced && target_present && !inp.target_is_self && !inp.base_type_1c {
        let delta = inp.self_pos.sub(inp.target_pos);
        let dt = delta.length();
        if !(dt <= inp.near_limit && dt > inp.far_limit) {
            return ev;
        }
        ev.push(VoiceEv::AuxOn(dt));
    } else {
        ev.push(VoiceEv::AuxOff);
    }
    ev
}
