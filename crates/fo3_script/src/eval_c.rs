// Script condition evaluators, batch C (stateful / arithmetic).

/// VA 005100c0: GetInCell with a one-entry global cache.
/// Identity tokens stand in for pointers. Cache: (ref token, cell token,
/// cached float). Cell param counts only when its form type is 0x39;
/// ref param counts only for form types 0x3a..=0x40.
pub struct Cache5100c0 {
    pub cached_ref: usize,
    pub cached_cell: usize,
    pub cached_value: f32,
}
pub trait Ref5100c0 {
    fn parent_cell(&self) -> Option<(usize, String)>;
}
pub fn eval_005100c0(
    cache: &mut Cache5100c0,
    ref_object: Option<(usize, &dyn Ref5100c0)>,
    param1: Option<(u32, usize, String, usize)>, // (form type, cell token, cell name, cell name length)
    param2_form_type: Option<u32>,
    param2_ref: Option<(usize, &dyn Ref5100c0)>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut cell: Option<(usize, String, usize)> = None;
    if let Some((ft, tok, name, len)) = param1 {
        if ft == 0x39 {
            cell = Some((tok, name, len));
        }
    }
    let mut refr: Option<(usize, &dyn Ref5100c0)> = None;
    if let Some(ft) = param2_form_type {
        if (0x3a..=0x40).contains(&ft) {
            refr = param2_ref;
        }
    }
    if refr.is_none() {
        refr = ref_object;
    }
    if let Some((rtok, robj)) = refr {
        if rtok == cache.cached_ref && cell.as_ref().map(|c| c.0).unwrap_or(0) == cache.cached_cell {
            *result = cache.cached_value as f64;
        } else {
            // Canon re-tests ref for null before GetParentCell (always true here).
            let ref_cell = robj.parent_cell();
            if let (Some((_, ref_name)), Some((_, cell_name, cell_len))) = (ref_cell, &cell) {
                if strnicmp(&ref_name, cell_name, *cell_len) == 0 {
                    *result = 1.0;
                }
            }
            let value = *result;
            cache.cached_ref = rtok;
            cache.cached_value = value as f32;
            cache.cached_cell = cell.as_ref().map(|c| c.0).unwrap_or(0);
        }
    }
    if log_enabled {
        log.push(format!("005100c0 result {:.2}", result));
    }
    true
}

/// Case-insensitive prefix compare of exactly `n` bytes (canon _strnicmp).
fn strnicmp(a: &str, b: &str, n: usize) -> i32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    for i in 0..n {
        let (ca, cb) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        let (la, lb) = (ca.to_ascii_lowercase(), cb.to_ascii_lowercase());
        if la != lb || ca == 0 {
            return la as i32 - lb as i32;
        }
    }
    0
}

/// VA 005103f0: cached base-value lookup by form type.
/// Base seam returns (form type, direct value, query-seam value).
pub struct Cache5103f0 {
    pub cached_owner: usize,
    pub cached_value: u32,
}
pub fn eval_005103f0(
    cache: &mut Cache5103f0,
    owner: Option<(usize, u32, u32, &dyn Fn() -> u32)>, // (token, base type, base value, query get)
    expected: u32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some((tok, base_type, base_value, query_get)) = owner {
        let value: u32;
        if tok == cache.cached_owner && cache.cached_owner != 0 {
            value = cache.cached_value;
        } else {
            value = match base_type {
                0x16 => base_value,
                0x2a | 0x2b => query_get(),
                _ => 0,
            };
            cache.cached_owner = tok;
            cache.cached_value = value;
        }
        if value == expected {
            *result = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("005103f0 result {:.2}", result));
    }
    true
}

/// VA 0050ecf0: rotation axis in degrees. Canon does NOT zero the result;
/// axis is the raw int param ('X'=88, 'Y'=89, 'Z'=90). Scale is a seam
/// constant. The log call is inside `if(object)`.
pub struct Vec3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub fn eval_0050ecf0(
    rotation: Option<Vec3f>,
    axis: i32,
    scale: f32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    if let Some(r) = rotation {
        match axis {
            88 => *result = (r.x * scale) as f64,
            89 => *result = (r.y * scale) as f64,
            90 => *result = (r.z * scale) as f64,
            _ => {}
        }
        if log_enabled {
            log.push(format!("0050ecf0 axis {} result {:.2}", axis, result));
        }
    }
    true
}

/// VA 00510d00: heading angle to target, wrapped to [-pi, pi], in degrees.
/// Canon constants: wrap bounds +/-3.1415927f, step 6.2831855f,
/// degree factor 57.2957763671875 (f64 literal in canon).
pub trait T510d00 {
    fn is_mobile_object(&self) -> bool;
    fn pos(&self) -> (f32, f32, f32);
    fn current_target_distance(&self, arg: bool) -> f32;
}
pub fn eval_00510d00(
    ref_object: Option<&dyn T510d00>,
    target: Option<&dyn T510d00>,
    heading_angle: &dyn Fn(f32, f32, f32) -> f32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut pmobile: Option<&dyn T510d00> = None;
    if let Some(r) = ref_object {
        if r.is_mobile_object() {
            pmobile = Some(r);
        }
    }
    if let (Some(m), Some(t)) = (pmobile, target) {
        let (sx, sy, sz) = m.pos();
        let (tx, ty, tz) = t.pos();
        let dy = ty - sy;
        let dz = tz - sz;
        let hx = tx - sx;
        let target_angle = heading_angle(hx, dy, dz);
        *result = (target_angle - m.current_target_distance(false)) as f64;
        // Canon wrap constants are f32 literals compared against the
        // double result; keep their exact f32 values.
        while *result < -(3.1415927f32 as f64) {
            *result += 6.2831855f32 as f64;
        }
        while *result > 3.1415927f32 as f64 {
            *result -= 6.2831855f32 as f64;
        }
        *result *= 57.2957763671875f64;
    }
    if log_enabled {
        log.push(format!("Heading Angle: {:.2}", result));
    }
    true
}

/// VA 0050e650: GetVATSValue. Returns the `ok` flag (false when no target
/// or index outside 0..18). Target fields are seam snapshots; identity
/// tokens stand in for pointers.
pub struct Target50e650 {
    pub unk00: usize,
    pub unk04: bool,
    pub unk06: bool,
    pub unk07: bool,
    pub unk10: usize,
    pub unk0c_form: Option<usize>, // form token; its unk1C field below
    pub unk0c_field1c: Option<usize>,
    pub inner30: Option<usize>,    // target->unk14->unk30 token
    pub inner30_field_f4: i32,     // inner->unkF4
    pub inner50: Option<usize>,    // target->unk14->unk50 token
    pub flag58_2: bool,
    pub flag58_4: bool,
    pub flag58_5: bool,
    pub flag58_6: bool,
    pub flag58_7: bool,
}
pub trait Ref50e650 {
    fn set_contains(&self, key: usize) -> bool;
    fn vtbl_unk10c(&self, form: usize) -> bool;
}
pub fn eval_0050e650(
    mode: u32,
    target_mode4: &dyn Fn() -> Option<Target50e650>,
    target_other: &dyn Fn() -> Option<Target50e650>,
    index: i32,
    refr: Option<(usize, &dyn Ref50e650)>,
    case4_seam: &dyn Fn(Option<usize>) -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let mut ok = false;
    let target: Option<Target50e650> = if mode == 4 {
        target_mode4()
    } else if mode == 2 || mode == 3 {
        target_other()
    } else {
        None
    };
    if let Some(t) = target {
        if index >= 0 && index < 18 {
            let ref_tok = refr.map(|r| r.0).unwrap_or(0);
            match index {
                1 => {
                    if let (Some(r), Some(v)) = (refr, t.inner30) {
                        if r.1.set_contains(v) {
                            *result = 1.0;
                        }
                    }
                }
                3 => {
                    if let (Some(form), Some(r)) = (t.unk0c_field1c, refr) {
                        if r.1.set_contains(form) {
                            *result = 1.0;
                        }
                    }
                }
                10 => {
                    if let (Some(value), Some(r)) = (t.inner50, refr) {
                        if r.1.set_contains(value) {
                            *result = 1.0;
                        }
                    }
                }
                0 => {
                    if refr.is_some() && t.inner30 == Some(ref_tok) {
                        *result = 1.0;
                    }
                }
                15 => {
                    if t.inner30.is_some() {
                        if t.inner30_field_f4 == ref_tok as i32 {
                            *result = 1.0;
                        }
                    } else if refr.is_none() {
                        *result = 1.0;
                    }
                }
                2 => {
                    if let (Some(r), Some(form)) = (refr, t.unk0c_field1c) {
                        if !r.1.vtbl_unk10c(form) {
                            *result = 1.0;
                        }
                    }
                }
                5 => {
                    // Canon compares raw pointers (null == null holds).
                    if ref_tok == t.unk10 {
                        *result = 1.0;
                    }
                }
                6 => {
                    if ref_tok == t.unk00 {
                        *result = 1.0;
                    }
                }
                7 => *result = if t.unk04 { 1.0 } else { 0.0 },
                8 => *result = if t.flag58_2 { 1.0 } else { 0.0 },
                9 => {
                    if let (Some(r), Some(form)) = (refr, t.inner50) {
                        if !r.1.vtbl_unk10c(form) {
                            *result = 1.0;
                        }
                    }
                }
                4 => {
                    *result = case4_seam(t.unk0c_form);
                }
                11 => *result = if t.flag58_4 { 1.0 } else { 0.0 },
                12 => *result = if t.flag58_6 { 1.0 } else { 0.0 },
                13 => *result = if t.flag58_5 { 1.0 } else { 0.0 },
                14 => *result = if t.flag58_7 { 1.0 } else { 0.0 },
                16 => *result = if t.unk06 { 1.0 } else { 0.0 },
                17 => *result = if t.unk07 { 1.0 } else { 0.0 },
                _ => {}
            }
            ok = true;
        }
    }
    if log_enabled {
        log.push(format!(
            "GetVATSValue {}, {} -> {:.2}",
            index, ref_tok_of(refr), result
        ));
    }
    ok
}
fn ref_tok_of(r: Option<(usize, &dyn Ref50e650)>) -> usize {
    r.map(|x| x.0).unwrap_or(0)
}
