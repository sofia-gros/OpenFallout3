//! Animation group selection and weapon/action animation control
//! (00702430, 00702640, 007034e0, 00706310, 00706a80, 00707450, 00707f30,
//! 0071ed50, 0071f3c0). Group-table lookups and animation objects are
//! seams; selection arithmetic, gates and playback order are the trace.

/// Events of 00702430.
#[derive(Clone, Debug, PartialEq)]
pub enum GroupEv {
    Play(i32, u16, i32),
    ClearTime(i32),
    SetProcess(i32, i32),
    Finish,
}

pub struct GroupInput {
    pub special: bool,
    pub iron_sights: bool,
    pub iron_group: [i32; 3],
    pub selected: [u16; 3],
    pub group_of_selected: [i32; 3],
    pub variant: [bool; 3],
    pub next_id: [u16; 3],
    pub group_of_next: [i32; 3],
    pub play_result: [i32; 3],
    pub anim_is_player_anim: bool,
}

/// 00702430: resolve and play the three related animation groups.
pub fn resolve_anim_groups(group_in: i32, inp: &GroupInput) -> Vec<GroupEv> {
    let mut ev = Vec::new();
    let mut group = group_in;
    let count = if inp.special { 3 } else { 1 };
    let mut id: u16 = 0xff;
    for i in 0..count {
        let mut g = group;
        let mut nid: u16 = 0xff;
        if g != 0xff {
            if inp.special && inp.iron_sights {
                g = inp.iron_group[i as usize] + i;
            } else {
                g = group + i;
            }
            if i == 0 {
                nid = inp.selected[0];
                id = nid;
                if inp.special && inp.variant[0] {
                    let normal = g - 3;
                    if inp.group_of_selected[0] == normal {
                        g = normal;
                        group -= 3;
                    }
                }
                if inp.group_of_selected[0] != g {
                    nid = 0xff;
                }
            } else if id != 0xff {
                id = id.wrapping_add(1);
                nid = inp.next_id[i as usize];
                if inp.group_of_next[i as usize] != g {
                    nid = 0xff;
                }
            }
        }
        if nid != 0xff {
            ev.push(GroupEv::Play(i, nid, inp.play_result[i as usize]));
            if !inp.anim_is_player_anim {
                ev.push(GroupEv::SetProcess(i, inp.play_result[i as usize]));
            }
        } else {
            ev.push(GroupEv::ClearTime(i + 4));
            if !inp.anim_is_player_anim {
                ev.push(GroupEv::SetProcess(i, 0));
            }
        }
    }
    ev.push(GroupEv::Finish);
    ev
}

/// Events of 00702640.
#[derive(Clone, Debug, PartialEq)]
pub enum WeaponNodeEv {
    AttachNewWrap,
    WrapExisting,
    SetRotation(f32, f32, f32),
}

/// 00702640: first-person weapon node rotation setup.
pub fn weapon_node_setup(
    gate: bool,
    name_present: bool,
    object_present: bool,
    scale_base: f32,
    setting_scale: f32,
    use_setting: bool,
    child_present: bool,
    child_is_node: bool,
    child_is_wrap: bool,
    target_present: bool,
    euler: (f32, f32, f32),
) -> Vec<WeaponNodeEv> {
    let mut ev = Vec::new();
    if !gate || !name_present || !object_present {
        return ev;
    }
    let mut scale = scale_base;
    if use_setting {
        scale = scale_base * setting_scale;
    }
    if !child_present {
        ev.push(WeaponNodeEv::AttachNewWrap);
    } else if child_is_node && !child_is_wrap {
        ev.push(WeaponNodeEv::WrapExisting);
    }
    if target_present {
        ev.push(WeaponNodeEv::SetRotation(
            euler.0 * scale,
            euler.1 * scale,
            euler.2 * scale,
        ));
    }
    ev
}

/// Events of 007034e0.
#[derive(Clone, Debug, PartialEq)]
pub enum WeaponOutEv {
    SetOut(bool),
    SoundRefresh,
    ShowWeapon(i32),
    HideWeapon,
    SetNodeFlag(bool),
    ReselectSelf,
    ReselectAlt,
}

pub struct WeaponOutInput {
    pub process_present: bool,
    pub check21c: bool,
    pub current_out: bool,
    pub sequence_present: bool,
    pub sequence_state: i32,
    pub category: i32,
    pub is_player: bool,
    pub global_mode: i32,
    pub check450: bool,
    pub weapon_present: bool,
    pub model_name_nonempty: bool,
    pub state5aa_eq_5a9: bool,
    pub weapon_kind: i32,
    pub flag75640: bool,
    pub state5ae: bool,
    pub seq_group: i32,
    pub variant_seq: bool,
    pub weapon_check: bool,
    pub weapon_flag12c_complement: bool,
    pub weapon_flag100: u32,
    pub selected: u16,
    pub group_of_selected: i32,
    pub seq_group_short: u16,
    pub alt_seq_present: bool,
    pub alt_group: i32,
    pub alt_variant: bool,
    pub alt_selected: u16,
    pub alt_group_of_selected: i32,
    pub alt_group_short: u16,
}

/// 007034e0: set weapon drawn state and reselect the idle group.
pub fn set_weapon_out(desired: bool, force: bool, skip_one: bool, inp: &WeaponOutInput) -> Vec<WeaponOutEv> {
    let mut ev = Vec::new();
    if !inp.process_present || inp.check21c {
        return ev;
    }
    if !force && inp.current_out == desired {
        return ev;
    }
    let mut category = 10;
    if inp.sequence_present && inp.sequence_state != 3 {
        category = inp.category;
    }
    if skip_one && category == 1 {
        return ev;
    }
    ev.push(WeaponOutEv::SetOut(desired));
    if inp.is_player && inp.global_mode != 4 {
        ev.push(WeaponOutEv::SoundRefresh);
        if inp.check450 && inp.weapon_present && inp.model_name_nonempty && inp.state5aa_eq_5a9 {
            if desired {
                ev.push(WeaponOutEv::ShowWeapon(inp.weapon_kind));
                if !inp.flag75640 {
                    ev.push(WeaponOutEv::SetNodeFlag(true));
                }
            } else {
                ev.push(WeaponOutEv::HideWeapon);
                if !inp.state5ae {
                    ev.push(WeaponOutEv::SetNodeFlag(false));
                }
            }
        }
    }
    if category == 1 {
        if inp.sequence_present {
            let mut group = inp.seq_group;
            if inp.variant_seq {
                group -= 3;
            }
            if inp.weapon_check && (!inp.weapon_present || inp.weapon_flag12c_complement) {
                group += 3;
            }
            if inp.group_of_selected == group && inp.selected != inp.seq_group_short {
                ev.push(WeaponOutEv::ReselectSelf);
            }
        }
        if inp.is_player && inp.alt_seq_present {
            let mut group = inp.alt_group;
            if inp.alt_variant {
                group -= 3;
            }
            if inp.weapon_check && (!inp.weapon_present || (inp.weapon_flag100 & 0x44) == 0) {
                group += 3;
            }
            if inp.alt_group_of_selected == group && inp.alt_selected != inp.alt_group_short {
                ev.push(WeaponOutEv::ReselectAlt);
            }
        }
    }
    ev
}

/// Events of 00706310.
#[derive(Clone, Debug, PartialEq)]
pub enum ActivateActionEv {
    SetPlayerMode,
    ObjectActivate,
    ObjectClearGroup,
    PlayerAnimClear,
    ObjectPlay(u16),
    ControllerClear,
    ControllerAttach,
    GlobalB50,
    RestorePlayerMode,
}

/// 00706310: activate the current action/animation object.
pub fn activate_action(
    controller_query: bool,
    is_player: bool,
    old_mode: u8,
    object_present: bool,
    config_mode_bit1: bool,
    player_loading: bool,
    selected_id: u16,
    group_exists: bool,
) -> Vec<ActivateActionEv> {
    let mut ev = Vec::new();
    if !controller_query {
        return ev;
    }
    if is_player {
        ev.push(ActivateActionEv::SetPlayerMode);
    }
    if object_present {
        if config_mode_bit1 || player_loading {
            ev.push(ActivateActionEv::ObjectActivate);
        } else {
            ev.push(ActivateActionEv::ObjectClearGroup);
        }
        if is_player {
            ev.push(ActivateActionEv::PlayerAnimClear);
        } else if !group_exists {
            ev.push(ActivateActionEv::ObjectPlay(selected_id));
        }
        ev.push(ActivateActionEv::ControllerClear);
    }
    ev.push(ActivateActionEv::ControllerAttach);
    ev.push(ActivateActionEv::GlobalB50);
    if is_player && old_mode == 0 {
        ev.push(ActivateActionEv::RestorePlayerMode);
    }
    ev
}

/// Events of 00706a80.
#[derive(Clone, Debug, PartialEq)]
pub enum AttackEv {
    NotifySpecialAmmo,
    PlayNoAmmoSound(i32),
    SetAttacking(i32),
    SetSpeed(f32),
    PlayGroup(i32),
    NotifySeq(i32),
    SetAnimation(u16),
    SetBurst,
    ErrorLog,
}

pub struct AttackInput {
    pub weapon_present: bool,
    pub needs_ammo_kind: bool,
    pub special_ammo: bool,
    pub ammo_present: bool,
    pub ammo_count: u32,
    pub ammo_per_shot: u8,
    pub is_player: bool,
    pub player_flag74cb0: bool,
    pub weapon_sound: bool,
    pub input_ready: bool,
    pub sound_handle_exists: bool,
    pub first_person: bool,
    pub process_present: bool,
    pub process_action: i32,
    pub weapon_out: bool,
    pub aiming: bool,
    pub anim_present: bool,
    pub package_present: bool,
    pub package_type: i32,
    pub ammo_count_value: i32,
    pub weapon_drawn: bool,
    pub jam_random_pass: bool,
    pub reload_selected: u16,
    pub group_of_reload: i32,
    pub attack_anim: i32,
    pub special_global: bool,
    pub selected: u16,
    pub selected_special: bool,
    pub weapon_kind: i32,
    pub weapon_rate: f32,
    pub weapon_multiplier: f32,
    pub ammo_speed_factor: f32,
    pub seq_present: bool,
    pub seq_is_aim: bool,
    pub seq_is_attack: bool,
    pub seq_state: i32,
    pub seq5_state: Option<i32>,
    pub seq6_state: Option<i32>,
    pub is_creature: bool,
    pub seq_group_kind_bed0: i32,
    pub query_h: bool,
    pub table_kind: i32,
    pub selected_special50: bool,
    pub seq_time: f32,
    pub anim_state4: i32,
    pub current_group4: u16,
    pub special_result: bool,
    pub play_result: i32,
    pub process_special: bool,
    pub next_seq_present: bool,
    pub next_group_short: u16,
    pub automatic: bool,
    pub group_of_group4: i32,
}

/// 00706a80: attempt to start an attack action. Returns (events, result).
pub fn do_attack(action: i32, inp: &AttackInput) -> (Vec<AttackEv>, bool) {
    let mut ev = Vec::new();
    if inp.weapon_present {
        let mut needs_ammo = false;
        if inp.needs_ammo_kind {
            if !inp.ammo_present {
                needs_ammo = true;
            } else if inp.ammo_count < inp.ammo_per_shot as u32 {
                needs_ammo = true;
            }
        } else if inp.special_ammo {
            needs_ammo = true;
            if inp.is_player && inp.player_flag74cb0 {
                needs_ammo = false;
            } else {
                ev.push(AttackEv::NotifySpecialAmmo);
            }
        }
        if needs_ammo {
            if inp.weapon_sound && inp.is_player {
                if !inp.input_ready {
                    return (ev, false);
                }
                if !inp.sound_handle_exists {
                    ev.push(AttackEv::PlayNoAmmoSound(if inp.first_person { 0x102 } else { 0x200101 }));
                }
            }
            if inp.weapon_sound && inp.is_player {
                ev.push(AttackEv::SetAttacking(0));
            } else if inp.weapon_sound {
                // non-player: no sound block, still clears attacking below
                ev.push(AttackEv::SetAttacking(0));
            } else {
                ev.push(AttackEv::SetAttacking(0));
            }
            return (ev, false);
        }
    }
    if inp.process_present && inp.process_action == 9 {
        return (ev, false);
    }
    if !inp.process_present || !inp.weapon_out {
        return (ev, false);
    }
    if !inp.aiming {
        return (ev, false);
    }
    if !inp.anim_present {
        return (ev, false);
    }
    let mut can_reload = true;
    if inp.package_present {
        can_reload = inp.package_type != 8 && inp.package_type != 16;
    }
    if can_reload && inp.weapon_present && inp.needs_ammo_kind {
        let reload_action = (0x99..=0xa3).contains(&action);
        if reload_action
            || (!inp.weapon_drawn && (inp.ammo_count_value as f64) > 0.0 && inp.jam_random_pass)
        {
            let reload = if reload_action { action } else { inp.attack_anim + 0x99 };
            if inp.group_of_reload == reload {
                ev.push(AttackEv::PlayGroup(reload));
                ev.push(AttackEv::NotifySeq(9));
                ev.push(AttackEv::SetAnimation(inp.reload_selected));
            }
            return (ev, false);
        }
    }
    if inp.selected_special || inp.special_global {
        let mut result = true;
        if inp.weapon_present {
            if inp.weapon_kind > 2 {
                let speed = (inp.weapon_rate * inp.weapon_multiplier) * inp.ammo_speed_factor;
                ev.push(AttackEv::SetSpeed(speed));
            } else {
                ev.push(AttackEv::SetSpeed(inp.weapon_rate));
            }
        } else {
            ev.push(AttackEv::SetSpeed(1.0));
        }
        if inp.seq_present {
            if inp.seq_is_aim {
                if inp.seq_state != 1 {
                    return (ev, false);
                }
                if let Some(s) = inp.seq5_state {
                    if s != 1 {
                        return (ev, false);
                    }
                }
                if let Some(s) = inp.seq6_state {
                    if s != 1 {
                        return (ev, false);
                    }
                }
                if !inp.is_player && inp.is_creature {
                    match inp.seq_group_kind_bed0 {
                        1 => {
                            if !inp.query_h {
                                return (ev, false);
                            }
                        }
                        _ => {
                            if inp.query_h {
                                return (ev, false);
                            }
                        }
                    }
                }
            } else if inp.seq_is_attack {
                match inp.table_kind {
                    5 => {
                        if inp.selected_special50 && inp.seq_time == 0.0 {
                        } else if inp.anim_state4 != 3 {
                            return (ev, false);
                        }
                    }
                    1 | 9 => {}
                    _ => return (ev, false),
                }
            }
        } else {
            return (ev, false);
        }
        if inp.selected != inp.current_group4
            || !matches!(action, 74 | 77 | 80 | 83 | 86 | 89)
        {
            if inp.special_global {
                result = inp.special_result;
            } else if inp.selected_special50 {
                result = inp.play_result != 0;
                ev.push(AttackEv::PlayGroup(inp.selected as i32));
            } else {
                ev.push(AttackEv::PlayGroup(action));
            }
            if inp.next_seq_present {
                ev.push(AttackEv::NotifySeq(if inp.process_special { 5 } else { 2 }));
                ev.push(AttackEv::SetAnimation(inp.next_group_short));
            }
        }
        if inp.weapon_present && inp.automatic {
            if (24..=0x8a).contains(&inp.group_of_group4) && inp.seq_state == 1 {
                ev.push(AttackEv::SetBurst);
                ev.push(AttackEv::SetAttacking(0));
            }
        }
        return (ev, result);
    }
    ev.push(AttackEv::ErrorLog);
    (ev, false)
}

/// Events of 00707450.
#[derive(Clone, Debug, PartialEq)]
pub enum ActionStateEv {
    ControllerAction(bool),
    SetGroupScale(f32),
    PlayerGroupScale(f32),
    UpdateAction(i32),
    PlayGroup(u16),
    NotifySeq,
    SetGroup(u16),
}

/// 00707450: update the interaction/action state.
pub fn update_action_state(
    interaction_present: bool,
    interaction_state: i32,
    ready: bool,
    controller_type: i32,
    active: bool,
    obj_test_special: bool,
    obj_test_special50: bool,
    obj_state: i32,
    obj_action_special50: bool,
    interaction_form_group: i32,
    form_high: u8,
    form_low: u8,
    global_scale: f32,
    scale_divisor: f32,
    is_player: bool,
    controller_item_present: bool,
    controller_item_kind: i32,
    controller_present: bool,
    selected_id: u16,
    obj_action: u16,
) -> Vec<ActionStateEv> {
    let mut ev = Vec::new();
    if interaction_present && interaction_state != 1 {
        if ready {
            ev.push(ActionStateEv::ControllerAction(controller_type == 7));
        }
        return ev;
    }
    let mut eligible = active;
    match controller_type {
        -1 => eligible = true,
        4 => {
            if obj_test_special {
                if obj_test_special50 {
                    eligible = false;
                } else if obj_state < 3 {
                    eligible = false;
                }
            } else if obj_action_special50 {
                eligible = false;
            }
        }
        _ => {}
    }
    if interaction_present && interaction_form_group == 139 {
        if !active {
            let mut scale = global_scale;
            let mut a = form_low;
            if form_high > a {
                a = form_high;
            }
            if a != 0 {
                scale = a as f32 / scale_divisor;
            }
            ev.push(ActionStateEv::SetGroupScale(scale));
            if is_player {
                ev.push(ActionStateEv::PlayerGroupScale(scale));
            }
            ev.push(ActionStateEv::UpdateAction(-1));
        }
        return ev;
    }
    if !active {
        return ev;
    }
    if eligible && (!controller_item_present || controller_item_kind <= 2) {
        if controller_present {
            let t = controller_type;
            if t != -1 && t != 4 {
                eligible = false;
            }
        }
    }
    if active && eligible {
        if obj_action == selected_id {
            ev.push(ActionStateEv::UpdateAction(7));
        } else {
            ev.push(ActionStateEv::PlayGroup(selected_id));
            ev.push(ActionStateEv::NotifySeq);
            ev.push(ActionStateEv::SetGroup(selected_id));
            if ready {
                ev.push(ActionStateEv::ControllerAction(active));
            }
        }
    }
    ev
}

/// 00707f30: compute the action group for the given stance flags.
/// Returns (result, events, rate field) where result is 0xff on failure.
pub fn select_action_group(
    flags: u8,
    process_present: bool,
    obj_present: bool,
    weapon_present: bool,
    member_flags: u16,
    ammo_present: bool,
    ammo_kind_index: i32,
    is_x: bool,
    owner_check: bool,
    field_f8: bool,
    process_busy: bool,
    is_player: bool,
    player_field5fc: bool,
    process_flag: bool,
    weapon_group: u16,
    obj_rate: f32,
    time_value: f32,
) -> (i32, Vec<&'static str>, f32) {
    let mut ev = Vec::new();
    if !process_present || !obj_present {
        return (0xff, ev, 0.0);
    }
    let mut result: i32 = 0xff;
    if flags & 1 != 0 {
        result = 0xb;
    } else if flags & 2 != 0 {
        result = 0xc;
    } else if flags & 4 != 0 {
        result = 0xd;
    } else if flags & 8 != 0 {
        result = 0xe;
    }
    let mut code: u16 = 0xff;
    if weapon_present {
        let f = member_flags;
        let mut mode = 0;
        let mut b = 0;
        if f & 0x800 != 0 {
            mode = 2;
        } else if f & 0x2000 != 0 {
            mode = 3;
        } else if f & 0x400 != 0 {
            mode = 1;
        }
        if (!is_x && (owner_check || field_f8))
            || process_busy
            || (is_player && player_field5fc)
            || (ammo_present && (process_busy || (owner_check && result != 0x8b)))
        {
            b = if ammo_present { ammo_kind_index } else { 1 };
        }
        let _ = (mode, b, process_flag);
        code = weapon_group;
    }
    match code {
        0xb | 0xc | 0xd | 0xe => {
            ev.push("play_group");
            ev.push("notify_b");
            ev.push("set_code");
            let mut r = 1.0f32;
            let masked = (code & 0xff03) | 3;
            let _ = masked;
            if obj_rate != 0.0 {
                r = time_value / obj_rate;
            }
            (result, ev, r)
        }
        _ => (0xff, ev, 0.0),
    }
}

/// Events of 0071ed50.
#[derive(Clone, Debug, PartialEq)]
pub enum FlagTickEv {
    PlayIdleGroup,
    FinishGroup,
    Call7fa0,
    DoAttack(i32),
    ClearQueued,
    UpdateWeapon,
    Requeue800,
    CallFf2a0,
    UpdateActionState,
    RangedFire,
    MeleeAttack(bool),
    UseWeapon,
    Requeue2,
    ActivateAction,
    AttackSelf,
    SetAttackState0,
    AttackOther,
    PlayIdleForm,
    DoAction,
    BindIdle,
    PopIdle,
    PlayGroup40,
    PlayGroup100,
    Call92c0,
    WeaponBcd80,
    SetWeaponOutFinal,
}

pub struct FlagTickInput {
    pub process_present: bool,
    pub anim_present: bool,
    pub flags: u32,
    pub is_moving: bool,
    pub queued_attack: i32,
    pub process_queued: bool,
    pub process_timer: f32,
    pub anim_e240: bool,
    pub weapon_present: bool,
    pub firing_ranged: bool,
    pub is_player: bool,
    pub is_attacking: bool,
    pub package_type: Option<i32>,
    pub seq_states_ok: bool,
    pub attack_value: i32,
    pub attack_result: bool,
    pub attack_other_result: bool,
    pub idle_form_present: bool,
    pub idle_count: i32,
    pub weapon_fn_present: bool,
    pub final_weapon_present: bool,
}

/// 0071ed50: dispatch one frame of queued process flags.
pub fn process_flag_tick(inp: &FlagTickInput) -> (Vec<FlagTickEv>, u32) {
    let mut ev = Vec::new();
    let mut flags = inp.flags;
    if !inp.process_present {
        return (ev, flags);
    }
    if !inp.anim_present {
        return (ev, flags);
    }
    if flags & 0x20 != 0 {
        ev.push(FlagTickEv::PlayIdleGroup);
        ev.push(FlagTickEv::FinishGroup);
    }
    if inp.is_moving {
        return (ev, flags);
    }
    if flags & 0x1000 != 0 {
        ev.push(FlagTickEv::Call7fa0);
    }
    if inp.queued_attack != 0xff {
        ev.push(FlagTickEv::DoAttack(inp.queued_attack));
        if !inp.process_queued || inp.process_timer == 0.0 {
            ev.push(FlagTickEv::ClearQueued);
        }
    }
    if flags & 0x800 != 0 {
        if !inp.anim_e240 {
            ev.push(FlagTickEv::UpdateWeapon);
        } else {
            ev.push(FlagTickEv::Requeue800);
        }
    }
    if flags & 0x400 != 0 {
        ev.push(FlagTickEv::CallFf2a0);
    }
    if flags & 0x8000 != 0 {
        ev.push(FlagTickEv::UpdateActionState);
    }
    if flags & 1 != 0 && inp.weapon_present {
        if inp.firing_ranged {
            ev.push(FlagTickEv::RangedFire);
        } else {
            let enabled = if !inp.is_player && !inp.is_attacking {
                !(inp.package_type == Some(8) || inp.package_type == Some(16))
            } else {
                true
            };
            ev.push(FlagTickEv::MeleeAttack(enabled));
        }
    }
    if flags & 2 != 0 && inp.weapon_present {
        if inp.seq_states_ok {
            ev.push(FlagTickEv::UseWeapon);
        } else {
            ev.push(FlagTickEv::Requeue2);
        }
    }
    if flags & 4 != 0 {
        if inp.attack_value > 200 {
            ev.push(FlagTickEv::ActivateAction);
        } else if !inp.attack_result {
            ev.push(FlagTickEv::SetAttackState0);
        }
        flags &= !0x10;
    }
    if flags & 8 != 0 {
        if !inp.attack_other_result {
            ev.push(FlagTickEv::SetAttackState0);
        }
        flags &= !0x10;
    }
    if flags & 0x200 != 0 {
        ev.push(FlagTickEv::ActivateAction);
    }
    if flags & 0x80 != 0 && inp.idle_form_present {
        ev.push(FlagTickEv::PlayIdleForm);
    }
    if flags & 0x10 != 0 {
        ev.push(FlagTickEv::DoAction);
    }
    if flags & 0x2000 != 0 {
        for _ in 0..inp.idle_count {
            ev.push(FlagTickEv::BindIdle);
            ev.push(FlagTickEv::PopIdle);
        }
    }
    if flags & 0x40 != 0 {
        ev.push(FlagTickEv::PlayGroup40);
    }
    if flags & 0x100 != 0 && inp.weapon_fn_present {
        ev.push(FlagTickEv::PlayGroup100);
    }
    if flags & 0x4000 != 0 {
        ev.push(FlagTickEv::Call92c0);
    }
    if flags & 0x20000 != 0 && inp.final_weapon_present {
        ev.push(FlagTickEv::WeaponBcd80);
    }
    if flags & 0x10000 != 0 {
        ev.push(FlagTickEv::SetWeaponOutFinal);
    }
    (ev, flags)
}

/// Events of 0071f3c0 (locomotion group selection).
#[derive(Clone, Debug, PartialEq)]
pub enum LocoEv {
    ErrorFirstPerson,
    ProcessLog,
    ClearSeq4Self,
    ClearSeq4Second,
    NotifySeq(i32),
    Process60c(u32),
    HolsterPair,
    MeleeDispatch(i32, i32),
    SetNextAction(i32),
    PlayQueuedAttack,
    ChooseGroup(i32),
    PlayerV358,
    SetAnimSpeed(f32),
    SetWeaponSpeed(f32),
    PlayGroup(u16, i32),
    NotifyNext(i32),
    ExtraGroup(u16),
    StopSeq1,
    StopSeq1Second,
    Process458,
}

pub struct LocoInput {
    pub query22c0: bool,
    pub query230: bool,
    pub is_player: bool,
    pub first_person: bool,
    pub anim_present: bool,
    pub process_present: bool,
    pub info_present: bool,
    pub process_ready: bool,
    pub input_scale: f32,
    pub unused_speed: f32,
    // seq4 aim correction
    pub seq4_present: bool,
    pub seq4_group_kind: i32,
    pub query_h: bool,
    pub seq4_state: i32,
    pub seq4_is_aim: bool,
    pub seq4_group: i32,
    pub built_group: i32,
    pub group4_value: i32,
    pub seq4_present_b: bool,
    pub seq4_group_kind_b: i32,
    pub seq4_state_b: i32,
    pub seq4_is_aim_b: bool,
    pub seq4_group_b: i32,
    pub built_group_b: i32,
    pub group4_value_b: i32,
    // process state
    pub moving: bool,
    pub flags: u16,
    pub action: i32,
    pub state: i32,
    pub action_seq_present: bool,
    pub action_seq_state: bool,
    pub action_seq_group: i32,
    pub table_action: i32,
    pub table_channel: i32,
    pub anim_state4: i32,
    pub weapon_present: bool,
    pub weapon_kind: i32,
    pub weapon_flags100: u32,
    pub query_f: bool,
    pub anim_state2: i32,
    pub group2_action: i32,
    pub owner_v034: bool,
    pub ranged_kind: bool,
    pub flag_f8: bool,
    pub sub_kind: Option<i32>,
    pub process_v1b0: bool,
    pub v440_zero: bool,
    pub state_query: i32,
    pub seq1_group_special: bool,
    pub seq2_group_8b: bool,
    pub weapon_no_auto: bool,
    pub action_is_9: bool,
    pub group_special_b850: bool,
    pub jam_value: i32,
    pub jam_float: f32,
    pub jam_random: bool,
    pub attack_anim: i32,
    pub built_attack: u16,
    pub group_of_built_attack: i32,
    // idle choice
    pub info_time: f32,
    pub info_time_limit: f32,
    pub seq1_present: bool,
    pub seq1_group_id: i32,
    pub notify_check: bool,
    pub anim_e180: bool,
    // selection
    pub weapon_out: bool,
    pub query234: bool,
    pub state_fc: i32,
    pub equipped_present: bool,
    pub equipped_kind: i32,
    pub selected_condition: i32,
    pub selected_present: bool,
    pub anim_e160: bool,
    pub second_queued: bool,
    pub speed_value: f32,
    pub swim_query38c: bool,
    pub chosen_group_code: u16,
    pub group_of_code: i32,
    pub channel_code_current: u16,
    pub channel_seq_present: bool,
    pub channel_seq_state: i32,
    pub has_group_code: bool,
    pub base_group_code: u16,
    pub group0_current: u16,
    pub move_rate: f32,
    pub weapon_rate: f32,
    pub weapon_multiplier: f32,
    pub ammo_speed: f32,
    pub group_special_bf00: bool,
    pub seq1_is_action_seq: bool,
    pub anim_e1b0_is_seq1: bool,
    pub seq4_special_bf00: bool,
}

/// 0071f3c0: per-frame locomotion/animation group selection.
/// Returns (events, final anim speed when set).
pub fn locomotion_select(inp: &LocoInput) -> (Vec<LocoEv>, Option<f32>) {
    let mut ev = Vec::new();
    let mut anim_speed: Option<f32> = None;
    if inp.query22c0 || inp.query230 {
        return (ev, anim_speed);
    }
    if inp.is_player && !inp.first_person {
        ev.push(LocoEv::ErrorFirstPerson);
        return (ev, anim_speed);
    }
    if !inp.anim_present || !inp.process_present || !inp.info_present {
        return (ev, anim_speed);
    }
    if !inp.process_ready {
        ev.push(LocoEv::ProcessLog);
    }
    // seq4 aim correction (self, then player's second anim)
    let fix = |present: bool, kind: i32, state: i32, aim: bool, group: i32, built: i32, g4: i32| -> bool {
        if present && ((kind == 1) != inp.query_h) && state == 1 && aim {
            group != built
        } else {
            (g4 == 0x4a || g4 == 0x4d) && inp.v440_zero && state == 1
        }
    };
    if fix(inp.seq4_present, inp.seq4_group_kind, inp.seq4_state, inp.seq4_is_aim, inp.seq4_group, inp.built_group, inp.group4_value) {
        ev.push(LocoEv::ClearSeq4Self);
    }
    if inp.is_player
        && fix(inp.seq4_present_b, inp.seq4_group_kind_b, inp.seq4_state_b, inp.seq4_is_aim_b, inp.seq4_group_b, inp.built_group_b, inp.group4_value_b)
    {
        ev.push(LocoEv::ClearSeq4Second);
    }

    let mut scale = 1.0f32;
    let mut speed = 0.0f32;
    let moving = inp.moving;
    let flags = inp.flags;
    let mut chosen: i32 = 0;
    let mut next_action: i32 = -1;
    let action = inp.action;
    let state = inp.state;

    let mut goto_selection_done = false;
    let mut goto_action_done = false;

    if action != -1 {
        if inp.action_seq_present && inp.action_seq_state {
            match action {
                5 => {
                    let mut desired = 2;
                    match inp.table_action {
                        7 => {}
                        8 => desired = 1,
                        _ => {
                            goto_action_done = true;
                        }
                    }
                    if !goto_action_done {
                        if inp.anim_state4 == desired {
                            if inp.weapon_present && inp.weapon_kind > 2 {
                                ev.push(LocoEv::Process60c(1));
                            }
                            if inp.query_f {
                                ev.push(LocoEv::NotifySeq(6));
                            }
                        }
                    }
                }
                6 => {
                    let mut desired = 3;
                    match inp.table_action {
                        7 => {}
                        8 => desired = 2,
                        _ => {
                            goto_action_done = true;
                        }
                    }
                    if !goto_action_done && inp.anim_state4 == desired {
                        if inp.weapon_present && inp.weapon_kind > 2 {
                            ev.push(LocoEv::HolsterPair);
                        }
                        if inp.query_f {
                            ev.push(LocoEv::NotifySeq(4));
                        }
                    }
                }
                2 => match inp.table_channel {
                    4 => {
                        if inp.table_action == 1 || inp.anim_state4 == 1 {
                            match inp.group4_value {
                                9 => {
                                    if inp.v440_zero {
                                        ev.push(LocoEv::NotifySeq(4));
                                    }
                                }
                                6 => {
                                    let (a, b) = if !inp.is_player && !inp.flag_f8 {
                                        match inp.sub_kind {
                                            Some(k) if (k == 8 || k == 16) && !inp.process_v1b0 => (0, 1),
                                            _ => (1, 0),
                                        }
                                    } else {
                                        (1, 1)
                                    };
                                    ev.push(LocoEv::MeleeDispatch(a, b));
                                    if inp.query_f {
                                        ev.push(LocoEv::NotifySeq(4));
                                    }
                                }
                                5 => {
                                    if inp.owner_v034 {
                                        ev.push(LocoEv::Process60c(0));
                                    } else if !(inp.weapon_present && (inp.weapon_flags100 & 2) != 0) {
                                        if inp.weapon_present && inp.ranged_kind {
                                            ev.push(LocoEv::Process60c(1));
                                        } else if inp.is_player || inp.flag_f8 {
                                            ev.push(LocoEv::MeleeDispatch(0, 1));
                                        } else {
                                            match inp.sub_kind {
                                                Some(k) if k == 8 || k == 16 => {
                                                    ev.push(LocoEv::MeleeDispatch(0, 1))
                                                }
                                                _ => ev.push(LocoEv::MeleeDispatch(0, 0)),
                                            }
                                        }
                                    }
                                    if inp.query_f {
                                        if inp.weapon_present
                                            && (inp.weapon_flags100 & 2) == 0
                                            && inp.weapon_kind > 2
                                        {
                                            ev.push(LocoEv::NotifySeq(3));
                                        } else {
                                            ev.push(LocoEv::NotifySeq(4));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    2 => {
                        if inp.anim_state2 == 1 && matches!(inp.group2_action, 5 | 6) {
                            if inp.owner_v034 {
                                ev.push(LocoEv::Process60c(0));
                            }
                            ev.push(LocoEv::NotifySeq(4));
                        }
                    }
                    _ => {}
                },
                3 => {
                    if inp.table_channel == 4
                        && inp.weapon_present
                        && inp.table_action != 1
                        && inp.anim_state4 == 2
                    {
                        ev.push(LocoEv::Process60c(0x20000));
                        ev.push(LocoEv::NotifySeq(4));
                    }
                }
                0 | 1 => {
                    if (inp.weapon_out as i32) != (if action == 0 { 1 } else { 0 })
                        && inp.anim_state4 >= 1
                    {
                        ev.push(LocoEv::HolsterPair);
                        ev.push(LocoEv::NotifySeq(-2));
                    }
                }
                12 => {
                    if state == 0 {
                        match inp.state_query {
                            1 => ev.push(LocoEv::NotifySeq(-1)),
                            2 => {
                                if inp.seq1_present && inp.seq1_group_special {
                                    ev.push(LocoEv::NotifySeq(-1));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                11 => {
                    speed = inp.speed_value;
                }
                _ => {}
            }
        } else {
            if inp.seq2_group_8b {
                next_action = 7;
                ev.push(LocoEv::NotifySeq(7));
            }
            if inp.weapon_present
                && !inp.weapon_no_auto
                && action == 9
                && inp.group_special_b850
            {
                if inp.jam_float > 0.0 && inp.jam_random {
                    let attack = inp.attack_anim + 0x99;
                    if inp.group_of_built_attack == attack {
                        next_action = 9;
                        ev.push(LocoEv::PlayQueuedAttack);
                        goto_selection_done = true;
                    }
                }
            }
            if !goto_selection_done {
                if next_action == -1 {
                    ev.push(LocoEv::NotifySeq(-1));
                }
                goto_action_done = true;
            }
        }
    }

    if !goto_selection_done {
        // action_done / choose_idle / skip_selection
        let mut skip_selection = state != 0;
        if !skip_selection {
            match action {
                -1 | 2 | 4 | 12 => match inp.state_query {
                    2 => {
                        if inp.info_time > inp.info_time_limit || inp.seq1_group_special {
                            chosen = 0xa9;
                        }
                    }
                    1 => {
                        chosen = 0xa9;
                    }
                    0 => {
                        if inp.seq1_present && (inp.seq1_group_special || inp.seq1_group_id == 0xa8) {
                            next_action = 12;
                            chosen = if flags & 1 != 0 {
                                0xb3
                            } else if flags & 2 != 0 {
                                0xb4
                            } else if flags & 4 != 0 {
                                0xb5
                            } else if flags & 8 != 0 {
                                0xb6
                            } else {
                                0xaa
                            };
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
            if moving && !inp.weapon_out && action == -1 && inp.notify_check {
                if !inp.anim_e180 {
                    // animation sequence notification call (arguments 1, 1)
                    ev.push(LocoEv::NotifySeq(-3));
                }
                chosen = 0x18;
                next_action = 0;
            }
        }
        let _ = &mut skip_selection;
        if !moving
            && inp.weapon_out
            && action == -1
            && !inp.query234
            && !inp.query22c0
            && !inp.query230
            && inp.state_fc != 5
            && inp.state_fc != 3
        {
            chosen = 0x19;
            next_action = 1;
        }
    }

    // selection_done
    let mut category = 1;
    if (!inp.swim_query38c && (moving || inp.flag_f8)) || inp.weapon_out || next_action == 0 || next_action == 1 {
        category = if inp.equipped_present { inp.equipped_kind } else { 1 };
    }
    let stance = if flags & 0x800 != 0 {
        2
    } else if flags & 0x2000 != 0 {
        3
    } else if flags & 0x400 != 0 {
        1
    } else {
        0
    };
    if chosen == 0 {
        match state {
            3 | 8 => {
                if inp.anim_e160 || inp.anim_e180 {
                    if !inp.selected_present || inp.selected_condition <= 0x14 {
                        chosen = 1;
                    }
                }
            }
            4 | 5 | 9 | 10 => {
                if !inp.is_player || !inp.second_queued {
                    if !inp.selected_present || inp.selected_condition <= 0x14 {
                        chosen = 1;
                    }
                }
            }
            _ => {}
        }
        scale = inp.input_scale;
        if flags & 0xf != 0 {
            if flags & 0x200 != 0 {
                chosen = if flags & 1 != 0 {
                    7
                } else if flags & 2 != 0 {
                    8
                } else if flags & 4 != 0 {
                    9
                } else if flags & 8 != 0 {
                    10
                } else {
                    chosen
                };
                speed = if !inp.swim_query38c { inp.speed_value } else { 0.0 };
                if inp.swim_query38c {
                    speed = inp.speed_value;
                }
            } else if flags & 0xff00 != 0 {
                chosen = if flags & 1 != 0 {
                    3
                } else if flags & 2 != 0 {
                    4
                } else if flags & 4 != 0 {
                    5
                } else if flags & 8 != 0 {
                    6
                } else {
                    chosen
                };
                speed = inp.speed_value;
            }
        } else if flags & 0x10 != 0 {
            chosen = 15;
        } else if flags & 0x20 != 0 {
            chosen = 16;
        }
    } else if chosen == 0xa9 && (flags & 0xf) != 0 {
        chosen = if flags & 1 != 0 {
            0xae
        } else if flags & 2 != 0 {
            0xaf
        } else if flags & 4 != 0 {
            0xb0
        } else if flags & 8 != 0 {
            0xb1
        } else {
            chosen
        };
    }
    let _ = category;
    let _ = stance;
    if next_action != -1 && action != -1 {
        return (ev, anim_speed);
    }
    if speed < 1.0 && (chosen.wrapping_sub(3)) <= 13 && chosen != 15 && chosen != 16 {
        if inp.is_player {
            ev.push(LocoEv::PlayerV358);
        }
        chosen = 0;
    }
    let code = inp.chosen_group_code;
    let group = inp.group_of_code;
    if next_action != -1 && chosen != group {
        if next_action == 1 {
            ev.push(LocoEv::Process60c(0));
        }
        next_action = -1;
    }
    if action != -1 && inp.action_seq_present {
        // found == action_seq case: only action 14 adjusts speed and returns
        if inp.seq1_is_action_seq && action == 14 {
            anim_speed = Some(scale);
            return (ev, anim_speed);
        }
        if inp.seq1_is_action_seq {
            return (ev, anim_speed);
        }
    }
    if code != 255 {
        if group == 15 || group == 16 {
            anim_speed = Some(inp.unused_speed);
        } else if (3..=16).contains(&group) {
            if inp.move_rate != 0.0 {
                scale *= speed / inp.move_rate;
            }
            anim_speed = Some(scale);
        } else if (0x18..=0x8a).contains(&group) {
            if inp.weapon_present {
                if inp.group_special_bf00 && inp.weapon_kind > 2 {
                    let v = (inp.weapon_rate * inp.weapon_multiplier) * inp.ammo_speed;
                    ev.push(LocoEv::SetWeaponSpeed(v));
                } else {
                    ev.push(LocoEv::SetWeaponSpeed(inp.weapon_rate));
                }
            } else {
                ev.push(LocoEv::SetWeaponSpeed(1.0));
            }
        }
    }
    let channel = inp.table_channel;
    let _ = channel;
    if inp.channel_code_current != code || !inp.channel_seq_present || inp.channel_seq_state == 0 {
        if inp.has_group_code {
            ev.push(LocoEv::PlayGroup(code, 1));
            if next_action != -1 {
                ev.push(LocoEv::NotifyNext(next_action));
            }
            if group == 0xa8 {
                let extra = if (flags & 0xf) != 0 {
                    if flags & 1 != 0 {
                        group + 6
                    } else if flags & 2 != 0 {
                        0xaf
                    } else if flags & 4 != 0 {
                        0xb0
                    } else {
                        0xb1
                    }
                } else {
                    0xa9
                };
                ev.push(LocoEv::ExtraGroup(extra as u16));
            } else if (0xb3..=0xb6).contains(&group) && (flags & 0xf) != 0 {
                let extra = if flags & 0x200 != 0 {
                    if flags & 1 != 0 {
                        7
                    } else if flags & 2 != 0 {
                        8
                    } else if flags & 4 != 0 {
                        9
                    } else {
                        10
                    }
                } else if flags & 1 != 0 {
                    3
                } else if flags & 2 != 0 {
                    4
                } else if flags & 4 != 0 {
                    5
                } else {
                    6
                };
                ev.push(LocoEv::ExtraGroup(extra as u16));
            }
        }
    }
    if inp.seq1_present {
        let mut stop = true;
        if action != -1 && inp.seq1_is_action_seq {
            stop = false;
        }
        if inp.anim_e1b0_is_seq1 {
            stop = false;
        }
        if inp.channel_seq_state == 1 && stop {
            ev.push(LocoEv::StopSeq1);
            if inp.is_player {
                ev.push(LocoEv::StopSeq1Second);
            }
        }
    }
    if inp.seq4_special_bf00 {
        ev.push(LocoEv::Process458);
    }
    (ev, anim_speed)
}
