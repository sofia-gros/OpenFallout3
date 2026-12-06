// Pure-math and value-pipeline rows. Unidentified global constants are
// seam parameters; every arithmetic step follows the canon order.

#[derive(Clone, Copy, Default)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub struct Inner {
    pub unkdc: i32,
}

pub struct Outer {
    pub inner: Inner,
}

// Row 007a9c70 (HELD-family getter, trivial): return o->inner->unkDC == 0 (as char)
pub fn inner_is_zero(o: &Outer) -> i8 {
    (o.inner.unkdc == 0) as i8
}

// Row 007b7a70: v = v*v; disc = v*v - g*(g*x*x + 2*y*v); if (disc > 0)
// { s = sqrt(disc); r1 = (v-s)/(g*x); r2 = (v+s)/(g*x); r = high ? max(r1,r2) : min(r1,r2);
// return atan(r) } return 0.785398185
pub fn projectile_angle(x: f32, y: f32, v: f32, g: f32, high: bool) -> f32 {
    let v = v * v;
    let disc = v * v - g * (g * x * x + 2.0 * y * v);
    if disc > 0.0 {
        let s = disc.sqrt();
        let r1 = (v - s) / (g * x);
        let r2 = (v + s) / (g * x);
        let r = if high {
            if r1 > r2 { r1 } else { r2 }
        } else if r1 < r2 {
            r1
        } else {
            r2
        };
        return r.atan();
    }
    0.785398185f32
}

#[derive(Clone, Copy)]
pub struct Weapon {
    pub kind: i32,
    pub skill: f32,
}

// Row 007b7810: base = actor_base seam; if (!weapon) return unarmed * base;
// if (weapon->type > 2) return base * 128.0; return curve(weapon->skill) * base
pub fn weapon_value(
    base: f32,
    weapon: Option<&Weapon>,
    unarmed: f32,
    curve: impl Fn(f32) -> f32,
) -> f32 {
    match weapon {
        None => unarmed * base,
        Some(w) => {
            if w.kind > 2 {
                return base * 128.0;
            }
            curve(w.skill) * base
        }
    }
}

// Row 007b8e70: base = base seam; if (amount == -1.0) amount = fallback seam;
// amount = (float)(amount * scale seam); amount += base; if (!(amount > 0)) amount = 0; return amount
pub fn scaled_amount(
    mut amount: f32,
    base: f32,
    fallback: impl FnOnce(i32) -> f32,
    scale: f64,
) -> f32 {
    if amount == -1.0 {
        amount = fallback(0);
    }
    amount = (amount as f64 * scale) as f32;
    amount += base;
    if !(amount > 0.0) {
        amount = 0.0;
    }
    amount
}

// Row 007b92a0: if (a.x == b.x && a.y == b.y) return combine(a, c);
// d = c - b; distSq = d.sqr_length; if (distSq == 0) return combine(a, c);
// if (limit^2 > distSq) { len = sqrt(distSq); t = limit / len; c = d * t + b } return combine(a, c)
pub fn clamp_point(
    a: Pt,
    b: Pt,
    mut c: Pt,
    limit: f32,
    combine: impl Fn(Pt, Pt) -> Pt,
) -> Pt {
    if a.x == b.x && a.y == b.y {
        return combine(a, c);
    }
    let d = Pt { x: c.x - b.x, y: c.y - b.y, z: c.z - b.z };
    let dist_sq = d.x * d.x + d.y * d.y + d.z * d.z;
    if dist_sq == 0.0 {
        return combine(a, c);
    }
    if limit * limit > dist_sq {
        let len = dist_sq.sqrt();
        let t = limit / len;
        c = Pt { x: d.x * t + b.x, y: d.y * t + b.y, z: d.z * t + b.z };
    }
    combine(a, c)
}

// Row 007a2c00: bounds fetched by seam (caller passes first/second);
// sum = first + second; *out = sum * 0.5; delta = first - second; return delta.length_squared
pub fn bounds_midpoint(first: Pt, second: Pt, out: &mut Pt) -> f32 {
    let sum = Pt { x: first.x + second.x, y: first.y + second.y, z: first.z + second.z };
    *out = Pt { x: sum.x * 0.5, y: sum.y * 0.5, z: sum.z * 0.5 };
    let delta = Pt { x: first.x - second.x, y: first.y - second.y, z: first.z - second.z };
    delta.x * delta.x + delta.y * delta.y + delta.z * delta.z
}

pub struct CachedFloat {
    pub cached: f32,
    pub source: u32,
    pub input: u32,
}

// Row 007bbba0: if (cached >= 0) return cached; cached = eval(source, input);
// if (modifier present) { factor = value * c1 * c2 + c3; cached *= factor } return cached
pub fn cached_value(
    state: &mut CachedFloat,
    eval: impl FnOnce(u32, u32) -> f32,
    modifier: Option<(f32, f32, f32, f32)>,
) -> f32 {
    if state.cached >= 0.0 {
        return state.cached;
    }
    state.cached = eval(state.source, state.input);
    if let Some((value, c1, c2, c3)) = modifier {
        let factor = value * c1 * c2 + c3;
        state.cached *= factor;
    }
    state.cached
}

#[derive(Default)]
pub struct Thing {
    pub count: i32,
    pub value: f32,
}

// Row 007bca90: p = slot; if (!p) return; v = clamp_low(clamp_high(1.0, 1.0 - (a * 2.0) / b));
// p->count += 1; p->value = v   (clamp helpers are seams: canon names them but not their bodies)
pub fn clamp_store(
    slot: Option<&mut Thing>,
    a: f32,
    b: f32,
    clamp_high: impl Fn(f32, f32) -> f32,
    clamp_low: impl Fn(f32) -> f32,
) {
    let p = match slot {
        Some(p) => p,
        None => return,
    };
    let one = 1.0f32;
    let v = clamp_low(clamp_high(one, one - (a * 2.0) / b));
    p.count += 1;
    p.value = v;
}

// Row 007ac160: if (!force) { d = *b - a->pos; len2 = d.length_sq;
// if (len2 > 4194304.0) return false } return trace seam ? true : false
pub fn force_or_range(pos: Pt, target: &Pt, force: bool, trace_check: impl FnOnce() -> bool) -> bool {
    if !force {
        let d = Pt { x: target.x - pos.x, y: target.y - pos.y, z: target.z - pos.z };
        let len2 = d.x * d.x + d.y * d.y + d.z * d.z;
        if len2 > 4194304.0 {
            return false;
        }
    }
    trace_check()
}
