// Script condition evaluators, group A. Each function mirrors the canon
// computation trace: result is zeroed first, then conditionally overwritten,
// the debug-log seam fires last, and the return value is always true.

/// Seam for a reference-like object used by several evaluators.
pub trait RefSeam {
    fn is_actor(&self) -> bool;
    fn valid(&self) -> bool;
}

/// VA 00513100: masked low-nibble flag word mapped to 1..4.
pub fn eval_00513100(obj: Option<&dyn RefSeam>, flags: u32, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some(o) = obj {
        if o.valid() {
            let f = flags & 15;
            if f & 1 != 0 {
                *result = 1.0;
            } else if f & 2 != 0 {
                *result = 2.0;
            } else if f & 4 != 0 {
                *result = 3.0;
            } else if f & 8 != 0 {
                *result = 4.0;
            }
        }
    }
    true
}

/// VA 005112a0: waiting check. 1.0 when actor and waiting seam holds.
pub fn eval_005112a0(
    obj: Option<&(dyn RefSeam + 'static)>,
    waiting: bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(o) = obj {
        if o.is_actor() && waiting {
            *result = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("Is Waiting >> {:.2}", result));
    }
    true
}

/// VA 00512500: ghost check, same trace shape as 005112a0.
pub fn eval_00512500(
    obj: Option<&(dyn RefSeam + 'static)>,
    ghost: bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(o) = obj {
        if o.is_actor() && ghost {
            *result = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("GetGhost >> {:.2}", result));
    }
    true
}

/// VA 00513f50: measured value via seam; scale constant is a named seam.
pub fn eval_00513f50(
    valid: bool,
    present: bool,
    measure: &dyn Fn(f32) -> f64,
    scale_seam: f32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present && valid {
        *result = measure(scale_seam);
    }
    if log_enabled {
        log.push(format!("{}", result));
    }
    true
}

/// VA 00514180: angle via seam with the canon float constant 3.1415927.
pub fn eval_00514180(
    valid: bool,
    present: bool,
    argument: i32,
    angle_fn: &dyn Fn(i32, f32) -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present && valid {
        *result = angle_fn(argument, 3.1415927_f32);
    }
    if log_enabled {
        log.push(format!("{}", result));
    }
    true
}

/// VA 00511a60: 1.0 when valid and the base-object check seam holds.
pub fn eval_00511a60(
    present: bool,
    valid: bool,
    base_present: bool,
    base_check: bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present && valid && base_present && base_check {
        *result = 1.0;
    }
    if log_enabled {
        log.push(format!("{}", result));
    }
    true
}
