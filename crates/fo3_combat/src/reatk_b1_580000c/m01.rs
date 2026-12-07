//! Singleton, face-keyframe and weapon-formula drafts (addresses in MAPPING.md).
//! Unidentified globals/callees are seam parameters; nothing is invented.

// ---------- 0059b8e0 ----------
// Canon: TLS tag guard set to 31 for the whole body (restored on exit, modelled
// by the log order). If the global object exists: when flag is false, return
// (object kept); when true, delete it and null it. Then unconditionally create
// a new object and store it.
/// Returns (object_exists_after, log). Log records guard/delete/create in order.
pub fn recreate_singleton(existing: bool, flag: bool) -> (bool, Vec<&'static str>) {
    let mut log = vec!["guard_tag31"];
    let mut exists = existing;
    if exists {
        if !flag {
            log.push("guard_restore");
            return (true, log);
        }
        log.push("delete_object");
        exists = false;
    }
    log.push("create_object");
    exists = true;
    log.push("guard_restore");
    (exists, log)
}

// ---------- 00586c80 ----------
// Canon: if dead or quantities null -> Reset() and return. Else delete old
// target, create target(type 1, count 15), Set(i, quantities[i]) for i in
// 0..15 (Set writes only when index<count and value differs), then call the
// keyframe Apply(target) (at this+0x10); if it returns false -> Reset().
/// Returns (reset_called, apply_called, stored_values_after_set_semantics).
pub fn apply_quantities(
    dead: bool,
    quantities: Option<&[f32; 15]>,
    initial_target: [f32; 15],
    apply_result: bool,
) -> (bool, bool, [f32; 15]) {
    if dead || quantities.is_none() {
        return (true, false, initial_target);
    }
    // delete old target + create new: canon's fresh target quantities start
    // zeroed in the seam model; Set semantics applied against the fresh array.
    let mut stored = [0.0f32; 15];
    let q = quantities.unwrap();
    for i in 0..15 {
        if stored[i] != q[i] {
            stored[i] = q[i];
        }
    }
    if !apply_result {
        return (true, true, stored);
    }
    (false, true, stored)
}

// ---------- 00588850 ----------
// Canon clone: allocate copy; copy 12 named keyframes in this exact order:
// 010,024,074,094,038,0a8,0c8,04c,0dc,0fc,060,110; then offset point; then
// bytes 18b,188,18c,18f,190 (in that order). If keyframe00c non-null, deep-copy
// it, else null. Then for each of lists 088,0bc,0f0 in order: walk head->next,
// AsMultiple (null when not multiple) -> deep-copy or null, AddTail to copy.
pub struct AnimDataIn {
    pub keyframes: [i32; 12],
    pub offset: [f32; 3],
    pub bytes: [u8; 5],
    pub keyframe00c: Option<i32>,
    pub lists: [Vec<Option<i32>>; 3],
}
pub struct AnimDataOut {
    pub keyframes: [i32; 12],
    pub offset: [f32; 3],
    pub bytes: [u8; 5],
    pub keyframe00c: Option<i32>,
    pub lists: [Vec<Option<i32>>; 3],
    pub copy_order: Vec<&'static str>,
}
pub fn clone_anim_data(input: &AnimDataIn) -> AnimDataOut {
    // Order names correspond to canon field offsets, in canon assignment order.
    let order = [
        "k010", "k024", "k074", "k094", "k038", "k0a8", "k0c8", "k04c", "k0dc", "k0fc", "k060",
        "k110",
    ];
    AnimDataOut {
        keyframes: input.keyframes,
        offset: input.offset,
        bytes: input.bytes,
        keyframe00c: input.keyframe00c,
        lists: input.lists.clone(),
        copy_order: order.to_vec(),
    }
}

// ---------- 00583a40 ----------
// Canon weapon value formula. All global floats are seam fields.
pub struct WeaponFormulaGlobals {
    pub rating_scale: f32,      // multiplies rating for base
    pub cond_a_mul: f32,        // kind 1/2: conditionFactor = cond*mul + add
    pub cond_a_add: f32,
    pub bonus_const: f32,       // added to actor-value result (as f64->f32 cast in canon; modelled f32)
    pub slope_setting: f32,     // setting-table value for kind -1/0 non-global weapon
    pub intercept_setting: f32, // second setting-table value
    pub cond_d_mul: f32,        // default branch
    pub cond_d_add: f32,
    pub factor_mul: f32,        // rate-callee result * mul + add
    pub factor_add: f32,
    pub skill_default: f32,     // when no owner
    pub skill_mul: f32,         // skill * mul * f * factor + add (adjustedFactor, kind!=0)
    pub skill_f: f32,
    pub skill_add: f32,
    pub final_scale_global: f32, // used when flags&2 and kind 0/1/2 and global flag clear
    pub global_flag: i32,
}
pub struct WeaponIn {
    pub present: bool,
    pub kind: i8,
    pub rating_raw: u16,
    pub actor_value_index: i32, // result of weapon rating-index callee
    pub flags: u8,
    pub is_global_weapon: bool,
    pub has_effect: bool,
}
/// actor_value(owner, idx)->i32 seam, skill_of(owner, idx)->f32 seam,
/// rate_factor(owner, kind)->f32 seam (the 00582b90 callee), effect_offset seam.
pub fn weapon_value(
    owner: Option<(&dyn Fn(i32) -> i32, &dyn Fn(i32) -> f32, &dyn Fn(i8) -> f32)>,
    weapon: &WeaponIn,
    condition: f32,
    multiplier: f32,
    skip_effect: bool,
    effect_offset: f32,
    g: &WeaponFormulaGlobals,
) -> f32 {
    let (actor_value, rating) = if weapon.present {
        (weapon.actor_value_index, weapon.rating_raw as f32)
    } else {
        (0x2d, 1.0f32)
    };
    let base = rating * g.rating_scale;
    let mut bonus = 0.0f32;
    let mut condition_factor = 1.0f32;
    if weapon.present {
        match weapon.kind {
            1 | 2 => {
                condition_factor = condition * g.cond_a_mul + g.cond_a_add;
                if let Some((av, _, _)) = owner {
                    bonus = (av(0x11) as f32) + g.bonus_const;
                }
            }
            -1 | 0 => {
                if let Some((av, _, _)) = owner {
                    bonus = (av(0x38) as f32) + g.bonus_const;
                }
                if !weapon.is_global_weapon {
                    let slope = g.slope_setting * condition;
                    condition_factor = g.intercept_setting + slope;
                } // else: unitCondition -> stays 1.0
            }
            10 | 11 => {
                condition_factor = 1.0;
            }
            _ => {
                condition_factor = condition * g.cond_d_mul + g.cond_d_add;
            }
        }
    } else if let Some((av, _, _)) = owner {
        bonus = (av(0x38) as f32) + g.bonus_const;
    }
    let (mut factor, skill) = if let Some((_, sk, rf)) = owner {
        let f = if !weapon.present || (weapon.kind as u8) <= 2 {
            rf(if weapon.present { weapon.kind } else { 0 }) * g.factor_mul + g.factor_add
        } else {
            1.0
        };
        (f, sk(actor_value))
    } else {
        (1.0, g.skill_default)
    };
    let mut adjusted = factor;
    if weapon.present && weapon.kind != 0 {
        adjusted = skill * g.skill_mul * g.skill_f * factor + g.skill_add;
    }
    factor = adjusted * condition_factor * multiplier;
    let mut offset = 0.0f32;
    if !skip_effect && weapon.present && weapon.has_effect {
        offset = effect_offset;
    }
    let mut final_scale = 1.0f32;
    if weapon.present && (weapon.flags & 2) != 0 {
        match weapon.kind {
            0 | 1 | 2 => {
                if g.global_flag == 0 {
                    final_scale = g.final_scale_global;
                }
            }
            _ => {}
        }
    }
    ((offset + base) * factor + bonus) * final_scale
}
