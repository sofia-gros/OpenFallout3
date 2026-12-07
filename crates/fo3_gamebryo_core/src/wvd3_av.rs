// WV-D3 continuation: two routines (0x0078dda0, 0x00727fb0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// List refresh under lock.
pub const LOCK_ACQUIRE: u32 = 0x0040_9a80;
pub const REF_DISTANCE: u32 = 0x004e_dbf0;
pub const LIST_ADD: u32 = 0x0078_bd90;
pub const LIST_FINISH: u32 = 0x0078_c970;
/// Shake sampling.
pub const MGR_UPDATE: u32 = 0x0082_64c0;

/// 0x0078dda0 - refresh the nearby-reference list: acquire the
/// lock (0x00409a80 with 0, on the lock block - a premise here,
/// since it sits beyond this model's block), zero the count
/// word (at +0x150) and the fifty reference slots (at +0x88).
/// Release the lock (its inline trace: decrement the depth word
/// at +0x04; when it reaches zero, clear the owner word). Then
/// walk the data array (premise; size word at +0x24): the
/// current reference is replaced whenever an entry passes its
/// valid virtual (byte offset 0x190); whenever a current
/// reference exists, measure its distance to the player
/// (0x004edbf0 with (player, 0, 0)) and, when below the premise
/// threshold, add it (0x0078bd90). Note the current reference
/// persists across iterations, so the check repeats. Finish
/// with the close-out call (0x0078c970).
pub fn und_78dda0(
    seam: Seam,
    list: &mut Obj,
    lock: &mut Obj,
    refs: &mut [Obj],
    array: &[i64],
    player: &mut Obj,
    player_id: i64,
    threshold: f32,
) {
    seam_call(seam, LOCK_ACQUIRE, lock, &[0]);
    list.set_word(0x150, 0);
    for i in 0..50usize {
        list.set_word(0x88 + i * 4, 0);
    }
    let depth = lock.word(0x04).wrapping_sub(1);
    lock.set_word(0x04, depth);
    if depth == 0 {
        lock.set_word(0x00, 0);
    }
    let size = list.word(0x24) as i64;
    let mut current = 0i64;
    let mut i = 0i64;
    while i < size {
        let r = array[i as usize];
        i += 1;
        if r != 0 && vdispatch(seam, &mut refs[(r - 1) as usize], 0x190, &[]) != 0 {
            current = r;
        }
        if current != 0 {
            let d = seam_call(seam, REF_DISTANCE, &mut refs[(current - 1) as usize], &[player_id, 0, 0]);
            let _ = player;
            if f32::from_bits(d as u32) < threshold {
                seam_call(seam, LIST_ADD, list, &[current]);
            }
        }
    }
    seam_call(seam, LIST_FINISH, list, &[]);
}

/// 3x3 matrix inverse (row-major), per the canon's inline body:
/// the adjugate, the determinant from the first row, false when
/// |det| <= 1e-6, otherwise scale by 1/det.
fn mat_inverse(m: &[f32; 9], inv: &mut [f32; 9]) -> bool {
    inv[0] = m[4] * m[8] - m[5] * m[7];
    inv[1] = m[2] * m[7] - m[1] * m[8];
    inv[2] = m[1] * m[5] - m[2] * m[4];
    inv[3] = m[5] * m[6] - m[3] * m[8];
    inv[4] = m[0] * m[8] - m[2] * m[6];
    inv[5] = m[2] * m[3] - m[0] * m[5];
    inv[6] = m[3] * m[7] - m[4] * m[6];
    inv[7] = m[1] * m[6] - m[0] * m[7];
    inv[8] = m[0] * m[4] - m[1] * m[3];
    let det = m[0] * inv[0] + m[1] * inv[3] + m[2] * inv[6];
    if det.abs() <= 1e-6 {
        return false;
    }
    let inv_det = 1.0 / det;
    for v in inv.iter_mut() {
        *v *= inv_det;
    }
    true
}

/// Inverse by value; the zero matrix when there is no inverse.
fn mat_inverse_or_zero(m: &[f32; 9]) -> [f32; 9] {
    let mut inv = [0.0f32; 9];
    if !mat_inverse(m, &mut inv) {
        return [0.0; 9];
    }
    inv
}

/// 3x3 matrix product (this * b), per the canon's inline body.
fn mat_mul(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut p = [0.0f32; 9];
    for col in 0..3 {
        for row in 0..3 {
            p[col * 3 + row] =
                a[row] * b[col * 3] + a[3 + row] * b[col * 3 + 1] + a[6 + row] * b[col * 3 + 2];
        }
    }
    p
}

/// 0x00727fb0 - sample the shake state: when the manager exists
/// and both globals (strength at the block's float +0x34c,
/// duration at +0x350) are non-zero: push the initial update
/// (the manager's inner value, premise) through the update call
/// (0x008264c0); save the manager's matrix (premise); push the
/// update with the argument value; write the product
/// inverse(saved) * current matrix (premise) to the output. The
/// duration decreases by the premise tick delta: below zero both
/// globals zero out; below the limit setting, return
/// duration * strength / resolved limit. Otherwise (manager
/// missing or a global zero) any non-zero global is zeroed.
/// Returns the strength global.
#[allow(clippy::too_many_arguments)]
pub fn und_727fb0(
    seam: Seam,
    globals: &mut Obj,
    manager: Option<&mut Obj>,
    value: f32,
    inner_value: f32,
    saved_matrix: [f32; 9],
    current_matrix: [f32; 9],
    output: &mut [f32; 9],
    tick_delta: f32,
    limit_value: f32,
    resolved_limit: f32,
) -> f32 {
    let mut g34c = globals.f32_at(0x34c);
    let mut g350 = globals.f32_at(0x350);
    if let Some(mgr) = manager {
        if g34c != 0.0 && g350 != 0.0 {
            seam_call(seam, MGR_UPDATE, mgr, &[inner_value.to_bits() as i64]);
            seam_call(seam, MGR_UPDATE, mgr, &[value.to_bits() as i64]);
            *output = mat_mul(&mat_inverse_or_zero(&saved_matrix), &current_matrix);
            g350 -= tick_delta;
            globals.set_f32(0x350, g350);
            if g350 < 0.0 {
                globals.set_f32(0x350, 0.0);
                globals.set_f32(0x34c, 0.0);
            } else if g350 < limit_value {
                return g350 * g34c / resolved_limit;
            }
            return globals.f32_at(0x34c);
        }
    }
    if g350 != 0.0 || g34c != 0.0 {
        globals.set_f32(0x350, 0.0);
        globals.set_f32(0x34c, 0.0);
    }
    globals.f32_at(0x34c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_identity() {
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let inv = mat_inverse_or_zero(&id);
        assert_eq!(inv, id);
        assert_eq!(mat_mul(&id, &id), id);
    }
}
