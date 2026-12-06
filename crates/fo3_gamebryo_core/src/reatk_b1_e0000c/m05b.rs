//! Group 5b drafts: activation gate chain, busy check, container add,
//! parameter application.

#[derive(Clone, Copy, PartialEq)]
pub enum BaseKind {
    Linked,
    Other,
}

#[derive(Clone, Copy)]
pub struct ActivatorInfo {
    pub is_actor: bool,
    pub has_process: bool,
    pub detection: bool,
    pub knocked: i32,
    pub is_player: bool,
    pub in_combat: bool,
    pub sneak_check: bool,
    pub u5a8: u8,
    pub u5aa: u8,
}

#[derive(Clone, Copy)]
pub struct CellInfo2 {
    pub interior: bool,
}

#[derive(Clone, Copy)]
pub struct TeleportInfo {
    pub cell: Option<CellInfo2>,
}

pub struct ActInput {
    pub base_kind: BaseKind,
    pub linked_result: Option<bool>,
    pub activator: Option<ActivatorInfo>,
    pub self_is_actor: bool,
    pub self_is_player: bool,
    pub persistent_locked: bool,
    pub base_type: u8,
    pub name_empty: bool,
    pub extra_cb10: bool,
    pub extra_cac0: bool,
    pub extra_bit1: bool,
    pub fun61: bool,
    pub msg3_target: bool,
    pub teleport: Option<TeleportInfo>,
    pub activate_result: bool,
    pub disabled: bool,
}

#[derive(Default)]
pub struct ActGlobals {
    pub flag758: bool,
    pub counter: i32,
}

/// 0x004ee000: the activation gate chain. All callees, globals and string
/// payloads are seams; branch order and early returns follow the canon trace.
/// The 0x1c case falls through into the default activation, as in the canon.
pub fn activate(
    inp: &ActInput,
    gs: &mut ActGlobals,
    _object: i32,
    _count: i32,
    log: &mut Vec<String>,
) -> bool {
    if inp.base_kind == BaseKind::Linked {
        if let Some(r) = inp.linked_result {
            return r;
        }
    }
    gs.flag758 = false;
    let act = &inp.activator;
    let b_unconscious = match act {
        Some(a) => {
            a.is_actor && a.has_process && !a.detection && a.knocked == 4
        }
        None => false,
    };
    if let Some(a) = act {
        if a.is_player {
            if inp.fun61 {
                return true;
            }
            if a.u5a8 != a.u5aa {
                return false;
            } else if a.in_combat && !a.sneak_check {
                log.push("msg1".to_string());
                return true;
            }
        }
    }
    if inp.persistent_locked && !inp.self_is_actor {
        return true;
    }
    if inp.base_type == 0x1c {
        if let Some(a) = act {
            if a.is_actor && inp.name_empty {
                return false;
            }
        }
    }
    if let Some(a) = act {
        if a.is_player && inp.name_empty && inp.base_type != 0x23 && inp.base_type != 0x16 {
            return false;
        }
    }
    if inp.disabled {
        return false;
    }
    if inp.extra_cb10 && !inp.extra_cac0 {
        if let Some(a) = act {
            if a.is_player {
                log.push("msg2".to_string());
            }
        }
        return false;
    }
    if act.is_some() && !b_unconscious {
        if inp.msg3_target {
            log.push("msg3".to_string());
        }
        if !inp.self_is_player && !inp.extra_bit1 {
            log.push("extra_set2".to_string());
            log.push("extra_set_act".to_string());
            if gs.counter < 5 {
                gs.counter += 1;
                log.push("call6c50".to_string());
                gs.counter -= 1;
            }
            if !gs.flag758 {
                if let Some(a) = act {
                    if a.is_actor {
                        log.push("act_notify:true".to_string());
                    }
                }
            }
            return gs.flag758;
        }
    }
    log.push("extra_d000".to_string());
    log.push("extra_a3f0:124".to_string());
    match inp.base_type {
        0x20 | 0x21 | 0x22 | 0x25 => {}
        0x30 => return true,
        0x1c => {
            if let (Some(tp), Some(a)) = (&inp.teleport, act) {
                if a.is_player && a.knocked != 4 {
                    if let Some(cell) = &tp.cell {
                        if cell.interior {
                            log.push("cell_call".to_string());
                        }
                    }
                }
            }
            return activate_default(inp, gs, log);
        }
        _ => {
            return activate_default(inp, gs, log);
        }
    }
    false
}

fn activate_default(inp: &ActInput, gs: &mut ActGlobals, log: &mut Vec<String>) -> bool {
    log.push("call_ed0d0".to_string());
    if inp.activate_result {
        if let Some(a) = &inp.activator {
            if a.is_actor {
                log.push("act_notify:false".to_string());
                if !a.is_player {
                    log.push("player_notify".to_string());
                }
            }
        }
        gs.flag758 = true;
        return true;
    }
    false
}

#[derive(Clone, Copy)]
pub struct TargetInfo {
    pub is_set: bool,
    pub v154: bool,
    pub value: f32,
}

pub struct BusyInput {
    pub flags: u32,
    pub is_player: bool,
    pub target: Option<TargetInfo>,
}

/// 0x004ed390: busy when the flag bit or the target's set bit holds; else,
/// for non-players, when the target value exceeds 700.
/// (A null target is dereferenced by the canon body on the value path;
/// undefined behaviour, modelled as not busy.)
pub fn is_busy_like(inp: &BusyInput) -> bool {
    let mut result = false;
    let busy = inp.flags & 0x8000 != 0
        || inp.target.map(|t| t.is_set).unwrap_or(false);
    if busy {
        result = true;
    } else if !inp.is_player {
        let skip = match &inp.target {
            None => false,
            Some(t) => t.v154,
        };
        if !skip {
            if let Some(t) = &inp.target {
                if t.value > 700.0 {
                    result = true;
                }
            }
        }
    }
    result
}

pub struct AddItemInput {
    pub base_type: Option<u8>,
    pub is_actor: bool,
    pub flag800: bool,
    pub parent_cell: bool,
    pub item_script: Option<bool>,
    pub check: bool,
}

/// 0x004e8350: container bases only. Scripted items notify the parent cell
/// unless the actor check suppresses it; then the update and the inventory
/// handler run unconditionally.
pub fn add_item(inp: &AddItemInput, count: i32, extra: i32, log: &mut Vec<String>) {
    let container = matches!(inp.base_type, Some(0x1b) | Some(0x2a) | Some(0x2b));
    if !container {
        return;
    }
    if (!inp.is_actor || inp.flag800) && inp.parent_cell {
        if let Some(has_script) = inp.item_script {
            if has_script && !inp.check {
                log.push("notify".to_string());
            }
        }
    }
    log.push(format!("update:{}:true", count));
    log.push(format!("handle:{}:{}", count, extra));
}

pub struct ItemInfo {
    pub has_unk2c: bool,
}

pub struct ParamInput {
    pub item: Option<ItemInfo>,
    pub self_token: i32,
    pub global_token: i32,
    pub target: Option<bool>,
}

/// 0x004eef90: copy the item params, set field 0x0c to 0.2 or 0.0, apply;
/// then, when the owner token differs from the global, set the target flag
/// to the negation of the argument.
pub fn apply_params(inp: &mut ParamInput, b: bool, log: &mut Vec<String>) {
    if let Some(it) = &inp.item {
        if it.has_unk2c {
            let v = if b { 0.2f32 } else { 0.0f32 };
            log.push(format!("apply:{}", v));
            if inp.self_token != inp.global_token {
                if inp.target.is_some() {
                    inp.target = Some(!b);
                    log.push(format!("target_set:{}", !b));
                }
            }
        }
    }
}
