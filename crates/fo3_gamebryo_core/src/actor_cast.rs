// Group 3: magic / cast rows (6 rows). External object states are seam
// premises (MAPPING); call order and constants follow the canon bodies.

use crate::process_model::{Obj, Seam, seam_call};

/// 0x00721720 - magic resistance value.
/// Premises: item_effects_empty (callee 0x00403250 result, negated in
/// canon as the negation of the effects-empty callee), effect_flagged (bit8 of effect flags),
/// magic_type (item virtual GetMagicType at byte 0x18 of the item's own
/// table = slot 6), alchemy/alchemy_effects/ingredient_food etc.
/// Trace: if item effects empty OR effect flagged -> return 1.0.
/// source = magic_type==7 ? cast(item)->alchemy : null (cast seam 0x00c0050a)
/// result = source && alchemy_effects (0x00403450)
/// if source && !result && !effect_item_check (0x004023b0) -> return 1.0
/// if magic_type==8 { ingredient = cast; if ingredient && (food&2) -> return 1.0 }
/// cast(caster) seam (result unused); owner = this-0x8c (modelled by args)
/// target = (!result && magic_type!=5) ? 0.0 : actor_values_get(19)
/// resistance = 0; if owner { index = effect item value index;
///   if index!=-1 && target==0.0 { resistance = owner_values_get(index) }
///   if owner_limited && resistance > setting_value { resistance = *setting_get (0x00401eb0) } }
/// return seam 0x00585810(target, resistance)
#[allow(clippy::too_many_arguments)]
pub fn f_00721720(seam: Seam, obj: &mut Obj, item_effects_empty: bool, effect_flagged: bool,
    magic_type: i32, alchemy_effects: bool, effect_item_check: bool, ingredient_food: u8,
    value_index: i32, owner_present: bool, owner_limited: bool,
    values_get: &[i64], setting_value: f32, setting_get_value: f32) -> f32 {
    if item_effects_empty || effect_flagged { return 1.0; }
    let source = magic_type == 7;
    if source { seam_call(seam, 0x00c0050a, obj, &[7]); }
    let result = source && alchemy_effects;
    if source && !result && !effect_item_check { return 1.0; }
    if magic_type == 8 {
        seam_call(seam, 0x00c0050a, obj, &[8]);
        if ingredient_food & 2 != 0 { return 1.0; }
    }
    seam_call(seam, 0x00c0050a, obj, &[0]);
    let target: f32 = if !result && magic_type != 5 { 0.0 } else { f32::from_bits(values_get[19] as u32) };
    let mut resistance: f32 = 0.0;
    if owner_present {
        if value_index != -1 && target == 0.0 {
            resistance = f32::from_bits(values_get[value_index as usize] as u32);
        }
        if owner_limited && resistance > setting_value { resistance = setting_get_value; }
    }
    let r = seam_call(seam, 0x00585810, obj, &[target.to_bits() as i64, resistance.to_bits() as i64]);
    f32::from_bits(r as u32)
}

/// 0x00721af0 - caster apply check.
/// Trace: if owner_check (0x006f7ba0) && item_type!=4 -> false.
/// result = seam 0x006b85b0(caster, item, origin, false)
/// if item_effects (0x00403250):
///   kind = item_type; if kind!=1 && kind!=4 && kind!=10:
///     other = dynamic_cast premise; if other && other_base != owner_base:
///       seam 0x00518df0(other, owner_extra, 128)
///       apply = true
///       if item_type==6 { enchant premise: if enchant && enchant_kind==2
///           && (!origin_node || origin_node_type!=0x29 || !allow) { apply=false } }
///       if item_type!=7 && apply { notify seam (owner, other, origin) }
///       if other == global_player { seam 0x00619550(owner) }
/// return result
#[allow(clippy::too_many_arguments)]
pub fn f_00721af0(seam: Seam, obj: &mut Obj, owner_check: bool, item_type: i32,
    item_effects: bool, other: i64, other_base: i64, owner_base: i64,
    enchant: bool, enchant_kind: i32, origin_node: i64, origin_node_type: i32,
    allow: bool, is_global_player: bool) -> bool {
    if owner_check && item_type != 4 { return false; }
    let result = seam_call(seam, 0x006b85b0, obj, &[item_type as i64]) != 0;
    if item_effects {
        let kind = item_type;
        if kind != 1 && kind != 4 && kind != 10 && other != 0 && other_base != owner_base {
            seam_call(seam, 0x00518df0, obj, &[other, 128]);
            let mut apply = true;
            if item_type == 6 && enchant && enchant_kind == 2
                && (origin_node == 0 || origin_node_type != 0x29 || !allow) { apply = false; }
            if item_type != 7 && apply { seam_call(seam, 0x00721af0, obj, &[other]); }
            if is_global_player { seam_call(seam, 0x00619550, obj, &[]); }
        }
    }
    result
}

/// 0x00721c90 and 0x00721d50 - hit-effect spawn (identical trace, two
/// shader globals: 0x0106c864 for 721c90, 0x0106c860 for 721d50).
/// effect = new seam 0x006b5c50(owner = this-0x8c, shader, 0.0)
/// if effect finished (premise) -> seam 0x00793f90(effect) on the global list
/// else -> delete effect (seam target 0, arg = effect id)
pub fn hit_effect(seam: Seam, obj: &mut Obj, shader_global: u32, effect: i64, finished: bool) {
    seam_call(seam, 0x006b5c50, obj, &[shader_global as i64, 0]);
    if finished { seam_call(seam, 0x00793f90, obj, &[effect]); }
    else { seam_call(seam, 0, obj, &[effect]); }
}
pub fn f_00721c90(seam: Seam, obj: &mut Obj, effect: i64, finished: bool) { hit_effect(seam, obj, 0x0106c864, effect, finished); }
pub fn f_00721d50(seam: Seam, obj: &mut Obj, effect: i64, finished: bool) { hit_effect(seam, obj, 0x0106c860, effect, finished); }

/// 0x00722ae0 - cast event handling.
/// ev is re-read through a volatile copy (same value). If !ev or the
/// process pointer at this-0x2c is null -> return.
/// setting = ev.effect(+0x0c).setting(+0x14); effect = seam 0x00887da0(setting)
/// if effect && !process.contains(resolve(effect)) -> process.reset (seams)
/// (setting/effect re-read) if effect && process.contains && global
///   seam 0x00791300(actor=this-0x8c, effect) -> ev.flags(+0x18) |= 6
/// blocked: ingredient cast premise -> (flags at +0xa0 >>1)&1;
///   else alchemy cast premise -> seam 0x0047cb20 result
/// if ev.effect.check (0x004023b0) && ev.kind(+0x2c)!=4
///   && !(setting.flags(+0x5b)&1) && !blocked -> actor seam 0x006ff9e0(true,true)
#[allow(clippy::too_many_arguments)]
pub fn f_00722ae0(seam: Seam, obj: &mut Obj, ev: &mut Obj, ev_nonnull: bool, process_nonnull: bool,
    contains: bool, global_ok: bool, ingredient: bool, ingredient_flags: u32,
    alchemy: bool, alchemy_result: bool, effect_check: bool) {
    if !ev_nonnull || !process_nonnull { return; }
    let effect = seam_call(seam, 0x00887da0, obj, &[ev.word(0x14) as i64]);
    if effect != 0 && !contains { seam_call(seam, 0x00722ae0, obj, &[]); }
    let effect2 = seam_call(seam, 0x00887da0, obj, &[ev.word(0x14) as i64]);
    if effect2 != 0 && contains && global_ok {
        let r = seam_call(seam, 0x00791300, obj, &[effect2]);
        if r != 0 { let f = ev.word(0x18); ev.set_word(0x18, f | 6); }
    }
    let blocked = if ingredient { (ingredient_flags >> 1) & 1 != 0 }
        else if alchemy { alchemy_result } else { false };
    if effect_check && ev.word(0x2c) != 4 && (ev.byte(0x14 + 0x5b) & 1) == 0 && !blocked {
        seam_call(seam, 0x006ff9e0, obj, &[1, 1]);
    }
}

/// 0x007234e0 - queued cast attempt.
/// if !can_cast(queued_item, false, &effect, 0) (premise):
///   if (this-0x80) == global player:
///     player seam 0x0076d910( seam 0x0044f5b0(queued_item_type) )
///     seam 0x0061b850( queued_item seam 0x004073c0(effect), 0,0,0, 2.0f )
/// else: process = actor.process; if process -> process.finish(1) seam
pub fn f_007234e0(seam: Seam, obj: &mut Obj, can_cast: bool, is_global_player: bool,
    effect: i32, process_nonnull: bool) {
    if !can_cast {
        if is_global_player {
            let t = seam_call(seam, 0x0044f5b0, obj, &[]);
            seam_call(seam, 0x0076d910, obj, &[t]);
            let v = seam_call(seam, 0x004073c0, obj, &[effect as i64]);
            seam_call(seam, 0x0061b850, obj, &[v, 0, 0, 0, 2.0f32.to_bits() as i64]);
        }
    } else if process_nonnull {
        seam_call(seam, 0x007234e0, obj, &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resistance_721720() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, a: &[i64]| -> i64 { a[0] };
        let mut vals = [0i64; 32];
        vals[19] = 3.0f32.to_bits() as i64;
        // effects empty -> 1.0 regardless
        assert_eq!(f_00721720(&mut seam, &mut o, true, false, 5, false, false, 0, -1, false, false, &vals, 0.0, 0.0), 1.0);
        // type 5, result false -> target = values[19] = 3.0; seam returns target
        assert_eq!(f_00721720(&mut seam, &mut o, false, false, 5, false, true, 0, -1, false, false, &vals, 0.0, 0.0), 3.0);
        // type 8 with food bit1 -> 1.0
        assert_eq!(f_00721720(&mut seam, &mut o, false, false, 8, false, true, 2, -1, false, false, &vals, 0.0, 0.0), 1.0);
        // boundary: index -1 vs 0; target==0 branch: type 5 with values[19]=0, index 0 -> resistance=values[0]
        vals[19] = 0; vals[0] = 7.0f32.to_bits() as i64;
        let mut seam2 = |_c: u32, _o: &mut Obj, a: &[i64]| -> i64 { if a.len() > 1 { a[1] } else { 0 } };
        assert_eq!(f_00721720(&mut seam2, &mut o, false, false, 5, false, true, 0, 0, true, false, &vals, 0.0, 0.0), 7.0);
        assert_eq!(f_00721720(&mut seam2, &mut o, false, false, 5, false, true, 0, -1, true, false, &vals, 0.0, 0.0), 0.0);
    }
    #[test]
    fn cast_gate_721af0() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 1i64;
        assert!(!f_00721af0(&mut seam, &mut o, true, 3, false, 0, 0, 0, false, 0, 0, 0, false, false));
        assert!(f_00721af0(&mut seam, &mut o, true, 4, false, 0, 0, 0, false, 0, 0, 0, false, false));
        assert!(f_00721af0(&mut seam, &mut o, false, 3, false, 0, 0, 0, false, 0, 0, 0, false, false));
    }
}
