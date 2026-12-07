//! Batch N drafts (medium bodies).
use super::Log;

// 0x007daf90: save: base save; write field10 (4,0); save strings at 0x14
// and 0x24; write field34 (4,0); write the form at 0x38 (class 0); write
// field3c (4,0); write field60 (4,0) — note field60 written before the
// parts; save parts in the order 64, 40, 6c, 74; write the block at 0x48
// (0xc,0); write byte54 (1,0); flag5c = (field58 != 0) is recomputed
// before writing; write flag5c (1,0).
pub fn save_scattered_parts(field58: i32, log: &mut Log) -> bool {
    log.rec("base_save(stream)");
    log.rec("write(field10,4,0)");
    log.rec("string14_save(stream)");
    log.rec("string24_save(stream)");
    log.rec("write(field34,4,0)");
    log.rec("write_form(field38,0)");
    log.rec("write(field3c,4,0)");
    log.rec("write(field60,4,0)");
    log.rec("part64_save(stream)");
    log.rec("part40_save(stream)");
    log.rec("part6c_save(stream)");
    log.rec("part74_save(stream)");
    log.rec("write(block48,0xc,0)");
    log.rec("write(byte54,1,0)");
    let flag5c = field58 != 0;
    log.rec("write(flag5c,1,0)");
    flag5c
}

// 0x007db060: stream rebind: s = owner query; call the sibling setter with
// the stream; rebind field38 through the form lookup (only if present);
// if flag5c: p = s.getter(); old = field58; if old != p: if old: decref
// it, deleting at zero; field58 = p; if p: incref it.
pub fn stream_rebind(
    flag5c: bool,
    slot: &mut Option<(u32, i32)>,
    new: Option<(u32, i32)>,
    log: &mut Log,
) {
    log.rec("owner_query()");
    log.rec("sibling_set(stream)");
    log.rec("rebind(field38)");
    if flag5c {
        log.rec("sub_getter()");
        let same = match (&*slot, &new) {
            (Some((a, _)), Some((b, _))) => a == b,
            (None, None) => true,
            _ => false,
        };
        if !same {
            if let Some((_, refs)) = *slot {
                if refs - 1 == 0 {
                    log.rec("old_delete_this()");
                }
            }
            *slot = new.map(|(id, refs)| (id, refs + 1));
            if slot.is_some() {
                log.rec("new_incref()");
            }
        }
    }
}

// 0x007dc240: write the four-word vector to the output: out[0] = x,
// out[1] = y, out[2..4] = the 64-bit tail starting at z (z and w).
pub fn write_vector4(vector: [u32; 4]) -> [u32; 4] {
    vector
}

// 0x007dc450: refcounted assignment (same trace family as the pointer
// assignment in h.rs's family): if old != new: if old and its decref
// reaches zero, release it; store new; if new, incref it.
pub fn assign_refcounted(slot: &mut Option<(u32, i32)>, new: Option<(u32, i32)>, log: &mut Log) {
    let same = match (&*slot, &new) {
        (Some((a, _)), Some((b, _))) => a == b,
        (None, None) => true,
        _ => false,
    };
    if same {
        return;
    }
    if let Some((_, refs)) = *slot {
        if refs - 1 == 0 {
            log.rec("old_release()");
        }
    }
    *slot = new.map(|(id, refs)| (id, refs + 1));
    if slot.is_some() {
        log.rec("new_incref()");
    }
}

// 0x007dd870: load weapon: base load; weapon = rebind(lookup(buffer id),
// 0, type_a, type_b, 0) — unconditionally (no null check in canon);
// read the state byte (1).
pub fn load_weapon_rebind(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("rebind(lookup(buffer_id),0,type_a,type_b,0)");
    log.rec("read(state,1)");
}

// 0x007dd990: update flag from target: if the target at 0x24 is null,
// nothing happens. Else: if flag75 is set and target.query() == 0, flag =
// false; else if target.query() == 0 (queried again), nothing; else flag
// = true. Net effect with the double query preserved in the log.
pub fn update_flag_from_target(flag: &mut bool, has_target: bool, query: impl Fn() -> bool, log: &mut Log) {
    if !has_target {
        return;
    }
    if *flag {
        log.rec("target_query()");
        if !query() {
            *flag = false;
            return;
        }
        // canon's else branch queries again only when the first query in
        // the else-if chain runs; with flag set and query true, the first
        // branch condition fails on the query, so the else chain queries
        // a second time and sets the flag.
        log.rec("target_query()");
        let _ = query();
        *flag = true;
    } else {
        log.rec("target_query()");
        if query() {
            *flag = true;
        }
    }
}

// 0x007dd9d0: if the target at 0x24 is present, call target.set(v).
pub fn set_target_value(has_target: bool, v: i32, log: &mut Log) {
    if has_target {
        log.rec("target_set(v)");
        let _ = v;
    }
}

// 0x007dd9f0: return the inner object's get() result, or null when the
// inner pointer is absent. (Modelled as an Option value.)
pub fn inner_get<T>(inner: Option<T>) -> Option<T> {
    inner
}

// 0x007dda10 / 0x007dda30 / 0x007dda50: three sibling getters with the
// same trace: if the inner pointer at 0x24 is present, return its float
// value query; else return 0.0.
pub fn inner_float_or_zero(inner: Option<f32>) -> f32 {
    inner.unwrap_or(0.0)
}

// 0x007ddac0: return field at 0x6c == 4.
pub fn field_equals_four(value: i32) -> bool {
    value == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_order_n() {
        let mut log = Log::default();
        assert!(save_scattered_parts(3, &mut log));
        assert_eq!(log.0[7], "write(field60,4,0)");
        assert_eq!(log.0[8], "part64_save(stream)");
        assert!(!save_scattered_parts(0, &mut Log::default()));
    }

    #[test]
    fn flag_update_queries() {
        let mut log = Log::default();
        let mut flag = true;
        update_flag_from_target(&mut flag, true, || false, &mut log);
        assert!(!flag);
        let mut flag2 = false;
        update_flag_from_target(&mut flag2, true, || true, &mut log);
        assert!(flag2);
        let mut flag3 = true;
        update_flag_from_target(&mut flag3, false, || false, &mut log);
        assert!(flag3);
    }

    #[test]
    fn misc_n() {
        assert_eq!(inner_float_or_zero(None), 0.0);
        assert_eq!(inner_float_or_zero(Some(2.5)), 2.5);
        assert!(field_equals_four(4));
        assert!(!field_equals_four(5));
        let mut log = Log::default();
        let mut slot = Some((1u32, 1i32));
        assign_refcounted(&mut slot, Some((2, 3)), &mut log);
        assert_eq!(slot, Some((2, 4)));
        assert_eq!(write_vector4([1, 2, 3, 4]), [1, 2, 3, 4]);
    }
}
