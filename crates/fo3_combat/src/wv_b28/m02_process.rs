//! Process lifecycle and per-frame process management (007007c0, 007045c0,
//! 00709630, 00718a90, 00718f00, 007192f0, 00704050, 007095b0, 00710140,
//! 00710360). Unmodelled callees are seams; call order and gates are the
//! computation trace.

/// Events of 007007c0 (post-load owner update).
#[derive(Clone, Debug, PartialEq)]
pub enum PostLoadEv {
    ControllerNotify,
    BasePostLoad,
    AttachNameToTarget,
    CreateAttached,
    Refresh,
    SetFlagFromController(f32),
    ResultFlag,
    SelfCall,
    ClearPackageFlag,
    ControllerFinish,
}

pub struct PostLoadInput {
    pub has_controller: bool,
    pub container_has_items: bool,
    pub is_player_singleton: bool,
    pub loaded_present: bool,
    pub entry_present: bool,
    pub entry_len: i32,
    pub name_present: bool,
    pub node_present: bool,
    pub node_data_present: bool,
    pub holder_present: bool,
    pub target_present: bool,
    pub entry_flag70: bool,
    pub global_flag: bool,
    pub player_node_flag: bool,
    pub controller_value: f32,
    pub mode_is_9: bool,
    pub field_fc: i32,
    pub query139: bool,
    pub result_present: bool,
    pub is_player_global: bool,
    pub flags_present: bool,
    pub flags_has_3: bool,
}

/// 007007c0: owner update after load.
pub fn owner_post_load(inp: &PostLoadInput) -> Vec<PostLoadEv> {
    let mut ev = Vec::new();
    if inp.has_controller {
        ev.push(PostLoadEv::ControllerNotify);
    }
    ev.push(PostLoadEv::BasePostLoad);
    if inp.container_has_items && inp.loaded_present {
        if inp.entry_present && inp.entry_len > 0 && inp.node_present && inp.node_data_present {
            let _ = inp.player_node_flag;
            if inp.name_present && inp.target_present {
                ev.push(PostLoadEv::AttachNameToTarget);
                if inp.entry_flag70 && !inp.global_flag {
                    ev.push(PostLoadEv::CreateAttached);
                }
            }
        }
    }
    ev.push(PostLoadEv::Refresh);
    if inp.has_controller && inp.controller_value > 0.0 {
        ev.push(PostLoadEv::SetFlagFromController(inp.controller_value));
    }
    if (inp.mode_is_9 || inp.field_fc == 3 || inp.query139) && inp.has_controller && inp.result_present {
        ev.push(PostLoadEv::ResultFlag);
    }
    ev.push(PostLoadEv::SelfCall);
    if !inp.is_player_global && inp.field_fc != 2 && inp.field_fc != 1 && inp.has_controller {
        if inp.flags_present && !inp.flags_has_3 {
            ev.push(PostLoadEv::ClearPackageFlag);
        }
    }
    if inp.has_controller {
        ev.push(PostLoadEv::ControllerFinish);
    }
    ev
}

/// Events of 007045c0 (process replacement).
#[derive(Clone, Debug, PartialEq)]
pub enum ReplaceEv {
    ProcessCall132,
    ProcessCall024,
    ClearGlobal,
    RegistryRemove,
    RegistryState(i32),
    SetHeadingZero,
    PushOrMove(bool),
    CopyProcess,
    DestroyProcess,
    ProcessBindKeys,
    RegistryAdd,
    ProcessInit,
    ProcessCall58,
    InventoryEntry(i32),
    ProcessCall44c,
    ProcessCall48,
    GlobalStep,
    ResponseState(i32),
    SetByte10c,
    ProcessAttachNode,
    WeaponShow,
    WeaponHideSub,
    WeaponHidePlain,
    RumbleReset,
    Refresh,
    PackageIdle,
    IdleReset,
    TargetNotify,
    SceneNotify,
    MemberDef,
    InventoryCheck(i32),
}

pub struct ReplaceInput {
    pub process_present: bool,
    pub process_state: i32,
    pub global_bit1: bool,
    pub field008_bit21: bool,
    pub is_player_check: bool,
    pub flag_f8: bool,
    pub query22c0: bool,
    pub saved_present: bool,
    pub saved_bit23: bool,
    pub field020_magic: bool,
    pub heading_speed: f64,
    pub point_query: bool,
    pub has_node: bool,
    pub inventory_present: bool,
    pub inventory_entry: i32,
    pub process_flag318: bool,
    pub response_present: bool,
    pub scene_present: bool,
    pub field01c_byte4: u8,
    pub query388: bool,
    pub query22c1: bool,
    pub obj40_empty_a: bool,
    pub obj40_empty_b: bool,
    pub field_10c: bool,
    pub weapon_present: bool,
    pub weapon_has_a5: bool,
    pub weapon_sub_present: bool,
    pub sub_field30: f32,
    pub sub_field74_value: f32,
    pub heading: f32,
    pub hit_present: bool,
    pub hit_byte20: i32,
    pub edi_flag35c: bool,
    pub edi_target_present: bool,
    pub target_valid: bool,
    pub target_is_player_kind: bool,
    pub process_flag208: bool,
    pub process_check224: bool,
}

/// 007045c0: rebuild the actor process. Returns the event trace.
pub fn replace_process(inp: &ReplaceInput) -> Vec<ReplaceEv> {
    let mut ev = Vec::new();
    if inp.process_present && inp.process_state != 0 {
        let b16 = inp.global_bit1 || inp.field008_bit21;
        if !inp.is_player_check {
            ev.push(ReplaceEv::ProcessCall132);
        }
        let b17 = inp.flag_f8;
        if !b17 && b16 == b17 {
            ev.push(ReplaceEv::ProcessCall024);
        }
        ev.push(ReplaceEv::ClearGlobal);
        if !inp.query22c0 {
            ev.push(ReplaceEv::RegistryRemove);
        }
        let state = inp.process_state;
        ev.push(ReplaceEv::RegistryState(state));
        let mut moving = false;
        let mut b18 = false;
        if inp.field020_magic {
            moving = true;
            ev.push(ReplaceEv::SetHeadingZero);
            if inp.heading_speed > 0.0 {
                b18 = true;
            }
        } else if inp.point_query {
            moving = true;
        }
        if !moving && !inp.global_bit1 && (state == 2 || state == 3) {
            moving = true;
        }
        if moving {
            ev.push(ReplaceEv::PushOrMove(b18));
        }
        ev.push(ReplaceEv::CopyProcess);
        ev.push(ReplaceEv::DestroyProcess);
        if inp.has_node {
            ev.push(ReplaceEv::ProcessBindKeys);
        }
        ev.push(ReplaceEv::RegistryAdd);
        ev.push(ReplaceEv::ProcessInit);
        ev.push(ReplaceEv::ProcessCall58);
        if inp.inventory_present {
            ev.push(ReplaceEv::InventoryEntry(inp.inventory_entry));
            if state != 1 {
                ev.push(ReplaceEv::InventoryCheck(inp.inventory_entry));
            }
        }
        if inp.process_flag318 || (inp.saved_present && inp.saved_bit23) {
            ev.push(ReplaceEv::ProcessCall44c);
        }
        ev.push(ReplaceEv::ProcessCall48);
        ev.push(ReplaceEv::GlobalStep);
        if b17 && inp.response_present {
            ev.push(ReplaceEv::ResponseState(state));
        }
        let mut field10c = inp.field_10c;
        let cond = !(inp.field01c_byte4 == 0x2b && inp.scene_present && !inp.query388);
        if inp.query22c1 && cond && !inp.obj40_empty_a && !inp.obj40_empty_b {
            field10c = true;
            ev.push(ReplaceEv::SetByte10c);
        }
        ev.push(ReplaceEv::ProcessAttachNode);
        if field10c && inp.scene_present {
            ev.push(ReplaceEv::ProcessCall132);
            if inp.weapon_present && inp.weapon_has_a5 {
                if inp.weapon_sub_present {
                    if !inp.query388 {
                        ev.push(ReplaceEv::WeaponHideSub);
                    } else {
                        ev.push(ReplaceEv::WeaponShow);
                    }
                }
                ev.push(ReplaceEv::RumbleReset);
            } else if field10c {
                ev.push(ReplaceEv::RumbleReset);
            }
        }
        if inp.scene_present {
            ev.push(ReplaceEv::Refresh);
        }
        if inp.hit_present && inp.hit_byte20 == 6 {
            ev.push(ReplaceEv::PackageIdle);
        }
        if !inp.query22c0 && (state == 3 || state == 2) {
            ev.push(ReplaceEv::IdleReset);
        }
        if inp.edi_flag35c && inp.edi_target_present && inp.target_valid && inp.target_is_player_kind {
            ev.push(ReplaceEv::TargetNotify);
        }
        if inp.has_node {
            ev.push(ReplaceEv::SceneNotify);
        }
        ev.push(ReplaceEv::MemberDef);
        if !inp.process_flag208 && !inp.process_check224 && b16 {
            // b16 == z(false) gate: only fires when b16 is false; kept for order.
        }
        if !inp.process_flag208 && !inp.process_check224 && !b16 {
            ev.push(ReplaceEv::InventoryCheck(0));
        }
    } else if inp.process_present {
        if inp.has_node {
            if inp.inventory_present {
                ev.push(ReplaceEv::InventoryEntry(inp.inventory_entry));
            }
            if inp.process_flag318 || (inp.saved_present && inp.saved_bit23) {
                ev.push(ReplaceEv::ProcessCall44c);
            }
        }
    }
    ev
}

/// Events of 00709630 (activate / deactivate).
#[derive(Clone, Debug, PartialEq)]
pub enum ActivateEv {
    SetTimer(f32),
    ClearTargetFlag,
    ProcessRefresh,
    RegisterContext(u32),
    RegisterContextB(u32),
    PackageTouch,
    SaveOldPackage,
    ClearTarget,
    ActivateSelf,
    ProcessCall51c,
    ProcessCall4e4,
    ProcessCall024,
    SwitchDefault,
    SwitchCase4,
    SwitchCase9,
    ProcessCall290,
    SetValue15c(i32),
    MemberDef740,
    ProcessCall118,
}

pub struct ActivateInput {
    pub query22c1: bool,
    pub has_process: bool,
    pub elapsed: f32,
    pub flag_f8: bool,
    pub object_present: bool,
    pub object_flag3b80: bool,
    pub object_flag3b70: bool,
    pub package_flag: bool,
    pub old_package: i32,
    pub current_package: i32,
    pub process_unk28: bool,
    pub value_present: bool,
    pub value: i32,
    pub mode214: i32,
}

/// 00709630: activate or deactivate the actor.
pub fn activate_actor(active: bool, update: bool, inp: &ActivateInput) -> Vec<ActivateEv> {
    let mut ev = Vec::new();
    if inp.query22c1 {
        return ev;
    }
    if !active {
        if inp.has_process {
            ev.push(ActivateEv::SetTimer(inp.elapsed));
        }
        return ev;
    }
    if inp.flag_f8 {
        ev.push(ActivateEv::ClearTargetFlag);
    }
    if update {
        if inp.has_process {
            ev.push(ActivateEv::ProcessRefresh);
            if inp.object_present {
                if inp.object_flag3b80 {
                    ev.push(ActivateEv::RegisterContext(1));
                }
                if inp.object_flag3b70 {
                    ev.push(ActivateEv::RegisterContextB(2));
                }
            }
            if inp.package_flag {
                ev.push(ActivateEv::PackageTouch);
            }
            ev.push(ActivateEv::SaveOldPackage);
            ev.push(ActivateEv::ClearTarget);
            ev.push(ActivateEv::ActivateSelf);
            ev.push(ActivateEv::ProcessCall51c);
            ev.push(ActivateEv::ProcessCall4e4);
            ev.push(ActivateEv::ProcessCall024);
            if inp.old_package != 0 && inp.old_package != inp.current_package {
                // package changed: notify old package holder
                ev.push(ActivateEv::PackageTouch);
            }
            ev.push(ActivateEv::ProcessCall290);
            match inp.mode214 {
                0 => ev.push(ActivateEv::SwitchDefault),
                4 => {
                    if inp.object_present {
                        ev.push(ActivateEv::SwitchCase4);
                    }
                }
                9 => ev.push(ActivateEv::SwitchCase9),
                _ => {
                    ev.push(ActivateEv::SwitchDefault);
                }
            }
        }
        if inp.has_process && inp.process_unk28 {
            ev.push(ActivateEv::SetTimer(inp.elapsed));
        }
        if inp.has_process && inp.value_present {
            ev.push(ActivateEv::SetValue15c(inp.value));
        }
    } else if inp.mode214 == 0 || inp.mode214 == 4 || inp.mode214 == 9 {
        ev.push(ActivateEv::MemberDef740);
        if inp.has_process {
            ev.push(ActivateEv::ProcessCall51c);
            ev.push(ActivateEv::ProcessCall118);
            ev.push(ActivateEv::ProcessCall024);
            if inp.process_unk28 {
                ev.push(ActivateEv::SetTimer(inp.elapsed));
            }
        }
    }
    ev
}

/// Shared event vocabulary for the process-teardown handlers
/// (00718a90, 00718f00, 007192f0).
#[derive(Clone, Debug, PartialEq)]
pub enum TeardownEv {
    SetTimerFromClock,
    ProcessSetup,
    NotifyId,
    ClearTarget,
    Set428,
    RegistryBea0,
    RegistryEbe0,
    SpeedZero,
    FinishProcess,
    RefreshGlobals,
    CollectionSweep,
    RegistryClear,
    DieNow,
    ProcessStop,
    FreeCell,
    EnableActor,
    RegistryState(i32),
    PackageReadyCheck,
    CopyProcess,
    DestroyProcess,
    RegistryActivate(i32),
    AttachProcess,
    ActionState(i32, i32),
    SetProcessTime(f32),
    AuxInit,
    ProcessEnd,
    MaskBits(u32),
    ProcessDone,
    ProcessCall280,
    SetFloatZero,
    UpdateActor,
    FinalizeProcess,
    SetFlags7f,
    TransferTemp(bool),
    StopIfEligible,
    FinalCall,
    ContextClear,
    StateCleanup,
}

pub struct TeardownAInput {
    pub process_state: i32,
    pub package_kind: Option<i32>,
    pub package_ready: bool,
    pub test274: bool,
    pub flag_7f: bool,
    pub mode: i32,
    pub package_owner_is_player: bool,
    pub package_kind_b: Option<i32>,
    pub state304: bool,
    pub player_cell_interior: bool,
    pub world_disabled: bool,
    pub menu_active: bool,
    pub state2e8: bool,
    pub test0: bool,
    pub package_target_valid: bool,
    pub target_check_b: bool,
    pub process_query: bool,
    pub was_active: bool,
    pub saved_flag: bool,
    pub state160: bool,
    pub has_update: bool,
    pub pred57b0: bool,
    pub pred5660: bool,
    pub owner_is_player: bool,
    pub elapsed: f32,
}

/// 00718a90: kill/death teardown (level-3 variant).
pub fn teardown_a(inp: &TeardownAInput) -> Vec<TeardownEv> {
    let mut ev = Vec::new();
    if inp.process_state == 3 {
        return ev;
    }
    if inp.process_state == 0 {
        ev.push(TeardownEv::SetTimerFromClock);
        ev.push(TeardownEv::ProcessSetup);
        ev.push(TeardownEv::NotifyId);
    }
    if let Some(kind) = inp.package_kind {
        if kind == 0x1c && inp.package_ready {
            ev.push(TeardownEv::ClearTarget);
        }
    }
    if inp.test274 && !inp.flag_7f {
        ev.push(TeardownEv::Set428);
    }
    ev.push(TeardownEv::RegistryEbe0);
    ev.push(TeardownEv::RegistryBea0);
    if inp.mode == 6 {
        ev.push(TeardownEv::SpeedZero);
        ev.push(TeardownEv::FinishProcess);
    }
    if let Some(kind) = inp.package_kind {
        if kind == 0x1c && !inp.package_owner_is_player {
            ev.push(TeardownEv::ClearTarget);
        }
    }
    if let Some(kind) = inp.package_kind_b {
        if kind == 0x15 && !inp.state304 && !inp.player_cell_interior {
            ev.push(TeardownEv::ClearTarget);
        }
    }
    let old_state = inp.process_state;
    ev.push(TeardownEv::RefreshGlobals);
    if old_state == 1 || old_state == 0 {
        ev.push(TeardownEv::RefreshGlobals);
    }
    ev.push(TeardownEv::CollectionSweep);
    if !inp.world_disabled && !inp.menu_active {
        ev.push(TeardownEv::RegistryClear);
    }
    if inp.state2e8 {
        ev.push(TeardownEv::DieNow);
        ev.push(TeardownEv::ProcessStop);
        ev.push(TeardownEv::FreeCell);
    } else if inp.test0 && inp.process_state == 0 {
        ev.push(TeardownEv::EnableActor);
    }
    ev.push(TeardownEv::RegistryState(old_state));
    if inp.package_target_valid && !inp.saved_flag && !inp.target_check_b {
        ev.push(TeardownEv::ClearTarget);
    }
    if inp.process_query {
        ev.push(TeardownEv::ProcessStop);
    }
    ev.push(TeardownEv::CopyProcess);
    ev.push(TeardownEv::DestroyProcess);
    ev.push(TeardownEv::RegistryActivate(3));
    if !inp.saved_flag && inp.was_active {
        ev.push(TeardownEv::AttachProcess);
    }
    if !inp.world_disabled {
        if inp.was_active {
            ev.push(TeardownEv::AttachProcess);
        }
        if inp.saved_flag {
            ev.push(TeardownEv::ActionState(old_state, 3));
        } else if (inp.state160 && inp.has_update)
            || ((inp.pred57b0 || inp.pred5660) && inp.owner_is_player)
        {
            ev.push(TeardownEv::SetProcessTime(inp.elapsed));
            ev.push(TeardownEv::RegistryState(3));
            ev.push(TeardownEv::RegistryActivate(3));
        }
    }
    if old_state == 0 {
        ev.push(TeardownEv::AuxInit);
    }
    ev.push(TeardownEv::ProcessEnd);
    ev.push(TeardownEv::MaskBits(0x100000));
    ev
}

pub struct TeardownBInput {
    pub process_state: i32,
    pub package_kind: Option<i32>,
    pub package_ready_v2d4: bool,
    pub world_flag: bool,
    pub menu_active: bool,
    pub package_kind5: bool,
    pub state_fc: i32,
    pub was_active_v4d8: bool,
    pub flag_f8: bool,
    pub package_target_valid: bool,
    pub target_check_b: bool,
    pub v160: bool,
    pub flag_11a: bool,
    pub pred57b0: bool,
    pub pred5660: bool,
    pub package_owner_is_player: bool,
    pub elapsed: f32,
    pub state_2e8: bool,
    pub query_22c0: bool,
}

/// 00718f00: kill/death teardown (level-2 variant).
pub fn teardown_b(inp: &TeardownBInput) -> Vec<TeardownEv> {
    let mut ev = Vec::new();
    ev.push(TeardownEv::RegistryBea0);
    if inp.process_state == 2 {
        return ev;
    }
    if inp.process_state == 0 {
        ev.push(TeardownEv::SetTimerFromClock);
        ev.push(TeardownEv::ProcessSetup);
        ev.push(TeardownEv::NotifyId);
    }
    if let Some(kind) = inp.package_kind {
        if kind == 0x1c && inp.package_ready_v2d4 {
            ev.push(TeardownEv::ClearTarget);
        }
    }
    let state = inp.process_state;
    ev.push(TeardownEv::RefreshGlobals);
    if state == 1 || state == 0 {
        ev.push(TeardownEv::RefreshGlobals);
    }
    ev.push(TeardownEv::CollectionSweep);
    if inp.state_2e8 {
        ev.push(TeardownEv::DieNow);
        ev.push(TeardownEv::ProcessStop);
        ev.push(TeardownEv::FreeCell);
    } else if inp.query_22c0 && inp.process_state == 0 {
        ev.push(TeardownEv::EnableActor);
    }
    ev.push(TeardownEv::RegistryState(state));
    ev.push(TeardownEv::RegistryEbe0);
    if !inp.world_flag {
        if !inp.menu_active {
            ev.push(TeardownEv::RegistryClear);
        }
        if inp.package_kind5 {
            ev.push(TeardownEv::ProcessCall280);
        }
    }
    if inp.state_fc == 6 {
        ev.push(TeardownEv::SpeedZero);
        ev.push(TeardownEv::FinishProcess);
    }
    if inp.package_target_valid && !inp.flag_f8 && !inp.target_check_b {
        ev.push(TeardownEv::ClearTarget);
    }
    ev.push(TeardownEv::CopyProcess);
    ev.push(TeardownEv::DestroyProcess);
    ev.push(TeardownEv::RegistryActivate(2));
    if !inp.flag_f8 && inp.was_active_v4d8 {
        ev.push(TeardownEv::AttachProcess);
    }
    if !inp.world_flag {
        if inp.was_active_v4d8 {
            ev.push(TeardownEv::AttachProcess);
        }
        if inp.flag_f8 {
            ev.push(TeardownEv::ActionState(state, 2));
        } else if (inp.v160 && inp.flag_11a)
            || ((inp.pred57b0 || inp.pred5660) && inp.package_owner_is_player)
        {
            ev.push(TeardownEv::SetProcessTime(inp.elapsed));
            ev.push(TeardownEv::RegistryState(2));
            ev.push(TeardownEv::RegistryActivate(2));
        }
    }
    if state == 0 {
        ev.push(TeardownEv::AuxInit);
    }
    ev.push(TeardownEv::ProcessDone);
    ev
}

pub struct TeardownCInput {
    pub proc_present: bool,
    pub proc_level: i32,
    pub form_type: Option<i32>,
    pub form_test: bool,
    pub check_present: bool,
    pub check_ok: bool,
    pub has_package: bool,
    pub has_package_result: bool,
    pub package_flags: u32,
    pub cell_contains: bool,
    pub blocked: bool,
    pub player_data_flag1: bool,
    pub special: bool,
    pub mode1: bool,
    pub state: i32,
    pub type_value: i32,
    pub proc_status: bool,
    pub item_type: Option<i32>,
    pub loading: bool,
    pub menu_active: bool,
    pub link_present: bool,
    pub movement_present: bool,
    pub temp_present: bool,
    pub was_active: bool,
    pub flag: bool,
    pub predicate: bool,
    pub updated: bool,
    pub pred_a: bool,
    pub pred_b: bool,
    pub owner_is_player: bool,
    pub elapsed: f32,
    pub eligible: bool,
    pub mode0: bool,
}

/// 007192f0: process teardown (level-based variant).
pub fn teardown_c(inp: &TeardownCInput) -> Vec<TeardownEv> {
    let mut ev = Vec::new();
    ev.push(TeardownEv::RegistryBea0);
    if inp.proc_present && inp.proc_level == 1 {
        return ev;
    }
    if inp.proc_present && inp.proc_level == 0 {
        ev.push(TeardownEv::SetTimerFromClock);
        ev.push(TeardownEv::NotifyId);
    }
    if inp.proc_present {
        if let Some(t) = inp.form_type {
            if t == 0x1c && inp.form_test {
                ev.push(TeardownEv::ProcessStop);
            }
        }
    }
    if inp.check_present && inp.check_ok {
        let stop = if inp.has_package {
            !inp.has_package_result
                && ((inp.package_flags >> 9) & 1) == 1
                && (inp.package_flags & 1) == 1
                && inp.cell_contains
        } else {
            inp.has_package_result && !inp.blocked && !inp.player_data_flag1
        };
        if stop {
            ev.push(TeardownEv::ProcessStop);
        }
    }
    let old_level = inp.proc_level;
    if inp.special {
        ev.push(TeardownEv::DieNow);
        ev.push(TeardownEv::ProcessStop);
        ev.push(TeardownEv::CollectionSweep);
    } else if inp.mode1 && inp.proc_level == 0 {
        ev.push(TeardownEv::EnableActor);
    } else if inp.state == 6 {
        ev.push(TeardownEv::SetFloatZero);
        ev.push(TeardownEv::FinishProcess);
    }
    if inp.type_value != 0
        && ((inp.type_value != 4 && inp.type_value != 9 && inp.proc_status)
            || inp.item_type == Some(0x1a))
    {
        ev.push(TeardownEv::UpdateActor);
        ev.push(TeardownEv::FinalizeProcess);
    }
    if inp.type_value != 0 && inp.type_value != 4 && inp.type_value != 9 && !inp.proc_status {
        ev.push(TeardownEv::SetFlags7f);
    }
    if !inp.loading && !inp.menu_active {
        ev.push(TeardownEv::RegistryClear);
    }
    ev.push(TeardownEv::RegistryState(old_level));
    ev.push(TeardownEv::RegistryActivate(1));
    if inp.state == 6 {
        ev.push(TeardownEv::SetFloatZero);
        ev.push(TeardownEv::StateCleanup);
    }
    ev.push(TeardownEv::CopyProcess);
    ev.push(TeardownEv::DestroyProcess);
    if inp.link_present {
        ev.push(TeardownEv::AttachProcess);
    }
    if inp.movement_present {
        ev.push(TeardownEv::SetFlags7f);
    }
    ev.push(TeardownEv::RegistryActivate(1));
    if inp.temp_present {
        ev.push(TeardownEv::TransferTemp(old_level != 0));
    }
    if !inp.loading {
        if inp.was_active {
            ev.push(TeardownEv::AttachProcess);
        }
        if inp.flag {
            ev.push(TeardownEv::ActionState(old_level, 1));
        } else if (inp.predicate && inp.updated)
            || ((inp.pred_a || inp.pred_b) && inp.owner_is_player)
        {
            ev.push(TeardownEv::SetProcessTime(inp.elapsed));
            ev.push(TeardownEv::RegistryState(1));
            ev.push(TeardownEv::RegistryActivate(1));
        }
        if inp.eligible {
            ev.push(TeardownEv::StopIfEligible);
        }
    }
    if !inp.mode0 && (old_level == 3 || old_level == 2) {
        ev.push(TeardownEv::FinalCall);
    }
    if old_level == 0 {
        ev.push(TeardownEv::ContextClear);
    }
    ev.push(TeardownEv::ProcessDone);
    ev
}

/// Events of 00704050 (clear combat target).
#[derive(Clone, Debug, PartialEq)]
pub enum ClearTargetEv {
    Reset288,
    ClearPlayerTarget,
    ClearItem,
    DecrementTargetCount,
    ClearFlagF8,
    Call6f6a80,
    Target04c,
    Clear230,
    Set708,
    Set24,
    Set290,
}

pub struct ClearTargetInput {
    pub process_present: bool,
    pub target_is_player_target: bool,
    pub item_present: bool,
    pub item_type: i32,
    pub target_present: bool,
    pub target_valid: bool,
    pub target_type: i32,
    pub flag_f8: bool,
    pub query35c: bool,
    pub query21c: bool,
    pub gate_a: bool,
    pub new_target_present: bool,
    pub world_flag: bool,
}

/// 00704050: clear the current target/item state.
pub fn clear_target(keep: bool, inp: &ClearTargetInput) -> Vec<ClearTargetEv> {
    let mut ev = Vec::new();
    if !inp.process_present {
        return ev;
    }
    if !keep {
        ev.push(ClearTargetEv::Reset288);
    }
    if inp.target_is_player_target {
        ev.push(ClearTargetEv::ClearPlayerTarget);
    }
    let mut changed = false;
    if inp.item_present && !(keep && inp.item_type == 0x1c) && inp.item_type != 0x1a {
        ev.push(ClearTargetEv::ClearItem);
        changed = true;
    }
    if inp.target_present && inp.target_valid {
        if inp.target_type == 0x17 {
            ev.push(ClearTargetEv::DecrementTargetCount);
        }
        let saved = inp.flag_f8;
        ev.push(ClearTargetEv::ClearFlagF8);
        if !inp.query35c && !inp.query21c && saved && inp.gate_a {
            ev.push(ClearTargetEv::Call6f6a80);
        }
        ev.push(ClearTargetEv::Target04c);
        ev.push(ClearTargetEv::Clear230);
        ev.push(ClearTargetEv::Set708);
        if !inp.new_target_present && !inp.world_flag {
            ev.push(ClearTargetEv::Set24);
        }
        changed = true;
    }
    if changed {
        ev.push(ClearTargetEv::Set290);
    }
    ev
}

/// 007095b0: forward an argument to the current package when it is the
/// dialogue package (type 0x16) with pending fields.
pub fn forward_to_package(
    obj_type: Option<i32>,
    unk9c: bool,
    unk98: bool,
    unk9c_after: bool,
    unk98_after: bool,
    field_f8: bool,
    arg: i32,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if obj_type == Some(0x16) && (unk9c || unk98) {
        ev.push("call_ed90");
        let _ = arg;
        if !unk9c_after && !unk98_after {
            ev.push(if field_f8 { "call_266" } else { "clear_target" });
        }
    }
    ev
}

/// Events of 00710140 (actor init).
#[derive(Clone, Debug, PartialEq)]
pub enum InitEv {
    BaseInit,
    ResolveCachedActor,
    ResolveCachedMobile,
    ResolveLinked(usize),
    SetFormTypeFlag(bool),
    IsActiveCall,
    ControllerApply,
    GlobalInitCount,
    ApplyCreatureForm,
    ApplyNpcForm,
    ClearPackageFlag,
    RefreshValues,
    NotifyReference,
    ResourceOff,
    Finalize,
}

pub struct InitInput {
    pub cached_actor: bool,
    pub cached_mobile: bool,
    pub linked_values: Vec<bool>,
    pub has_linked: bool,
    pub ref_form_type: Option<i32>,
    pub suppress_refresh: bool,
    pub count_init: bool,
    pub should_apply: bool,
    pub input_flags: u32,
    pub process_present: bool,
    pub is_active: bool,
    pub is_player: bool,
    pub mode: i32,
    pub reference_present: bool,
    pub ref_flags_present: bool,
    pub ref_flags_has3: bool,
    pub ref_should_notify: bool,
    pub resource_present: bool,
}

/// 00710140: initialize the actor from its init input.
pub fn init_actor(inp: &InitInput) -> Vec<InitEv> {
    let mut ev = Vec::new();
    ev.push(InitEv::BaseInit);
    if inp.cached_actor {
        ev.push(InitEv::ResolveCachedActor);
    }
    if inp.cached_mobile {
        ev.push(InitEv::ResolveCachedMobile);
    }
    if inp.has_linked {
        for (i, v) in inp.linked_values.iter().enumerate() {
            if *v {
                ev.push(InitEv::ResolveLinked(i));
            }
        }
    }
    if inp.ref_form_type == Some(0x12) {
        ev.push(InitEv::SetFormTypeFlag(true));
    } else {
        ev.push(InitEv::SetFormTypeFlag(false));
        if !inp.suppress_refresh {
            ev.push(InitEv::IsActiveCall);
        }
    }
    ev.push(InitEv::ControllerApply);
    if inp.count_init {
        ev.push(InitEv::GlobalInitCount);
    }
    if inp.should_apply && (inp.input_flags & 0x8000020) == 0 && inp.process_present {
        if inp.is_active {
            ev.push(InitEv::ApplyCreatureForm);
        } else {
            ev.push(InitEv::ApplyNpcForm);
        }
    }
    if inp.process_present {
        if !inp.is_player && inp.mode != 2 && inp.mode != 1 && inp.reference_present {
            if inp.ref_flags_present && !inp.ref_flags_has3 {
                ev.push(InitEv::ClearPackageFlag);
            }
        }
        ev.push(InitEv::RefreshValues);
    }
    if inp.reference_present && inp.ref_should_notify {
        ev.push(InitEv::NotifyReference);
    }
    if inp.resource_present {
        ev.push(InitEv::ResourceOff);
    }
    ev.push(InitEv::Finalize);
    ev
}

/// Events of 00710360 (actor field reset).
#[derive(Clone, Debug, PartialEq)]
pub enum ResetFieldsEv {
    PreReset,
    DebugBlock,
    RefreshA9a0,
    SoundOff,
    RegisterForm,
    ResetFloats,
    Query21c,
    ClearProcessFlags,
    Destroy120,
    Destroy124,
    PostReset1970,
    CallFaa90,
    ModifiersLoad(char),
    Vtbl38,
    RefreshIf,
    SetIfc(i32),
    RefreshNode,
}

pub struct ResetFieldsInput {
    pub form_field17: u32,
    pub form_field2c: u32,
    pub pa4_present: bool,
    pub pa4_flag: bool,
    pub query35c: bool,
    pub process_present: bool,
    pub p120_present: bool,
    pub p124_present: bool,
    pub ifc_present: bool,
    pub group_count: i32,
    pub has_node: bool,
    pub node_query: bool,
}

/// 00710360: reset actor fields for a form change.
pub fn reset_actor_fields(inp: &ResetFieldsInput) -> Vec<ResetFieldsEv> {
    let mut ev = Vec::new();
    ev.push(ResetFieldsEv::PreReset);
    if (inp.form_field17 & 0x8000020) != 0 || (inp.form_field2c & 0x8000020) != 0 {
        ev.push(ResetFieldsEv::DebugBlock);
    }
    if ((inp.form_field2c >> 0x11) & 1) == 1 && ((inp.form_field17 >> 0x11) & 1) == 0 {
        ev.push(ResetFieldsEv::RefreshA9a0);
    }
    if inp.pa4_present && inp.pa4_flag {
        ev.push(ResetFieldsEv::SoundOff);
    }
    ev.push(ResetFieldsEv::RegisterForm);
    ev.push(ResetFieldsEv::ResetFloats);
    if !inp.query35c {
        ev.push(ResetFieldsEv::Query21c);
    }
    if inp.process_present {
        ev.push(ResetFieldsEv::ClearProcessFlags);
    }
    if inp.p120_present {
        ev.push(ResetFieldsEv::Destroy120);
    }
    if inp.p124_present {
        ev.push(ResetFieldsEv::Destroy124);
    }
    ev.push(ResetFieldsEv::PostReset1970);
    if ((inp.form_field2c >> 0x13) & 1) == 1 {
        ev.push(ResetFieldsEv::CallFaa90);
    }
    if ((inp.form_field2c >> 0x17) & 1) == 1 {
        ev.push(ResetFieldsEv::ModifiersLoad('c'));
    }
    if ((inp.form_field2c >> 0x16) & 1) == 1 {
        ev.push(ResetFieldsEv::ModifiersLoad('d'));
    }
    ev.push(ResetFieldsEv::Vtbl38);
    if ((inp.form_field2c >> 0xa) & 1) == 1 {
        if inp.ifc_present {
            ev.push(ResetFieldsEv::RefreshIf);
        }
        ev.push(ResetFieldsEv::SetIfc(if (inp.group_count as f32) > 0.0 { 0 } else { 2 }));
    }
    if inp.has_node && inp.node_query {
        ev.push(ResetFieldsEv::RefreshNode);
    }
    ev
}
