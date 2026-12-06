//! Module m02: list save/load, name fallback, effect update, amount
//! tick, effect factories, candidate check, active load, effect clone,
//! registration and sound playback.

use crate::{ev, Events};

// 0x006a2690: take a marker, save each present item in order, then patch
// the marker with the number of saved items.
pub fn save_list(items: &[Option<i64>], events: &mut Events) {
    ev(events, "mark");
    let mut count = 0i32;
    for item in items {
        if let Some(value) = item {
            ev(events, &format!("save:{value}"));
            count += 1;
        }
    }
    ev(events, &format!("patch:{count}"));
}

// 0x006a2e20: run the base load, read the count, load that many items
// and add each present one with the shared callback.
pub fn load_list(count: u32, loaded: &[Option<i64>], events: &mut Events) {
    ev(events, "base");
    for i in 0..count {
        if let Some(Some(value)) = loaded.get(i as usize) {
            ev(events, &format!("add:{value}"));
        }
    }
}

// 0x006a3050: the inner object's name when the owner and the inner
// object both exist; otherwise the shared default block (None here).
pub fn name_or_default(owner_present: bool, inner_name: Option<String>) -> Option<String> {
    if owner_present {
        if let Some(name) = inner_name {
            return Some(name);
        }
    }
    None
}

// 0x006a5c80: per-item effect update. The actor is fetched and the base
// update runs first. When active and the global gate passes, a scaled
// path clamps the actor value percentage and interpolates inverted;
// otherwise a fallback update runs. The clamp bounds are global
// constants exposed as seams.
#[allow(clippy::too_many_arguments)]
pub fn update_effect(
    active: bool,
    global_present: bool,
    global_level: u32,
    value: f32,
    rand_a: f32,
    rand_b: f32,
    bound_lo: f32,
    bound_hi: f32,
    events: &mut Events,
) {
    ev(events, "get_actor");
    ev(events, "base_update");
    if active {
        if global_present && global_level >= 2 {
            ev(events, "slot260:1");
            let x = value / 100.0;
            let y = if x < bound_lo { 0.0 } else { x };
            let z = if y > bound_hi { 1.0 } else { y };
            let inverted = 1.0f32 - z;
            let lo = 0.0f32;
            let hi = 1.0f32;
            let result = rand_a + (rand_b - rand_a) * ((inverted - lo) / (hi - lo));
            ev(events, &format!("slot224:1:{result}"));
            return;
        }
        ev(events, "fallback_update");
    }
}

// 0x006a67c0: accumulate the delta, then apply through the provider's
// actor when both provider and actor resolve.
pub fn tick_amount(amount: &mut f32, delta: f32, actor: Option<i64>, events: &mut Events) {
    *amount += delta;
    if let Some(actor) = actor {
        ev(events, &format!("apply:{actor}"));
    }
}

// 0x006a7520 / 0x006a8370 / 0x006a8a50: allocate, initialize with the
// three arguments, set the table tag and return the effect. A failed
// allocation returns None; the guard would free a held allocation on
// any early exit, which cannot occur after a successful initialize.
pub struct MadeEffect {
    pub args: (i64, i64, i64),
    pub table_tag: u32,
}

pub fn make_effect(
    alloc_ok: bool,
    first: i64,
    second: i64,
    third: i64,
    table_tag: u32,
    events: &mut Events,
) -> Option<MadeEffect> {
    ev(events, "alloc");
    if !alloc_ok {
        return None;
    }
    ev(events, &format!("init:{first}:{second}:{third}"));
    ev(events, &format!("tag:{table_tag}"));
    Some(MadeEffect { args: (first, second, third), table_tag })
}

// 0x006a7ce0: after the base call, resolve both providers; the flag is
// set only when the first resolves, the second returns non-zero and the
// byte at offset 0xf8 of the first is non-zero.
pub fn candidate_check(first_byte: Option<u8>, second_value: i32, events: &mut Events) -> bool {
    ev(events, "base");
    if let Some(byte) = first_byte {
        if second_value != 0 && byte != 0 {
            return true;
        }
    }
    false
}

// 0x006a7d80: run the base load, then read the active flag from the
// global reader seam.
pub fn load_active(read_value: bool, events: &mut Events) -> bool {
    ev(events, "base");
    ev(events, "read_active");
    read_value
}

// 0x006a7db0: clone an effect. Allocation failure dereferences null in
// the original (undefined behaviour, out of scope); here it yields
// None. The clone is initialized with (third, first, second), tagged,
// given the source's active flag, and finally the table copy runs.
pub struct CloneSource {
    pub first: i64,
    pub second: i64,
    pub third: i64,
    pub active: bool,
}

pub struct ClonedEffect {
    pub args: (i64, i64, i64),
    pub table_tag: u32,
    pub active: bool,
}

pub fn clone_effect(
    source: &CloneSource,
    alloc_ok: bool,
    table_tag: u32,
    events: &mut Events,
) -> Option<ClonedEffect> {
    ev(events, "alloc");
    if !alloc_ok {
        return None;
    }
    ev(events, &format!("init:{}:{}:{}", source.third, source.first, source.second));
    ev(events, &format!("tag:{table_tag}"));
    let cloned = ClonedEffect {
        args: (source.third, source.first, source.second),
        table_tag,
        active: source.active,
    };
    ev(events, "copy");
    Some(cloned)
}

// 0x006a8620: register the held item with the global manager when the
// item exists, the manager exists and the lookup reports it absent.
pub struct Registry {
    pub present: bool,
    pub events: Events,
}

pub fn register_if_absent(item: Option<i64>, manager: Option<&mut Registry>) {
    if let Some(item) = item {
        if let Some(manager) = manager {
            ev(&mut manager.events, &format!("lookup:{item}"));
            if !manager.present {
                ev(&mut manager.events, &format!("register:{item}:1"));
            }
        }
    }
}

// 0x006a17d0: play the linked sound. The name is read before a memory
// barrier; playback requires the name, a reference and a controller
// mode other than 4. The loop flag starts from info bit 10 and is
// replaced by the descriptor classification when a sound exists. With
// an actor, playback goes through it (mode 0x112 looping, 0x102 not);
// without one, the manager plays at the target's position. A looping
// result replaces the stored handle after stopping the previous one.
#[derive(Clone, Copy)]
pub struct SoundState {
    pub sound_name: Option<i64>,
    pub has_ref: bool,
    pub controller_mode: i32,
    pub actor: Option<i64>,
    pub info_flags: u32,
    pub desc_class: Option<i32>,
    pub handle: (i32, u8, i32),
    pub handle_busy: bool,
    pub target: Option<i64>,
}

pub fn play_sound(state: &mut SoundState, events: &mut Events) {
    let name = state.sound_name;
    ev(events, "barrier");
    if let Some(name) = name {
        if state.has_ref && state.controller_mode != 4 {
            let mut handle: (i32, u8, i32) = (-1, 0, 0);
            let mut loop_flag = ((state.info_flags >> 10) & 1) == 1;
            if let Some(class) = state.desc_class {
                loop_flag = class != 0;
            }
            if let Some(actor) = state.actor {
                let mode = if loop_flag { 0x112 } else { 0x102 };
                ev(events, &format!("play_actor:{actor}:{name}:{loop_flag}:{mode}"));
                handle = (100, 3, 4);
            } else if let Some(target) = state.target {
                ev(events, &format!("play_at:{target}:{name}:258"));
                ev(events, "set_pos:1:2:3");
                ev(events, &format!("set_loop:{loop_flag}"));
            }
            if loop_flag {
                if state.handle_busy {
                    ev(events, "handle_check");
                    ev(events, "handle_stop_a");
                    ev(events, "handle_stop_b");
                }
                state.handle = handle;
            }
        }
    }
}
