//! Batch B drafts.
use super::Log;

// 0x007c3730: total += size; append size to the sizes array; append item to
// the items array (append = grow-slot then store), in that order.
pub struct ItemSizeAccumulator {
    pub items: Vec<i32>,
    pub sizes: Vec<i32>,
    pub total: i32,
}
pub fn accumulate_item(acc: &mut ItemSizeAccumulator, item: i32, size: i32) {
    acc.total += size;
    acc.sizes.push(size);
    acc.items.push(item);
}

// 0x007c4300: dispatch: if a6 != 0 call the five-argument worker with
// (a1,a2,a3,a4,a6); else call the other worker with (a1,a2,a3,a4,a5).
pub fn dispatch_worker(a6: i32, log: &mut Log) {
    if a6 != 0 {
        log.rec("worker_with_extra(a1,a2,a3,a4,a6)");
    } else {
        log.rec("worker_with_flag(a1,a2,a3,a4,a5)");
    }
}

// Shared reset used by 0x007c4350 (and the already-landed sibling): every
// field zeroed except f0c = 0x49, f10 = -1, and the two position triples
// copied from the shared default triple (passed in as values).
#[derive(Default, Debug, PartialEq)]
pub struct ProcedureState {
    pub f00: i32,
    pub f04: i32,
    pub f08: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub f30: i32,
    pub f34: f32,
    pub f38: i32,
    pub f3c: i32,
    pub f40: i32,
    pub f44: i32,
    pub f48: i32,
    pub f4c: i32,
    pub f50: i32,
    pub f54: i32,
    pub f58: i32,
    pub f5c: f32,
    pub f60: i32,
}
pub fn reset_procedure_state(default_triple: [i32; 3]) -> ProcedureState {
    let mut s = ProcedureState::default();
    s.f0c = 0x49;
    s.f10 = -1;
    s.f38 = default_triple[0];
    s.f3c = default_triple[1];
    s.f40 = default_triple[2];
    s.f44 = default_triple[0];
    s.f48 = default_triple[1];
    s.f4c = default_triple[2];
    s
}

// 0x007c4350: null object -> 0.0. Else build a fresh reset state, set its
// f58 |= 0x1800, save the object's flag byte, set it to 1, run the fill
// worker on (state, object), read result = state.f14, restore the saved
// flag, return result. The worker seam writes state.f14 via the closure.
pub fn compute_with_forced_flag(
    object_flag: Option<&mut u8>,
    default_triple: [i32; 3],
    fill: impl Fn(&mut ProcedureState),
) -> f32 {
    let flag = match object_flag {
        None => return 0.0,
        Some(f) => f,
    };
    let mut state = reset_procedure_state(default_triple);
    state.f58 |= 0x1800;
    let saved = *flag;
    *flag = 1;
    fill(&mut state);
    let result = state.f14;
    *flag = saved;
    result
}

// 0x007c44c0: constructor: run base constructor with all arguments, member
// init value140 = 0 and flag144 = 0, then type byte = 0x3d.
pub struct ZeroedProjectile {
    pub kind: u8,
    pub value140: u32,
    pub flag144: u8,
}
pub fn zeroed_projectile_new(log: &mut Log) -> ZeroedProjectile {
    log.rec("projectile_base_ctor(a,b,c,point,yaw,pitch)");
    ZeroedProjectile { value140: 0, flag144: 0, kind: 0x3d }
}

// 0x007c4590: call the base reset with the argument, then field140 = 0.
pub fn reset_and_clear_word(field140: &mut i32, log: &mut Log) {
    log.rec("base_reset(a)");
    *field140 = 0;
}

// 0x007c45e0: field0c = a ? a.field8 : 0; field10 = b ? b.field8 : 0.
pub fn copy_two_source_fields(a: Option<i32>, b: Option<i32>) -> (i32, i32) {
    (a.unwrap_or(0), b.unwrap_or(0))
}

// 0x007c4ea0: impact attempt: eligible = impact list empty or its head's
// field28 set; layer = body ? body.flags & 0x7f : 0. If eligible and the
// gate call passes: if impact result == 3 and layer not in
// {1,2,9,17,13,20} return false; if the inner impact call passes, run the
// commit call and return true. Otherwise return false.
pub fn attempt_impact(
    impacts_empty_or_head_flag: bool,
    body_flags: Option<u32>,
    gate_ok: bool,
    impact_result: u32,
    inner_ok: bool,
    log: &mut Log,
) -> bool {
    let layer = body_flags.map(|f| f & 0x7f).unwrap_or(0);
    if impacts_empty_or_head_flag {
        log.rec("gate(first,body,this,field1c)");
        if gate_ok {
            if impact_result == 3 && ![1, 2, 9, 17, 13, 20].contains(&layer) {
                return false;
            }
            if inner_ok {
                log.rec("inner_impact(first,second,third,body,fifth,sixth)");
                log.rec("commit_impact()");
                return true;
            }
        }
    }
    false
}

// 0x007c4f60: constructor chain: base sets field04=0, field0c=0, field10=0,
// field08=1 (in the order 04, 0c, 10, 08); derived constructor adds nothing.
pub struct BaseFlags {
    pub field04: i32,
    pub field08: i32,
    pub field0c: i32,
    pub field10: i32,
}
pub fn base_flags_new() -> BaseFlags {
    BaseFlags { field04: 0, field0c: 0, field10: 0, field08: 1 }
}

// 0x007c6960: if field04 <= 0.0: flag00 = 1, flag02 = 1,
// field08 = interval.length8c.
pub struct IntervalTarget {
    pub flag00: u8,
    pub flag02: u8,
    pub field04: f32,
    pub field08: f32,
    pub interval_length: f32,
}
pub fn open_interval(t: &mut IntervalTarget) {
    if t.field04 <= 0.0 {
        t.flag00 = 1;
        t.flag02 = 1;
        t.field08 = t.interval_length;
    }
}

// 0x007c6d70: if target present: if owner flag byte set and the manager's
// first query on the target fails, call the manager's setter(target, true);
// then v = flag ? 1.0 : 0.0; target.field_a8 += 1; target.field_c4 = v.
pub struct WatchedTarget {
    pub field_a8: i32,
    pub field_c4: f32,
}
pub fn touch_target(
    target: Option<&mut WatchedTarget>,
    owner_flag: u8,
    manager_query_ok: bool,
    log: &mut Log,
) {
    let t = match target {
        None => return,
        Some(t) => t,
    };
    if owner_flag != 0 && !manager_query_ok {
        log.rec("manager_set(target,true)");
    }
    let v = if owner_flag != 0 { 1.0f32 } else { 0.0f32 };
    t.field_a8 += 1;
    t.field_c4 = v;
}

// 0x007c7240: store the point at offset 0xec.
pub fn set_position_ec(position: [f32; 3]) -> [f32; 3] {
    position
}

// 0x007c7270: if the reference at 0x1c is present, call its release helper;
// then clear the reference (whether it was present or not).
pub fn release_and_clear_reference(present: bool, log: &mut Log) -> bool {
    if present {
        log.rec("reference_release()");
    }
    false
}

// 0x007c7480: return registry.contains(value) as a byte boolean.
pub fn registry_contains(contains: bool) -> u8 {
    contains as u8
}

// 0x007c7960: return ((1 - b) * global_scale + a * b) * c, where
// global_scale is the shared constant passed in as a value.
pub fn blend_scaled(a: f32, b: f32, c: f32, global_scale: f32) -> f32 {
    ((1.0 - b) * global_scale + a * b) * c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulate_order() {
        let mut acc = ItemSizeAccumulator { items: vec![], sizes: vec![], total: 0 };
        accumulate_item(&mut acc, 7, 3);
        accumulate_item(&mut acc, 8, 4);
        assert_eq!((acc.total, acc.items, acc.sizes), (7, vec![7, 8], vec![3, 4]));
    }

    #[test]
    fn forced_flag_restores() {
        let mut flag = 0u8;
        let r = compute_with_forced_flag(Some(&mut flag), [1, 2, 3], |s| {
            assert_eq!(s.f58 & 0x1800, 0x1800);
            s.f14 = 2.5;
        });
        assert_eq!(r, 2.5);
        assert_eq!(flag, 0);
        assert_eq!(compute_with_forced_flag(None, [0; 3], |_| {}), 0.0);
        let s = reset_procedure_state([9, 8, 7]);
        assert_eq!((s.f0c, s.f10, s.f38, s.f44), (0x49, -1, 9, 9));
    }

    #[test]
    fn impact_paths() {
        let mut log = Log::default();
        assert!(attempt_impact(true, Some(0x80 | 1), true, 3, true, &mut log));
        let mut log = Log::default();
        assert!(!attempt_impact(true, Some(5), true, 3, true, &mut log));
        let mut log = Log::default();
        assert!(!attempt_impact(false, Some(1), true, 0, true, &mut log));
        let mut log = Log::default();
        assert!(!attempt_impact(true, None, false, 0, true, &mut log));
    }

    #[test]
    fn misc_b() {
        let mut log = Log::default();
        dispatch_worker(0, &mut log);
        dispatch_worker(3, &mut log);
        assert_eq!(log.0.len(), 2);
        assert_eq!(copy_two_source_fields(Some(4), None), (4, 0));
        assert_eq!(base_flags_new().field08, 1);
        let mut t = IntervalTarget { flag00: 0, flag02: 0, field04: 0.0, field08: 0.0, interval_length: 12.0 };
        open_interval(&mut t);
        assert_eq!((t.flag00, t.field08), (1, 12.0));
        let mut log = Log::default();
        let mut w = WatchedTarget { field_a8: 0, field_c4: 0.0 };
        touch_target(Some(&mut w), 1, false, &mut log);
        assert_eq!((w.field_a8, w.field_c4), (1, 1.0));
        assert_eq!(log.0, vec!["manager_set(target,true)"]);
        assert_eq!(blend_scaled(2.0, 0.5, 3.0, 10.0), ((1.0f32 - 0.5) * 10.0 + 2.0 * 0.5) * 3.0);
        assert_eq!(registry_contains(true), 1);
    }
}
