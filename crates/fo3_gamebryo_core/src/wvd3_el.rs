// WV-D3 bundle B batch 38: six routines (0x00953550,
// 0x009535d0, 0x00953630, 0x00953850, 0x00954840, 0x00954b60).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const GROW_CALL18: u32 = 0x0090_1f10;
pub const CB_S18: u32 = 0xFFFF_01ff;
pub const NOTIFY_S18: u32 = 0xFFFF_0200;
pub const STRING_S18: u32 = 0xFFFF_0201;

/// 0x00953550 - append the pair and fire the callbacks: the
/// items array (modelled state: a pair vector and a capacity)
/// grows (0x00901f10 with 8) when full; the pair appends;
/// each premise callback runs with (a, b, true, its data)
/// (modelled seam).
pub fn und_953550(
    seam: Seam,
    heap: &mut Obj,
    items: &mut Vec<[i64; 2]>,
    capacity: &mut i64,
    a: i64,
    b: i64,
    callbacks: &[i64],
) {
    if items.len() as i64 == (*capacity & 0x3fff_ffff) {
        seam_call(seam, GROW_CALL18, heap, &[8]);
        *capacity += 8;
    }
    items.push([a, b]);
    for &data in callbacks {
        seam_call(seam, CB_S18, heap, &[a, b, 1, data]);
    }
}

/// 0x009535d0 - push both values onto the two arrays
/// (modelled state vectors; the push-backs are folded into
/// the pushes).
pub fn und_9535d0(first: &mut Vec<i64>, second: &mut Vec<i64>, a: i64, b: i64) {
    first.push(a);
    second.push(b);
}

/// 0x00953630 - notify over the elements: for each element
/// (premise inner ids, in order): with an inner, the notify
/// (modelled seam - a function-pointer call in the source)
/// runs with (the argument's field word (premise), the
/// inner's words at +0x38 and +0x3c).
pub fn und_953630(
    seam: Seam,
    heap: &mut Obj,
    objs: &[Obj],
    elements: &[i64],
    arg_field: i64,
) {
    for &inner in elements {
        if inner != 0 {
            let f38 = objs[(inner - 1) as usize].word(0x38) as i64;
            let f3c = objs[(inner - 1) as usize].word(0x3c) as i64;
            seam_call(seam, NOTIFY_S18, heap, &[arg_field, f38, f3c]);
        }
    }
}

/// 0x00953850 - append a new string: the string object is a
/// premise fresh id (its construction from the text is a
/// modelled seam) and is pushed onto the modelled vector.
pub fn und_953850(seam: Seam, heap: &mut Obj, strings: &mut Vec<i64>, fresh: i64) {
    seam_call(seam, STRING_S18, heap, &[fresh]);
    strings.push(fresh);
}

/// 0x00954840 - add the value uniquely: when the modelled
/// array already contains it, return; when full, grow
/// (0x00901f10 with 4); append.
pub fn und_954840(
    seam: Seam,
    heap: &mut Obj,
    items: &mut Vec<i64>,
    capacity: &mut i64,
    value: i64,
) {
    if items.contains(&value) {
        return;
    }
    if items.len() as i64 == (*capacity & 0x3fff_ffff) {
        seam_call(seam, GROW_CALL18, heap, &[4]);
        *capacity += 4;
    }
    items.push(value);
}

/// 0x00954b60 - the random float: the premise global state
/// updates as (12345 minus state times 0x3E39B193, wrapping)
/// masked to 0x7FFFFFFF; the result is the new state as a
/// float times the premise constant.
pub fn und_954b60(state: &mut u32, scale: f32) -> f32 {
    let value = 12345u32
        .wrapping_sub(state.wrapping_mul(0x3E39_B193))
        & 0x7FFF_FFFF;
    *state = value;
    (value as f32) * scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_step() {
        let mut s = 0u32;
        let r = und_954b60(&mut s, 1.0);
        assert_eq!(s, 12345);
        assert_eq!(r, 12345.0);
    }
}
