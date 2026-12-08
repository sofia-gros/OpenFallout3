//! Activation dispatch and object disposal.

// VA 0x006fd530: when the manager seam is false, activate a lone target or reset the
// table; then the two unconditional calls; then, when the table validates, dispatch by
// form type (42 -> first form, 43 -> second form), with the active flag cleared when
// the flags seam exists and reports suppressed.
pub struct ActivateSeams {
    pub manager_result: bool,
    pub target_count: Option<i32>, // None = no target
    pub table_valid: bool,
    pub form_type: i32,
    pub suppressed: Option<bool>, // None = no flags object
}

pub fn activate_dispatch(seams: &ActivateSeams, arg: i32, log: &mut Vec<String>) {
    if !seams.manager_result {
        if matches!(seams.target_count, Some(count) if count <= 1) {
            log.push("target_activate".to_string());
        } else {
            log.push("table_reset".to_string());
        }
    }
    log.push("member_call".to_string());
    log.push(format!("arg_call:{arg}"));
    if seams.table_valid {
        let mut first = false;
        let mut second = false;
        match seams.form_type {
            42 => first = true,
            43 => second = true,
            _ => {}
        }
        let mut active = true;
        if let Some(suppressed) = seams.suppressed {
            if suppressed {
                active = false;
            }
        }
        if first {
            log.push(format!("first_form:{active}"));
        } else if second {
            log.push(format!("second_form:{active}"));
        }
    }
}

// VA 0x006e32a0: object disposal under the named lock seam (acquire first, release
// last on every path). Identity mismatch -> destroy only. Otherwise the fixed call
// order, the bit-6 owner chain, and the list-append vs destroy decision: append when
// the global flag is set and the checker seam does not report its bit set (list growth
// when size >= capacity happens before the append).
pub struct DisposeSeams {
    pub identity_match: bool,
    pub bit100: bool,
    pub flag_bit6: bool,
    pub owner_chain: [Option<bool>; 2], // two separate evaluations: condition, then notify target
    pub global_flag: bool,
    pub checker_bit: Option<bool>, // None = no checker object
    pub list_size: u32,
    pub list_capacity: u32,
    pub list_grow_by: u32,
}

pub fn object_dispose(seams: &DisposeSeams, log: &mut Vec<String>) {
    log.push("lock_acquire".to_string());
    if !seams.identity_match {
        log.push("destroy".to_string());
    } else {
        log.push("call_c4".to_string());
        log.push("call_89a0".to_string());
        if seams.bit100 {
            log.push("call_428".to_string());
        }
        log.push("manager_register".to_string());
        log.push("call_52a0".to_string());
        if seams.flag_bit6 {
            if seams.owner_chain[0] == Some(true) && seams.owner_chain[1] == Some(true) {
                log.push("owner_notify".to_string());
            }
        }
        log.push("call_228".to_string());
        let checker_blocks = seams.checker_bit == Some(true);
        if seams.global_flag && !checker_blocks {
            if seams.list_size >= seams.list_capacity {
                log.push(format!("list_grow:{}", seams.list_grow_by + seams.list_size));
            }
            log.push(format!("list_append:{}", seams.list_size));
        } else {
            log.push("destroy".to_string());
        }
    }
    log.push("lock_release".to_string());
}