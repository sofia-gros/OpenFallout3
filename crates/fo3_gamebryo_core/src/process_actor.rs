// Group 3: actor/controller logic bodies.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// 0x0072e650: controller busy-flag protocol. `ctrl` is the controller object;
/// its busy byte is modelled at byte offset 0. The flag query seam is called
/// exactly as often as the canon body calls it (once per condition element).
pub fn controller_busy_protocol(seam: Seam, obj: &mut Obj, ctrl: &mut Obj) {
    ctrl.set_byte(0, 1);
    if (seam_call(seam, 0x006f58b0, ctrl, &[]) as u32 & 0x400) == 0
        || (seam_call(seam, 0x006f58b0, ctrl, &[]) as u32 & 0x800) != 0
    {
        seam_call(seam, 0x006f5b30, ctrl, &[]);
    }
    seam_call(seam, 0x006f8ca0, ctrl, &[0x400]);
    if vdispatch(seam, obj, 492 * 4, &[0, 0]) != 0 {
        if (seam_call(seam, 0x006f58b0, ctrl, &[]) as u32 & 0x400) != 0
            && (seam_call(seam, 0x006f58b0, ctrl, &[]) as u32 & 0x800) == 0
        {
            seam_call(seam, 0x006f5b30, ctrl, &[]);
        }
        ctrl.set_byte(0, 0);
        seam_call(seam, 0x006f8cd0, ctrl, &[0x400]);
    }
}

/// Inputs for 0x00731c20 whose values the canon body reads through calls.
pub struct ClassifyInputs {
    pub actor_type: i64,
    pub blocked: bool,
    pub disabled: bool,
    pub state_present: bool,
    pub state_bits: u32,
    pub actor_flags: u32,
}

/// 0x00731c20: return-code classification (derivation in MAPPING 2.3).
/// Order: (1) actor flag query (result discarded), (2) self slot at byte
/// offset 0x278 yields the state object, (3) the checks in canon order.
pub fn classify_actor(
    seam: Seam,
    obj: &mut Obj,
    actor: &mut Obj,
    input: &ClassifyInputs,
    x: f32,
    y: f32,
    z: f32,
    b: bool,
    c: bool,
) -> i64 {
    seam_call(seam, 0x006f58b0, actor, &[]);
    vdispatch(seam, obj, 0x278, &[]);
    if input.actor_type == 5 || input.actor_type == 3 {
        return 0;
    }
    if input.blocked || (input.state_present && (input.state_bits & 1) != 0) || input.disabled || b {
        return 0x201;
    }
    if c {
        return 0x101;
    }
    if (input.actor_flags & 0x200) != 0 {
        if x < y {
            0x101
        } else {
            0x201
        }
    } else if x > z {
        0x201
    } else {
        0x101
    }
}

/// 0x0072b5a0: flag composition (derivation in MAPPING 2.5).
/// Skips entirely when the owner's skip predicate (seam query) is true.
pub fn compose_value_flags(
    seam: Seam,
    obj: &mut Obj,
    value: &mut Obj,
    value_flags: u32,
    mut mode: i64,
    allow: bool,
    target_present: bool,
    target_is_special: bool,
) {
    if seam_call(seam, 0x0072b5a0, obj, &[]) != 0 {
        return; // Skip() true
    }
    if mode == -1 {
        mode = 256;
    }
    if allow && target_present && target_is_special {
        mode = 513;
    }
    let flags = ((value_flags & 0xc00) | (mode as u32)) as u16;
    seam_call(seam, 0x006f8ca0, value, &[flags as i64]);
}

/// 0x0072b710: if the actor state is not 0, 4 or 9, return at once.
/// Otherwise: animation seam (when an animation exists), then face seam and
/// its reset (when a face exists). State queries go through the seam:
/// query 0 = state, query 1 = animation presence, query 2 = face reset args.
pub fn reset_actor_visuals(seam: Seam, actor: &mut Obj) {
    let state = seam_call(seam, 0x0072b710, actor, &[0]);
    if state != 0 && state != 4 && state != 9 {
        return;
    }
    if seam_call(seam, 0x0072b710, actor, &[1]) != 0 {
        seam_call(seam, 0x00460090, actor, &[1, 0]);
    }
    if seam_call(seam, 0x006f7c60, actor, &[]) != 0 {
        seam_call(seam, 0x0072b710, actor, &[2, 1, 1, 1, 1]);
    }
}

/// 0x00731590: two-entry scan. Entry layout: info word at +0, id word at +8.
/// Entry A is at byte offset 0x04 of the owner, entry B at 0xf4.
/// The item gate (item vtable byte offset 0x100) and the actor==id early
/// return come first; entries are scanned B then A.
pub fn scan_two_entries(
    seam: Seam,
    obj: &mut Obj,
    actor: &mut Obj,
    item: &mut Obj,
    actor_id: i64,
    id: i64,
) -> bool {
    if vdispatch(seam, item, 0x100, &[]) == 0 {
        return false;
    }
    if actor_id == id {
        return false;
    }
    for entry_off in [0xf4usize, 0x04usize] {
        let info = obj.word(entry_off);
        let entry_id = obj.word(entry_off + 8) as i64;
        if info != 0 {
            let info_type = seam_call(seam, 0x00731590, obj, &[info as i64]);
            if info_type == 0x29 && entry_id == id {
                if seam_call(seam, 0x00716fb0, actor, &[item.word(0) as i64]) != 0 {
                    vdispatch(seam, obj, 206 * 4, &[actor_id, item.word(0) as i64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
                    return true;
                }
            }
        }
    }
    false
}

/// 0x007319a0: current target word at byte offset 0x1c0.
/// If current is set and the new target is null, dispatch self byte offset
/// 0x3e8 with (-1, target); then always call the set-target seam.
pub fn set_actor_target(seam: Seam, obj: &mut Obj, target_id: i64) {
    let current = obj.word(0x1c0);
    if current != 0 && target_id == 0 {
        vdispatch(seam, obj, 250 * 4, &[-1, target_id]);
    }
    seam_call(seam, 0x007544d0, obj, &[target_id]);
}

/// 0x007313b0: hub/target fan-out. Target fields: flags word at 0x1c,
/// first word at 0x60, sink word at 0x64, last word at 0x68.
/// Apply is self slot 17 (byte 0x44); Last is self slot 168 (byte 0x2a0);
/// Enable is a non-virtual member modelled as a named seam (target 0).
pub fn fan_out_to_target(seam: Seam, obj: &mut Obj, hub: &mut Obj, target: Option<&mut Obj>) {
    let t = match target {
        Some(t) => t,
        None => return,
    };
    let sink = t.word(0x64);
    if sink != 0 {
        let looked_up = seam_call(seam, 0x0040ad00, hub, &[0, 1]);
        seam_call(seam, 0x00518c40, hub, &[sink as i64, looked_up]);
    }
    let first = t.word(0x60);
    if first != 0 {
        vdispatch(seam, obj, 0x44, &[first as i64, 2, 1, 0, 1]);
        let flags = t.word(0x1c);
        if ((flags >> 2) & 1) != 0 {
            seam_call(seam, 0, obj, &[1]); // Enable(1) named seam
        }
    }
    let last = t.word(0x68);
    if last != 0 {
        vdispatch(seam, obj, 0x2a0, &[last as i64, 0, 0, 1, 1]);
    }
}

/// 0x00731320: data fields: object word at 0x70, first word at 0x6c,
/// second word at 0x74. The trailing self call is byte offset 0x228.
/// The inner object's (flags at 0x2c/0x30) non-zero test is a seam query.
pub fn process_data_links(seam: Seam, obj: &mut Obj, arg: &mut Obj, data: Option<&mut Obj>) {
    if let Some(d) = data {
        let inner = d.word(0x70);
        if inner != 0 {
            let inner_flags = seam_call(seam, 0x00731320, d, &[inner as i64]);
            if inner_flags != 0 {
                let looked_up = seam_call(seam, 0x0040ad00, arg, &[0, 1]);
                seam_call(seam, 0x00518c40, arg, &[looked_up]);
            }
        }
        let first = d.word(0x6c);
        if first != 0 {
            vdispatch(seam, obj, 0x44, &[first as i64, 2, 1, 0, 1]);
        }
        let second = d.word(0x74);
        if second != 0 {
            vdispatch(seam, obj, 0x2a0, &[second as i64, 0, 0, 1, 1]);
        }
    }
    vdispatch(seam, obj, 0x228, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn classify_boundaries() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        let mut actor = Obj::new(None);
        let base = ClassifyInputs { actor_type: 1, blocked: false, disabled: false, state_present: false, state_bits: 0, actor_flags: 0x200 };
        assert_eq!(classify_actor(&mut seam, &mut obj, &mut actor, &base, 1.0, 1.0, 0.0, false, false), 0x201);
        assert_eq!(classify_actor(&mut seam, &mut obj, &mut actor, &base, 0.5, 1.0, 0.0, false, false), 0x101);
        let noflag = ClassifyInputs { actor_type: 1, blocked: false, disabled: false, state_present: false, state_bits: 0, actor_flags: 0 };
        assert_eq!(classify_actor(&mut seam, &mut obj, &mut actor, &noflag, 2.0, 0.0, 2.0, false, false), 0x101);
        let typed = ClassifyInputs { actor_type: 3, blocked: false, disabled: false, state_present: false, state_bits: 0, actor_flags: 0 };
        assert_eq!(classify_actor(&mut seam, &mut obj, &mut actor, &typed, 0.0, 0.0, 0.0, false, false), 0);
        let blocked = ClassifyInputs { actor_type: 1, blocked: true, disabled: false, state_present: false, state_bits: 0, actor_flags: 0 };
        assert_eq!(classify_actor(&mut seam, &mut obj, &mut actor, &blocked, 0.0, 0.0, 0.0, false, false), 0x201);
    }

    #[test]
    fn compose_flags_cases() {
        let seen = RefCell::new(0i64);
        let mut seam = |addr: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if addr == 0x006f8ca0 {
                *seen.borrow_mut() = args[0];
            }
            0
        };
        let mut obj = Obj::new(None);
        let mut value = Obj::new(None);
        compose_value_flags(&mut seam, &mut obj, &mut value, 0xc00, -1, false, false, false);
        assert_eq!(*seen.borrow(), 0xd00);
        compose_value_flags(&mut seam, &mut obj, &mut value, 0xc00, 7, true, true, true);
        assert_eq!(*seen.borrow(), 0xe01);
        compose_value_flags(&mut seam, &mut obj, &mut value, 0xc00, 0, false, false, false);
        assert_eq!(*seen.borrow(), 0xc00);
    }

    #[test]
    fn busy_protocol_stays_busy_when_slot_fails() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        let mut ctrl = Obj::new(None);
        controller_busy_protocol(&mut seam, &mut obj, &mut ctrl);
        assert_eq!(ctrl.byte(0), 1);
    }

    #[test]
    fn fan_out_skips_null_target() {
        let calls = RefCell::new(0);
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 {
            *calls.borrow_mut() += 1;
            0
        };
        let mut obj = Obj::new(None);
        let mut hub = Obj::new(None);
        fan_out_to_target(&mut seam, &mut obj, &mut hub, None);
        assert_eq!(*calls.borrow(), 0);
    }
}
