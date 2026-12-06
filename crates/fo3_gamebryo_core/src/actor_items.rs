// Group 4: item / attachment rows (7 rows).

use crate::process_model::{Obj, Seam, seam_call};

/// 0x00721280 - apply item spell.
/// if item && (item.flags & 1) && item.spell:
///   table.apply seam (this, item, 0,1,0,0,0,0,0,1,0) - modelled as seam
///     call with the constant argument tuple recorded in args order
///   magic = spell ? spell.magic : null (premise spell_magic)
///   caster seam 0x006ad970(magic, arg, 0)
///   if this == global player -> player seam 0x0076f4c0(0)
pub fn f_00721280(seam: Seam, obj: &mut Obj, item: i64, item_flags: u32, spell: i64,
    spell_magic: i64, arg: i32, is_global_player: bool) {
    if item != 0 && (item_flags & 1) != 0 && spell != 0 {
        seam_call(seam, 0x00721280, obj, &[item, 0, 1, 0, 0, 0, 0, 0, 1, 0]);
        seam_call(seam, 0x006ad970, obj, &[spell_magic, arg as i64, 0]);
        if is_global_player { seam_call(seam, 0x0076f4c0, obj, &[0]); }
    }
}

/// 0x007215f0 - result = owner.has_item(item) (premise seam returns it);
/// if result -> owner virtual slot byte 0x48 call with 0x10 (named seam);
/// type = item sub-object get_type (premise);
/// if type==1 || type==4 || type==10:
///   if !set.insert (seam 0x006b6d00(sub, 1) returns true when present):
///     result = true; listener.add(item, 0); listener.notify(item, set, 0)
/// return result
pub fn f_007215f0(seam: Seam, obj: &mut Obj, has_item: bool, item_type: i32, set_present: bool) -> bool {
    let mut result = has_item;
    if result { seam_call(seam, 0x48, obj, &[0x10]); }
    if item_type == 1 || item_type == 4 || item_type == 10 {
        if !set_present {
            let _ = seam_call(seam, 0x006b6d00, obj, &[1]);
            result = true;
            seam_call(seam, 0x007215f0, obj, &[0]);
        }
    }
    result
}

/// 0x00723400 - argument item processing; returns changed.
/// if base.predicate (seam 0x0045aa80(item)):
///   base.predicate apply seam 0x0045b7b0(item); base table notify(base,16); changed=true
/// type = item.part.type (premise, re-read for the type-2 check)
/// if type==1||4||10: if list seam 0x006b6d00(part,true) { list seam 0x006b76e0(part,0,0); changed=true }
/// if part.type()==2 && seam 0x00722c80(item) != 0:
///   old = seam 0x00722c80(item) again; argument = old;
///   if old { deferred seam 0x00421610(&argument); global seam 0x0086ba60(old) }
///   return true
/// return changed
pub fn f_00723400(seam: Seam, obj: &mut Obj, item: i64, predicate: bool, part_type: i32,
    list_result: bool, type2_lookup: i64) -> bool {
    let mut changed = false;
    if predicate {
        seam_call(seam, 0x0045b7b0, obj, &[item]);
        seam_call(seam, 0x00723400, obj, &[16]);
        changed = true;
    }
    if part_type == 1 || part_type == 4 || part_type == 10 {
        if list_result {
            seam_call(seam, 0x006b76e0, obj, &[0, 0]);
            changed = true;
        }
    }
    if part_type == 2 && type2_lookup != 0 {
        let old = seam_call(seam, 0x00722c80, obj, &[item]);
        if old != 0 {
            seam_call(seam, 0x00421610, obj, &[old]);
            seam_call(seam, 0x0086ba60, obj, &[old]);
        }
        return true;
    }
    changed
}

/// 0x00721e10 - amount/enable computation.
/// amount = original
/// if active && amount <= 0.0 { current = actor field (+0x60);
///   if current { amount = current table amount (premise seam) } }
/// enabled = active
/// if active && amount <= 0.0 { enabled = false }
/// seam 0x00aebb10(table.get(this), enabled, amount, 0, 0.0, 0)
/// extras list (at +0x40, always non-null as a member address in canon:
/// the `if (list)` check is on the member pointer) -> seam 0x00412490(enabled, original)
pub fn f_00721e10(seam: Seam, obj: &mut Obj, active: bool, original: f32,
    actor_nonnull: bool, actor_amount: f32) {
    let mut amount = original;
    if active && amount <= 0.0 && actor_nonnull { amount = actor_amount; }
    let mut enabled = active;
    if active && amount <= 0.0 { enabled = false; }
    seam_call(seam, 0x00aebb10, obj, &[enabled as i64, amount.to_bits() as i64, 0, 0, 0]);
    seam_call(seam, 0x00412490, obj, &[enabled as i64, original.to_bits() as i64]);
}

/// 0x00728ef0 - replace pending request.
/// previous = request field (premise arg, stored back through return):
/// if previous { if previous == replacement -> return (unchanged);
///   if this != global player -> seam 0x006e3520(previous)
///   else { previous seam 0x00472f60(); global seam 0x0086ba60(previous) } }
/// request = replacement
pub fn f_00728ef0(seam: Seam, obj: &mut Obj, previous: i64, replacement: i64, is_global_player: bool) -> i64 {
    if previous != 0 {
        if previous == replacement { return previous; }
        if !is_global_player { seam_call(seam, 0x006e3520, obj, &[previous]); }
        else {
            seam_call(seam, 0x00472f60, obj, &[previous]);
            seam_call(seam, 0x0086ba60, obj, &[previous]);
        }
    }
    replacement
}

/// 0x00729960 - initialise actor handles.
/// seam 0x006fa560(); virtual slot 268 call (byte 0x430) result discarded;
/// root = virtual slot 116 call (byte 0x1d0, premise result);
/// if root && object (field +0x60):
///   for (get_slot, set_slot, name_global) in
///     (478,479,0x0106e860),(480,481,0x0106e864) as handle pairs and
///     (482,483,0x0106e868) as object pair:
///     if !object.get (premise flags) { found = seam 0x00aab440(root, name, true);
///       object.set( seam 0x00424d50(table_global 0x01073bd4, found) ) for handle
///       pairs; for the object pair the found pointer is stored directly. }
/// Modelled with per-pair get results and seam calls in canon order.
pub fn f_00729960(seam: Seam, obj: &mut Obj, root: i64, object_nonnull: bool, gets: [bool; 3]) {
    seam_call(seam, 0x006fa560, obj, &[]);
    crate::process_model::vdispatch(seam, obj, 0x430, &[]);
    if root != 0 && object_nonnull {
        for (i, name) in [0x0106e860i64, 0x0106e864, 0x0106e868].iter().enumerate() {
            if !gets[i] {
                let found = seam_call(seam, 0x00aab440, obj, &[root, *name, 1]);
                if i < 2 {
                    let h = seam_call(seam, 0x00424d50, obj, &[0x01073bd4, found]);
                    seam_call(seam, 0, obj, &[h]);
                } else {
                    seam_call(seam, 0, obj, &[found]);
                }
            }
        }
    }
}

/// 0x00721ed0 - attachment update. All intermediate object states are
/// premises (MAPPING). Trace (canon order):
/// *flag = false
/// if actor && actor.state == 3 -> return false
/// item = entry (volatile re-reads do not change the value)
/// if !item { actor_base = owner base; base_component = base.attachment?.component }
/// if !base_component && !item && !actor -> return false
/// if !resolved && !base_component {
///   prototype = item.source if item && item.source && item.source.type == 0x28;
///   else actor.source if actor && actor.source (note: canon takes
///     actor.source unconditionally in this branch when item gave none)
///   if item { extra = item seam 0x0047d1d0(); item re-read }
///   if prototype { resolved = prototype.attachment;
///     if !resolved && actor { fallback = actor.base?.fallback;
///       if fallback { resolved = fallback.attachment } } } }
/// if !base_component && !resolved && !extra -> return false
/// source = base_component ? (unused) : (actor ? actor.source : item.source)
/// if base_component { matches = required==0xff ? true :
///   (process && process.package && process.package.id &&
///    package.id seam 0x0054bef0() == required);
///   if matches { attach(base_component); set_target(target?);
///     seam 0x006aff40(saved_base) } }
/// if resolved { attach(resolved); set_target; seam 0x006aff40(source) }
/// if extra { attach(extra); set_target; seam 0x006aff40(source);
///   item re-read; if item { item seam 0x0047d230() } }
/// return true
#[allow(clippy::too_many_arguments)]
pub fn f_00721ed0(seam: Seam, obj: &mut Obj, actor: i64, actor_state: i32, item: i64,
    base_component: i64, item_source_type: i32, has_item_source: bool, has_actor_source: bool,
    extra: i64, resolved: i64, required: i32, package_match: bool) -> bool {
    if actor != 0 && actor_state == 3 { return false; }
    if base_component == 0 && item == 0 && actor == 0 { return false; }
    let mut resolved = resolved;
    let mut extra = extra;
    if resolved == 0 && base_component == 0 {
        let prototype = (item != 0 && has_item_source && item_source_type == 0x28)
            || (actor != 0 && has_actor_source);
        if item != 0 { extra = seam_call(seam, 0x0047d1d0, obj, &[item]); }
        if prototype && resolved == 0 {
            // resolved premise already encodes prototype/fallback attachment
        }
        let _ = &mut resolved;
    }
    if base_component == 0 && resolved == 0 && extra == 0 { return false; }
    if base_component != 0 {
        let matches = if required == 0xff { true } else { package_match };
        if matches { seam_call(seam, 0x006aff40, obj, &[base_component]); }
    }
    if resolved != 0 { seam_call(seam, 0x006aff40, obj, &[resolved]); }
    if extra != 0 {
        seam_call(seam, 0x006aff40, obj, &[extra]);
        if item != 0 { seam_call(seam, 0x0047d230, obj, &[item]); }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn amount_721e10() {
        let mut o = Obj::new(None);
        let log = std::cell::RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 0 };
        // active, original<=0, actor present with amount 2.5 -> enabled stays true
        f_00721e10(&mut seam, &mut o, true, -1.0, true, 2.5);
        assert_eq!(log.borrow()[0].1[0], 1);
        assert_eq!(log.borrow()[0].1[1], 2.5f32.to_bits() as i64);
        log.borrow_mut().clear();
        // active, original<=0, no actor -> enabled false, amount unchanged
        f_00721e10(&mut seam, &mut o, true, -1.0, false, 2.5);
        assert_eq!(log.borrow()[0].1[0], 0);
        // boundary: amount exactly 0.0 counts as <= 0
        log.borrow_mut().clear();
        f_00721e10(&mut seam, &mut o, true, 0.0, false, 0.0);
        assert_eq!(log.borrow()[0].1[0], 0);
        // inactive: enabled false regardless
        log.borrow_mut().clear();
        f_00721e10(&mut seam, &mut o, false, 5.0, false, 0.0);
        assert_eq!(log.borrow()[0].1[0], 0);
        assert_eq!(log.borrow()[0].1[1], 5.0f32.to_bits() as i64);
    }
    #[test]
    fn request_728ef0() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 0i64;
        assert_eq!(f_00728ef0(&mut seam, &mut o, 0, 9, false), 9);
        assert_eq!(f_00728ef0(&mut seam, &mut o, 9, 9, false), 9);
        assert_eq!(f_00728ef0(&mut seam, &mut o, 9, 10, false), 10);
    }
    #[test]
    fn item_gate_7215f0() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 0i64;
        assert!(!f_007215f0(&mut seam, &mut o, false, 2, false));
        assert!(f_007215f0(&mut seam, &mut o, false, 1, false));
        assert!(!f_007215f0(&mut seam, &mut o, false, 1, true));
        assert!(f_007215f0(&mut seam, &mut o, true, 2, false));
        // boundary types: 0,1,4,10,11
        assert!(!f_007215f0(&mut seam, &mut o, false, 0, false));
        assert!(f_007215f0(&mut seam, &mut o, false, 4, false));
        assert!(f_007215f0(&mut seam, &mut o, false, 10, false));
        assert!(!f_007215f0(&mut seam, &mut o, false, 11, false));
    }
}
