//! Item use, equip, damage and inventory operations (0070cc70, 0070da60,
//! 0070dd00, 0070e0a0, 00713470, 00715950, 007199e0, 00719e10, 0071a090).
//! Inventory containers and forms are seams; type dispatch, gates and
//! count arithmetic are the trace.

/// Events of 0070cc70.
#[derive(Clone, Debug, PartialEq)]
pub enum UseItemEv {
    SetContext,
    ActivateAction,
    Reset40c,
    MarkRecord,
    ScaleScalar(f32),
    ClearFlagF8,
    Set22c,
    RegisterRecord,
    Set60c,
    Set20c,
    Notify290,
    Set48,
    Set12c,
    Reset240,
    RelatedRefresh,
    RefreshValues,
}

pub struct UseItemInput {
    pub process_present: bool,
    pub context: u32,
    pub record_type: i32,
    pub mode: i32,
    pub procedure_type: Option<i32>,
    pub scalar: f32,
    pub scalar_const: f32,
    pub flag_f8: bool,
    pub check35c: bool,
    pub check21c: bool,
    pub gate_a: bool,
    pub anim_present: bool,
    pub base_flag_a910: bool,
    pub special: bool,
}

/// 0070cc70: use an item record through the process.
pub fn use_item_record(alternate: bool, mark: bool, inp: &UseItemInput) -> Vec<UseItemEv> {
    let mut ev = Vec::new();
    if !inp.process_present {
        return ev;
    }
    if inp.context == 0xffffffff {
        ev.push(UseItemEv::SetContext);
    }
    if !matches!(inp.record_type, 0x1c | 0x1b | 0x1a) && inp.mode != 0 {
        if !((inp.record_type == 0x15 || inp.record_type == 0x1c) && inp.mode == 4) {
            if inp.mode != 4
                && inp.mode != 9
                && (inp.procedure_type.is_none() || inp.procedure_type.unwrap() <= 0x14)
            {
                ev.push(UseItemEv::ActivateAction);
            } else {
                ev.push(UseItemEv::Reset40c);
                if alternate {
                    return ev;
                }
            }
        }
    }
    if mark {
        ev.push(UseItemEv::MarkRecord);
    }
    if !alternate {
        if inp.scalar > 0.0 {
            ev.push(UseItemEv::ScaleScalar(inp.scalar * inp.scalar_const));
            ev.push(UseItemEv::Notify290);
        }
        if inp.record_type != 0x12 {
            if inp.flag_f8 {
                ev.push(UseItemEv::ClearFlagF8);
            }
            if !inp.check35c && !inp.check21c && inp.flag_f8 && inp.gate_a {
                ev.push(UseItemEv::ActivateAction);
            }
        }
        ev.push(UseItemEv::Set22c);
        ev.push(UseItemEv::RegisterRecord);
        if !inp.flag_f8
            && inp.anim_present
            && matches!(inp.mode, 0 | 9 | 4)
            && inp.record_type != 0x1c
        {
            ev.push(UseItemEv::Set60c);
        }
    } else {
        ev.push(UseItemEv::Set20c);
        if inp.record_type != 0x1c || !inp.special {
            ev.push(UseItemEv::Notify290);
        }
        ev.push(UseItemEv::Set48);
    }
    ev.push(UseItemEv::Set12c);
    ev.push(UseItemEv::Reset240);
    if !inp.flag_f8 && !inp.base_flag_a910 {
        ev.push(UseItemEv::RelatedRefresh);
    }
    ev.push(UseItemEv::RefreshValues);
    ev
}

/// Events of 0070da60.
#[derive(Clone, Debug, PartialEq)]
pub enum AddItemEv {
    ClearFlags,
    BlockedMessage,
    AddCore,
    SoundFadeA,
    SoundDropA,
    SoundFadeB,
    SoundDropB,
    Process454,
    Process168Clear,
    ClearTargetFalse,
    SetField17c,
    NotifyItem,
    Call3c0,
    RegisterItem,
    PlayerRegister,
}

/// 0070da60: add an item to the actor. Returns (events, result).
pub fn add_item(
    item_type: Option<i32>,
    extra_present: bool,
    extra_blocked: bool,
    extra_flag1: bool,
    query22c0: bool,
    is_player: bool,
    sound_a_playing: bool,
    sound_b_playing: bool,
    process_present: bool,
    process_has_weapon: bool,
    process_action: i32,
    core_result: bool,
    menu_check: bool,
    player_loading: bool,
) -> (Vec<AddItemEv>, bool) {
    let mut ev = Vec::new();
    ev.push(AddItemEv::ClearFlags);
    if extra_present && extra_blocked && !query22c0 {
        if is_player {
            ev.push(AddItemEv::BlockedMessage);
        }
        return (ev, false);
    }
    let _flag = extra_present && extra_flag1;
    let item_type = match item_type {
        Some(t) => t,
        None => return (ev, false),
    };
    let mut result = false;
    match item_type {
        0x28 => {
            result = core_result;
            ev.push(AddItemEv::AddCore);
            if sound_a_playing {
                ev.push(AddItemEv::SoundFadeA);
            } else {
                ev.push(AddItemEv::SoundDropA);
            }
            if sound_b_playing {
                ev.push(AddItemEv::SoundFadeB);
            } else {
                ev.push(AddItemEv::SoundDropB);
            }
            if process_present {
                ev.push(AddItemEv::Process454);
                if process_has_weapon {
                    ev.push(AddItemEv::Process168Clear);
                }
                if process_action == 7 {
                    ev.push(AddItemEv::ClearTargetFalse);
                }
            }
            ev.push(AddItemEv::SetField17c);
        }
        0x18 | 0x1a => {
            if item_type == 0x18 {
                ev.push(AddItemEv::Call3c0);
            }
            ev.push(AddItemEv::RegisterItem);
            if is_player {
                if menu_check && !player_loading {
                    ev.push(AddItemEv::PlayerRegister);
                }
            }
            result = core_result;
            ev.push(AddItemEv::AddCore);
        }
        _ => {}
    }
    (ev, result)
}

/// Events of 0070dd00.
#[derive(Clone, Debug, PartialEq)]
pub enum EquipEv {
    UnequipOther(i32, i32),
    ClearSlot(i32, i32),
    UnequipWeapon,
    ClearWeapon,
    EquipForm,
    UnequipAmmo,
    ManagerEquip,
    ContextUpdate,
    EnchantTouch,
    ExtraUpdate,
}

/// 0070dd00: equip a form, unequipping conflicting slots first.
/// `slot_conflicts[slot][j]` = Some(blocked) when slot j holds a biped form
/// using `slot`; blocked marks the cannot-unequip extra flag.
pub fn equip_item(
    form_type: i32,
    biped_present: bool,
    data_present: bool,
    slot_conflicts: &[[Option<bool>; 20]; 20],
    menu_active: bool,
    proc_present: bool,
    weapon_entry: Option<(bool, bool)>,
    ready: bool,
    is_player: bool,
    ammo_entry: Option<bool>,
    active: bool,
    data2_present: bool,
    enchant_present: bool,
    global_update: bool,
) -> (Vec<EquipEv>, bool) {
    let mut ev = Vec::new();
    let mut blocked = false;
    if biped_present && data_present {
        for slot in 0..20 {
            for j in 0..20 {
                if let Some(b) = slot_conflicts[slot][j] {
                    if b {
                        blocked = true;
                    }
                    if !blocked {
                        ev.push(EquipEv::UnequipOther(slot as i32, j as i32));
                        for k in 0..20 {
                            ev.push(EquipEv::ClearSlot(j as i32, k));
                        }
                    }
                }
            }
        }
        if blocked && !menu_active {
            return (ev, false);
        }
    }
    if proc_present {
        match form_type {
            40 | 51 => {
                if let Some((differs, entry_blocked)) = weapon_entry {
                    ev.push(EquipEv::UnequipWeapon);
                    if entry_blocked && differs && !menu_active {
                        return (ev, false);
                    }
                    if !ready {
                        ev.push(EquipEv::ClearWeapon);
                    }
                } else if is_player {
                    ev.push(EquipEv::ClearWeapon);
                }
                ev.push(EquipEv::EquipForm);
            }
            41 => {
                if let Some(differs) = ammo_entry {
                    if differs {
                        ev.push(EquipEv::UnequipAmmo);
                    }
                }
            }
            _ => {}
        }
    }
    ev.push(EquipEv::ManagerEquip);
    if active && !is_player && form_type != 40 && data2_present {
        ev.push(EquipEv::ContextUpdate);
    }
    if enchant_present {
        ev.push(EquipEv::EnchantTouch);
    }
    if global_update {
        ev.push(EquipEv::ExtraUpdate);
    }
    (ev, true)
}

/// Events of 0070e0a0.
#[derive(Clone, Debug, PartialEq)]
pub enum DamageItemEv {
    DebugLog,
    ApplyCondition(f32),
    Call3c0,
    WeaponBreakFx,
    RefreshGroups,
    DropBolt,
    DropWeapon,
    BreakSound,
    UnequipBroken,
}

/// 0070e0a0: apply condition damage to an inventory item.
/// Returns (events, destroyed).
pub fn damage_item(
    item_present: bool,
    amount: f32,
    package_type: Option<i32>,
    form_type: i32,
    is_player: bool,
    weapon_explosive: bool,
    projectile_flag2: bool,
    flag80_clear: bool,
    condition: f32,
    debug_on: bool,
    weapon_drawn: bool,
) -> (Vec<DamageItemEv>, bool) {
    let mut ev = Vec::new();
    if !item_present || amount <= 0.0 {
        return (ev, false);
    }
    if let Some(t) = package_type {
        if t == 8 || t == 16 {
            return (ev, false);
        }
    }
    let is_weapon = form_type == 40;
    let is_armor = form_type == 24;
    if is_weapon && is_player && weapon_explosive && projectile_flag2 {
        return (ev, false);
    }
    if is_weapon && !flag80_clear {
        return (ev, false);
    }
    let mut loss = amount;
    if is_weapon && !is_player && weapon_explosive && projectile_flag2 {
        loss = condition;
    }
    let mut remaining = condition - loss;
    if remaining < 1.0 {
        remaining = 0.0;
    }
    if debug_on && is_armor {
        ev.push(DamageItemEv::DebugLog);
    }
    ev.push(DamageItemEv::ApplyCondition(remaining));
    if is_armor {
        ev.push(DamageItemEv::Call3c0);
    }
    if is_weapon {
        ev.push(DamageItemEv::WeaponBreakFx);
    }
    ev.push(DamageItemEv::RefreshGroups);
    if remaining > 0.0 {
        return (ev, false);
    }
    if is_weapon {
        if !is_player {
            if projectile_flag2 && weapon_explosive {
                ev.push(DamageItemEv::DropBolt);
            } else if weapon_drawn {
                ev.push(DamageItemEv::DropWeapon);
            }
        } else {
            ev.push(DamageItemEv::BreakSound);
            ev.push(DamageItemEv::UnequipBroken);
        }
    }
    (ev, true)
}

/// Events of 00713470.
#[derive(Clone, Debug, PartialEq)]
pub enum UseInvEv {
    ClearFlags,
    CopyExtra,
    Message(i32),
    EquipItem,
    RefreshPlayer,
    Call3c0,
    TorchSound(i32),
    AddAmmoQueue,
    PlaySoundItem,
    BookTopic(i32),
    BookRead,
    NoteShow,
    UnknownMessage,
    SoundIfPlayer(bool),
    FinalCopy,
}

pub struct UseInvInput {
    pub item_type: i32,
    pub item_flag94: bool,
    pub is_player: bool,
    pub player_byte70b: bool,
    pub armor_wearable: bool,
    pub extra_present: bool,
    pub extra_blocked: bool,
    pub p4: bool,
    pub extra_quest: bool,
    pub item_count: i32,
    pub extra_value: Option<f32>,
    pub item_value: f32,
    pub equip_ok: bool,
    pub weapon_type: i32,
    pub clip_rounds: i32,
    pub global_ammo_flag: bool,
    pub book_skill: i32,
    pub book_is_special: i32,
    pub note_index: i32,
    pub note_usable: bool,
    pub p3: bool,
    pub p5: bool,
    pub menu_active: bool,
    pub query35c: bool,
}

/// 00713470: use an item from inventory (type dispatch).
pub fn use_inventory_item(count_in: i32, inp: &UseInvInput) -> Vec<UseInvEv> {
    let mut ev = Vec::new();
    let mut count = count_in;
    ev.push(UseInvEv::ClearFlags);
    if inp.item_type == 0x29 && inp.item_flag94 {
        ev.push(UseInvEv::CopyExtra);
        return ev;
    }
    if inp.is_player && !inp.player_byte70b && inp.item_type == 0x18 && inp.armor_wearable {
        ev.push(UseInvEv::Message(1));
        return ev;
    }
    if inp.extra_present && inp.extra_blocked && !inp.p4 {
        if inp.is_player {
            ev.push(UseInvEv::Message(2));
        }
        return ev;
    }
    if inp.item_type != 0x29 && inp.item_type != 0x28 && inp.extra_present && inp.extra_quest {
        return ev;
    }
    if inp.item_count > 0 {
        if count <= 0 && inp.item_type == 0x29 {
            count = inp.item_count;
        }
    } else {
        return ev;
    }
    let value = inp.extra_value.unwrap_or(inp.item_value);
    let mut play_sound = false;
    let mut unknown = false;
    match inp.item_type {
        0x28 => {
            if count > 1 {
                count = 1;
            }
            if value > 0.0 {
                ev.push(UseInvEv::EquipItem);
            } else if inp.is_player {
                ev.push(UseInvEv::Message(3));
            }
            ev.push(UseInvEv::RefreshPlayer);
            ev.push(UseInvEv::Call3c0);
        }
        0x33 => {
            ev.push(UseInvEv::EquipItem);
            ev.push(UseInvEv::RefreshPlayer);
            ev.push(UseInvEv::Call3c0);
        }
        0x18 | 0x1e | 0x1a => {
            if inp.item_type == 0x18 {
                if value <= 0.0 {
                    if inp.query35c {
                        ev.push(UseInvEv::Message(3));
                    }
                    // break out of the switch
                    return finish_use(ev, unknown, inp, play_sound);
                }
                ev.push(UseInvEv::Call3c0);
            }
            if inp.item_type == 0x1e {
                ev.push(UseInvEv::TorchSound(if inp.is_player { 0x120 } else { 0x102 }));
            }
            // 0x1a arm
            if inp.equip_ok {
                if count > 1 {
                    count = 1;
                }
                ev.push(UseInvEv::EquipItem);
                if !inp.is_player || inp.p3 {
                    ev.push(UseInvEv::PlaySoundItem);
                }
            } else if inp.is_player {
                ev.push(UseInvEv::Message(4));
                return ev;
            }
        }
        0x29 => {
            let mut c = count;
            if inp.weapon_type != 10 && inp.weapon_type != 11 && inp.weapon_type != 12 {
                c = inp.clip_rounds.min(c);
            }
            let _ = c;
            if inp.global_ammo_flag {
                ev.push(UseInvEv::AddAmmoQueue);
            }
            ev.push(UseInvEv::AddAmmoQueue);
        }
        0x1d => {
            ev.push(UseInvEv::CopyExtra);
            if !inp.item_flag94 {
                play_sound = true;
                ev.push(UseInvEv::PlaySoundItem);
            } else if inp.is_player {
                ev.push(UseInvEv::Message(5));
            }
            return ev;
        }
        0x2f => {
            play_sound = true;
            if inp.query35c {
                match inp.book_is_special {
                    0 => ev.push(UseInvEv::BookTopic(9)),
                    1 => ev.push(UseInvEv::BookTopic(6)),
                    3 => ev.push(UseInvEv::BookTopic(8)),
                    2 => ev.push(UseInvEv::BookTopic(7)),
                    _ => {}
                }
                let _ = inp.book_skill;
            }
            if inp.item_flag94 {
                if inp.is_player {
                    ev.push(UseInvEv::BookRead);
                    return ev;
                }
            } else {
                ev.push(UseInvEv::CopyExtra);
                ev.push(UseInvEv::PlaySoundItem);
                return ev;
            }
        }
        0x19 => {
            if inp.query35c && inp.note_index != -1 && inp.note_usable {
                ev.push(UseInvEv::NoteShow);
                return ev;
            }
        }
        _ => {
            unknown = true;
        }
    }
    finish_use(ev, unknown, inp, play_sound)
}

fn finish_use(mut ev: Vec<UseInvEv>, unknown: bool, inp: &UseInvInput, play_sound: bool) -> Vec<UseInvEv> {
    if unknown && inp.is_player {
        ev.push(UseInvEv::UnknownMessage);
    }
    if inp.is_player && inp.p5 {
        ev.push(UseInvEv::SoundIfPlayer(play_sound));
    }
    if !inp.menu_active {
        ev.push(UseInvEv::FinalCopy);
    }
    ev
}

/// 00715950: consume ammunition. Returns the remaining count.
pub fn consume_ammo(
    requested_in: u32,
    process_present: bool,
    weapon_data_present: bool,
    ammo_data_present: bool,
    ammo_count: u32,
    capacity: u32,
    weapon_multiplier: u32,
    remove_from_inventory: bool,
    runtime_present: bool,
    switch_result: Option<u32>,
    same_form: bool,
    is_player: bool,
    state_present: bool,
    controller_present: bool,
) -> (Vec<&'static str>, u32) {
    let mut ev = Vec::new();
    if !(process_present && weapon_data_present && ammo_data_present) {
        return (ev, 0);
    }
    let mut remaining = ammo_count;
    let mut requested = requested_in;
    if requested == 0xffffffff {
        requested = capacity;
    }
    if weapon_data_present {
        requested = requested.wrapping_mul(weapon_multiplier);
    }
    if requested > remaining {
        requested = remaining;
    }
    remaining -= requested;
    ev.push("set_ammo_count");
    if remove_from_inventory {
        ev.push("remove_item");
    }
    if remaining == 0 {
        if runtime_present {
            ev.push("runtime_timer_zero");
        }
        match switch_result {
            Some(new_count) => {
                remaining = new_count;
            }
            None => {
                if weapon_data_present && ammo_data_present && same_form {
                    if is_player {
                        ev.push("clear_biped_both");
                    } else if state_present {
                        ev.push("clear_state");
                    }
                    ev.push("clear_inventory");
                    ev.push("weapon_out_false");
                }
                ev.push("clear_ammo");
            }
        }
        if remaining == 0 {
            ev.push("add_ammo_back");
            if controller_present {
                ev.push("controller_notify");
            }
        }
    }
    (ev, remaining)
}

/// Events of 007199e0.
#[derive(Clone, Debug, PartialEq)]
pub enum DropEv {
    ClearRefFlag,
    RetargetWitness(usize, bool),
    FreeList,
    ReportCrime,
    ClearOwnerList,
    SetOwner,
    AmmoCountDefault(i32),
    UnequipForDrop,
    DropDispatch(i32),
    EquipWeaponBack,
    EquipAmmoBack,
    QueryEquipment,
    SetRefFlag,
    QueueDrop(bool),
}

/// 007199e0: drop an item from the actor into the world.
/// Returns (events, final count, final arg flag).
pub fn drop_item(
    count_in: i32,
    base_type: i32,
    ammo_count_default: i32,
    extra_count: i32,
    weapon_type: i32,
    process_weapon_matches: bool,
    is_weapon_out: bool,
    ref_flag1: bool,
    ref_flag_face0_a: bool,
    ref_flag_e8040: bool,
    ref_v224: bool,
    witnesses: &[bool],
    is_actor: bool,
    owner_present: bool,
    claim_ok: bool,
    process_flag28: bool,
    flag_f8: bool,
    has_ammo_entry: bool,
    ammo_matches: bool,
    equipment_present: bool,
    equipment_flag_ok: bool,
    in_package_list: bool,
    queued_mode: bool,
) -> (Vec<DropEv>, i32, bool) {
    let mut ev = Vec::new();
    let mut count = count_in;
    let mut arg = true;
    ev.push(DropEv::ClearRefFlag);
    for (i, matches) in witnesses.iter().enumerate() {
        ev.push(DropEv::RetargetWitness(i, *matches));
    }
    if !witnesses.is_empty() {
        ev.push(DropEv::FreeList);
    }
    if is_actor {
        if owner_present && !claim_ok && !process_flag28 {
            ev.push(DropEv::ReportCrime);
            if flag_f8 {
                ev.push(DropEv::ClearOwnerList);
            } else {
                ev.push(DropEv::SetOwner);
            }
        } else {
            ev.push(DropEv::ClearOwnerList);
        }
    }
    let mut equipped = false;
    match base_type {
        0x29 => {
            arg = false;
            if extra_count < 1 {
                count = ammo_count_default;
                ev.push(DropEv::AmmoCountDefault(count));
            }
        }
        0x28 => {
            if weapon_type == 10 || weapon_type == 11 {
                if process_weapon_matches && is_weapon_out {
                    ev.push(DropEv::UnequipForDrop);
                    equipped = true;
                }
            }
        }
        _ => {}
    }
    let mut dropped = false;
    let variant = if ref_flag1 || ref_flag_face0_a {
        0
    } else if ref_flag_e8040 || ref_v224 {
        1
    } else {
        dropped = true;
        2
    };
    ev.push(DropEv::DropDispatch(variant));
    if equipped {
        ev.push(DropEv::EquipWeaponBack);
    }
    if !has_ammo_entry || !ammo_matches {
        if has_ammo_entry {
            ev.push(DropEv::EquipAmmoBack);
        }
    }
    if !flag_f8 && base_type == 0x28 && equipment_present {
        if equipment_flag_ok && (is_actor || in_package_list) {
            ev.push(DropEv::QueryEquipment);
        }
    }
    ev.push(DropEv::SetRefFlag);
    ev.push(DropEv::QueueDrop(dropped));
    let _ = queued_mode;
    (ev, count, arg)
}

/// Events of 00719e10.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdateItemEv {
    PlayerSkillBook,
    DeleteExtra,
    SourceRetarget,
    BaseUpdate,
    ActionUse(bool),
    RefreshAction,
    Notify,
}

/// 00719e10: update an item on the actor (equip refresh path).
pub fn update_item(
    form_type: i32,
    is_player: bool,
    extra_present: bool,
    extra_owner_is_player_base: bool,
    source_present: bool,
    related: &[bool],
    can_update_action: bool,
    menu_mode: bool,
    special_action_present: bool,
    busy: bool,
    menu_check: bool,
    mode: bool,
    process_present: bool,
    action_data_present: bool,
    form_is_active: bool,
    is_dead_check: bool,
    notification_present: bool,
) -> Vec<UpdateItemEv> {
    let mut ev = Vec::new();
    if form_type == 0x31 && is_player {
        ev.push(UpdateItemEv::PlayerSkillBook);
        if extra_present {
            ev.push(UpdateItemEv::DeleteExtra);
        }
        return ev;
    }
    if extra_present {
        if is_player && extra_owner_is_player_base {
            // owner extra cleared
        }
        if source_present {
            ev.push(UpdateItemEv::SourceRetarget);
            for _ in related {
                // per-actor process retarget
            }
        }
    }
    ev.push(UpdateItemEv::BaseUpdate);
    if can_update_action && !is_player && (!menu_mode) && form_type == 0x28 {
        if special_action_present {
            if !busy {
                ev.push(UpdateItemEv::ActionUse(menu_check && mode));
            }
        }
    }
    if process_present && action_data_present && form_is_active && (is_player || !is_dead_check) {
        ev.push(UpdateItemEv::RefreshAction);
    }
    if notification_present {
        ev.push(UpdateItemEv::Notify);
    }
    ev
}

/// Events of 0071a090.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoveEv {
    QuestMessage,
    ProcessRegister,
    AnimTextKeys,
    CellRemoveFast,
    OwnerClearDead,
    OwnerSetPlayer,
    RemoveCore,
    WeaponDropFx,
    EquipRefresh,
    Sound3D,
    NotifyItem,
    Call3c0,
}

/// 0071a090: remove an item, possibly dropping it into the world.
/// Returns (events, produced a world reference).
pub fn remove_item_to_world(
    quest_item: bool,
    is_player: bool,
    sit_sleep_state: i32,
    process_present: bool,
    item_type: i32,
    anim_seq_present: bool,
    seq_time_valid: bool,
    cell_flag: bool,
    cell_present: bool,
    cell_entry_present: bool,
    extra_owner_present: bool,
    is_dead: bool,
    cell_is_container: bool,
    weight_ok: bool,
    produced: bool,
    owner_check: bool,
    ammo_present: bool,
    ammo_type_ok: bool,
    clip: i32,
    random_rounds: i32,
    equipment_present: bool,
) -> (Vec<RemoveEv>, bool) {
    let mut ev = Vec::new();
    if is_player && sit_sleep_state != -1 && quest_item {
        ev.push(RemoveEv::QuestMessage);
        return (ev, false);
    }
    if process_present {
        ev.push(RemoveEv::ProcessRegister);
    }
    if quest_item && item_type == 0x28 && anim_seq_present && seq_time_valid {
        ev.push(RemoveEv::AnimTextKeys);
    }
    if cell_flag && cell_present {
        if cell_entry_present {
            ev.push(RemoveEv::CellRemoveFast);
            return (ev, false);
        }
    }
    if !extra_owner_present || is_dead {
        if is_dead {
            ev.push(RemoveEv::OwnerClearDead);
        }
        if cell_is_container && (weight_ok || is_dead) {
            ev.push(RemoveEv::OwnerSetPlayer);
        }
    }
    ev.push(RemoveEv::RemoveCore);
    let mut out = produced;
    if out && item_type == 0x28 && !is_player {
        if process_present && owner_check {
            ev.push(RemoveEv::WeaponDropFx);
        }
        if ammo_present && ammo_type_ok && random_rounds > 0 {
            let _ = clip;
            ev.push(RemoveEv::WeaponDropFx);
        }
    }
    if !is_player && item_type == 0x28 {
        // is-actor gate is folded into the equipment query input
    }
    let mut equip = false;
    if !is_player && !is_dead {
        match item_type {
            0x18 => {
                ev.push(RemoveEv::Call3c0);
            }
            0x28 => {
                equip = equipment_present;
            }
            _ => {}
        }
    }
    if equip {
        ev.push(RemoveEv::EquipRefresh);
    }
    if out {
        ev.push(RemoveEv::Sound3D);
        if !is_dead {
            ev.push(RemoveEv::NotifyItem);
        }
    }
    out = out && true;
    (ev, out)
}
