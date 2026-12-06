// Script condition evaluators, batch B.

// VA 00510390: actor-base id equality.
pub trait Base510390 {
    fn id_value(&self) -> i32;
}
pub trait T510390 {
    fn actor_base(&self) -> Option<&dyn Base510390>;
}
pub fn eval_00510390(
    object: Option<&dyn T510390>,
    expected: i32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(o) = object {
        if let Some(b) = o.actor_base() {
            if b.id_value() == expected {
                *result = 1.0;
            }
        }
    }
    if log_enabled {
        log.push(format!("00510390 result {:.2}", result));
    }
    true
}

/// VA 00511fc0: faction-member murder flag bit 0.
pub trait T511fc0 {
    fn query_flags(&self) -> u32;
}
pub fn eval_00511fc0(
    object: Option<&dyn T511fc0>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if o.query_flags() & 1 != 0 {
            *out = 1.0;
        }
    }
    if log_enabled {
        if *out != 0.0 {
            log.push("PC murdered a faction member.".to_string());
        } else {
            log.push("PC did not Murder a faction member.".to_string());
        }
    }
    true
}

/// VA 005120a0: faction PC-enemy flag. Canon ignores the ref object.
pub trait T5120a0 {
    fn pc_an_enemy(&self) -> bool;
}
pub fn eval_005120a0(
    faction: Option<&dyn T5120a0>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(f) = faction {
        if f.pc_an_enemy() {
            *result = 1.0;
        }
    }
    if log_enabled {
        if *result != 0.0 {
            log.push("PC attacked a faction member.".to_string());
        } else {
            log.push("PC did not attack a faction member.".to_string());
        }
    }
    true
}

/// VA 00513390: emotion-value stub — canon calls v182 when v63 holds but
/// never writes `out` after zeroing it. Object is dereferenced unchecked in
/// canon, so it is a required seam here.
pub fn eval_00513390(
    v63: &dyn Fn() -> bool,
    v182: &dyn Fn(),
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if v63() {
        v182();
    }
    if log_enabled {
        log.push(format!("GetEmotionValue >> {:.2}", out));
    }
    true
}

/// VA 00513310: emotion value; -1 when emotion use is disabled. Object is
/// dereferenced unchecked in canon, so it is a required seam here.
pub trait T513310 {
    fn is_mobile_object(&self) -> bool;
    fn emotion(&self) -> f64;
    fn use_emotion(&self) -> bool;
}
pub fn eval_00513310(
    obj: &dyn T513310,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if obj.is_mobile_object() {
        *result = obj.emotion();
        if !obj.use_emotion() {
            *result = -1.0;
        }
    }
    if log_enabled {
        log.push(format!("GetEmotion >> {:.2}", result));
    }
    true
}

/// VA 005124a0: two-step predicate. Object unchecked in canon: required seam.
pub trait T5124a0 {
    fn check(&self) -> bool;
    fn step2(&self) -> bool;
}
pub fn eval_005124a0(
    object: &dyn T5124a0,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if object.check() && object.step2() {
        *result = 1.0;
    }
    if log_enabled {
        log.push(format!("005124a0 result {:.2}", result));
    }
    true
}

/// VA 00511ad0: package-near-PC value via vtable predicate.
pub trait T511ad0 {
    fn predicate(&self) -> bool;
    fn value(&self) -> f64;
}
pub fn eval_00511ad0(
    object: Option<&dyn T511ad0>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if o.predicate() {
            *out = o.value();
        }
    }
    if log_enabled {
        log.push(format!("is continuing package near PC value {:.2}", out));
    }
    true
}

/// VA 00514110: VATS left-target visibility value.
pub trait T514110 {
    fn predicate(&self) -> bool;
    fn value(&self, arg: i32, seam_const: f64) -> f64;
}
pub fn eval_00514110(
    object: Option<&dyn T514110>,
    arg: i32,
    seam_const: f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if o.predicate() {
            *out = o.value(arg, seam_const);
        }
    }
    if log_enabled {
        log.push(format!("VATSLeftTargetVisible >> {:.2}", out));
    }
    true
}

/// VA 0050f190: canon does NOT zero the result; it writes only inside the
/// check branch and logs the local value copy.
pub trait T50f190 {
    fn check(&self) -> bool;
    fn value(&self) -> f64;
}
pub fn eval_0050f190(
    object: Option<&dyn T50f190>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    if let Some(o) = object {
        if o.check() {
            let value = o.value();
            *result = value;
            if log_enabled {
                log.push(format!("0050f190 value {:.2}", value));
            }
        }
    }
    true
}

/// VA 00515680: killer-object check. Canon does NOT zero `out`.
pub trait T515680 {
    fn slot64(&self) -> bool;
    fn state_present(&self) -> bool;
    fn slot139(&self, arg: i32) -> bool;
    fn component_value(&self) -> Option<usize>;
}
pub trait Other515680 {
    fn contains(&self, value: usize) -> bool;
}
pub fn eval_00515680(
    object: Option<&dyn T515680>,
    other: Option<&dyn Other515680>,
    log_enabled: bool,
    log: &mut Vec<String>,
    out: &mut f64,
) -> bool {
    if let Some(o) = object {
        if o.slot64() && o.state_present() && o.slot139(0) {
            if let Some(oth) = other {
                if let Some(value) = o.component_value() {
                    if oth.contains(value) {
                        *out = 1.0;
                    }
                }
            }
        }
    }
    if log_enabled {
        log.push(format!("IsKillerObject >> {:.2}", out));
    }
    true
}

/// VA 00513050: targeted-actor check. Canon log-flag test is inside the
/// actor branch. Identity tokens stand in for pointers.
pub trait T513050 {
    fn unk100(&self) -> bool;
    fn unk22c(&self, arg: i32) -> bool;
    fn unk_b8(&self) -> usize;
}
pub fn eval_00513050(
    actor: Option<&dyn T513050>,
    target: usize,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(a) = actor {
        if a.unk100() {
            if a.unk22c(0) && target == a.unk_b8() {
                *result = 1.0;
            }
            if log_enabled {
                log.push(format!("00513050 result {:.2}", result));
            }
        }
    }
    true
}

/// VA 00514d30: equipped-form membership in the query set.
/// slot form: (form type, form identity token).
pub trait Proc514d30 {
    fn slot_form(&self) -> Option<(u32, usize)>;
}
pub trait T514d30 {
    fn valid(&self) -> bool;
    fn process(&self) -> Option<&dyn Proc514d30>;
}
pub fn eval_00514d30(
    reference: Option<&dyn T514d30>,
    query_contains: Option<&dyn Fn(usize) -> bool>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(r) = reference {
        if r.valid() {
            if let (Some(p), Some(q)) = (r.process(), query_contains) {
                if let Some((form_type, form_id)) = p.slot_form() {
                    if form_type == 0x28 && q(form_id) {
                        *result = 1.0;
                    }
                }
            }
        }
    }
    if log_enabled {
        log.push(format!("00514d30 result {:.2}", result));
    }
    true
}

/// VA 005123c0: player-object query value; only when the object is the
/// player global itself.
pub fn eval_005123c0(
    object_token: usize,
    player_token: usize,
    player_query: &dyn Fn() -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if object_token == player_token && player_token != 0 {
        *result = player_query();
    }
    if log_enabled {
        log.push(format!("005123c0 result {:.2}", result));
    }
    true
}
