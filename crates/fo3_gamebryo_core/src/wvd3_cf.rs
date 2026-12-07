// WV-D3 continuation: two routines (0x0072fdc0, 0x00676b70).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const PLAYER_SET_MODE: u32 = 0x0077_5430;
pub const ACTOR_CALL_A3: u32 = 0x006f_8ce0;
pub const ACTOR_CALL_B3: u32 = 0x0071_f3c0;
pub const SCENE_LOAD: u32 = 0x0042_9eb0;
pub const SCENE_INIT: u32 = 0x0047_9030;
pub const SCENE_UPDATE: u32 = 0x0082_64c0;
pub const SCENE_CONTROLLER: u32 = 0x0082_5200;
pub const CTRL_SET_TIME: u32 = 0x0045_c7f0;
pub const SEQ_START: u32 = 0x008a_ecd0;
pub const SCENE_TICK: u32 = 0x0083_7ec0;
pub const ROOT_TEST: u32 = 0x00ae_32a0;
pub const ROOT_ADJUST: u32 = 0x00ae_3160;
pub const CTOR_A: u32 = 0x0067_5c10;
pub const CTOR_B: u32 = 0x0067_4eb0;
pub const CTOR_C: u32 = 0x0067_6a80;
pub const SCENE_SET_SCALE: u32 = 0xFFFF_014d;
pub const SCENE_SET_POS: u32 = 0xFFFF_014e;
pub const SCENE_ROTATE: u32 = 0xFFFF_014f;
pub const LOOKUP_SEQ: u32 = 0xFFFF_0150;
pub const CAST_CTRL: u32 = 0xFFFF_0151;
pub const CTRL_UPDATE: u32 = 0xFFFF_0152;
pub const SCENE_RADIUS: u32 = 0xFFFF_0153;
pub const SCENE_CLONE: u32 = 0xFFFF_0154;
pub const ROOT_ATTACH: u32 = 0xFFFF_0155;
pub const ADD_EARLY: u32 = 0xFFFF_014c;
/// Append-at-end add (distinct from AddEarly), modelled seam.
pub const ADD: u32 = 0xFFFF_0302;
/// The trailing texture load call (0x00675030).
pub const LOAD_TEXTURES: u32 = 0x0067_5030;
/// Final sweep: per-control Update / Activate, modelled seams.
pub const CONTROL_UPDATE_M: u32 = 0xFFFF_0303;
pub const CONTROL_ACTIVATE_M: u32 = 0xFFFF_0304;

/// 0x0072fdc0 - start the actor's timed state: set the state
/// word (+0x3dc) to 6 and the counter (+0x3e4) to 0; when the
/// value float (+0x3e0) is not positive, set it to 1.0. The old
/// mode starts true; when the actor is the player, read the
/// player's mode (premise flag) and, when it was off, set it
/// (0x00775430 with false). Run the actor calls 0x006f8ce0 and
/// 0x0071f3c0 (with (1.0, 1.0)). When the old mode was off, set
/// the player's mode again (0x00775430 with true).
pub fn und_72fdc0(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    player: &mut Obj,
    actor_id: i64,
    player_id: i64,
    player_mode: bool,
) {
    this.set_word(0x3dc, 6);
    this.set_word(0x3e4, 0);
    if this.f32_at(0x3e0) <= 0.0 {
        this.set_f32(0x3e0, 1.0);
    }
    let mut old = true;
    if actor_id == player_id {
        old = player_mode;
        if !old {
            seam_call(seam, PLAYER_SET_MODE, player, &[0]);
        }
    }
    seam_call(seam, ACTOR_CALL_A3, actor, &[]);
    seam_call(seam, ACTOR_CALL_B3, actor, &[1.0f32.to_bits() as i64, 1.0f32.to_bits() as i64]);
    if !old {
        seam_call(seam, PLAYER_SET_MODE, player, &[1]);
    }
}

/// 0x00676b70 - build the terminal menu: load the scene through
/// the loader (0x00429eb0 with (the premise scene name id, 0, 1,
/// 0, 0, 0)) into the state object's scene slot (word at +0x00,
/// premise layout), initialise it (0x00479030), set its scale
/// (0.05), position (0, 0, the premise height) and rotation
/// (pi/2 about x) (modelled seams), update it (0x008264c0) and
/// advance the state clock (its time float at +0x04 grows by
/// the premise delta). Take the scene's controller (0x00825200
/// with the premise type id); when it exists and its named
/// sequence (modelled lookup with the premise name id) exists:
/// set the controller time (0x0045c7f0 with 0.0), start the
/// sequence (0x008aecd0 with (0, true, 1.0, 0.0, 0, 0)), set the
/// controller flags word (at +0x00, premise layout) bit 3, and
/// set the sequence's float at +0x48 to the float minimum.
/// Tick the scene (0x00837ec0). Walk the controller chain (next
/// word at +0x04, premise layout): the first controller passing
/// the cast (modelled seam with the premise type id) is updated
/// (modelled seam) and the walk stops. Update the scene again
/// and take its radius (modelled seam); the distance is radius
/// * 20. When the root's test (0x00ae32a0 with the scene's
/// clone at that distance, modelled seam) fails: create a light
/// (the premise fresh id): its word at +0xa8 grows by 3, its
/// position (premise layout at +0xb0) is (0, 0, 0), its diffuse
/// (at +0xc0) is the premise grey on all channels, its ambient
/// (at +0xd0) is (distance, 0, 0), its intensity (float at
/// +0xe0) is 1.0; update it (0x008264c0), attach it to the root
/// (modelled seam with true) and adjust it (0x00ae3160 with
/// false). Attach the scene to the root (modelled seam with
/// true). Then build the control groups: group 0 receives one
/// simple control (constructor seam 0x00675c10 with (the
/// premise callback pair, the premise name id)) in its actions.
/// Groups 1..8 each receive, with index = group + 4 and the
/// group's eight premise name ids: three value controls
/// (constructor seam 0x00674eb0: (callback, name, 0, index),
/// (callback, name, 0, -1), (callback, name, aux name, -1)),
/// two action controls (constructor seam 0x00676a80 with
/// (callback pair, name, index, 2, first value control, third
/// value control)) and two simple controls (0x00675c10), added
/// early to the group's values/actions lists in creation order
/// (modelled seam with (list kind, control id): 0 = values, 1 =
/// actions). Control ids are allocated from the premise base.
/// Groups 1..=6 follow that shape exactly; group 7's actions are
/// appended with Add instead of AddEarly; group 8 interleaves one
/// value control and two action controls per index 5..=11 (all
/// Add, reusing group 7's third value control), then adds its
/// remaining controls (its first simple control uses the callback
/// pair 0x00676360 / 0x00676070). Finally the routine calls
/// 0x00675030 and sweeps all nine groups, Updating every value
/// control and Activating every action control in list order.
#[allow(clippy::too_many_arguments)]
pub fn und_676b70(
    seam: Seam,
    state: &mut Obj,
    loader: &mut Obj,
    root: &mut Obj,
    scenes: &mut [Obj],
    controllers: &mut [Obj],
    sequences: &mut [Obj],
    groups: &mut [Obj],
    heap: &mut Obj,
    light_obj: &mut Obj,
    scene_name: i64,
    height: f32,
    delta: f32,
    ctrl_type: i64,
    seq_name: i64,
    cast_type: i64,
    grey: f32,
    group0_name: i64,
    names: &[[i64; 8]],
    names8: &[i64; 26],
    mut next_id: i64,
    light_id: i64,
) {
    let scene = seam_call(seam, SCENE_LOAD, loader, &[scene_name, 0, 1, 0, 0, 0]);
    state.set_word(0x00, scene as u32);
    seam_call(seam, SCENE_INIT, heap, &[scene]);
    let s = &mut scenes[(scene - 1) as usize];
    seam_call(seam, SCENE_SET_SCALE, s, &[0.05f32.to_bits() as i64]);
    seam_call(seam, SCENE_SET_POS, s, &[0, 0, height.to_bits() as i64]);
    seam_call(seam, SCENE_ROTATE, s, &[1.57079637f32.to_bits() as i64, 1.0f32.to_bits() as i64, 0, 0]);
    seam_call(seam, SCENE_UPDATE, s, &[0]);
    let t = state.f32_at(0x04) + delta;
    state.set_f32(0x04, t);
    let mut controller = seam_call(seam, SCENE_CONTROLLER, s, &[ctrl_type]);
    if controller != 0 {
        let seq = seam_call(seam, LOOKUP_SEQ, &mut controllers[(controller - 1) as usize], &[seq_name]);
        if seq != 0 {
            seam_call(seam, CTRL_SET_TIME, &mut controllers[(controller - 1) as usize], &[0]);
            seam_call(seam, SEQ_START, &mut sequences[(seq - 1) as usize], &[0, 1, 1.0f32.to_bits() as i64, 0, 0, 0]);
            let f = controllers[(controller - 1) as usize].word(0x00) | 8;
            controllers[(controller - 1) as usize].set_word(0x00, f);
            sequences[(seq - 1) as usize].set_f32(0x48, -3.402823466e38f32);
        }
    }
    seam_call(seam, SCENE_TICK, heap, &[scene]);
    while controller != 0 {
        let cast = seam_call(seam, CAST_CTRL, heap, &[controller, cast_type]);
        if cast != 0 {
            seam_call(seam, CTRL_UPDATE, &mut controllers[(controller - 1) as usize], &[0]);
            break;
        }
        controller = controllers[(controller - 1) as usize].word(0x04) as i64;
    }
    seam_call(seam, SCENE_UPDATE, &mut scenes[(scene - 1) as usize], &[0]);
    let radius = f32::from_bits(seam_call(seam, SCENE_RADIUS, &mut scenes[(scene - 1) as usize], &[]) as u32);
    let distance = radius * 20.0;
    let clone = seam_call(seam, SCENE_CLONE, &mut scenes[(scene - 1) as usize], &[distance.to_bits() as i64]);
    if seam_call(seam, ROOT_TEST, root, &[clone]) == 0 {
        let light = light_id;
        let w = light_obj.word(0xa8) + 3;
        light_obj.set_word(0xa8, w);
        light_obj.set_f32(0xb0, 0.0);
        light_obj.set_f32(0xb4, 0.0);
        light_obj.set_f32(0xb8, 0.0);
        light_obj.set_f32(0xc0, grey);
        light_obj.set_f32(0xc4, grey);
        light_obj.set_f32(0xc8, grey);
        light_obj.set_f32(0xd0, distance);
        light_obj.set_f32(0xd4, 0.0);
        light_obj.set_f32(0xd8, 0.0);
        light_obj.set_f32(0xe0, 1.0);
        seam_call(seam, SCENE_UPDATE, light_obj, &[0]);
        seam_call(seam, ROOT_ATTACH, root, &[light, 1]);
        seam_call(seam, ROOT_ADJUST, root, &[light, 0]);
    }
    seam_call(seam, ROOT_ATTACH, root, &[scene, 1]);
    // Per-group list sizes, for the final Update/Activate sweep.
    let mut values_count = [0i64; 9];
    let mut actions_count = [0i64; 9];
    // group 0
    let c = next_id;
    next_id += 1;
    seam_call(seam, CTOR_A, heap, &[c, 0x0067_6a20, 0x0067_6010, group0_name]);
    seam_call(seam, ADD_EARLY, &mut groups[0], &[1, c]);
    actions_count[0] += 1;
    let mut group7_control2: i64 = 0;
    for g in 1..=7usize {
        let index = (g + 4) as i64;
        let n = &names[g - 1];
        let b0 = next_id;
        seam_call(seam, CTOR_B, heap, &[b0, 0x0067_5d90, n[0], 0, index]);
        next_id += 1;
        let b1 = next_id;
        seam_call(seam, CTOR_B, heap, &[b1, 0x0067_5de0, n[1], 0, -1]);
        next_id += 1;
        let b2 = next_id;
        seam_call(seam, CTOR_B, heap, &[b2, 0x0067_5e50, n[2], n[3], -1]);
        next_id += 1;
        let c0 = next_id;
        seam_call(seam, CTOR_C, heap, &[c0, 0x0067_6880, 0x0067_5f10, n[4], index, 2, b0, b2]);
        next_id += 1;
        let c1 = next_id;
        seam_call(seam, CTOR_C, heap, &[c1, 0x0067_6940, 0x0067_5f80, n[5], index, 2, b0, b2]);
        next_id += 1;
        let a0 = next_id;
        seam_call(seam, CTOR_A, heap, &[a0, 0x0067_6a20, 0x0067_6010, n[6]]);
        next_id += 1;
        let a1 = next_id;
        seam_call(seam, CTOR_A, heap, &[a1, 0x0067_6a50, 0x0067_6040, n[7]]);
        next_id += 1;
        if g == 7 {
            group7_control2 = b2;
        }
        let grp = &mut groups[g];
        for ctl in [b0, b1, b2] {
            seam_call(seam, ADD_EARLY, grp, &[0, ctl]);
            values_count[g] += 1;
        }
        // Group 7's actions are appended with Add, not AddEarly.
        let add_op = if g == 7 { ADD } else { ADD_EARLY };
        for ctl in [c0, c1, a0, a1] {
            seam_call(seam, add_op, grp, &[1, ctl]);
            actions_count[g] += 1;
        }
    }
    // Group 8 has its own structure: for each index 5..=11 it creates
    // one value control and two action controls (appended with Add,
    // reusing group 7's third value control), then the remaining
    // controls; its first simple control uses a different callback
    // pair (0x00676360 / 0x00676070). names8 layout: per index, the
    // value/action/action name ids (21), then the trailing five name
    // ids (value, value, value aux, simple, simple).
    for k in 0..7i64 {
        let index = k + 5;
        let n = &names8[(k as usize) * 3..];
        let b0 = next_id;
        seam_call(seam, CTOR_B, heap, &[b0, 0x0067_5d90, n[0], 0, index]);
        next_id += 1;
        seam_call(seam, ADD, &mut groups[8], &[0, b0]);
        values_count[8] += 1;
        let c0 = next_id;
        seam_call(seam, CTOR_C, heap, &[c0, 0x0067_6880, 0x0067_5f10, n[1], index, 2, b0, group7_control2]);
        next_id += 1;
        seam_call(seam, ADD, &mut groups[8], &[1, c0]);
        actions_count[8] += 1;
        let c1 = next_id;
        seam_call(seam, CTOR_C, heap, &[c1, 0x0067_6940, 0x0067_5f80, n[2], index, 2, b0, group7_control2]);
        next_id += 1;
        seam_call(seam, ADD, &mut groups[8], &[1, c1]);
        actions_count[8] += 1;
    }
    let b1 = next_id;
    seam_call(seam, CTOR_B, heap, &[b1, 0x0067_5de0, names8[21], 0, -1]);
    next_id += 1;
    seam_call(seam, ADD, &mut groups[8], &[0, b1]);
    values_count[8] += 1;
    let b2 = next_id;
    seam_call(seam, CTOR_B, heap, &[b2, 0x0067_5e50, names8[22], names8[23], -1]);
    next_id += 1;
    seam_call(seam, ADD, &mut groups[8], &[0, b2]);
    values_count[8] += 1;
    let a0 = next_id;
    seam_call(seam, CTOR_A, heap, &[a0, 0x0067_6360, 0x0067_6070, names8[24]]);
    next_id += 1;
    seam_call(seam, ADD, &mut groups[8], &[1, a0]);
    actions_count[8] += 1;
    let a1 = next_id;
    seam_call(seam, CTOR_A, heap, &[a1, 0x0067_6a50, 0x0067_6040, names8[25]]);
    next_id += 1;
    seam_call(seam, ADD, &mut groups[8], &[1, a1]);
    actions_count[8] += 1;
    // Trailing call, then for every group: Update each value control
    // and Activate each action control, in list order.
    seam_call(seam, LOAD_TEXTURES, heap, &[]);
    for g in 0..9usize {
        for j in 0..values_count[g] {
            seam_call(seam, CONTROL_UPDATE_M, &mut groups[g], &[0, j]);
        }
        for j in 0..actions_count[g] {
            seam_call(seam, CONTROL_ACTIVATE_M, &mut groups[g], &[1, j]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fdc0_defaults() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut actor = Obj::new(None);
        let mut player = Obj::new(None);
        und_72fdc0(&mut seam, &mut this, &mut actor, &mut player, 1, 2, false);
        assert_eq!(this.word(0x3dc), 6);
        assert_eq!(this.f32_at(0x3e0), 1.0);
    }
}
