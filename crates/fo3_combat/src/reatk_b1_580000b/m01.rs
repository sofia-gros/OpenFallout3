//! Pure formulas and evaluators (addresses in MAPPING.md).
//! Unidentified globals are seam parameters; nothing is invented.

// ---------- 00582f00 ----------
/// Weapon fields read by the formula (offsets in MAPPING.md).
pub struct WeaponScale {
    pub kind: i8,
    pub flags: u32,
    pub divisor_field: f32,
    pub scale_field: f32,
}
/// 00582f00: actor value (index 14) scaled by weapon divisor / count
/// multiplier / optional weapon scale. `actor_value` is the actor's
/// value-getter seam; `global_mult` is the unidentified global float seam.
pub fn actor_value_scaled(actor_value: Option<&dyn Fn(i32) -> f32>, weapon: Option<&WeaponScale>, count: i32, global_mult: f32) -> f32 {
    let kind: i8 = if let Some(w) = weapon { w.kind } else { -1 };
    let mut divisor = 1.0f32;
    if let Some(w) = weapon {
        if w.flags & 2 != 0 {
            divisor = w.divisor_field;
            if divisor == 0.0 { divisor = 1.0; }
        }
    }
    let value = if let Some(get) = actor_value { get(14) } else { 0.0 };
    let multiplier = if weapon.is_some() && kind != 0 { (count as f32 + 1.0) * global_mult } else { 1.0 };
    let mut result = multiplier * value / divisor;
    if let Some(w) = weapon {
        if w.scale_field >= 0.0 { result *= w.scale_field; }
    }
    result
}

// ---------- 00582fd0 ----------
/// Unidentified global ints read by the roll (seam).
pub struct ChanceSettings {
    pub limit_base: i32,
    pub second_base: i32,
}
/// 00582fd0: one roll against two limits, then the actor-mode override.
/// `roll_raw` is the random source's raw return (taken modulo 100 here, in
/// body order); outputs are written through `first` / `second`.
pub fn chance_outcome(roll_raw: u32, chance: i32, base: i32, bonus: i32, flat: bool, actor_mode: Option<i32>, s: &ChanceSettings, first: &mut bool, second: &mut bool) {
    *second = false;
    *first = false;
    let roll = (roll_raw % 100) as i32;
    let limit;
    if flat {
        limit = chance + bonus;
    } else {
        let total = (s.limit_base + bonus) as f64;
        limit = (total * (chance as f32 * 0.01f32) as f64) as i32;
    }
    let limit2 = base + s.second_base;
    if roll < limit {
        *first = true;
    } else if roll < limit2 {
        *second = true;
    }
    if let Some(mode) = actor_mode {
        if *first || *second {
            match mode {
                1 => { *first = false; *second = true; }
                2 => { *first = true; *second = false; }
                3 => { *first = false; *second = false; }
                _ => {}
            }
        }
    }
}

// ---------- 00582460 ----------
/// Item fields read by the formula.
pub struct RateItem {
    pub skill: u8,
    pub item_type: i8,
    pub base: f32,
    pub flags: u8,
    pub count: u8,
    pub scale: f32,
    pub default_rate: f32,
    pub key_field: u32,
}
/// Stats-object seams: key lookup, index-to-key, entry value by selector.
pub struct RateStats<'a> {
    pub lookup: &'a dyn Fn(u32, i32) -> u16,
    pub index_key: &'a dyn Fn(u16) -> u32,
    pub entry: &'a dyn Fn(u16, i32) -> Option<f32>,
}
/// 00582460: base * rate * scale, where the rate optionally combines a
/// per-use value when averaging. `type_table` is the per-type key table
/// seam; `make_key` is the key-composition callee seam.
pub fn item_use_rate(item: &RateItem, stats: Option<&RateStats>, average: bool, type_table: &[i32], make_key: &dyn Fn(i32, i32, u32, i32) -> u32) -> f32 {
    let mut rate = 0.0f32;
    let mut use_value = 0.0f32;
    if let (Some(st), true) = (stats, average) {
        let mut skill_key = item.skill as u32 + 0x8e;
        if skill_key == 0xff { skill_key = 0x8e; }
        let key_id = make_key(0, type_table[item.item_type as usize], skill_key, 0);
        let index = (st.lookup)(key_id, 0);
        if (st.index_key)(index) == skill_key {
            if let Some(v) = (st.entry)(index, 1) {
                use_value = item.base * v;
            }
        }
    }
    if item.flags & 2 == 0 && stats.is_some() {
        let st = stats.unwrap();
        let mut key = item.key_field;
        if key == 0xff { key = 0x20; }
        let key_id = make_key(0, type_table[item.item_type as usize], key, 0);
        let index = (st.lookup)(key_id, 0);
        if (st.index_key)(index) == key {
            // Canon dereferences the entry without a null check here; a
            // missing entry is a canon-side null dereference (undefined
            // behaviour, out of scope) — the draft keeps rate unchanged.
            if let Some(v) = (st.entry)(index, 3) {
                rate = 1.0 / v;
            }
        }
    } else {
        rate = item.default_rate;
    }
    if average && use_value > 0.0 && rate > 0.0 {
        let is_weapon = item.item_type >= 3 && item.item_type <= 12;
        let is_gun = item.item_type >= 3 && item.item_type <= 9;
        let count = if is_weapon && !is_gun { 1.0 } else { item.count as f32 };
        let per_use = use_value / count;
        let sum = per_use + 1.0 / rate;
        rate = 1.0 / sum;
    }
    item.base * rate * item.scale
}

// ---------- 005817e0 ----------
/// Tail-object chain result (all four short-circuit conditions).
pub struct TailInfo {
    pub first_ok: bool,
    pub second_ok: bool,
    pub has_object: bool,
    pub check_ok: bool,
}
/// Seams for the indexed value lookup: per-index setting (value, id) from
/// the unidentified tables, the actor value getters, the two combine
/// callees, the tail chain and the bonus setting value.
pub struct IndexValueSeams<'a> {
    pub setting: Option<(f32, i32)>,
    pub combine: &'a dyn Fn(f32, f32, f32) -> f32,
    pub value_a: &'a dyn Fn(i32) -> f32,
    pub value_b1: &'a dyn Fn(i32) -> f32,
    pub value_b6: &'a dyn Fn(i32) -> f32,
    pub adjust: &'a dyn Fn(i32, f32) -> f32,
    pub tail: Option<TailInfo>,
    pub bonus_setting: f32,
}
/// 005817e0: setting value for indices 0x20..=0x2d, optionally combined
/// with actor values, plus a conditional tail bonus.
pub fn actor_value_by_index(index: u32, flag: bool, s: &IndexValueSeams) -> f32 {
    let mut result = 0.0f32;
    if index.wrapping_sub(0x20) <= 0xd {
        let (setting_value, id) = s.setting.unwrap_or((0.0, -1));
        result = setting_value;
        if id != -1 {
            if !flag {
                result = (s.combine)(result, (s.value_a)(id), (s.value_a)(0xb));
            } else {
                let base0b = (s.value_b6)(0xb) as f64;
                let base_id = (s.value_b6)(id) as f64;
                result = (s.combine)(
                    result,
                    (s.adjust)(id, ((s.value_b1)(id) as f64 + base_id) as f32),
                    (s.adjust)(0xb, ((s.value_b1)(0xb) as f64 + base0b) as f32),
                );
            }
        }
        if let Some(t) = &s.tail {
            if t.first_ok && t.second_ok && t.has_object && t.check_ok {
                result += s.bonus_setting;
            }
        }
    }
    result
}

// ---------- 00587170 ----------
/// The 18 unidentified float settings, in address order (see MAPPING.md).
pub struct WanderSettings {
    pub s5870: f32, pub s587c: f32, pub s5888: f32, pub s5894: f32,
    pub s58a0: f32, pub s58ac: f32, pub s58b8: f32, pub s58c4: f32,
    pub s58d0: f32, pub s58dc: f32, pub s58e8: f32, pub s58f4: f32,
    pub s5918: f32, pub s5924: f32, pub s5930: f32, pub s593c: f32,
    pub s5948: f32, pub s5954: f32,
}
/// Wander state: countdown timer and current velocity.
pub struct Wander {
    pub timer: f32,
    pub vx: f32,
    pub vy: f32,
}
/// 00587170: count the timer down by `dt`; on expiry pick a new timer and
/// velocity by state group, then always integrate velocity into x/y.
/// `chance` is the probability callee seam, `rand_range` the ranged-random
/// callee seam; call order matches the body (timer, then vy, then vx).
pub fn wander_step(w: &mut Wander, state: i32, x: &mut f32, y: &mut f32, dt: f32, s: &WanderSettings, chance: &mut dyn FnMut(f32) -> bool, rand_range: &mut dyn FnMut(f32, f32) -> f32) {
    w.timer -= dt;
    if w.timer <= 0.0 {
        match state {
            -1 | 0 | 8 | 11 => {
                if chance(0.3) {
                    w.timer = rand_range(2.0, 3.0);
                    w.vx = 0.0; w.vy = 0.0;
                } else {
                    w.timer = rand_range(0.5, 1.5);
                    w.vy = rand_range(s.s58dc, s.s58d0);
                    w.vx = rand_range(s.s58f4, s.s58e8);
                }
            }
            2 | 4 => {
                if chance(0.3) {
                    w.timer = rand_range(3.0, 4.0);
                    w.vx = 0.0; w.vy = 0.0;
                } else {
                    w.timer = rand_range(0.5, 1.5);
                    w.vy = rand_range(s.s587c, s.s5870);
                    w.vx = rand_range(s.s5894, s.s5888);
                }
            }
            3 | 9 | 12 => {
                w.timer = rand_range(2.0, 3.0);
                if chance(0.3) {
                    w.vx = 0.0; w.vy = 0.0;
                } else {
                    w.vy = rand_range(s.s58ac, s.s58a0);
                    w.vx = rand_range(s.s58c4, s.s58b8);
                }
            }
            1 | 6 => {
                w.timer = rand_range(0.5, 1.5);
                w.vy = 0.0;
                if chance(0.5) { w.vx = 0.0; } else { w.vx = rand_range(s.s5924, s.s5918); }
            }
            5 => {
                if chance(0.3) {
                    w.timer = rand_range(3.0, 4.0);
                    w.vx = 0.0; w.vy = 0.0;
                } else {
                    w.timer = rand_range(0.5, 1.5);
                    w.vy = rand_range(s.s593c, s.s5930);
                    w.vx = rand_range(s.s5954, s.s5948);
                }
            }
            _ => {}
        }
    }
    *x += w.vx;
    *y += w.vy;
}
