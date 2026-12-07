// WV-D3 continuation: one routine (0x0066e7b0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const NPC_SEX: u32 = 0x0054_a930;
pub const NPC_FACE: u32 = 0x0055_4cb0;
pub const MORPH_LOAD: u32 = 0x0058_e230;
pub const FACEGEN_GET: u32 = 0x0058_ef50;
pub const FACEGEN_COUNT: u32 = 0x0058_f2a0;
pub const MORPH_VALUE: u32 = 0x0058_f320;
pub const GROUP_ADD_SLIDER: u32 = 0x0066_c8c0;
pub const TILE_CALL: u32 = 0x00bf_11a0;
pub const GROUP_MOVE: u32 = 0x0066_d6c0;
pub const FACE_CALL_A: u32 = 0x0066_d910;
pub const FACE_CALL_B: u32 = 0x0066_bad0;

/// One slider definition row: (group, label id, range kind).
/// Range kind 0 = the premise global range, 1 = (-2, 2),
/// 2 = the premise global minimum with the alternate premise
/// maximum, 3 = empty (no label).
const SHAPES: [(i64, i64, u8); 55] = [
    (12, 0x00f6_4278, 0), (12, 0x00f6_4284, 0), (12, 0x00f6_4290, 0),
    (16, 0x00f6_429c, 0), (16, 0x00f6_42a8, 0), (20, 0, 3),
    (16, 0x00f6_42c0, 0), (20, 0, 3), (18, 0x00f6_42d8, 0),
    (18, 0x00f6_42e4, 0), (20, 0, 3), (18, 0x00f6_42fc, 0),
    (20, 0, 3), (18, 0x00f6_4314, 0), (20, 0, 3),
    (13, 0x00f6_432c, 0), (13, 0x00f6_4308, 0), (20, 0, 3),
    (13, 0x00f6_4344, 0), (20, 0, 3), (20, 0, 3),
    (10, 0x00f6_4368, 1), (20, 0, 3), (10, 0x00f6_42b4, 1),
    (11, 0x00f6_4308, 0), (11, 0x00f6_4314, 0), (11, 0x00f6_4374, 0),
    (17, 0x00f6_42f0, 0), (17, 0x00f6_4320, 0), (17, 0x00f6_4380, 0),
    (17, 0x00f6_42c0, 0), (20, 0, 3), (20, 0, 3),
    (20, 0, 3), (20, 0, 3), (15, 0x00f6_43b0, 0),
    (20, 0, 3), (20, 0, 3), (20, 0, 3),
    (15, 0x00f6_43e0, 0), (20, 0, 3), (14, 0x00f6_43f8, 0),
    (20, 0, 3), (14, 0x00f6_432c, 0), (14, 0x00f6_4410, 0),
    (14, 0x00f6_441c, 0), (20, 0, 3), (14, 0x00f6_4434, 0),
    (20, 0, 3), (14, 0x00f6_4440, 2), (20, 0, 3),
    (20, 0, 3), (20, 0, 3), (14, 0x00f6_4464, 2),
    (20, 0, 3),
];

const COLORS: [(i64, u8); 32] = [
    (0, 3), (0, 3), (0, 3), (0x00f6_3b94, 0),
    (0, 3), (0x00f6_44b8, 0), (0x00f6_3b34, 0), (0, 3),
    (0x00f6_4230, 0), (0x00f6_3ba0, 0), (0, 3), (0, 3),
    (0, 3), (0, 3), (0, 3), (0, 3),
    (0, 3), (0, 3), (0x00f6_3f0c, 0), (0, 3),
    (0, 3), (0, 3), (0x00f6_3bb8, 0), (0, 3),
    (0, 3), (0, 3), (0, 3), (0x00f6_3b70, 0),
    (0x00f6_447c, 0), (0x00f6_4590, 0), (0x00f6_459c, 0), (0x00f6_45a8, 0),
];

const COLOR_ORDER: [usize; 12] = [29, 28, 30, 31, 8, 9, 18, 27, 22, 5, 6, 3];

fn range_of(kind: u8, glob_min: f32, glob_max: f32, alt_max: f32) -> (f32, f32) {
    match kind {
        0 => (glob_min, glob_max),
        1 => (-2.0, 2.0),
        2 => (glob_min, alt_max),
        _ => (0.0, 0.0),
    }
}

fn clamp(value: f32, minimum: f32, maximum: f32) -> f32 {
    value.min(maximum).max(minimum)
}

/// 0x0066e7b0 - build the face-customisation sliders: the two
/// definition tables above are the canon's static data (label
/// ids are the string addresses; the ranges reference premise
/// global floats). Take the npc (this word at +0xd8), its race
/// (word at +0x110) and sex (0x0054a930); the morph set is the
/// race's male set (word at +0x458) when the sex is 0, else the
/// female set (word at +0x3f8). Load the morphs (0x0058e230
/// with (the set, the npc's face call 0x00554cb0 result, the
/// local morph slot, 0, 0.0)). For each index below the face
/// generator's count (0x0058ef50 then 0x0058f2a0 with (0, 0),
/// re-evaluated per iteration as written): when the shape's
/// group is below 20 and it has a label, read the morph value
/// (0x0058f320 with (morphs, 0, 0, index)), clamp it to the
/// shape's range, and add the slider to that group (0x0066c8c0
/// with (label, 0x21, (int)(scale * minimum), (int)(scale *
/// maximum), (int)(scale * clamped), the premise id)); when
/// the slider has a tile (word at +0x00), call it (0x00bf11a0
/// with (0x1009, the premise id, true)); store the index in the
/// slider's word at +0x08. Then the twelve colour sliders in
/// the fixed order above run the same shape with (morphs, 1, 0,
/// index), group 19 and kind 0x22. Then two retry loops call
/// the group move (0x0066d6c0 with (10, 19, false), then (19,
/// 20, true)), each repeating while it succeeds and the retry
/// counter (post-incremented, as written) is below 3. Finally
/// the flags word at +0xec: bit 8 runs the first face call
/// (0x0066d910 with (1, 1, false)) and clears; bit 9 runs the
/// second (0x0066bad0) and clears.
#[allow(clippy::too_many_arguments)]
pub fn und_66e7b0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    npcs: &mut [Obj],
    races: &[Obj],
    morphs_obj: &mut Obj,
    facegen: &mut Obj,
    groups: &mut [Obj],
    sliders: &mut [Obj],
    tiles: &mut [Obj],
    glob_min: f32,
    glob_max: f32,
    alt_max: f32,
    scale: f32,
    slider_id_arg: i64,
    tile_id_arg: i64,
) {
    let npc = this.word(0xd8) as i64;
    let race = npcs[(npc - 1) as usize].word(0x110) as i64;
    let sex = seam_call(seam, NPC_SEX, &mut npcs[(npc - 1) as usize], &[]);
    let morph_set = if sex == 0 {
        races[(race - 1) as usize].word(0x458) as i64
    } else {
        races[(race - 1) as usize].word(0x3f8) as i64
    };
    let face = seam_call(seam, NPC_FACE, &mut npcs[(npc - 1) as usize], &[]);
    seam_call(seam, MORPH_LOAD, heap, &[morph_set, face, 0, 0, 0]);
    let mut index = 0i64;
    loop {
        let gen = seam_call(seam, FACEGEN_GET, heap, &[]);
        let count = if gen != 0 {
            seam_call(seam, FACEGEN_COUNT, facegen, &[0, 0])
        } else {
            0
        };
        if index >= count {
            break;
        }
        let (group, label, kind) = SHAPES[index as usize];
        if group < 20 && label != 0 {
            let (minimum, maximum) = range_of(kind, glob_min, glob_max, alt_max);
            let raw = f32::from_bits(seam_call(seam, MORPH_VALUE, morphs_obj, &[0, 0, index]) as u32);
            let clamped = clamp(raw, minimum, maximum);
            let slider = seam_call(seam, GROUP_ADD_SLIDER, &mut groups[group as usize], &[
                label, 0x21,
                (scale * minimum) as i64,
                (scale * maximum) as i64,
                (scale * clamped) as i64,
                slider_id_arg,
            ]);
            if slider != 0 {
                let tile = sliders[(slider - 1) as usize].word(0x00) as i64;
                if tile != 0 {
                    seam_call(seam, TILE_CALL, &mut tiles[(tile - 1) as usize], &[0x1009, tile_id_arg, 1]);
                }
                sliders[(slider - 1) as usize].set_word(0x08, index as u32);
            }
        }
        index += 1;
    }
    for &ci in COLOR_ORDER.iter() {
        let (label, kind) = COLORS[ci];
        let (minimum, maximum) = range_of(kind, glob_min, glob_max, alt_max);
        let raw = f32::from_bits(seam_call(seam, MORPH_VALUE, morphs_obj, &[1, 0, ci as i64]) as u32);
        let value = clamp(raw, minimum, maximum);
        let slider = seam_call(seam, GROUP_ADD_SLIDER, &mut groups[19], &[
            label, 0x22,
            (scale * minimum) as i64,
            (scale * maximum) as i64,
            (scale * value) as i64,
            slider_id_arg,
        ]);
        if slider != 0 {
            let tile = sliders[(slider - 1) as usize].word(0x00) as i64;
            if tile != 0 {
                seam_call(seam, TILE_CALL, &mut tiles[(tile - 1) as usize], &[0x1009, tile_id_arg, 1]);
            }
            sliders[(slider - 1) as usize].set_word(0x08, ci as u32);
        }
    }
    let mut retry = 0i64;
    loop {
        let ok = seam_call(seam, GROUP_MOVE, heap, &[10, 19, 0]);
        if ok == 0 {
            break;
        }
        let old = retry;
        retry += 1;
        if old >= 3 {
            break;
        }
    }
    let mut retry = 0i64;
    loop {
        let ok = seam_call(seam, GROUP_MOVE, heap, &[19, 20, 1]);
        if ok == 0 {
            break;
        }
        let old = retry;
        retry += 1;
        if old >= 3 {
            break;
        }
    }
    let mut flags = this.word(0xec);
    if (flags >> 8) & 1 != 0 {
        seam_call(seam, FACE_CALL_A, heap, &[1, 1, 0]);
        flags &= !0x100;
    }
    if (flags >> 9) & 1 != 0 {
        seam_call(seam, FACE_CALL_B, heap, &[]);
        flags &= !0x200;
    }
    this.set_word(0xec, flags);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_len() {
        assert_eq!(SHAPES.len(), 55);
        assert_eq!(COLORS.len(), 32);
        assert_eq!(SHAPES[21], (10, 0x00f6_4368, 1));
        assert_eq!(SHAPES[49], (14, 0x00f6_4440, 2));
    }
}
