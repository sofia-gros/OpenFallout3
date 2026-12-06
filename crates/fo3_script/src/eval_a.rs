// Script condition evaluators, batch A. Trace pattern per canon body:
// result slot written first (where the canon writes it), conditional
// overwrite next, debug-log seam last, return value as in canon.

/// VA 0050f840: ready+check(1) gate.
pub trait T50f840 {
    fn ready(&self) -> bool;
    fn check(&self, mode: u32) -> bool;
}
pub fn eval_0050f840(
    obj: Option<&dyn T50f840>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = obj {
        if o.ready() && o.check(1) {
            *out = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("0050f840 result {:.2}", out));
    }
    true
}

/// VA 00513c30: process value sum. Canon log call is inside the actor branch.
pub trait Proc513c30 {
    fn value760(&self) -> f64;
    fn value750(&self) -> f64;
    fn value758(&self) -> f64;
}
pub trait T513c30 {
    fn is_actor(&self) -> bool;
    fn current_process(&self) -> Option<&dyn Proc513c30>;
    fn name(&self) -> String;
}
pub fn eval_00513c30(
    reference: Option<&dyn T513c30>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(r) = reference {
        if r.is_actor() {
            *result = 0.0;
            if let Some(p) = r.current_process() {
                *result = p.value760() + p.value750() + p.value758();
            }
            if log_enabled {
                log.push(format!("00513c30 {} {:.2}", r.name(), result));
            }
        }
    }
    true
}

/// VA 00511310: idle-playing check via two-step seam.
/// `actor_state` is Some(blocked-flag result) when the form and its actor exist.
pub fn eval_00511310(
    actor_state: Option<bool>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(blocked) = actor_state {
        if !blocked {
            *out = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("Is Idle Playing >> {:.2}", out));
    }
    true
}

/// VA 00513ce0: marker state; second flag overwrites with seam constant.
pub trait Val513ce0 {
    fn flag1(&self) -> bool;
    fn flag2(&self) -> bool;
}
pub trait T513ce0 {
    fn value(&self) -> Option<&dyn Val513ce0>;
}
pub fn eval_00513ce0(
    object: Option<&dyn T513ce0>,
    marker_value: f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if let Some(v) = o.value() {
            if v.flag1() {
                *out = 1.0;
                if v.flag2() {
                    *out = marker_value;
                }
            }
        }
    }
    if log_enabled {
        log.push(format!("marker state = {:.0}", out));
    }
    true
}

/// VA 00514320: ignoring-crime check via vtable slots 64 and 200.
/// Canon fetches the name for the log even when object is null (original UB
/// in that case); here the name seam is only consulted when object exists.
pub trait T514320 {
    fn slot64(&self) -> bool;
    fn slot200(&self) -> bool;
    fn name(&self) -> String;
}
pub fn eval_00514320(
    object: Option<&dyn T514320>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if o.slot64() && o.slot200() {
            *out = 1.0;
        }
    }
    if log_enabled {
        let name = object.map(|o| o.name()).unwrap_or_default();
        if *out > 0.0 {
            log.push(format!("{} is ignoring crime", name));
        } else {
            log.push(format!("{} is not ignoring crime", name));
        }
    }
    true
}

/// VA 00513870: default seam value, overwritten by measure when object exists.
pub fn eval_00513870(
    object: Option<&dyn Fn() -> f64>,
    default_value: f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = default_value;
    if let Some(m) = object {
        *result = m();
    }
    if log_enabled {
        log.push(format!("00513870 result {:.2}", result));
    }
    true
}

/// VA 00512a20: deep chain check; `chain_result` is None when any link is null.
pub trait T512a20 {
    fn check(&self) -> bool;
    fn field140_present(&self) -> bool;
    fn chain_result(&self) -> Option<bool>;
}
pub fn eval_00512a20(object: Option<&dyn T512a20>, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some(o) = object {
        if o.check()
            && o.field140_present()
            && matches!(o.chain_result(), Some(true))
        {
            *result = 1.0;
        }
    }
    true
}

/// VA 00510a50: value from global-object seam chain (arg 100 in canon).
pub fn eval_00510a50(
    value_seam: &dyn Fn() -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    let value = value_seam();
    *result = value;
    if log_enabled {
        log.push(format!("00510a50 value {:.2}", value));
    }
    true
}

/// VA 00512b40: canon writes *result=1 first, then overwrites with the
/// float form of the negated seam flag.
pub fn eval_00512b40(
    seam_flag: &dyn Fn() -> bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 1.0;
    let value: f32 = if seam_flag() { 0.0 } else { 1.0 };
    *result = value as f64;
    if log_enabled {
        log.push(format!("00512b40 value {:.2}", value));
    }
    true
}

/// VA 00514980: manager seam predicate as float.
pub fn eval_00514980(
    seam_pred: &dyn Fn() -> bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    let value: f32 = if seam_pred() { 1.0 } else { 0.0 };
    *result = value as f64;
    if log_enabled {
        log.push(format!("00514980 value {:.2}", value));
    }
    true
}

/// VA 00514a40: manager value field read directly (no zeroing in canon).
pub fn eval_00514a40(
    seam_value: &dyn Fn() -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = seam_value();
    if log_enabled {
        log.push(format!("00514a40 result {:.2}", result));
    }
    true
}

/// VA 00510710: current-object type equality. Canon re-reads the type
/// parameter through a volatile pointer; modelled as a plain read.
pub fn eval_00510710(
    type_param: i32,
    current_type: &dyn Fn() -> Option<i32>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    let t = type_param;
    *result = 0.0;
    // Canon calls the current-object getter twice (guard, then ->type).
    if t != 0 && current_type().is_some() {
        if let Some(ct) = current_type() {
            if ct == t {
                *result = 1.0;
            }
        }
    }
    if log_enabled {
        log.push(format!("00510710 result {:.2}", result));
    }
    true
}
