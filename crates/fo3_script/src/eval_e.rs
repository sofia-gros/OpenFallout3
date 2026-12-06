// Script condition evaluators, batch E (B1-12b2 remainder).
// Trace pattern per canon body: result slot zeroed first, conditional
// overwrite next, debug-log seam last, return value as in canon.

/// VA 00515270: sneaking check. Canon calls the flags getter twice as
/// two separate expressions with short-circuit between them:
/// (flags() & 0x400) && !(flags() & 0x800). Canon dereferences the
/// actor unconditionally after the valid() gate; a null actor there is
/// original UB and is not reproduced (see MAPPING.md).
pub trait SneakActor {
    /// Vtable valid() slot at offset 0x100.
    fn valid(&self) -> bool;
    /// Flags getter; called once or twice per the trace above.
    fn flags(&mut self) -> u32;
    fn name(&self) -> String;
}
pub fn eval_00515270(
    input: Option<&mut dyn SneakActor>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    let mut name = String::new();
    if let Some(a) = input {
        if a.valid() {
            if (a.flags() & 0x400) != 0 && (a.flags() & 0x800) == 0 {
                *out = 1.0;
            }
            name = a.name();
        }
    }
    if log_enabled {
        if *out != 0.0 {
            log.push(format!("{} is sneaking", name));
        } else {
            log.push(format!("{} is not sneaking", name));
        }
    }
    true
}

/// VA 00513ee0: VATS right-area-free evaluator. The area function
/// returns f32 in canon and is widened into the f64 result slot.
pub trait VatsActor {
    /// Vtable IsEssentialActor slot at offset 0x100.
    fn is_essential_actor(&self) -> bool;
    /// Area query; `target` is the canon param1 pointer as a token,
    /// `angle` is the canon f32 literal 1.5707963705062866.
    fn right_area_free(&mut self, target: Option<usize>, angle: f32) -> f32;
}
pub fn eval_00513ee0(
    object: Option<&mut dyn VatsActor>,
    target: Option<usize>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if o.is_essential_actor() {
            *out = o.right_area_free(target, 1.5707963705062866f32) as f64;
        }
    }
    if log_enabled {
        log.push(format!("VATSRightAreaFree >> {:.2}", out));
    }
    true
}

/// VA 00510230: race-match evaluator. Canon: actor form is the input's
/// base form when its type byte (offset 4) == 42; the race form is the
/// other form when its type byte == 7; result is 1.0 iff the actor
/// form's race pointer (offset 304) equals the race form pointer.
/// Pointer identity is modelled as token equality. The canon log
/// format string is an unidentified global; the log line uses the
/// lane-convention placeholder (see MAPPING.md).
pub struct Form10230 {
    pub form_type: u8,
    pub race: Option<usize>,
    pub token: usize,
}
pub fn eval_00510230(
    input_base: Option<&Form10230>,
    other: Option<&Form10230>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let actor = match input_base {
        Some(f) if f.form_type == 42 => Some(f),
        _ => None,
    };
    let race = match other {
        Some(f) if f.form_type == 7 => Some(f),
        _ => None,
    };
    if let (Some(a), Some(r)) = (actor, race) {
        if a.race == Some(r.token) {
            *result = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("00510230 result {:.2}", result));
    }
    true
}

/// VA 00511420: guard check. Canon AsType returns the base form when
/// its kind byte (offset 4) == 42, else null; the condition pointer
/// sits at offset 304 of the base form.
pub struct GuardForm<'a> {
    pub kind: u8,
    pub condition_check: Option<&'a dyn Fn() -> bool>,
}
pub fn eval_00511420(
    base: Option<&GuardForm>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(b) = base {
        let typed = if b.kind == 42 { Some(b) } else { None };
        if let Some(t) = typed {
            if let Some(check) = t.condition_check {
                if check() {
                    *out = 1.0;
                }
            }
        }
    }
    if log_enabled {
        log.push(format!("Is Guard >> {:.2}", out));
    }
    true
}

/// VA 005133f0: water-activator check on the current object obtained
/// from the canon global getter. query() is the vtable slot at
/// offset 0x140.
pub fn eval_005133f0(
    get_current: &dyn Fn() -> Option<usize>,
    query: &dyn Fn(usize) -> bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(object) = get_current() {
        if query(object) {
            *out = 1.0;
        }
    }
    if log_enabled {
        log.push(format!("IsWaterActivator >> {:.2}", out));
    }
    true
}
