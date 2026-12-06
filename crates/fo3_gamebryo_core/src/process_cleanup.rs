// Group H6: reference cleanup body 0x00736e00.
// Derivation: MAPPING.md section 2.6.
// Named-seam tags (MAPPING section 3): 10=GlobalFlagWrite 11=SetStateAnim.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

/// Inputs for 0x00736e00 supplied by the caller.
pub struct CleanupInputs {
    pub player_token: i64,
    pub link_value: i64,     // value behind the double link, when present
    pub base_token: i64,     // ref's base object token
    pub base_kind: i64,
    pub extra_value: i64,    // ref's extra field
    pub pair: [i64; 2],      // outputs of the 0x005563f0 pair call
    pub global_flag: bool,   // the global toggled inside the flags&1 block
    pub data_number: i64,    // number from the 0x0040ddb0 call
    pub ref_id: i64,
    pub ref_height: i64,
    pub player_flag_byte: u8,
}

/// 0x00736e00: reference cleanup (MAPPING 2.6). Virtual calls on `obj`
/// (self) and `r` (the reference) use the byte offsets named in the
/// canon trace. The base object is modelled on `base_obj`.
pub fn cleanup_reference(
    seam: Seam,
    obj: &mut Obj,
    r: &mut Obj,
    base_obj: &mut Obj,
    inputs: &CleanupInputs,
) {
    let flags = vdispatch(seam, obj, 0x474, &[]) as u32;
    let mut global_flag = inputs.global_flag;
    if vdispatch(seam, r, 0x21c, &[]) == 0 && flags != 0 {
        let target_obj = vdispatch(seam, r, 0x1d0, &[]);
        if target_obj != 0 {
            let bit = flags & 4;
            if (flags & 4) != 0 || (flags & 8) != 0 {
                if vdispatch(seam, r, 0x0c, &[]) != 0 {
                    let link = vdispatch(seam, obj, 0x1b4, &[]);
                    let value = if link != 0 { inputs.link_value } else { 0 };
                    let a = vdispatch(seam, r, 0x1b0, &[0]);
                    if a != 0 {
                        vdispatch(seam, obj, 0x784, &[0]);
                        seam_call(seam, 0x008388a0, r, &[a, value]);
                        vdispatch(seam, r, 0x0e8, &[a]);
                    }
                    let a2 = vdispatch(seam, r, 0x1ac, &[0]);
                    if a2 != 0 {
                        vdispatch(seam, obj, 0x77c, &[0]);
                        vdispatch(seam, obj, 0x78c, &[0]);
                        seam_call(seam, 0x008388a0, r, &[a2, value]);
                        vdispatch(seam, r, 0x0e8, &[a2]);
                    }
                }
                if bit != 0 {
                    seam_call(seam, 0x00530bd0, base_obj, &[]);
                }
                vdispatch(seam, obj, 0x058, &[]);
                seam_call(seam, 0x005563f0, base_obj, &[]);
                seam_call(seam, 0x005564a0, base_obj, &[1, inputs.extra_value, inputs.pair[0], inputs.pair[1]]);
                if inputs.base_kind == 7 {
                    seam_call(seam, 0x00560c20, base_obj, &[]);
                }
            }
            if (flags & 1) != 0 {
                seam_call(seam, 0x00ae1a30, obj, &[target_obj]);
                let mut changed = false;
                if (flags & 2) != 0 && !global_flag {
                    global_flag = true;
                    changed = true;
                    tagged(seam, obj, 10, &[1]);
                }
                seam_call(seam, 0x004f8e60, r, &[]);
                if changed {
                    global_flag = false;
                    tagged(seam, obj, 10, &[0]);
                }
                seam_call(seam, 0x00ae5eb0, obj, &[target_obj]);
                let saved = if vdispatch(seam, r, 0x218, &[]) != 0 { inputs.base_token } else { 0 };
                let obj2 = seam_call(seam, 0x006f7c60, r, &[]);
                if obj2 != 0 {
                    let st = vdispatch(seam, r, 0x22c, &[0]);
                    tagged(seam, r, 11, &[st, 1]);
                }
                if saved != 0 {
                    seam_call(seam, 0x0055ac50, base_obj, &[1]);
                }
                vdispatch(seam, obj, 0x578, &[1, 1, 0]);
                if seam_call(seam, 0x0051dea0, obj, &[]) != 0 && seam_call(seam, 0x00721eb0, r, &[]) != 0 {
                    vdispatch(seam, r, 0x380, &[1, inputs.data_number]);
                } else {
                    seam_call(seam, 0x00722a10, r, &[]);
                }
                let ref_is_player = r.word(0) as i64 == inputs.player_token;
                if ref_is_player && seam_call(seam, 0x00619a80, obj, &[]) != 0 {
                    seam_call(seam, 0x00c24b70, r, &[]);
                } else {
                    let mut form = target_obj;
                    if ref_is_player && inputs.player_flag_byte == 0 {
                        form = seam_call(seam, 0x00434470, r, &[0]);
                    }
                    seam_call(seam, 0x00701b40, r, &[form]);
                    if !ref_is_player {
                        seam_call(seam, 0x00478c40, r, &[target_obj, inputs.ref_id]);
                    }
                }
            }
            if (flags & 16) != 0 {
                seam_call(seam, 0x004ebb30, r, &[inputs.ref_height]);
            }
        }
    }
    let _ = global_flag;
    vdispatch(seam, obj, 0x46c, &[]);
    if r.word(0) as i64 != inputs.player_token {
        seam_call(seam, 0x00766590, r, &[0]);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn cleanup_flags_zero_skips_inner() {
        // flags == 0 -> only the trailing 0x46c dispatch and (non-player)
        // the 0x00766590 call happen; no 0x00ae1a30.
        let seen = RefCell::new(Vec::new());
        let mut seam = |callee: u32, _: &mut Obj, _: &[i64]| -> i64 {
            seen.borrow_mut().push(callee);
            0
        };
        let mut obj = Obj::new(None);
        let mut r = Obj::new(None);
        let mut base = Obj::new(None);
        let inputs = CleanupInputs {
            player_token: 999,
            link_value: 0,
            base_token: 0,
            base_kind: -1,
            extra_value: 0,
            pair: [0, 0],
            global_flag: false,
            data_number: 0,
            ref_id: 0,
            ref_height: 0,
            player_flag_byte: 0,
        };
        cleanup_reference(&mut seam, &mut obj, &mut r, &mut base, &inputs);
        let v = seen.borrow();
        assert!(!v.contains(&0x00ae1a30));
        assert!(v.contains(&0x00766590));
    }
}
