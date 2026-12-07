// WV-D3 bundle A continued: four small routines (0x0078c060,
// 0x0072c3a0, 0x0073cdd0, 0x0072fe50).

use crate::wvd_model::{seam_call, Obj, Seam};

/// The visitor's per-item callback (named seam).
pub const VISIT_ITEM: u32 = 0xFFFF_00fd;
/// Rng fetch / next and the vector normalise.
pub const RNG_GET: u32 = 0x0044_a2d0;
pub const RNG_NEXT: u32 = 0x0086_c4b0;
pub const VEC_NORMALISE: u32 = 0x0046_8d00;
/// The list-add condition and the list insert.
pub const ADD_CONDITION: u32 = 0x004e_74a0;
pub const LIST_INSERT: u32 = 0x0049_fac0;
/// Package run helpers.
pub const ACTOR_STEP: u32 = 0x006f_8ce0;
pub const ACTOR_APPLY: u32 = 0x0071_f3c0;
pub const PLAYER_TOGGLE: u32 = 0x0077_5430;

/// 0x0078c060 - visit a slice of the owner's items: the start
/// index is the premise first table at the visitor's index word
/// (+0x04); iterate i from first[idx] to the premise stop: skip
/// null items and items whose flags word (modelled at +0x00) has
/// bit 21; visit the rest (named seam).
pub fn und_78c060(seam: Seam, visitor: &mut Obj, items: &[Obj], first: &[i64], stop: i64, array: &[i64]) {
    let idx = visitor.word(0x04) as i64;
    let mut i = first[idx as usize];
    while i < stop {
        let item_id = array[i as usize];
        if item_id != 0 {
            let item = &items[(item_id - 1) as usize];
            if (item.word(0x00) >> 21) & 1 == 0 {
                seam_call(seam, VISIT_ITEM, visitor, &[item_id]);
            }
        }
        i += 1;
    }
}

/// One random fraction: fetch the generator (0x0044a2d0), take
/// its next value (0x0086c4b0 with -1) as an unsigned, and scale
/// by the premise double constant, as a float.
fn random_fraction(seam: Seam, rng: &mut Obj, scale_const: f64) -> f32 {
    seam_call(seam, RNG_GET, rng, &[]);
    let value = seam_call(seam, RNG_NEXT, rng, &[-1]) as u32;
    ((value as f32) as f64 * scale_const) as f32
}

/// 0x0072c3a0 - build a random offset vector: draw two fractions
/// (and a third when include_z is set, else z stays 0.0) into the
/// output vector; normalise it in place (0x00468d00); draw another
/// fraction; scale = (range_a + range_b) * fraction, raised to
/// range_b when below it; the output becomes output * scale +
/// center. The vector is three floats in the output block at
/// +0x00/+0x04/+0x08.
pub fn und_72c3a0(
    seam: Seam,
    rng: &mut Obj,
    output: &mut Obj,
    center: [f32; 3],
    range_a: f32,
    range_b: f32,
    include_z: bool,
    scale_const: f64,
) {
    let r0 = random_fraction(seam, rng, scale_const);
    let r1 = random_fraction(seam, rng, scale_const);
    let r2 = if include_z { random_fraction(seam, rng, scale_const) } else { 0.0 };
    output.set_word(0x00, r0.to_bits());
    output.set_word(0x04, r1.to_bits());
    output.set_word(0x08, r2.to_bits());
    seam_call(seam, VEC_NORMALISE, output, &[]);
    let random_scale = random_fraction(seam, rng, scale_const);
    let mut scale = (range_a + range_b) * random_scale;
    if scale < range_b {
        scale = range_b;
    }
    for i in 0..3 {
        let v = output.f32_at(4 * i) * scale + center[i];
        output.set_word(4 * i, v.to_bits());
    }
}

/// 0x0073cdd0 - maybe add a reference to the global list: a null
/// reference returns false; when its flags word (+0x00) has bit 5
/// or bit 14, return false; when its sub-object (word at +0x1c)
/// has a word at +0x04 other than 0x1c, return false; when the
/// condition (0x004e74a0) holds, add the reference to the list
/// (0x0049fac0). Always returns false.
pub fn und_73cdd0(seam: Seam, list: &mut Obj, subs: &[Obj], ref_id: i64, flags: i64, sub_id: i64) -> bool {
    if ref_id == 0 {
        return false;
    }
    if (flags >> 5) & 1 != 0 {
        return false;
    }
    if (flags >> 14) & 1 != 0 {
        return false;
    }
    if subs[(sub_id - 1) as usize].word(0x04) != 0x1c {
        return false;
    }
    if seam_call(seam, ADD_CONDITION, list, &[]) != 0 {
        seam_call(seam, LIST_INSERT, list, &[ref_id]);
    }
    false
}

/// 0x0072fe50 - run a package on an actor: set the state word
/// (+0x3dc) to 5 and the word at +0x3e4 to 0; when the float at
/// +0x3e0 is at most zero, set it to 1.0. A flag starts true; when
/// the actor is the player premise: the flag becomes the player's
/// byte at +0x5a8, and when it is false, toggle the player off
/// (0x00775430 with 0). Step the actor (0x006f8ce0) and apply
/// (0x0071f3c0 with (1.0, 1.0)). When the flag is false, toggle
/// the player back on (0x00775430 with 1).
pub fn und_72fe50(seam: Seam, package: &mut Obj, actor: &mut Obj, player: &mut Obj, is_player: bool) {
    package.set_word(0x3dc, 5);
    package.set_word(0x3e4, 0);
    if package.f32_at(0x3e0) <= 0.0 {
        package.set_word(0x3e0, 1.0f32.to_bits());
    }
    let mut b = true;
    if is_player {
        b = player.byte(0x5a8) != 0;
        if !b {
            seam_call(seam, PLAYER_TOGGLE, player, &[0]);
        }
    }
    seam_call(seam, ACTOR_STEP, actor, &[]);
    seam_call(seam, ACTOR_APPLY, actor, &[1.0f32.to_bits() as i64, 1.0f32.to_bits() as i64]);
    if !b {
        seam_call(seam, PLAYER_TOGGLE, player, &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_reject_bits() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut list = Obj::new(None);
        let subs = vec![Obj::new(None)];
        assert!(!und_73cdd0(&mut seam, &mut list, &subs, 1, 1 << 5, 1));
    }
}
