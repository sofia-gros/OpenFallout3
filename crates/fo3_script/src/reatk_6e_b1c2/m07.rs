//! Owner refresh, view render pass and package installation (ordered event logs).

// VA 0x006fa560: state reset only when a secondary exists; table update always; the two
// loops run only when the global predicate seam is false. Counts are fixed: 73 and
// 3..16 (the second loop dereferences the secondary unconditionally in the original —
// recorded in STATUS; modelled as running only when the secondary exists, with the
// discrepancy noted for file-level verification).
pub fn owner_refresh(has_secondary: bool, predicate: bool, log: &mut Vec<String>) {
    if has_secondary {
        log.push("state_reset".to_string());
    }
    log.push("table_update".to_string());
    if !predicate {
        for index in 0..73u32 {
            log.push(format!("value:{index}"));
        }
        if has_secondary {
            for index in 3..16u32 {
                log.push(format!("reset:{index}"));
            }
        }
    }
}

// VA 0x006e7200: view render pass. Early returns: existing global, no active view, or
// the active view being the singleton. Reference release uses an interlocked-style
// decrement: destroy exactly when the count reaches zero, then clear the slot, then
// the closing call.
pub struct ViewPassSeams {
    pub has_global_e0: bool,
    pub has_active: bool,
    pub active_is_singleton: bool,
    pub has_scene: bool,
    pub flag_216: bool,
    pub dims_ok: bool,
}

pub fn view_render_pass(seams: &ViewPassSeams, reference: &mut Option<i32>, counters: &mut (i32, i32), log: &mut Vec<String>) {
    if seams.has_global_e0 || !seams.has_active {
        return;
    }
    if seams.active_is_singleton {
        return;
    }
    log.push("context_begin".to_string());
    log.push(format!("scene:{}", if seams.has_scene { "active" } else { "default" }));
    log.push("context_target".to_string());
    log.push("target_state".to_string());
    if seams.flag_216 && dims_ok(seams) {
        log.push("scene_viewport".to_string());
    } else {
        log.push("scene_bounds_default".to_string());
    }
    log.push("render_a".to_string());
    log.push("counter_call15".to_string());
    log.push("call_0_1".to_string());
    log.push("call_8_1".to_string());
    log.push("render_b".to_string());
    log.push("counter_call0".to_string());
    counters.0 -= 1;
    log.push("call_7_0".to_string());
    counters.1 -= 1;
    log.push("call_1_0".to_string());
    log.push("render_a".to_string());
    log.push("render_b".to_string());
    if let Some(count) = reference {
        *count -= 1;
        if *count == 0 {
            log.push("reference_destroy".to_string());
        }
        *reference = None;
        log.push("reference_clear".to_string());
    }
    log.push("context_end".to_string());
}

fn dims_ok(seams: &ViewPassSeams) -> bool {
    seams.dims_ok
}

// VA 0x006f9700: package installation. No process -> return before any allocation.
// Data fallback: process data missing or passing its test -> extras seam value.
pub struct PackageSeams {
    pub has_process: bool,
    pub process_data: Option<u64>,
    pub process_data_test: bool,
    pub extras_data: Option<u64>,
    pub optional_descriptor: Option<u64>,
    pub count: u32,
    pub flags: (bool, bool, bool, bool), // E, F, C, D in original assignment order
}

pub fn package_install(seams: &PackageSeams, log: &mut Vec<String>) {
    if !seams.has_process {
        return;
    }
    log.push("alloc_package16".to_string());
    log.push("package_init16".to_string());
    log.push("flags_or2".to_string());
    log.push("type_2c".to_string());
    log.push("build_descriptor".to_string());
    log.push("attach_descriptor".to_string());
    log.push("drop_descriptor".to_string());
    log.push("build_target_location".to_string());
    log.push("attach_target_location".to_string());
    log.push("drop_target_location".to_string());
    log.push("build_location".to_string());
    let mut data = seams.process_data;
    if data.is_none() || seams.process_data_test {
        data = seams.extras_data;
    }
    if data.is_some() {
        log.push("attach_data".to_string());
    }
    if seams.optional_descriptor.is_some() {
        log.push("build_optional".to_string());
        log.push("attach_optional".to_string());
        log.push("drop_optional".to_string());
    }
    let (e, f, c, d) = seams.flags;
    log.push(format!("details:{e},{f},{c},{d}"));
    log.push("details_enabled".to_string());
    log.push("details_mode1".to_string());
    log.push("details_location".to_string());
    let count16 = seams.count as u16;
    log.push(format!("details_counts:{count16}"));
    log.push("process_refresh".to_string());
    log.push("install".to_string());
}