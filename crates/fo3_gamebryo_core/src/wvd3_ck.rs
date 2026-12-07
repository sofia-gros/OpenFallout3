// WV-D3 continuation: one routine (0x0073e030).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const SRC_REQUEST: u32 = 0x006f_6de0;
pub const SRC_RENEW: u32 = 0x004e_8ab0;
pub const SRC_CHECK: u32 = 0x006f_8d70;
pub const SRC_APPLY_A: u32 = 0x0071_a460;
pub const REQ_DONE: u32 = 0x0047_fd30;
pub const RELEASE_REQ: u32 = 0x0086_ba60;
pub const DATA_KIND2: u32 = 0x005a_d6e0;
pub const DATA_RADIUS: u32 = 0x004a_0890;
pub const CTX_COUNT: u32 = 0x005a_3d30;
pub const CTX_RANGE: u32 = 0x005a_6550;
pub const CTX_ARG_A: u32 = 0x005a_53d0;
pub const CTX_ARG_B: u32 = 0x005a_52a0;
pub const CTX_ARG_C: u32 = 0x005a_5140;
pub const STATE_READY2: u32 = 0x005a_49a0;
pub const PKG_CHOSEN: u32 = 0x005a_cd80;
pub const OBJ_INNER: u32 = 0x0040_bd70;
pub const OBJ_CHECK5: u32 = 0x004e_66c0;
pub const FORM_CALL_A2: u32 = 0x0055_5db0;
pub const FORM_CALL_B2: u32 = 0x0054_f680;
pub const SRC_CLEAR2: u32 = 0x006f_8cf0;
pub const SRC_DIST: u32 = 0x004e_dbf0;
pub const SRC_APPLY_B: u32 = 0x006f_8a70;
pub const OTHER_CALL: u32 = 0x006f_4d30;
pub const QUEUE_REMOVE: u32 = 0x0042_1610;
pub const VALID_OWNER_S: u32 = 0xFFFF_0172;
pub const HAS_FLAG_S: u32 = 0xFFFF_0174;

// Premise member layout for the object pool in this routine:
// queue next +0x30, queue item +0x34, owner +0x38, pending
// +0x3c, target +0x40, changed byte +0x44, form +0x48,
// flag-data pointer +0x4c. Context: data +0x00, package +0x04.
// Request: owner handle +0x00, index +0x04, id +0x08, actor
// +0x0c. State: mode word +0x00. Flag data: flags word +0x00.

fn vec_len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

#[allow(clippy::too_many_arguments)]
fn apply_request(
    seam: Seam,
    this: &mut Obj,
    source: &mut Obj,
    objs: &mut [Obj],
    contexts: &mut [Obj],
    packages: &mut [Obj],
    requests: &[Obj],
    owner_values: &[i64],
    positions: &[[f32; 3]],
    context: i64,
    package: i64,
    request: i64,
    chosen: i64,
    reference_id: i64,
    source_id: i64,
) {
    let mut request_owner = 0i64;
    let handle = requests[(request - 1) as usize].word(0x00) as i64;
    if handle != 0 {
        request_owner = owner_values[handle as usize];
    }
    if chosen != 0 && seam_call(seam, OBJ_CHECK5, &mut objs[(chosen - 1) as usize], &[]) != 0 {
        let index = requests[(request - 1) as usize].word(0x04) as i64;
        let count = seam_call(seam, CTX_COUNT, &mut contexts[(context - 1) as usize], &[]);
        seam_call(seam, SRC_APPLY_A, source, &[index, request_owner, chosen, count, reference_id]);
    } else {
        if handle != 0 {
            request_owner = owner_values[handle as usize];
        }
        let mut point: Option<[f32; 3]> = None;
        if package != 0 {
            let mut obj = seam_call(seam, PKG_CHOSEN, &mut packages[(package - 1) as usize], &[]);
            if obj == 0 {
                obj = this.word(0x40) as i64;
            }
            if obj != 0 {
                let form = objs[(obj - 1) as usize].word(0x48) as i64;
                if form == 0x0107_1660 || form == 0x0107_1664 {
                    point = Some(positions[(obj - 1) as usize]);
                }
            }
        }
        let index = requests[(request - 1) as usize].word(0x04) as i64;
        let count = seam_call(seam, CTX_COUNT, &mut contexts[(context - 1) as usize], &[]);
        let mut args = vec![index, request_owner, count];
        match point {
            Some(p) => {
                args.push(1);
                for v in p.iter() {
                    args.push(v.to_bits() as i64);
                }
            }
            None => args.push(0),
        }
        args.push(0);
        vdispatch(seam, source, 0x3c8, &args);
        let _ = source_id;
    }
}

/// 0x0073e030 - process the source's request (virtual slots
/// are named by byte offset in the canon file and used as
/// such): take the context (this virtual 0x278); without one,
/// return false. Take the source's request (0x006f6de0);
/// without one: when the owner is invalid (modelled seam),
/// clear the source (this virtual 0x08c), re-check, and when
/// still invalid mark it (this virtual 0x284 with (source, 1)),
/// run the finish step (this virtual 0x290 with the source
/// when the source check 0x006f8d70 fails) and return false;
/// when the pending member (+0x3c) names this source as its
/// actor, renew the request (0x004e8ab0 with (pending id, 0)).
/// Follow mode: when the owner member (+0x38) exists, passes
/// its virtual 0x100 and is not the source: follow is set; the
/// state of the owner's queue-next object (word at +0x30;
/// virtual 0x228) must satisfy: when the owner is not the
/// player and (there is no state, or its mode word is not 1
/// and it is not ready (0x005a49a0)), reset (this virtual 0x280
/// with 0) and return false. Positions: the first slot copies
/// the source's position (premise positions); in follow mode
/// the second slot is source minus owner position and the
/// first slot is overwritten with it, as written. The follow
/// distance: the context data's radius (0x004a0890; the
/// context's data word is at +0x00), defaulting to 200 when not
/// positive; the full radius for the player, the premise flag
/// distance when the source's flag data (word at +0x4c) has
/// flag bit 0, else radius times the premise scale. When the
/// context has a package (word at +0x04) and its virtual 0x13c
/// (with (source, 0, the premise float, 0)) passes: in
/// non-follow mode, apply the request (see the helper: the
/// chosen object is the package's (0x005acd80) or the target
/// member; the apply call 0x0071a460 or this-source virtual
/// 0x3c8), clear the changed byte (+0x44), finish the request
/// (0x0047fd30) and release it (0x0086ba60); when the data kind
/// (0x005ad6e0, evaluated per comparison as written) is 12 or
/// in [19, 23], drain the queue (members at +0x30/+0x34;
/// removal 0x00421610): each pending item is taken, its actor
/// notified (this virtual 0x12c), renewed, released, and
/// applied the same way, then finished and released; the
/// notify flag drops when this state (virtual 0x228) has its
/// flag (modelled seam); the source's form is called through
/// 0x00555db0 (when the source virtual 0x218 passes) or
/// 0x0054f680 (when 0x21c passes); set this virtual 0x118 with
/// 1. Mark the source (this virtual 0x284) and run the finish
/// step; return false. In follow mode, when the first
/// position's length is within the distance and the second
/// position's length check (computed twice, as written)
/// passes: mark the source; when the owner's queue-next object
/// has a context (its virtual 0x278): mark it too, and when
/// its state is ready (0x005a49a0): run its virtual 0x230, run
/// the owner's call (0x006f4d30) when its check (0x006f8d70)
/// passes, set this virtual 0x118 with 1, run this virtual
/// 0x024 with (source, 0) and return false. Then the finish
/// step; return false. When the package test fails: take the
/// range (0x005a6550 with (source, 0)); when the owner is the
/// player, clear the source (0x006f8cf0) and return false; when
/// there is no owner, it fails its virtual 0x100, or the
/// source's distance call (0x004edbf0 with (owner, 0, 0))
/// exceeds the range: apply through the source (0x006f8a70
/// with the context's three argument calls - 0x005a53d0 with
/// (the second position, the source), 0x005a52a0 and
/// 0x005a5140 with the source - the range and 0). Return false.
#[allow(clippy::too_many_arguments)]
pub fn und_73e030(
    seam: Seam,
    this: &mut Obj,
    source: &mut Obj,
    objs: &mut [Obj],
    contexts: &mut [Obj],
    datas: &mut [Obj],
    packages: &mut [Obj],
    requests: &mut [Obj],
    states: &mut [Obj],
    forms: &mut [Obj],
    heap: &mut Obj,
    owner_values: &[i64],
    positions: &[[f32; 3]],
    source_id: i64,
    player_id: i64,
    flag_distance: f32,
    radius_scale: f32,
    range_float_bits: i64,
) -> bool {
    let context = vdispatch(seam, this, 0x278, &[]);
    if context == 0 {
        return false;
    }
    let mut request = seam_call(seam, SRC_REQUEST, source, &[]);
    if request == 0 {
        if seam_call(seam, VALID_OWNER_S, this, &[source_id]) == 0 {
            vdispatch(seam, this, 0x08c, &[source_id]);
            if seam_call(seam, VALID_OWNER_S, this, &[source_id]) == 0 {
                vdispatch(seam, this, 0x284, &[source_id, 1]);
                if seam_call(seam, SRC_CHECK, source, &[]) == 0 {
                    vdispatch(seam, this, 0x290, &[source_id]);
                }
                return false;
            }
        }
        let pending = this.word(0x3c) as i64;
        if pending != 0 && requests[(pending - 1) as usize].word(0x0c) as i64 == source_id {
            let pid = requests[(pending - 1) as usize].word(0x08) as i64;
            request = seam_call(seam, SRC_RENEW, source, &[pid, 0]);
        }
    }
    let owner = this.word(0x38) as i64;
    let mut follow = false;
    if owner != 0
        && vdispatch(seam, &mut objs[(owner - 1) as usize], 0x100, &[]) != 0
        && owner != source_id
    {
        follow = true;
        let qn = objs[(owner - 1) as usize].word(0x30) as i64;
        let state = if qn != 0 {
            vdispatch(seam, &mut objs[(qn - 1) as usize], 0x228, &[])
        } else {
            0
        };
        if owner != player_id
            && (state == 0
                || (states[(state - 1) as usize].word(0x00) != 1
                    && seam_call(seam, STATE_READY2, &mut states[(state - 1) as usize], &[]) == 0))
        {
            vdispatch(seam, this, 0x280, &[0]);
            return false;
        }
    }
    let mut positions0 = positions[(source_id - 1) as usize];
    let mut positions1 = [0.0f32; 3];
    if follow {
        let sp = positions[(source_id - 1) as usize];
        let op = positions[(owner - 1) as usize];
        positions1 = [sp[0] - op[0], sp[1] - op[1], sp[2] - op[2]];
        positions0 = positions1;
    }
    let mut distance = 0.0f32;
    if follow {
        let data = contexts[(context - 1) as usize].word(0x00) as i64;
        let mut radius = seam_call(seam, DATA_RADIUS, &mut datas[(data - 1) as usize], &[]);
        if radius <= 0 {
            radius = 200;
        }
        if owner == player_id {
            distance = radius as f32;
        } else {
            let flag_data = objs[(source_id - 1) as usize].word(0x4c) as i64;
            if flag_data != 0 && objs[(flag_data - 1) as usize].word(0x00) & 1 != 0 {
                distance = flag_distance;
            } else {
                distance = radius as f32 * radius_scale;
            }
        }
    }
    let package = contexts[(context - 1) as usize].word(0x04) as i64;
    if package != 0
        && vdispatch(seam, &mut contexts[(context - 1) as usize], 0x13c, &[source_id, 0, range_float_bits, 0]) != 0
    {
        if !follow {
            if request != 0 {
                let mut request_owner = 0i64;
                let handle = requests[(request - 1) as usize].word(0x00) as i64;
                if handle != 0 {
                    request_owner = owner_values[handle as usize];
                }
                let mut reference_id = 0i64;
                if request_owner != 0 {
                    let inner = seam_call(seam, OBJ_INNER, &mut objs[(request_owner - 1) as usize], &[]);
                    if inner != 0 {
                        reference_id = inner;
                    }
                }
                let mut chosen = seam_call(seam, PKG_CHOSEN, &mut packages[(package - 1) as usize], &[]);
                if chosen == 0 {
                    chosen = this.word(0x40) as i64;
                }
                apply_request(seam, this, source, objs, contexts, packages, requests, owner_values, positions, context, package, request, chosen, reference_id, source_id);
                this.set_byte(0x44, 0);
                seam_call(seam, REQ_DONE, &mut requests[(request - 1) as usize], &[]);
                seam_call(seam, RELEASE_REQ, heap, &[request]);
                let data = contexts[(context - 1) as usize].word(0x00) as i64;
                let kind = seam_call(seam, DATA_KIND2, &mut datas[(data - 1) as usize], &[]);
                let drain = kind == 12
                    || (seam_call(seam, DATA_KIND2, &mut datas[(data - 1) as usize], &[]) >= 19
                        && seam_call(seam, DATA_KIND2, &mut datas[(data - 1) as usize], &[]) <= 23);
                if drain {
                    while this.word(0x30) != 0 || this.word(0x34) != 0 {
                        let pending = this.word(0x34) as i64;
                        this.set_word(0x3c, pending as u32);
                        seam_call(seam, QUEUE_REMOVE, this, &[pending]);
                        if pending != 0 {
                            let pactor = requests[(pending - 1) as usize].word(0x0c) as i64;
                            vdispatch(seam, this, 0x12c, &[pactor]);
                            let pid = requests[(pending - 1) as usize].word(0x08) as i64;
                            let next = seam_call(seam, SRC_RENEW, source, &[pid, 0]);
                            seam_call(seam, RELEASE_REQ, heap, &[pending]);
                            this.set_word(0x3c, 0);
                            if next != 0 {
                                apply_request(seam, this, source, objs, contexts, packages, requests, owner_values, positions, context, package, next, chosen, reference_id, source_id);
                                seam_call(seam, REQ_DONE, &mut requests[(next - 1) as usize], &[]);
                                seam_call(seam, RELEASE_REQ, heap, &[next]);
                            }
                        } else {
                            this.set_word(0x3c, 0);
                        }
                    }
                    let mut notify = true;
                    let st = vdispatch(seam, this, 0x228, &[]);
                    if st != 0 && seam_call(seam, HAS_FLAG_S, &mut states[(st - 1) as usize], &[]) != 0 {
                        notify = false;
                    }
                    let form = objs[(source_id - 1) as usize].word(0x48) as i64;
                    if vdispatch(seam, source, 0x218, &[]) != 0 {
                        if form != 0 {
                            seam_call(seam, FORM_CALL_A2, &mut forms[(form - 1) as usize], &[source_id, 1, notify as i64, 0, 1]);
                        }
                    } else if vdispatch(seam, source, 0x21c, &[]) != 0 {
                        if form != 0 {
                            seam_call(seam, FORM_CALL_B2, &mut forms[(form - 1) as usize], &[source_id, 1, notify as i64, 1]);
                        }
                    }
                }
                vdispatch(seam, this, 0x118, &[1]);
            }
            vdispatch(seam, this, 0x284, &[source_id, 1]);
            if seam_call(seam, SRC_CHECK, source, &[]) == 0 {
                vdispatch(seam, this, 0x290, &[source_id]);
            }
            return false;
        }
        // follow mode with a package
        if vec_len(positions0) <= distance {
            let old_length = vec_len(positions1);
            if vec_len(positions1) >= old_length {
                vdispatch(seam, this, 0x284, &[source_id, 1]);
                let qn = objs[(owner - 1) as usize].word(0x30) as i64;
                if qn != 0 && vdispatch(seam, &mut objs[(qn - 1) as usize], 0x278, &[]) != 0 {
                    vdispatch(seam, &mut objs[(qn - 1) as usize], 0x284, &[source_id, 1]);
                    let st = vdispatch(seam, &mut objs[(qn - 1) as usize], 0x278, &[]);
                    if st != 0 && seam_call(seam, STATE_READY2, &mut states[(st - 1) as usize], &[]) != 0 {
                        vdispatch(seam, &mut objs[(qn - 1) as usize], 0x230, &[]);
                        if seam_call(seam, SRC_CHECK, &mut objs[(owner - 1) as usize], &[]) != 0 {
                            seam_call(seam, OTHER_CALL, &mut objs[(owner - 1) as usize], &[]);
                        }
                        vdispatch(seam, this, 0x118, &[1]);
                        vdispatch(seam, this, 0x024, &[source_id, 0]);
                        return false;
                    }
                }
            }
        }
        if seam_call(seam, SRC_CHECK, source, &[]) == 0 {
            vdispatch(seam, this, 0x290, &[source_id]);
        }
        return false;
    }
    let range_bits = seam_call(seam, CTX_RANGE, &mut contexts[(context - 1) as usize], &[source_id, 0]);
    let range = f32::from_bits(range_bits as u32);
    if owner == player_id {
        seam_call(seam, SRC_CLEAR2, source, &[]);
        return false;
    }
    if owner == 0
        || vdispatch(seam, &mut objs[(owner - 1) as usize], 0x100, &[]) == 0
        || f32::from_bits(seam_call(seam, SRC_DIST, source, &[owner, 0, 0]) as u32) > range
    {
        let mut p1args: Vec<i64> = Vec::new();
        for v in positions1.iter() {
            p1args.push(v.to_bits() as i64);
        }
        p1args.push(source_id);
        let a1 = seam_call(seam, CTX_ARG_A, &mut contexts[(context - 1) as usize], &p1args);
        let a2 = seam_call(seam, CTX_ARG_B, &mut contexts[(context - 1) as usize], &[source_id]);
        let a3 = seam_call(seam, CTX_ARG_C, &mut contexts[(context - 1) as usize], &[source_id]);
        seam_call(seam, SRC_APPLY_B, source, &[a1, a2, a3, range_bits, 0]);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e030_no_context() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut source = Obj::new(None);
        let mut objs: Vec<Obj> = Vec::new();
        let mut contexts: Vec<Obj> = Vec::new();
        let mut datas: Vec<Obj> = Vec::new();
        let mut packages: Vec<Obj> = Vec::new();
        let mut requests: Vec<Obj> = Vec::new();
        let mut states: Vec<Obj> = Vec::new();
        let mut forms: Vec<Obj> = Vec::new();
        let mut heap = Obj::new(None);
        let r = und_73e030(&mut seam, &mut this, &mut source, &mut objs, &mut contexts, &mut datas, &mut packages, &mut requests, &mut states, &mut forms, &mut heap, &[], &[], 1, 9, 0.0, 1.0, 0);
        assert!(!r);
    }
}
