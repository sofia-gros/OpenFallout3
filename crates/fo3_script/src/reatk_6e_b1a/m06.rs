//! m06: 0x006f7bd0, 0x006f7c80, 0x006f8530, 0x006f8fb0, 0x006f91f0,
//! 0x006f9440, 0x006f9630, 0x006f9e20.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006f7bd0: set a bool member, mirror a flag bit, then notify ----
#[derive(Default)]
pub struct FlagNotify {
    pub link_present: bool,
    pub child_flags: Option<u32>,
}

pub fn set_flag_notify(value: bool, st: &mut FlagNotify, log: &mut Log) {
    e(log, format!("member_b530({value})"));
    if st.link_present {
        if let Some(flags) = &mut st.child_flags {
            if value {
                *flags |= 0x1000_0000;
            } else {
                *flags &= !0x1000_0000u32;
            }
        }
    }
    e(log, "notify(0x80000000)".into());
}

// ---- 0x006f7c80: pick the inventory sound name ----
pub struct SoundObj {
    pub form_type: u8,
    pub is_sounds: bool,
    pub pickup: Option<String>,
    pub putdown: Option<String>,
    pub c8_sound: Option<String>,
}

pub fn pickup_sound_name(
    obj: Option<&SoundObj>,
    up: bool,
    alt: bool,
    sub_kind: &mut dyn FnMut() -> i32,
) -> Option<String> {
    let obj = obj?;
    if !alt {
        if up {
            if obj.is_sounds {
                if let Some(s) = &obj.pickup {
                    return Some(s.clone());
                }
            }
        } else if obj.is_sounds {
            if let Some(s) = &obj.putdown {
                return Some(s.clone());
            }
        }
    }
    match obj.form_type {
        0x28 => match sub_kind() {
            0 => {
                return Some(
                    if up { "UIItemGunsBigUp" } else { "UIItemGunsBigDown" }.to_string(),
                )
            }
            2 => {
                return Some(
                    if up { "UIItemGunsSmallUp" } else { "UIItemGunsSmallDown" }.to_string(),
                )
            }
            3 => {
                return Some(
                    if up { "UIItemMeleeUp" } else { "UIItemMeleeDown" }.to_string(),
                )
            }
            _ => {}
        },
        0x2f => {
            if alt {
                return obj.c8_sound.clone();
            }
        }
        _ => {}
    }
    Some(if up { "UIItemGenericUp" } else { "UIItemGenericDown" }.to_string())
}

// ---- 0x006f8530: settle the owning actor for an extra-data entry ----
pub fn settle_owner(
    actor: u32,
    actor_form: u32,
    out: &mut u32,
    log: &mut Log,
    list_entry: &mut dyn FnMut() -> Option<u32>,
    form_actor: &mut dyn FnMut() -> u32,
) -> u32 {
    let form = actor_form;
    e(log, format!("list_add(form={form},actor={actor})"));
    e(log, format!("actor_mark({actor},0x80000000)"));
    let entry = list_entry();
    e(log, "list_entry()".into());
    let mut result = actor;
    if let Some(owner) = entry {
        result = owner;
        *out = result;
        // The form call is repeated: the second result replaces the first
        // test's value when non-null.
        let first = form_actor();
        e(log, format!("form_actor()->{first}"));
        if first != 0 {
            result = form_actor();
            e(log, format!("form_actor()->{result}"));
        }
    }
    e(log, format!("container_dispatch({result})"));
    result
}

// ---- 0x006f8fb0: set a value on the extra entry, creating it if needed ----
pub fn set_extra_value(
    key: i32,
    value: i8,
    log: &mut Log,
    list_get: &mut dyn FnMut() -> Option<u32>,
) {
    e(log, "mark_changed(0x80000000)".into());
    let mut extra = list_get();
    e(log, "list_get()".into());
    if extra.is_none() {
        e(log, "list_create()".into());
        extra = list_get();
        e(log, "list_get()".into());
        if extra.is_none() {
            return;
        }
    }
    e(log, format!("entry_set({},{key},{value})", extra.unwrap()));
}

// ---- 0x006f91f0: fetch a value and store it into the node target ----
#[derive(Default)]
pub struct FetchStore {
    pub node_present: bool,
    pub target: Option<(f32, u32)>,
}

pub fn fetch_and_store(
    st: &mut FetchStore,
    log: &mut Log,
    base_value: &mut dyn FnMut() -> f32,
) -> f32 {
    let value = base_value();
    e(log, format!("base_value()->{value}"));
    if st.node_present {
        if let Some(t) = &mut st.target {
            t.0 = value;
            t.1 |= 0x10;
            e(log, format!("target_store({value},flags|=0x10)"));
        }
    }
    value
}

// ---- 0x006f9440: dispatch a value (slot 15) and store it ----
#[derive(Default)]
pub struct DispatchStore {
    pub parent_present: bool,
    pub target: Option<(f32, u32)>,
}

pub fn dispatch_store(
    st: &mut DispatchStore,
    log: &mut Log,
    source_get: &mut dyn FnMut(i32) -> f32,
) -> f32 {
    let value = source_get(15);
    e(log, format!("source_get(15)->{value}"));
    if st.parent_present {
        if let Some(t) = &mut st.target {
            t.0 = value;
            t.1 |= 0x80;
            e(log, format!("target_store({value},flags|=0x80)"));
        }
    }
    value
}

// ---- 0x006f9630: predicate over two flag groups ----
pub fn flags_predicate(log: &mut Log, get_flags: &mut dyn FnMut() -> u32) -> bool {
    let flags = get_flags();
    e(log, format!("target_flags()->{flags:#x}"));
    if (flags & 0xDC) == 0 && (flags & 0x3D00) == 0 {
        return false;
    }
    true
}

// ---- 0x006f9e20: cached owner value, computing it if absent ----
pub struct CachedOwner {
    pub has_field: bool,
    pub is_player: bool,
}

pub fn cached_owner_value(
    st: &CachedOwner,
    log: &mut Log,
    field_get: &mut dyn FnMut() -> i32,
    field_set: &mut dyn FnMut(i32),
    player_owner: &mut dyn FnMut() -> i32,
    self_owner: &mut dyn FnMut() -> i32,
    get_holder: &mut dyn FnMut() -> u32,
    holder_value: &mut dyn FnMut(u32, i32) -> i32,
    global_lookup: &mut dyn FnMut(i32, i32, i32) -> i32,
) -> i32 {
    if st.has_field {
        let result = field_get();
        e(log, format!("field_get()->{result}"));
        if result != 0 {
            return result;
        }
        let owner = if st.is_player {
            let o = player_owner();
            e(log, format!("player_owner()->{o}"));
            o
        } else {
            let o = self_owner();
            e(log, format!("self_owner()->{o}"));
            o
        };
        if owner == 0 {
            return 0;
        }
        let holder = get_holder();
        e(log, format!("get_holder()->{holder}"));
        let value = if holder != 0 {
            let v = holder_value(holder, owner);
            e(log, format!("holder_value({holder},{owner})->{v}"));
            v
        } else {
            let v = global_lookup(owner, 0xDCB25C, 1);
            e(log, format!("global_lookup({owner},0xdcb25c,1)->{v}"));
            v
        };
        field_set(value);
        e(log, format!("field_set({value})"));
        return value;
    }
    0
}