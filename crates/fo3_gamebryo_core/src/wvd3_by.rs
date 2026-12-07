// WV-D3 continuation: two routines (0x00722d80, 0x0072bbc0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const STAGE_LOOKUP: u32 = 0x0050_c4b0;
pub const MESSAGE_SHOW: u32 = 0x0061_b850;
pub const ACTOR_REMOVE_SPELL: u32 = 0x006b_76e0;
pub const ACTOR_RESET: u32 = 0x006b_8190;
pub const PLAYER_REFRESH: u32 = 0x0076_df50;
pub const SPELL_NAME: u32 = 0xFFFF_012e;
pub const ACTOR_SET2: u32 = 0x006f_6f90;
pub const ACTOR_CHECK2: u32 = 0x006f_8d70;
pub const OBJECT_POINT: u32 = 0x007f_0c70;
pub const TARGET_INNER: u32 = 0x004e_8880;
pub const ACTOR_PLACE: u32 = 0x006f_8a70;

/// Premise string ids for 0x00722d80's messages: the four
/// message texts and the two icon paths, plus the combined
/// stage-name text.
pub struct StageStrings {
    pub pain_text: i64,
    pub happy_text: i64,
    pub stage_prefix: i64,
    pub no_stage_text: i64,
    pub pain_icon: i64,
    pub happy_icon: i64,
}

/// 0x00722d80 - react to an actor value change: without a
/// player actor (the actor's player virtual at byte offset
/// 0x35c), return. Take the current value (virtual at byte
/// offset 0x37c with the index). When the actor is the player
/// and the delta is non-zero, refresh the player (0x0076df50).
/// Look both stages up by value (0x0050c4b0 with the float).
/// When the stage changed: remove the old stage's spell (the
/// spell word at stage +0x14) through 0x006b76e0 with (spell,
/// 0, 0); cast the new stage's spell (virtual at byte offset
/// 0x368 with (spell, false)). When the actor is the player:
/// show the pain message (premise ids) when the delta is
/// positive, else the happy message (0x0061b850 with (text, 0,
/// icon, 0, 2.0)); then, when there is a new stage, show the
/// combined stage message with the pain icon, else the
/// no-stage text with the happy icon; finally reset the actor
/// (0x006b8190 with 0.0). The spell's full name is a premise
/// (modelled seam) folded into the combined message id by the
/// caller.
#[allow(clippy::too_many_arguments)]
pub fn und_722d80(
    seam: Seam,
    actor: &mut Obj,
    player: &mut Obj,
    stages: &[Obj],
    heap: &mut Obj,
    actor_value: i64,
    old_value: f32,
    delta: f32,
    is_player_actor: bool,
    strings: &StageStrings,
    combined_text: i64,
) {
    if vdispatch(seam, actor, 0x35c, &[]) == 0 {
        return;
    }
    let value_bits = vdispatch(seam, actor, 0x37c, &[actor_value]);
    let value = f32::from_bits(value_bits as u32);
    if vdispatch(seam, actor, 0x35c, &[]) != 0 && delta != 0.0 {
        seam_call(seam, PLAYER_REFRESH, player, &[]);
    }
    let old_stage = seam_call(seam, STAGE_LOOKUP, heap, &[old_value.to_bits() as i64]);
    let new_stage = seam_call(seam, STAGE_LOOKUP, heap, &[value.to_bits() as i64]);
    if old_stage == new_stage {
        return;
    }
    if old_stage != 0 {
        let spell = stages[(old_stage - 1) as usize].word(0x14) as i64;
        seam_call(seam, ACTOR_REMOVE_SPELL, actor, &[spell, 0, 0]);
    }
    if new_stage != 0 {
        let spell = stages[(new_stage - 1) as usize].word(0x14) as i64;
        vdispatch(seam, actor, 0x368, &[spell, 0]);
    }
    if is_player_actor {
        if delta > 0.0 {
            seam_call(seam, MESSAGE_SHOW, heap, &[strings.pain_text, 0, strings.pain_icon, 0, 2.0f32.to_bits() as i64]);
        } else {
            seam_call(seam, MESSAGE_SHOW, heap, &[strings.happy_text, 0, strings.happy_icon, 0, 2.0f32.to_bits() as i64]);
        }
        if new_stage != 0 {
            let spell = stages[(new_stage - 1) as usize].word(0x14) as i64;
            seam_call(seam, SPELL_NAME, heap, &[spell]);
            seam_call(seam, MESSAGE_SHOW, heap, &[combined_text, 0, strings.pain_icon, 0, 2.0f32.to_bits() as i64]);
        } else {
            seam_call(seam, MESSAGE_SHOW, heap, &[strings.no_stage_text, 0, strings.happy_icon, 0, 2.0f32.to_bits() as i64]);
        }
        seam_call(seam, ACTOR_RESET, actor, &[0]);
    }
}

/// 0x0072bbc0 - engage an actor: take the object (virtual at
/// byte offset 0x278); without one, return. When its type byte
/// (+0x20) is 30, take the object again (as written) as the
/// working object. When there is no target (word at +0x40), set
/// it (virtual at byte offset 0x8c with the actor). Set the
/// actor's flag (0x006f6f90 with true). The timer float
/// (+0x2d8) grows by the premise delta. Notify (virtual at byte
/// offset 0x34c with (actor, 0x201, true)). When the actor
/// check (0x006f8d70) passes: set the state (virtual at byte
/// offset 0x118 with true); compute the point through the
/// working object (0x007f0c70 with the actor - the canon calls
/// this through the working object even when it is null, which
/// is not modelled here); when the actor's place call
/// (0x006f8a70 with (point, the target's item word at +0x3c,
/// the target's inner call 0x004e8880 result, 0.0, 0)) passes,
/// store the point into the position floats at +0xfc.
pub fn und_72bbc0(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    objects: &mut [Obj],
    targets: &mut [Obj],
    actor_id: i64,
    delta: f32,
    point: [f32; 3],
) {
    let initial = vdispatch(seam, this, 0x278, &[]);
    if initial == 0 {
        return;
    }
    let mut object = 0i64;
    if objects[(initial - 1) as usize].byte(0x20) == 30 {
        object = vdispatch(seam, this, 0x278, &[]);
    }
    if this.word(0x40) == 0 {
        vdispatch(seam, this, 0x8c, &[actor_id]);
    }
    seam_call(seam, ACTOR_SET2, actor, &[1]);
    let timer = this.f32_at(0x2d8) + delta;
    this.set_f32(0x2d8, timer);
    vdispatch(seam, this, 0x34c, &[actor_id, 0x201, 1]);
    if seam_call(seam, ACTOR_CHECK2, actor, &[]) != 0 {
        vdispatch(seam, this, 0x118, &[1]);
        if object != 0 {
            seam_call(seam, OBJECT_POINT, &mut objects[(object - 1) as usize], &[actor_id]);
        }
        let target = this.word(0x40) as i64;
        if target != 0 {
            let t = &mut targets[(target - 1) as usize];
            let item = t.word(0x3c) as i64;
            let inner = seam_call(seam, TARGET_INNER, t, &[]);
            let pt: Vec<i64> = point.iter().map(|v| v.to_bits() as i64).collect();
            let mut args = pt.clone();
            args.extend([item, inner, 0, 0]);
            if seam_call(seam, ACTOR_PLACE, actor, &args) != 0 {
                this.set_f32(0xfc, point[0]);
                this.set_f32(0x100, point[1]);
                this.set_f32(0x104, point[2]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bbc0_no_object() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut actor = Obj::new(None);
        let mut objects: Vec<Obj> = Vec::new();
        let mut targets: Vec<Obj> = Vec::new();
        und_72bbc0(&mut seam, &mut this, &mut actor, &mut objects, &mut targets, 1, 0.1, [0.0; 3]);
    }
}
