// WV-D3 continuation: four range-loop routines (0x0078e230,
// 0x0078e270, 0x0078e2b0, 0x0078dd20). In all of them the
// per-actor check is the virtual at byte offset 0x100, and the
// actor pointer arrays are premises (element id at index i).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const CHECK_VT: usize = 0x100;
pub const STEP_A: u32 = 0x0072_3100;
pub const STEP_B: u32 = 0x004e_6c50;
pub const STEP_C: u32 = 0x0072_2620;

/// Shared walk: for i in begin..end over the premise array, when
/// the actor exists and its check virtual passes, run the step.
fn walk(seam: Seam, actors: &mut [Obj], array: &[i64], begin: i64, end: i64, step: u32, arg: Option<i64>) {
    let mut i = begin;
    while i < end {
        let id = array[i as usize];
        i += 1;
        if id == 0 {
            continue;
        }
        let a = &mut actors[(id - 1) as usize];
        if vdispatch(seam, a, CHECK_VT, &[]) != 0 {
            match arg {
                Some(v) => {
                    seam_call(seam, step, a, &[v]);
                }
                None => {
                    seam_call(seam, step, a, &[]);
                }
            }
        }
    }
}

/// 0x0078e230 - for each actor in the range (begin word at
/// +0x14, end word at +0x24) whose check passes, run the step
/// call (0x00723100) with argument 0.
pub fn und_78e230(seam: Seam, list: &Obj, actors: &mut [Obj], array: &[i64]) {
    walk(
        seam,
        actors,
        array,
        list.word(0x14) as i64,
        list.word(0x24) as i64,
        STEP_A,
        Some(0),
    );
}

/// 0x0078e270 - the same range walk (begin +0x14, end +0x24)
/// with the step call 0x004e6c50 and no argument.
pub fn und_78e270(seam: Seam, list: &Obj, actors: &mut [Obj], array: &[i64]) {
    walk(
        seam,
        actors,
        array,
        list.word(0x14) as i64,
        list.word(0x24) as i64,
        STEP_B,
        None,
    );
}

/// 0x0078e2b0 - for each object in the range (first word at
/// +0x14, end word at +0x24) whose check passes, run the check
/// on its link object (word at +0x60).
pub fn und_78e2b0(seam: Seam, list: &Obj, objs: &mut [Obj], array: &[i64]) {
    let mut i = list.word(0x14) as i64;
    let end = list.word(0x24) as i64;
    while i < end {
        let id = array[i as usize];
        i += 1;
        if id == 0 {
            continue;
        }
        if vdispatch(seam, &mut objs[(id - 1) as usize], CHECK_VT, &[]) != 0 {
            let link = objs[(id - 1) as usize].word(0x60) as i64;
            if link != 0 {
                vdispatch(seam, &mut objs[(link - 1) as usize], CHECK_VT, &[]);
            }
        }
    }
}

/// 0x0078dd20 - two walks over the actor array (premise): first
/// indices 0..count (count word at +0x20), then start..end
/// (words at +0x18 / +0x24); each actor whose check passes runs
/// the step call (0x00722620). Finally, when the global actor
/// exists, it runs the step unconditionally.
pub fn und_78dd20(
    seam: Seam,
    list: &Obj,
    actors: &mut [Obj],
    array: &[i64],
    global_actor: Option<&mut Obj>,
) {
    walk(seam, actors, array, 0, list.word(0x20) as i64, STEP_C, None);
    walk(
        seam,
        actors,
        array,
        list.word(0x18) as i64,
        list.word(0x24) as i64,
        STEP_C,
        None,
    );
    if let Some(g) = global_actor {
        seam_call(seam, STEP_C, g, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_range() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let list = Obj::new(None);
        let mut actors: Vec<Obj> = Vec::new();
        und_78e230(&mut seam, &list, &mut actors, &[]);
    }
}
