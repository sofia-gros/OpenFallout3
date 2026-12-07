//! Batch A drafts.
use crate::Log;

// 0x007c1090: constructor: run base constructor with the argument, then
// field140 = 0.0, field144 = 0.0, flags byte = 0x40, in that order.
pub struct FlaggedProjectile {
    pub flags: u8,
    pub field140: f32,
    pub field144: f32,
}
pub fn flagged_projectile_new(log: &mut Log) -> FlaggedProjectile {
    log.rec("base_ctor(arg)");
    FlaggedProjectile { field140: 0.0, field144: 0.0, flags: 0x40 }
}

// 0x007c10d0: constructor: run the shared projectile base constructor with all
// six arguments, then field140 = 0.0, field144 = 0.0, type byte = 0x40.
pub struct TypedProjectile {
    pub kind: u8,
    pub field140: f32,
    pub field144: f32,
}
pub fn typed_projectile_new(log: &mut Log) -> TypedProjectile {
    log.rec("projectile_base_ctor(a0,a1,a2,params,a6,a7)");
    TypedProjectile { field140: 0.0, field144: 0.0, kind: 0x40 }
}

// 0x007c1c80: grenade projectile constructor: run base projectile constructor
// with the argument, then field140 byte = 0, type byte at offset 4 = 0x3e.
pub struct GrenadeProjectileState {
    pub kind: u8,
    pub field140: u8,
}
pub fn grenade_projectile_new(log: &mut Log) -> GrenadeProjectileState {
    log.rec("projectile_ctor(arg)");
    GrenadeProjectileState { field140: 0, kind: 0x3e }
}

// 0x007c1cb0: constructor: run the shared projectile base constructor with all
// six arguments, then field140 flag = false, type byte = 0x3e.
pub struct FlaggedTypedProjectile {
    pub kind: u8,
    pub field140: bool,
}
pub fn flagged_typed_projectile_new(log: &mut Log) -> FlaggedTypedProjectile {
    log.rec("projectile_base_ctor(a0,a1,a2,params,a6,a7)");
    FlaggedTypedProjectile { field140: false, kind: 0x3e }
}

// 0x007c1140: flags = (flags & ~0x33) | 0x188, then return the init/update
// helper's result.
pub fn refresh_flags_and_update(flags: &mut u32, update: impl Fn() -> i32) -> i32 {
    *flags = (*flags & !0x33u32) | 0x188;
    update()
}

// 0x007c1160: save: call the base save with the buffer, then write field140
// (4 bytes, flag 0), then field144 (4 bytes, flag 0), in that order.
pub fn save_two_floats(field140: f32, field144: f32, log: &mut Log) {
    log.rec("base_save(buffer)");
    let _ = (field140, field144);
    log.rec("write(field140,4,0)");
    log.rec("write(field144,4,0)");
}

// 0x007c1d90: call the reset helper with the argument, then store byte 0 at
// offset 0x140.
pub fn reset_and_clear_byte(field140: &mut u8, log: &mut Log) {
    log.rec("reset_helper(arg)");
    *field140 = 0;
}

// 0x007c1db0: predicate query: context = this; if the context query fails,
// context = the key object; if the registry contains that context, return 0;
// otherwise return 1.
pub fn predicate_query(query_ok: bool, registry_contains_key: bool) -> i32 {
    if !query_ok && registry_contains_key {
        return 0;
    }
    1
}

// 0x007c1e00: flags |= 4; if bit10 set { flags &= ~0x100; flags |= 2 } else
// { flags |= 0x100 }; if data.second() && !data.third() { flags |= 0x2000 }
// else { flags &= ~0x2000 }; flags |= 0x48000; then call the update helper.
pub fn recompute_owner_flags(flags: &mut u32, data_flags: u32, log: &mut Log) {
    *flags |= 4;
    if (*flags >> 10) & 1 == 1 {
        *flags &= !0x100;
        *flags |= 2;
    } else {
        *flags |= 0x100;
    }
    let second = (data_flags >> 1) & 1 == 1;
    let third = (data_flags >> 2) & 1 == 1;
    if second && !third {
        *flags |= 0x2000;
    } else {
        *flags &= !0x2000;
    }
    *flags |= 0x48000;
    log.rec("update_helper()");
}

// 0x007c2750: if bit2 of the data flags is set and the data value > 0.0,
// return 1; else return 0.
pub fn data_flag_and_positive(data_flags: u32, value: f32) -> i32 {
    if ((data_flags >> 2) as u8 & 1) == 1 && value > 0.0 {
        return 1;
    }
    0
}

// 0x007c3260: if v > field at 0x5c, store v there (running maximum).
pub fn raise_maximum(current: &mut f32, v: f32) {
    if v > *current {
        *current = v;
    }
}

// 0x007c3290: free function: null target returns at once; else slot0 = b,
// slot4 = c, slot8 = b, field14 = value, field18 = value, then call the
// target's reset(0), then its refresh(), in that order.
pub struct ActorValuePair {
    pub slot0: i32,
    pub slot4: i32,
    pub slot8: i32,
    pub field14: f32,
    pub field18: f32,
}
pub fn init_actor_value_pair(
    target: Option<&mut ActorValuePair>,
    b: i32,
    c: i32,
    value: f32,
    log: &mut Log,
) {
    let t = match target {
        None => return,
        Some(t) => t,
    };
    t.slot0 = b;
    t.slot4 = c;
    t.slot8 = b;
    t.field14 = value;
    t.field18 = value;
    log.rec("target_reset(0)");
    log.rec("target_refresh()");
}

// 0x007c35b0: contains: linear scan; the array may be null (modelled as an
// empty slice); return true iff some element equals the value. (The scan
// itself is the canon Find; this entry point is Find(value) != -1.)
pub fn pointer_array_contains(data: &[usize], value: usize) -> bool {
    data.iter().any(|v| *v == value)
}

// 0x007c3640: constructor: both arrays default-construct empty, then
// field at 0x20 = 0.
pub struct BodyPartArrays {
    pub parts_len: usize,
    pub indices_len: usize,
    pub field20: u32,
}
pub fn body_part_arrays_new() -> BodyPartArrays {
    BodyPartArrays { parts_len: 0, indices_len: 0, field20: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctors_set_type_bytes() {
        let mut log = Log::default();
        assert_eq!(flagged_projectile_new(&mut log).flags, 0x40);
        let mut log = Log::default();
        let p = typed_projectile_new(&mut log);
        assert_eq!((p.kind, p.field140), (0x40, 0.0));
        let mut log = Log::default();
        assert_eq!(grenade_projectile_new(&mut log).kind, 0x3e);
        let mut log = Log::default();
        let p = flagged_typed_projectile_new(&mut log);
        assert_eq!((p.kind, p.field140), (0x3e, false));
    }

    #[test]
    fn flags_update() {
        let mut f = 0xffffu32;
        let r = refresh_flags_and_update(&mut f, || 7);
        assert_eq!(f, (0xffff & !0x33) | 0x188);
        assert_eq!(r, 7);
    }

    #[test]
    fn owner_flags_paths() {
        let mut log = Log::default();
        let mut f = 1 << 10;
        recompute_owner_flags(&mut f, 0b010, &mut log);
        assert!(f & 2 != 0 && f & 0x100 == 0 && f & 0x2000 != 0 && f & 0x48000 == 0x48000);
        let mut f = 0;
        recompute_owner_flags(&mut f, 0b110, &mut log);
        assert!(f & 0x100 != 0 && f & 0x2000 == 0);
    }

    #[test]
    fn misc_small() {
        assert_eq!(predicate_query(true, true), 1);
        assert_eq!(predicate_query(false, true), 0);
        assert_eq!(predicate_query(false, false), 1);
        assert_eq!(data_flag_and_positive(0b100, 0.5), 1);
        assert_eq!(data_flag_and_positive(0b100, 0.0), 0);
        assert_eq!(data_flag_and_positive(0, 0.5), 0);
        let mut m = 1.0f32;
        raise_maximum(&mut m, 0.5);
        assert_eq!(m, 1.0);
        raise_maximum(&mut m, 2.0);
        assert_eq!(m, 2.0);
        assert!(pointer_array_contains(&[3, 4], 4));
        assert!(!pointer_array_contains(&[], 4));
        let mut log = Log::default();
        let mut pair = ActorValuePair { slot0: 0, slot4: 0, slot8: 0, field14: 0.0, field18: 0.0 };
        init_actor_value_pair(Some(&mut pair), 5, 6, 1.5, &mut log);
        assert_eq!((pair.slot0, pair.slot4, pair.slot8), (5, 6, 5));
        assert_eq!(log.0, vec!["target_reset(0)", "target_refresh()"]);
        init_actor_value_pair(None, 5, 6, 1.5, &mut log);
        assert_eq!(log.0.len(), 2);
    }
}
