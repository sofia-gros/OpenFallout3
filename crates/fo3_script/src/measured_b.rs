// Script condition evaluators, group B. Same trace discipline as group A.

/// VA 00511060: process-level switch. Returns via result; always true.
pub fn eval_00511060(
    present: bool,
    is_actor: bool,
    has_process_owner: bool,
    process_level: Option<i32>,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present && is_actor && has_process_owner {
        if let Some(level) = process_level {
            *result = match level {
                0 => 0.0,
                1 => 1.0,
                2 => 2.0,
                3 => 3.0,
                4 => 4.0,
                18 => 5.0,
                28 => 6.0,
                20 => 7.0,
                21 => 8.0,
                24 => 9.0,
                22 => 10.0,
                23 => 11.0,
                25 => 12.0,
                5 => 13.0,
                6 => 14.0,
                7 => 15.0,
                8 => 16.0,
                9 => 17.0,
                10 => 18.0,
                11 => 19.0,
                19 => 20.0,
                26 => 21.0,
                27 => 24.0,
                29 => 28.0,
                30 => 29.0,
                31 => 32.0,
                16 => 33.0,
                15 => 34.0,
                14 => 35.0,
                12 => 36.0,
                13 => 37.0,
                _ => -1.0,
            };
        }
    }
    if log_enabled {
        log.push(format!("{}", result));
    }
    true
}

/// VA 00510bf0: alerted value; early true returns keep result at 0.
pub fn eval_00510bf0(
    present: bool,
    v64: bool,
    alert_value: i32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if !present {
        return true;
    }
    if !v64 {
        return true;
    }
    let value = alert_value as f64;
    *result = value;
    if log_enabled {
        log.push(format!("GetIsAlerted: {:.2}", value));
        return true;
    }
    true
}

/// VA 005138d0: ratio of two seam metrics sharing one seam id.
pub fn eval_005138d0(
    first_present: bool,
    first_valid: bool,
    second_present: bool,
    first_metric: &dyn Fn(u32) -> f64,
    second_metric: &dyn Fn(u32) -> f64,
    metric_id_seam: u32,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if first_present && first_valid && second_present {
        let numerator = first_metric(metric_id_seam);
        *result = numerator / second_metric(metric_id_seam);
        if log_enabled {
            log.push(format!("{}", result));
        }
    } else if log_enabled {
        log.push(String::new());
    }
    true
}

/// VA 00511e00: relation value via seam.
pub fn eval_00511e00(
    present: bool,
    valid: bool,
    target_present: bool,
    rel_value: &dyn Fn() -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present {
        *result = 0.0;
        if valid && target_present {
            *result = rel_value();
            if log_enabled {
                log.push(format!("{}", result));
            }
        }
    }
    true
}

/// Cache state for VA 00510520 (canon file-scope statics, modelled explicitly).
#[derive(Default)]
pub struct FactionCache {
    pub last_ref: usize,
    pub last_form: usize,
    pub last_result: f32,
    pub initialized: bool,
}

/// VA 00510520: faction membership with one-entry cache.
#[allow(clippy::too_many_arguments)]
pub fn eval_00510520(
    cache: &mut FactionCache,
    ref_id: usize,
    ref_present: bool,
    v40: bool,
    param_type_id: Option<u32>,
    param_id: usize,
    in_faction: &dyn Fn(usize) -> bool,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    let form_id: usize = match param_type_id {
        Some(8) => param_id,
        _ => 0,
    };
    if cache.initialized && ref_id == cache.last_ref && form_id == cache.last_form {
        *result = cache.last_result as f64;
    } else {
        if !ref_present || !v40 {
            return true;
        }
        if in_faction(form_id) {
            *result = 1.0;
        }
        cache.last_ref = ref_id;
        cache.last_result = *result as f32;
        cache.last_form = form_id;
        cache.initialized = true;
    }
    if log_enabled {
        log.push(format!("GetInFaction >> {:.2}", result));
    }
    true
}

/// VA 00514030: front-area measure via seam, second argument 0.0f in canon.
pub fn eval_00514030(
    present: bool,
    is_actor: bool,
    measure: &dyn Fn(f32) -> f64,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if present && is_actor {
        *result = measure(0.0);
    }
    if log_enabled {
        log.push(format!("VATSFrontAreaFree >> {:.2}", result));
    }
    true
}

/// VA 00514400: result is overwritten by the global seam value.
pub fn eval_00514400(
    global_value_seam: f64,
    logging: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    *result = global_value_seam;
    if logging {
        log.push(format!("{}", result));
    }
    true
}
