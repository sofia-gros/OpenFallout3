// WV-D3 bundle B batch 32 (part 2): the large projectile
// contact processing 0x007bf200 alone.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const EVENT_CALL9: u32 = 0x004c_2700;
pub const FALLOFF_CALL9: u32 = 0x0058_3800;
pub const NOTIFY_CALL9: u32 = 0x0051_8df0;
pub const BASE_CALL9: u32 = 0x007b_bba0;
pub const SOUND_CALL9: u32 = 0x0077_93c0;
pub const GATE_CALL9: u32 = 0x007b_dea0;
pub const HIT_INIT9: u32 = 0x007c_3280;
pub const HIT_CALL9: u32 = 0x007c_32d0;
pub const HIT_APPLY9: u32 = 0x0071_c930;
pub const SCENE_CALL9: u32 = 0x0076_ff40;
pub const SCENE_CALL10: u32 = 0x008d_7b90;
pub const SCENE_CALL11: u32 = 0x0082_64c0;
pub const PAIR_CALL9: u32 = 0x004c_3880;
pub const PAIR_CALL10: u32 = 0x0061_9e70;
pub const PAIR_CALL11: u32 = 0x0069_6fd0;
pub const TOUCH_CALL9: u32 = 0x006f_6f70;
pub const PROBE_CALL9: u32 = 0x0058_27f0;
pub const SIBLING_CALL9: u32 = 0x007b_bb40;
pub const FLAGS_CALL9: u32 = 0x004a_4bc0;
pub const APPLY_S9: u32 = 0xFFFF_01ed;

/// Premises for 0x007bf200.
pub struct CtxF200 {
    pub player: i64,
    pub self_pos: [f32; 3],
    pub self_subject: i64,
    pub sound_id: i64,
    pub setting_limit: f32,
    pub hit14: f32,
}

/// One premise contact for 0x007bf200: the contact object id,
/// its object id, and the strength value after the strength
/// computation (a premise of the strength setter).
pub struct ContactF200 {
    pub contact: i64,
    pub object: i64,
    pub strength_after: f32,
}

/// 0x007bf200 - process the contact list: this byte at +0xce
/// sets first. The list at +0x9c (the shared list model) is
/// walked: a contact is skipped when it or its object
/// (premise word offset on the contact) is absent, its byte
/// at a premise offset (b6) is set, or its object's word at
/// +0x08 has bit 23 or bit 11. The distance between this
/// position (premise) and the object's position (premise per
/// object; both read through the virtual at byte offset
/// 0x1f4) is computed for real. The strength starts at this
/// float at +0x8c with its setter applied (the value after is
/// a premise per contact). The sound radius (this float at
/// +0x90): when positive, the distance passes the falloff
/// call (0x00583800, float bits); else it becomes 1.0. When
/// the distance is positive, the object passes its virtual at
/// 0x100 and is the premise player: the owner (this word at
/// +0x1c) event word (premise offset +0x6c) fires the event
/// call (0x004c2700 with (the event, the distance bits, 0)).
/// When the strength is not positive, skip. When the
/// contact's b5 byte is set, the object runs its virtual at
/// 0x164 with this virtual at 0x168 result. The actor is the
/// object when its virtual at 0x100 passes: it runs its touch
/// call (0x006f6f70). The subject is this premise subject id.
/// The notify call (0x00518df0 with (the subject, the object
/// marker at +0x40, 0x80)) runs; then with this word at +0xd8
/// (else the owner id) and 0x100. The distance becomes the
/// base call (0x007bbba0, float bits) times the strength. When
/// the object's bit 23 is set and this word at +0xc0 is the
/// player, the sound call (0x007793c0 with (10, the premise
/// sound id, 0)) runs. With an actor: the gate call
/// (0x007bdea0 with (this position, the actor)) failing skips;
/// the hit block (premise object) initializes (0x007c3280),
/// the source is this word at +0xc0 when it passes its
/// virtual at 0x100 else 0, the hit call (0x007c32d0 with
/// (the source, the actor, this, the distance bits)) and the
/// actor's apply (0x0071c930 with the hit) run. When the actor
/// is the player and the strength exceeds the premise setting
/// limit, the pair chain (0x004c3880 twice with premise
/// pairs, 0x00619e70, 0x00696fd0) runs. The effect (the
/// owner's word at +0x58): when present and (the source object
/// passes its virtual or this word at +0xd4 is set): with a
/// caster word, its apply (modelled seam with (the effect
/// marker, the actor marker at +0x8c, 1.0, 0)) runs on the
/// caster object, else on the source object. When the actor's
/// virtual at 0x22c with 0 fails: the owner flags (0x004a4bc0
/// result's word at +0x14) bit 2, or bit 3 with the probe
/// (0x005827f0 with (the actor marker at +0x9c, the hit field
/// as int - premise)) passing, triggers the sibling
/// (0x007bbb40 with (the actor, the strength bits)) on this.
/// When the virtual at 0x22c passes: the scene is the player's
/// scene call (0x0076ff40 with 0) for the player, else the
/// actor's virtual at 0x1d0; the scene calls (0x008d7b90 with
/// (1, 1, 0, 1) and 0x008264c0 with a zeroed block) run.
/// Without an actor, the object runs its virtual at 0x144
/// with (the distance bits, 0).
#[allow(clippy::too_many_arguments)]
pub fn und_7bf200(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    objs: &mut [Obj],
    nodes: &[Obj],
    contacts: &[ContactF200],
    positions: &[[f32; 3]],
    head: usize,
    hit: i64,
    ctx: &CtxF200,
) {
    this.set_byte(0xce, 1);
    let owner = this.word(0x1c) as i64;
    let mut node = head;
    let mut ci = 0usize;
    while node != 0 {
        let next = nodes[node - 1].word(0x04) as usize;
        let item = nodes[node - 1].word(0x00) as i64;
        if next == 0 && item == 0 {
            break;
        }
        node = next;
        if item == 0 || ci >= contacts.len() {
            ci += 1;
            continue;
        }
        let c = &contacts[ci];
        ci += 1;
        let contact = c.contact;
        let object = c.object;
        if contact == 0 || object == 0 {
            continue;
        }
        if objs[(contact - 1) as usize].byte(0x06) != 0 {
            continue;
        }
        let ow = objs[(object - 1) as usize].word(0x08);
        if (ow >> 23) & 1 != 0 || (ow >> 11) & 1 != 0 {
            continue;
        }
        vdispatch(seam, this, 0x1f4, &[]);
        vdispatch(seam, &mut objs[(object - 1) as usize], 0x1f4, &[]);
        let op = positions[(object - 1) as usize];
        let delta = [
            op[0] - ctx.self_pos[0],
            op[1] - ctx.self_pos[1],
            op[2] - ctx.self_pos[2],
        ];
        let mut dist = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        let strength = c.strength_after;
        let sound_radius = this.f32_at(0x90);
        if sound_radius > 0.0 {
            let db = seam_call(
                seam,
                FALLOFF_CALL9,
                heap,
                &[sound_radius.to_bits() as i64, dist.to_bits() as i64],
            );
            dist = f32::from_bits(db as u32);
        } else {
            dist = 1.0;
        }
        if dist > 0.0
            && vdispatch(seam, &mut objs[(object - 1) as usize], 0x100, &[]) != 0
            && object == ctx.player
        {
            let event = objs[(owner - 1) as usize].word(0x6c) as i64;
            if event != 0 {
                seam_call(seam, EVENT_CALL9, heap, &[event, dist.to_bits() as i64, 0]);
            }
        }
        if !(strength > 0.0) {
            continue;
        }
        if objs[(contact - 1) as usize].byte(0x05) != 0 {
            let arg = vdispatch(seam, this, 0x168, &[]);
            vdispatch(seam, &mut objs[(object - 1) as usize], 0x164, &[arg]);
        }
        let actor = if vdispatch(seam, &mut objs[(object - 1) as usize], 0x100, &[]) != 0 {
            object
        } else {
            0
        };
        if actor != 0 {
            seam_call(seam, TOUCH_CALL9, &mut objs[(actor - 1) as usize], &[]);
        }
        seam_call(seam, NOTIFY_CALL9, heap, &[ctx.self_subject, object, 0x80]);
        let d8 = this.word(0xd8) as i64;
        if d8 != 0 {
            seam_call(seam, NOTIFY_CALL9, heap, &[d8, object, 0x100]);
        } else {
            seam_call(seam, NOTIFY_CALL9, heap, &[owner, object, 0x100]);
        }
        let bb = seam_call(seam, BASE_CALL9, heap, &[]);
        dist = f32::from_bits(bb as u32) * strength;
        let c0 = this.word(0xc0) as i64;
        if (ow >> 23) & 1 != 0 && c0 == ctx.player {
            seam_call(seam, SOUND_CALL9, heap, &[10, ctx.sound_id, 0]);
        }
        if actor != 0 {
            if seam_call(seam, GATE_CALL9, heap, &[actor]) == 0 {
                continue;
            }
            seam_call(seam, HIT_INIT9, &mut objs[(hit - 1) as usize], &[]);
            let source = if c0 != 0
                && vdispatch(seam, &mut objs[(c0 - 1) as usize], 0x100, &[]) != 0
            {
                c0
            } else {
                0
            };
            seam_call(
                seam,
                HIT_CALL9,
                &mut objs[(hit - 1) as usize],
                &[source, actor, dist.to_bits() as i64],
            );
            seam_call(seam, HIT_APPLY9, &mut objs[(actor - 1) as usize], &[hit]);
            if actor == ctx.player && strength > ctx.setting_limit {
                seam_call(seam, PAIR_CALL9, heap, &[strength.to_bits() as i64, 1]);
                seam_call(seam, PAIR_CALL9, heap, &[strength.to_bits() as i64, 2]);
                seam_call(seam, PAIR_CALL10, heap, &[]);
                seam_call(seam, PAIR_CALL11, heap, &[]);
            }
            let effect = objs[(owner - 1) as usize].word(0x58) as i64;
            let d4 = this.word(0xd4) as i64;
            if effect != 0
                && ((c0 != 0 && vdispatch(seam, &mut objs[(c0 - 1) as usize], 0x100, &[]) != 0)
                    || d4 != 0)
            {
                if d4 != 0 {
                    seam_call(seam, APPLY_S9, &mut objs[(d4 - 1) as usize], &[effect, actor]);
                } else {
                    seam_call(seam, APPLY_S9, &mut objs[(c0 - 1) as usize], &[effect, actor]);
                }
            }
            if vdispatch(seam, &mut objs[(actor - 1) as usize], 0x22c, &[0]) == 0 {
                let fl = seam_call(seam, FLAGS_CALL9, &mut objs[(owner - 1) as usize], &[]);
                let fw = objs[(fl - 1) as usize].word(0x14);
                if (fw >> 2) & 1 != 0
                    || ((fw >> 3) & 1 != 0
                        && seam_call(seam, PROBE_CALL9, heap, &[actor, ctx.hit14 as i64]) != 0)
                {
                    seam_call(
                        seam,
                        SIBLING_CALL9,
                        this,
                        &[actor, strength.to_bits() as i64],
                    );
                }
            }
            if vdispatch(seam, &mut objs[(actor - 1) as usize], 0x22c, &[0]) != 0 {
                let scene = if actor == ctx.player {
                    seam_call(seam, SCENE_CALL9, &mut objs[(actor - 1) as usize], &[0])
                } else {
                    vdispatch(seam, &mut objs[(actor - 1) as usize], 0x1d0, &[])
                };
                seam_call(seam, SCENE_CALL10, heap, &[scene, 1, 1, 0, 1]);
                seam_call(seam, SCENE_CALL11, &mut objs[(scene - 1) as usize], &[0]);
            }
        } else {
            vdispatch(
                seam,
                &mut objs[(object - 1) as usize],
                0x144,
                &[dist.to_bits() as i64, 0],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let ctx = CtxF200 {
            player: 0,
            self_pos: [0.0; 3],
            self_subject: 0,
            sound_id: 0,
            setting_limit: 0.0,
            hit14: 0.0,
        };
        und_7bf200(&mut seam, &mut this, &mut Obj::new(None), &mut [], &[], &[], &[], 0, 1, &ctx);
        assert_eq!(this.byte(0xce), 1);
    }
}
