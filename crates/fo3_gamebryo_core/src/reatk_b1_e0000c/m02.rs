//! Group 2 drafts: item flag query, constructor defaults, flag toggle,
//! door flag check, NPC extra flag, counter toggle.

#[derive(Clone, Copy)]
pub struct FlagItem {
    pub type04: u8,
    pub flags34: u32,
    pub sub_value: u8,
}

/// 0x004f2760: primary item: type 8 -> bit1 of flags34, type 0x2a -> sub call.
/// Fallback (slot item, then member item): only type 0x2a is consulted.
/// A null fallback item dereferences in the canon body (undefined behaviour,
/// outside the match target); here it yields the initial result 0.
pub fn flag_from_item(
    primary: Option<&FlagItem>,
    slot: Option<&FlagItem>,
    member: Option<&FlagItem>,
) -> u8 {
    let mut result: u8 = 0;
    if let Some(p) = primary {
        if p.type04 == 8 {
            result = (p.flags34 >> 1) as u8;
            result &= 1;
        } else if p.type04 == 0x2a {
            result = p.sub_value;
        }
    } else {
        let mut p = slot;
        if p.is_none() {
            p = member;
        }
        if let Some(p) = p {
            if p.type04 == 0x2a {
                result = p.sub_value;
            }
        }
    }
    result
}

#[derive(Clone, Copy, Default)]
pub struct SubDefaults {
    pub e4: f32,
    pub d8: i32,
    pub e8: f32,
    pub dc: i32,
    pub d0: i32,
    pub ec: f32,
    pub d4: i32,
    pub f0: f32,
    pub e0: i32,
    pub f4: i32,
}

pub struct ConstructedDefaults {
    pub base_byte4: u8,
    pub floats: [f32; 12],
    pub sub: SubDefaults,
    pub other_byte08: u8,
    pub byte190: u8,
    pub tail: [i32; 4],
    pub word80: i32,
}

/// 0x004ff260: constructor body after base/member initialisers; the init call
/// runs after the base byte store and before the sub-object field stores.
pub fn construct_defaults() -> (ConstructedDefaults, Vec<&'static str>) {
    let mut log = Vec::new();
    let mut v = ConstructedDefaults {
        base_byte4: 0,
        floats: [0.0; 12],
        sub: SubDefaults::default(),
        other_byte08: 0,
        byte190: 0,
        tail: [0; 4],
        word80: 0,
    };
    v.base_byte4 = 0x4e;
    log.push("base4");
    log.push("init");
    v.sub.e4 = 0.5;
    v.sub.d8 = 9;
    v.sub.e8 = 2.0;
    v.sub.dc = 9;
    v.sub.d0 = 0;
    v.sub.ec = 0.5;
    v.sub.d4 = 0;
    v.sub.f0 = 0.5;
    v.sub.e0 = 4;
    v.sub.f4 = 0;
    log.push("sub");
    v.other_byte08 = 1;
    log.push("byte08");
    v.byte190 = 0;
    v.tail = [0, 0, 0, 0];
    v.word80 = 0;
    log.push("tail");
    (v, log)
}

#[derive(Clone, Copy)]
pub struct ResState {
    pub flag24: u32,
    pub check: u8,
}

pub struct FlagToggle {
    pub flags08: u32,
    pub res: Option<ResState>,
}

/// 0x004e6b20: set/clear bit 0x400, then branch on the resource state.
/// The resource is fetched before the flag store in the canon trace.
pub fn set_flag_400(st: &mut FlagToggle, on: bool, log: &mut Vec<String>) {
    let res = st.res;
    let mut flags = st.flags08;
    if on {
        flags |= 0x400;
    } else {
        flags &= 0xffff_fbff;
    }
    st.flags08 = flags;
    if on {
        log.push("v48:1".to_string());
        let r = match res {
            Some(r) => r,
            None => return,
        };
        if r.flag24 & 1 != 0 {
            return;
        }
        if r.check != 0 {
            return;
        }
        log.push("chain_push".to_string());
        return;
    }
    let r = match res {
        Some(r) => r,
        None => return,
    };
    if r.check == 0 {
        return;
    }
    log.push("chain_apply".to_string());
    log.push("vc8:1".to_string());
}

#[derive(Clone, Copy)]
pub struct DoorForm {
    pub type04: u8,
    pub flags34: u32,
    pub flags94: u8,
    pub vf_f8: bool,
    pub extra_check: bool,
    pub sub_check: bool,
}

fn check_form(f: &DoorForm) -> bool {
    let mut result = false;
    if f.vf_f8 {
        if f.extra_check {
            result = true;
        } else if f.sub_check {
            result = true;
        }
    }
    result
}

/// 0x004ed320: if the combined check fails, fall back to the type switch:
/// door (0x1b) reads bit1 of flags94; 0x2a/0x2b read bit3 of flags34.
/// A null base form dereferences in the canon body (undefined behaviour);
/// here it yields false.
pub fn door_flag(base: Option<&DoorForm>) -> bool {
    let mut result = false;
    let f = match base {
        Some(f) => f,
        None => return false,
    };
    if !check_form(f) {
        match f.type04 {
            0x1b => {
                let bits = f.flags94 >> 1;
                result = bits & 1 != 0;
            }
            0x2a | 0x2b => {
                let bits = f.flags34 >> 3;
                result = bits & 1 != 0;
            }
            _ => {}
        }
    }
    result
}

pub struct NpcBase {
    pub type04: u8,
    pub slot_result: bool,
}

/// 0x004e7720: only for NPC bases (type 0x25): pass the flag through the
/// base's slot and hand the result to the extra list.
pub fn apply_flag_to_extra(base: Option<&NpcBase>, log: &mut Vec<String>) {
    if let Some(b) = base {
        if b.type04 == 0x25 {
            log.push(format!("apply:{}", b.slot_result));
        }
    }
}

#[derive(Clone, Copy)]
pub struct CounterState {
    pub counter: i32,
    pub head: Option<i32>,
}

#[derive(Clone, Copy)]
pub struct ListItem {
    pub token: i32,
    pub flag30: bool,
}

pub struct ToggleState {
    pub state: Option<CounterState>,
    pub extra: Option<Option<i32>>,
    pub items: Vec<Option<ListItem>>,
    pub has_container: bool,
    pub is_player: bool,
    pub base_type: u8,
}

/// 0x004efdb0: adjust the counter (clamped at 0), clear the head, then:
/// counter 0 -> head from the 0x7e extra; counter 1 -> first flagged item.
/// Both cases end with the player / type-0x1c early-outs before the flag call.
pub fn toggle_counter(st: &mut ToggleState, on: bool, log: &mut Vec<String>) {
    let cs = match &mut st.state {
        Some(cs) => cs,
        None => return,
    };
    cs.counter += if on { 1 } else { -1 };
    if cs.counter < 0 {
        cs.counter = 0;
    }
    cs.head = None;
    match cs.counter {
        0 => {
            if let Some(inner) = &st.extra {
                cs.head = *inner;
            }
            if st.is_player {
                return;
            }
            if st.base_type == 0x1c {
                return;
            }
            log.push("set_flag:0".to_string());
        }
        1 => {
            if st.has_container {
                for node in &st.items {
                    let it = match node {
                        Some(it) => it,
                        None => break,
                    };
                    if it.flag30 {
                        cs.head = Some(it.token);
                        break;
                    }
                }
            }
            if st.is_player {
                return;
            }
            if st.base_type == 0x1c {
                return;
            }
            log.push("set_flag:1".to_string());
        }
        _ => {}
    }
}
