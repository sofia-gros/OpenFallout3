// WV-D3 bundle B batch 19: six routines (0x0079e700, 0x0079e880,
// 0x0079eaf0, 0x0079ec00, 0x0079ec70, 0x0079ecc0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const ENTRY_SCORE: u32 = 0x0079_e310;
pub const OWNER_CHECK_N: u32 = 0x007a_e4a0;
pub const REF_OWNER: u32 = 0x004e_74a0;
pub const SNAP_CALL: u32 = 0x0042_3dd0;
pub const SNAP_CHECK: u32 = 0x007b_8860;
pub const DIST_CALL3: u32 = 0x004c_0dc0;
pub const SELECT_CALL: u32 = 0x007a_7190;
pub const COPY_CALL_N1: u32 = 0x0079_e600;
pub const COPY_CALL_N2: u32 = 0x0079_e680;
pub const IS_X_S: u32 = 0xFFFF_01c0;
pub const IS_Y_S: u32 = 0xFFFF_01c1;
pub const GET_PROC_S: u32 = 0xFFFF_01c2;
pub const RUN_S: u32 = 0xFFFF_01c3;
pub const TIMER_SET_S: u32 = 0xFFFF_01c4;
pub const ENTRY_CTOR_S: u32 = 0xFFFF_01c5;
pub const ALLOC_S2: u32 = 0xFFFF_01b1;
pub const REALLOC_S2: u32 = 0xFFFF_01b2;
pub const DEALLOC_S2: u32 = 0xFFFF_01b3;

/// 0x0079e700 - pick the best entry: the owner comes from the
/// actor's slot call (virtual at byte offset 0x41c) and its
/// position from its call (0x004eea80, a premise id). Scan the
/// entries (premise pool; count word at +0x118): the score is
/// the float at +0x18 minus the age (the premise global float
/// minus the float at +0x10); a matching skip location (premise
/// ids) adds a 5.0 bonus. When bonus + score is not below the
/// limit (compared as a double): the entry's score call
/// (0x0079e310 with the position) runs and its result is
/// discarded, as written; when the score is not below the best
/// so far and (there is no owner or the owner's member check
/// 0x007ae4a0 with (entry, true, false) passes - the member id
/// is a premise), take it. Return the best entry's id or 0.
#[allow(clippy::too_many_arguments)]
pub fn und_79e700(
    seam: Seam,
    this: &Obj,
    actors: &mut [Obj],
    entries: &mut [Obj],
    mids: &mut [Obj],
    actor: i64,
    limit: i64,
    skip: i64,
    global_now: f32,
    entry_loc: &[i64],
    owner_mid: i64,
) -> i64 {
    let owner = crate::wvd_model::vdispatch(seam, &mut actors[(actor - 1) as usize], 0x41c, &[]);
    let mut best = 0.0f32;
    let mut best_idx: i64 = -1;
    let count = this.word(0x118) as i64;
    let mut i = 0i64;
    while i < count {
        let e = entries[i as usize].clone();
        let age = global_now - e.f32_at(0x10);
        let score = e.f32_at(0x18) - age;
        let mut bonus = 0.0f32;
        if skip != 0 && entry_loc[i as usize] == skip {
            bonus += 5.0;
        }
        if !(((bonus + score) as f64) < limit as f64) {
            seam_call(seam, ENTRY_SCORE, &mut entries[i as usize], &[actor]);
            if !(score < best) {
                if owner == 0
                    || seam_call(seam, OWNER_CHECK_N, &mut mids[(owner_mid - 1) as usize], &[i + 1, 1, 0]) != 0
                {
                    best = score;
                    best_idx = i;
                }
            }
        }
        i += 1;
    }
    if best_idx != -1 {
        return best_idx + 1;
    }
    0
}

/// 0x0079e880 - find the nearest entry reference: when the
/// actor passes the first check (modelled seam) and its sub
/// object (word at +0x1c, premise sub id) passes the second
/// (modelled seam), return 0. The processor comes from the
/// actor (modelled seam); the origin position is a premise.
/// The range is squared. Scan the entries (premise pool; count
/// word at +0x128): an entry needs a reference (word +0x00), a
/// set word at +0x04, its word at +0x08 not above the premise
/// threshold, and clear byte +0x09 and short +0x0a. Its owner
/// (0x004e74a0 on the reference) must exist; with the check
/// flag, the owner's snapshot (0x00423dd0, premise id) must
/// pass the free check (0x007b8860 with (actor, snapshot)).
/// The position check (0x007ae4a0 on the processor's member,
/// premise id, with (position, 1, 0)) must pass when there is
/// a processor. The distance (0x004c0dc0, float bits) below
/// the current range takes the entry's reference.
#[allow(clippy::too_many_arguments)]
pub fn und_79e880(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    actors: &mut [Obj],
    entries: &[Obj],
    refs: &mut [Obj],
    owners: &mut [Obj],
    mids: &mut [Obj],
    actor: i64,
    range_in: f32,
    check: bool,
    sub: i64,
    threshold: i64,
    proc_mid: i64,
    snap_of: &[i64],
) -> i64 {
    if seam_call(seam, IS_X_S, &mut actors[(actor - 1) as usize], &[]) != 0
        && sub != 0
        && seam_call(seam, IS_Y_S, &mut actors[(sub - 1) as usize], &[]) != 0
    {
        return 0;
    }
    let proc = seam_call(seam, GET_PROC_S, &mut actors[(actor - 1) as usize], &[]);
    let mut best = 0i64;
    let mut range = range_in * range_in;
    let count = this.word(0x128) as i64;
    let mut i = 0i64;
    while i < count {
        let e = &entries[i as usize];
        let r = e.word(0x00) as i64;
        if r != 0
            && e.word(0x04) != 0
            && (e.word(0x08) as i64) <= threshold
            && e.u16_at(0x0a) == 0
            && e.byte(0x09) == 0
        {
            let o = seam_call(seam, REF_OWNER, &mut refs[(r - 1) as usize], &[]);
            if o != 0 {
                let mut go = true;
                if check {
                    let snap = snap_of[(o - 1) as usize];
                    seam_call(seam, SNAP_CALL, &mut owners[(o - 1) as usize], &[]);
                    if seam_call(seam, SNAP_CHECK, heap, &[actor, snap]) == 0 {
                        go = false;
                    }
                }
                if go
                    && (proc == 0
                        || seam_call(seam, OWNER_CHECK_N, &mut mids[(proc_mid - 1) as usize], &[r, 1, 0]) != 0)
                {
                    let d = f32::from_bits(
                        seam_call(seam, DIST_CALL3, &mut refs[(actor - 1) as usize], &[r]) as u32,
                    );
                    if d < range {
                        range = d;
                        best = r;
                    }
                }
            }
        }
        i += 1;
    }
    best
}

/// 0x0079eaf0 - the owner tick: with more than one entry
/// (premise count): when the flag (modelled state) is clear
/// and the select timer expired (premise), select the active
/// object (0x007a7190 with this, a free call on the heap), set
/// the select timer (modelled seam with the premise interval);
/// a selected object records its id word (premise offset) and
/// the premise global time into the modelled state. When there
/// is an active object and the run timer expired (premise):
/// run it (modelled seam with this id); a failure clears the
/// active object and the flag takes the (false) result; the
/// run timer is set to 1.0 (modelled seam). With at most one
/// entry: the active object and flag clear and the select
/// timer is set to 0.0.
#[allow(clippy::too_many_arguments)]
pub fn und_79eaf0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    actives: &mut [Obj],
    active: &mut i64,
    flag: &mut bool,
    active_id: &mut i64,
    active_time: &mut f32,
    count: i64,
    select_expired: bool,
    run_expired: bool,
    select_interval: f32,
    global_now: f32,
    id_off: usize,
    this_id: i64,
) {
    if count > 1 {
        if !*flag && select_expired {
            *active = seam_call(seam, SELECT_CALL, heap, &[this_id]);
            seam_call(seam, TIMER_SET_S, this, &[0, select_interval.to_bits() as i64]);
            if *active != 0 {
                *active_id = actives[(*active - 1) as usize].word(id_off) as i64;
                *active_time = global_now;
            }
        }
        if *active != 0 && run_expired {
            let result = seam_call(seam, RUN_S, &mut actives[(*active - 1) as usize], &[this_id]) != 0;
            if !result {
                *active = 0;
                *flag = result;
            }
            seam_call(seam, TIMER_SET_S, this, &[1, 1.0f32.to_bits() as i64]);
        }
    } else {
        *active = 0;
        *flag = false;
        seam_call(seam, TIMER_SET_S, this, &[0, 0]);
    }
}

/// Shared array growth (the 0x00799ae0 shape) with a per-row
/// copy callee: with a buffer: reallocate in place when the
/// preserve count equals the capacity (modelled seams);
/// otherwise allocate (modelled seam), copy through the given
/// callee, deallocate (modelled seam) and take the new buffer
/// (capacity unchanged, as written). Without a buffer:
/// allocate and set the capacity.
fn grow_with_copy(
    seam: Seam,
    heap: &mut Obj,
    buffer: &mut i64,
    capacity: &mut i64,
    new_capacity: i64,
    preserve_count: i64,
    copy_callee: u32,
) {
    if *buffer != 0 {
        if preserve_count == *capacity {
            *buffer = seam_call(seam, REALLOC_S2, heap, &[*buffer, new_capacity]);
        } else {
            let new_buffer = seam_call(seam, ALLOC_S2, heap, &[new_capacity]);
            seam_call(seam, copy_callee, heap, &[new_buffer, *buffer, preserve_count]);
            seam_call(seam, DEALLOC_S2, heap, &[*buffer]);
            *buffer = 0;
            *buffer = new_buffer;
        }
    } else {
        *buffer = seam_call(seam, ALLOC_S2, heap, &[new_capacity]);
        *capacity = new_capacity;
    }
}

/// 0x0079ec00 - grow the array (copy callee 0x0079e600);
/// see the shared growth note.
pub fn und_79ec00(
    seam: Seam,
    heap: &mut Obj,
    buffer: &mut i64,
    capacity: &mut i64,
    new_capacity: i64,
    preserve_count: i64,
) {
    grow_with_copy(seam, heap, buffer, capacity, new_capacity, preserve_count, COPY_CALL_N1);
}

/// 0x0079ec70 - construct n entries in place: each entry
/// (premise pool slice) is constructed (modelled seam).
pub fn und_79ec70(seam: Seam, entries: &mut [Obj]) {
    for e in entries.iter_mut() {
        seam_call(seam, ENTRY_CTOR_S, e, &[]);
    }
}

/// 0x0079ecc0 - grow the array (copy callee 0x0079e680);
/// see the shared growth note.
pub fn und_79ecc0(
    seam: Seam,
    heap: &mut Obj,
    buffer: &mut i64,
    capacity: &mut i64,
    new_capacity: i64,
    preserve_count: i64,
) {
    grow_with_copy(seam, heap, buffer, capacity, new_capacity, preserve_count, COPY_CALL_N2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ec70_constructs() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut entries = vec![Obj::new(None), Obj::new(None)];
        und_79ec70(&mut seam, &mut entries);
    }
}
