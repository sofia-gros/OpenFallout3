// Group 6: larger rows (6 rows).

use crate::process_model::{Obj, Seam, seam_call};

/// 0x00720f20 - per-frame actor update (slot 154 of the main vtables).
/// Premises encode sub-object virtual results (MAPPING). Canon order:
/// if !v1d0() return; if !v1d0.unk18 return;
/// seam 0x004f5430(); unk60.v418(this) (vdispatch premise seam)
/// item = v1e4()
/// if v21c() && item && item seam 0x0045d680(0xa6) && unk60 && unk60.v73c():
///   ebx = 0; f = item.field(+0xd0); now = unk60.v744();
///   t = (unsigned)((double)f * 1000.0)
///   if t > now { g = item.field(+0xd0); now2 = v744();
///     t2 = (unsigned)((double)g * -1000.0);
///     ebx = (unsigned)(-(now2 as i32) - t2) / 33 }
///   item seam 0x004617a0( unk60.v73c seam 0x0048bb10(ebx) )
///   if ebx > unk60.v73c.field(+0x00) { unk60.v738(0); unk60.v740(0) }
/// if unk10c && unk60 && seam 0x00424eb0() && unk1c.field(+0x04)==0x2b
///   && !v388() && item && item seam 0x0045d680(0xa5):
///   seam 0x006fd990(1); v2a0(); item seam 0x0045fba0(0x14, 0xa5, -1, 0.0, -1);
///   e = item.field(+0xe4); if e { e.field(+0x48) = e.field(+0x30);
///     item seam 0x00462020(this, 0.0, e.field(+0x30)); item seam 0x0045f3c0(this) }
///   seam 0x006fd3d0(); unk10c = 0 (field +0x10c)
/// if unk60 { if global_mode(0x0108d0a0)==4 && this==global_actor(0x0108d014)
///     { unk60.v734(this, seam 0x007cf120() * global_k) }
///   else { unk60.v734(this, global_k) } }   // global_k = 0x01090bac premise
/// if !v22c(0) && unk60 && unk60.v450() && item && item.field(+0xf0)==0
///   { seam 0x00702430(0x11, item) }
/// seam 0x0070d7d0(item, a1)
/// a1 = if !v21c() { if unk_f8 {G1} else {G2} } else { if unk_f8 {G3} else {G4} }
///   (globals 0x0108d750 / 0x0108d764 / 0x0108d798 / 0x0108d870, premises)
/// seam 0x0071f3c0(1.0, a1)
/// float->unsigned conversions: canon (unsigned)(double) truncates
/// toward zero; modelled on the f64 value with Rust `as` (premise:
/// value in range, MAPPING).
#[allow(clippy::too_many_arguments)]
pub fn f_00720f20(seam: Seam, obj: &mut Obj, a1_in: f32, v1d0: bool, v1d0_unk18: bool,
    item: i64, item_d0: f32, v21c: bool, item_a6: bool, unk60: bool, v73c: bool,
    now: u32, v73c_unk00: u32, gate2: bool, v450: bool, item_f0: u32,
    global_mode: u32, is_global_actor: bool, _cf120: f32, global_k: f32,
    a1_globals: [f32; 4]) -> f32 {
    if !v1d0 { return a1_in; }
    if !v1d0_unk18 { return a1_in; }
    seam_call(seam, 0x004f5430, obj, &[]);
    let mut ebx: u32 = 0;
    if v21c && item != 0 && item_a6 && unk60 && v73c {
        let t = (item_d0 as f64 * 1000.0) as u32;
        if t > now {
            let t2 = (item_d0 as f64 * -1000.0) as u32;
            ebx = (0u32.wrapping_sub(now).wrapping_sub(t2)) / 33;
        }
        seam_call(seam, 0x004617a0, obj, &[ebx as i64]);
        if ebx > v73c_unk00 {
            seam_call(seam, 0x00720f20, obj, &[0]);
        }
    }
    if obj.word(0x10c) != 0 && unk60 && gate2 {
        seam_call(seam, 0x006fd990, obj, &[1]);
        seam_call(seam, 0x0045fba0, obj, &[0x14, 0xa5, -1, 0, -1]);
        seam_call(seam, 0x006fd3d0, obj, &[]);
        obj.set_word(0x10c, 0);
    }
    if unk60 {
        if global_mode == 4 && is_global_actor {
            let v = seam_call(seam, 0x007cf120, obj, &[]);
            seam_call(seam, 0x00720f20, obj, &[(f32::from_bits(v as u32) * global_k).to_bits() as i64]);
        } else {
            seam_call(seam, 0x00720f20, obj, &[global_k.to_bits() as i64]);
        }
    }
    if unk60 && v450 && item != 0 && item_f0 == 0 {
        seam_call(seam, 0x00702430, obj, &[0x11, item]);
    }
    seam_call(seam, 0x0070d7d0, obj, &[item, a1_in.to_bits() as i64]);
    let unk_f8 = obj.byte(0xf8) != 0;
    let a1 = if !v21c {
        if unk_f8 { a1_globals[0] } else { a1_globals[1] }
    } else if unk_f8 { a1_globals[2] } else { a1_globals[3] };
    seam_call(seam, 0x0071f3c0, obj, &[1.0f32.to_bits() as i64, a1.to_bits() as i64]);
    a1
}

/// 0x00728690 - package command. Premise-driven version of the canon
/// sequence: locked check; process reset/clear/package; activity check;
/// package = seam 0x005a9b40(0x25); package.flags |= 6; location and
/// target-data sub-objects are created, attached, destroyed and freed
/// (seam markers in canon order); package.type = 0x1d;
/// package.target seams 0x005ad700(0), 0x005ad730(target), 0x007f9240(0);
/// process.refresh; saved-process store seam 0x004139e0(...) when a
/// package exists; then the canon tail (FIN check against the canon
/// body, which continues past the store call): process SetArguments
/// (first, second, third); InstallPackage(package, false, true)
/// dispatch seam (modelled like 0x00728f50's Dispatch); and the
/// argument release seam 0x006f7540(target).
pub fn f_00728690(seam: Seam, obj: &mut Obj, locked: bool, target: i64,
    activity: bool, activity_check: bool, has_package: bool,
    first: i64, second: i64, third: i64) {
    if locked { return; }
    seam_call(seam, 0x00728690, obj, &[0]);
    if activity && activity_check { seam_call(seam, 0x00728690, obj, &[]); }
    let package = seam_call(seam, 0x005a9b40, obj, &[0x25]);
    seam_call(seam, 0x005accf0, obj, &[0]);
    seam_call(seam, 0x005acd90, obj, &[]);
    seam_call(seam, 0x005a3bc0, obj, &[package]);
    seam_call(seam, 0x0086ba60, obj, &[]);
    seam_call(seam, 0x005a40f0, obj, &[package]);
    seam_call(seam, 0x0086ba60, obj, &[]);
    seam_call(seam, 0x005ad700, obj, &[0]);
    seam_call(seam, 0x005ad730, obj, &[target]);
    seam_call(seam, 0x007f9240, obj, &[0]);
    if has_package { seam_call(seam, 0x004139e0, obj, &[]); }
    seam_call(seam, 0x00728690, obj, &[first, second, third]);
    seam_call(seam, 0x00728690, obj, &[package, 0, 1]);
    seam_call(seam, 0x006f7540, obj, &[target]);
}

/// 0x00728f50 - request dispatch. If active (premise) return.
/// process reset/clear/state seams; activity-changed seam when the
/// activity premise chain holds; request = seam 0x005a9b40(0x26);
/// request.flags |= 6; task sub-object create/attach/delete seams;
/// parameter sub-object create/attach/delete seams; request.type = 0x2f;
/// property seams 0x005ad700(0), 0x005ad730(argument), 0x007f9240(0);
/// process.prepare; if process.state { handle seam 0x004139e0(...) }
/// dispatch(request, 0, 1) seam; argument seam 0x006f7540().
pub fn f_00728f50(seam: Seam, obj: &mut Obj, active: bool, argument: i64,
    activity: bool, activity_check: bool, has_state: bool) {
    if active { return; }
    seam_call(seam, 0x00728f50, obj, &[0]);
    if activity && activity_check { seam_call(seam, 0x00728f50, obj, &[]); }
    let request = seam_call(seam, 0x005a9b40, obj, &[0x26]);
    seam_call(seam, 0x005accf0, obj, &[0]);
    seam_call(seam, 0x005acd90, obj, &[]);
    seam_call(seam, 0x005a3bc0, obj, &[request]);
    seam_call(seam, 0x005a40f0, obj, &[request]);
    seam_call(seam, 0x005ad700, obj, &[0]);
    seam_call(seam, 0x005ad730, obj, &[argument]);
    seam_call(seam, 0x007f9240, obj, &[0]);
    if has_state { seam_call(seam, 0x004139e0, obj, &[]); }
    seam_call(seam, 0x00728f50, obj, &[request, 0, 1]);
    seam_call(seam, 0x006f7540, obj, &[argument]);
}

/// 0x00728da0 - cached weight query; returns f32.
/// count/ids are locals. If field(+0x1a4) < 0.0:
///   field = 0.0; base = query seam 0x0040ab00();
///   if base: for i in 0..20 { child = base seam 0x00483eb0(i, 0);
///     if child { form = child.field(+0x08);
///       id = seam 0x00c0050a(form, 0, globals) ;
///       if id != 0 { found = ids[0..count] contains id (inner loop with
///         early break on match, canon order);
///         if !found { field += child seam 0x0047d400(&field_09c);
///           ids[count++] = id; }
///       child seam 0x0047fd30(); global seam 0x0086ba60(child) } } }
/// result: if global_limit (0x00f61e90 premise) > 0.0
///   { cur < limit ? cur : limit } else { field }
/// Children are supplied as a premise array of (present, form_id, weight).
pub fn f_00728da0(seam: Seam, obj: &mut Obj, children: &[(bool, i32, f32)], global_limit: f32) -> f32 {
    if obj.f32_at(0x1a4) < 0.0 {
        obj.set_f32(0x1a4, 0.0);
        let base = seam_call(seam, 0x0040ab00, obj, &[]);
        if base != 0 {
            let mut ids = [0i32; 20];
            let mut count = 0usize;
            for i in 0..20 {
                let (present, id, weight) = children[i];
                if present {
                    if id != 0 {
                        let mut found = false;
                        for j in 0..count {
                            if found { break; }
                            found = ids[j] == id;
                        }
                        if !found {
                            let cur = obj.f32_at(0x1a4);
                            obj.set_f32(0x1a4, cur + weight);
                            ids[count] = id;
                            count += 1;
                        }
                    }
                    seam_call(seam, 0x0047fd30, obj, &[i as i64]);
                    seam_call(seam, 0x0086ba60, obj, &[i as i64]);
                }
            }
        }
    }
    let cur = obj.f32_at(0x1a4);
    if global_limit > 0.0 {
        if cur < global_limit { cur } else { global_limit }
    } else { cur }
}

/// 0x00725180 - DetectionTaskData slot 5: detection tick for one actor.
/// chance = (float)field(+0x30) * global (0x01090bac premise);
/// if !(chance < 5.0) chance = 5.0;
/// random = seam 0x0044a2d0(); roll = random seam 0x0086c4b0(-1) (unsigned)
/// if actor && actor.eligible (premise):
///   if actor.enabled && !actor.process.state (premise):
///     distance = actor seam 0x004edbf0(player, 0, 0) (premise value)
///     if actor != player && !global seam 0x008257f0():
///       if !(actor.value < 0.0) || actor.mode == 3 || actor.excluded(0):
///         if actor.value < 0.0 { player seam 0x0077a250(actor) }
///         actor.reset seam
///       else if global seam 0x00617c50(1) <= 0.0:
///         actor.adjust( (float)(0.0 + (chance - 0.0) * (float)roll
///           * (1.0/4294967296.0)) )   [double math in canon, cast to float]
///         if actor.extra.eligible(actor):
///           score = player seam 0x007086f0(1, actor, &outA, type, 0, 0, &outB)
///           good = actor seam 0x00710630(...) || actor seam 0x00703950(...)
///             || ((status==0||status==1) && inventory checks)
///           if distance < *setting1 { global seam 0x0078bd90(actor) }
///           if (float)score >= *setting2 { player seam 0x0077a0e0(actor, good, 0) }
///           else if !outB && !outA { player seam 0x0077a250(actor) }
///           else { player seam 0x0077a0e0(actor, good, 1) }
///   ++field(+0x3c)   [canon increments inside the actor&&eligible block]
#[allow(clippy::too_many_arguments)]
pub fn f_00725180(seam: Seam, obj: &mut Obj, global_k: f32, roll: u32,
    actor: i64, eligible: bool, enabled: bool, state: bool, distance: f32,
    is_player: bool, global_blocked: bool, actor_value: f32, actor_mode: i32,
    excluded: bool, sense_check: f32, extra_eligible: bool, score: i32,
    good_a: bool, good_b: bool, status: u32, inv_ok: bool,
    setting1: f32, setting2: f32, out_a: bool, out_b: bool) {
    let mut chance = obj.word(0x30) as f32 * global_k;
    if !(chance < 5.0) { chance = 5.0; }
    seam_call(seam, 0x0044a2d0, obj, &[]);
    seam_call(seam, 0x0086c4b0, obj, &[-1]);
    if actor != 0 && eligible {
        if enabled && !state && !is_player && !global_blocked {
            if !(actor_value < 0.0) || actor_mode == 3 || excluded {
                if actor_value < 0.0 { seam_call(seam, 0x0077a250, obj, &[actor]); }
                seam_call(seam, 0x00725180, obj, &[actor]);
            } else if sense_check <= 0.0 {
                let adj = (0.0f64 + (chance as f64 - 0.0) * roll as f64 * (1.0 / 4294967296.0)) as f32;
                seam_call(seam, 0x00725180, obj, &[adj.to_bits() as i64]);
                if extra_eligible {
                    let good = good_a || good_b
                        || ((status == 0 || status == 1) && inv_ok);
                    if distance < setting1 { seam_call(seam, 0x0078bd90, obj, &[actor]); }
                    if (score as f32) >= setting2 {
                        seam_call(seam, 0x0077a0e0, obj, &[actor, good as i64, 0]);
                    } else if !out_b && !out_a {
                        seam_call(seam, 0x0077a250, obj, &[actor]);
                    } else {
                        seam_call(seam, 0x0077a0e0, obj, &[actor, good as i64, 1]);
                    }
                }
            }
        }
        let c = obj.word(0x3c);
        obj.set_word(0x3c, c + 1);
    }
    let _ = distance;
}

/// 0x00726210 - PackageUpdateTaskData slot 5: reference update.
/// if !reference return; flags = reference.flags;
/// if bit21 return; if bit5 return; if bit11 return;
/// if !reference.process || reference seam 0x007650b0() return;
/// actor = null; update_related = true;
/// if reference.is_actor { actor = reference; if !actor.enabled return;
///   if actor seam 0x007019e0() { actor.process.update seam;
///     update_related = false; ++process_updates (field +0x40, canon Updater struct;
///     FIN check corrected the earlier +0x08 premise); actor.process.pending = true } }
/// if update_related { reference.update(0.0) seam; ++generic_updates }
/// if actor && player seam 0x0076c8e0() { actor seam 0x006fbd90(G);
///   actor seam 0x006fbe50(G) }   // G = 0x00dbcbd0 premise value
/// if reference seam 0x007650b0() { active = 0 (field +0x18) }
/// if !update_related return;
/// owner = &reference.related; if !owner return (member address: always
///   non-null in canon, the check is on the member pointer value premise)
/// related = owner seam 0x0040dd80(); if !related return;
/// selected/working lists: for each related node with reference:
///   working seam 0x0061c430(original)
/// for each working node: if !node.reference break;
///   selected.append_if_unrelated(node.reference, actor) (premise list)
/// for each selected node: owner seam 0x004175f0(node.reference)
/// selected seam 0x006c8220(); delete; working seam 0x006c8220(); delete;
/// if related.head seam 0x00645c20() { owner seam 0x0040dd90() }
/// List contents are premises: (working_refs, selected_refs).
#[allow(clippy::too_many_arguments)]
pub fn f_00726210(seam: Seam, obj: &mut Obj, reference: i64, flags: u32,
    process_nonnull: bool, check_650b0_first: bool, is_actor: bool, enabled: bool,
    check_019e0: bool, player_check: bool, check_650b0_second: bool,
    related_nonnull: bool, working_refs: &[i64], selected_refs: &[i64],
    head_check: bool) {
    if reference == 0 { return; }
    if (flags >> 21) as u8 & 1 != 0 { return; }
    if (flags >> 5) as u8 & 1 != 0 { return; }
    if (flags >> 11) as u8 & 1 != 0 { return; }
    if !process_nonnull || check_650b0_first { return; }
    let mut actor: i64 = 0;
    let mut update_related = true;
    if is_actor {
        actor = reference;
        if !enabled { return; }
        if check_019e0 {
            seam_call(seam, 0x00726210, obj, &[actor, 0]);
            update_related = false;
            let c = obj.word(0x40);
            obj.set_word(0x40, c + 1);
        }
    }
    if update_related {
        seam_call(seam, 0x00726210, obj, &[0]);
        let c = obj.word(0x3c);
        obj.set_word(0x3c, c + 1);
    }
    if actor != 0 && player_check {
        seam_call(seam, 0x006fbd90, obj, &[actor]);
        seam_call(seam, 0x006fbe50, obj, &[actor]);
    }
    if check_650b0_second { obj.set_word(0x18, 0); }
    if !update_related { return; }
    if !related_nonnull { return; }
    for r in working_refs { seam_call(seam, 0x0061c430, obj, &[*r]); }
    for r in selected_refs { seam_call(seam, 0x004175f0, obj, &[*r]); }
    seam_call(seam, 0x006c8220, obj, &[]);
    seam_call(seam, 0x006c8220, obj, &[]);
    if head_check { seam_call(seam, 0x0040dd90, obj, &[]); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weight_728da0() {
        let mut o = Obj::new(None);
        o.set_f32(0x1a4, -1.0);
        let mut children = [(false, 0, 0.0f32); 20];
        children[0] = (true, 5, 1.5);
        children[1] = (true, 5, 2.5); // duplicate id: not added
        children[2] = (true, 7, 1.0);
        children[3] = (true, 0, 9.0); // id 0: skipped add but still released
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { if c == 0x0040ab00 { 1 } else { 0 } };
        assert_eq!(f_00728da0(&mut seam, &mut o, &children, 0.0), 2.5);
        // cached: second call does not recompute
        assert_eq!(f_00728da0(&mut seam, &mut o, &children, 0.0), 2.5);
        // limit clamp: boundary cur == limit -> limit
        assert_eq!(f_00728da0(&mut seam, &mut o, &children, 2.5), 2.5);
        assert_eq!(f_00728da0(&mut seam, &mut o, &children, 2.0), 2.0);
    }
    #[test]
    fn update_gates_726210() {
        let mut o = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 0i64;
        // bit21 set -> early return, no counters
        f_00726210(&mut seam, &mut o, 1, 1 << 21, true, false, false, true, false, false, false, true, &[], &[], false);
        assert_eq!(o.word(0x3c), 0);
        f_00726210(&mut seam, &mut o, 1, 1 << 5, true, false, false, true, false, false, false, true, &[], &[], false);
        assert_eq!(o.word(0x3c), 0);
        f_00726210(&mut seam, &mut o, 1, 1 << 11, true, false, false, true, false, false, false, true, &[], &[], false);
        assert_eq!(o.word(0x3c), 0);
        // clean flags -> generic update counter increments
        f_00726210(&mut seam, &mut o, 1, 0, true, false, false, true, false, false, false, true, &[], &[], false);
        assert_eq!(o.word(0x3c), 1);
    }
    #[test]
    fn chance_clamp_725180() {
        // chance >= 5 clamps: observable via adjust seam arg when path taken;
        // here only the early seams run because actor is null.
        let mut o = Obj::new(None);
        o.set_word(0x30, 100);
        let log = std::cell::RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { log.borrow_mut().push(c); 0 };
        f_00725180(&mut seam, &mut o, 1.0, 0, 0, false, false, false, 0.0, false, false, 0.0, 0, false, 0.0, false, 0, false, false, 0, false, 0.0, 0.0, false, false);
        assert_eq!(log.borrow().as_slice(), &[0x0044a2d0, 0x0086c4b0]);
        assert_eq!(o.word(0x3c), 0); // actor null: no increment
    }
}
