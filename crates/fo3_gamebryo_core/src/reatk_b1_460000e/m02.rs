//! m02: 0x00461a70 (animation sequence load / register).
//! Sequences and objects are tokens (u32 ids); all external effects are
//! recorded in `log` in source order.

/// Loader state mirroring the source object's fields.
#[derive(Clone, Debug, Default)]
pub struct AnimLoader {
    /// Model has a controller sequence (group).
    pub has_group: bool,
    /// Group type byte.
    pub group_type: i32,
    /// Group code key.
    pub code: u16,
    /// Model name present (only used in the 0xff log branch).
    pub model_has_name: bool,
    /// Sequence map contains the code.
    pub map_has_code: bool,
    /// Existing base is a single-sequence base.
    pub base_is_single: bool,
    /// Base has a sequence at -1.
    pub base_has_seq: bool,
    /// Table entry flag for group_type (wrap-to-multiple gate).
    pub table_flag: bool,
    /// Existing sequence's anim group equals the model's.
    pub seq_group_matches: bool,
    /// Slot sequences equal to the existing sequence (removal guards).
    pub slot120_matches: bool,
    /// slot124 matches
    pub slot124_matches: bool,
    /// Current sequence token.
    pub seq_token: u32,
    /// Current-slot sequence token (cleared when equal).
    pub current_token: Option<u32>,
    /// Eight slots holding the old sequence (indices cleared in the loop).
    pub slots_e0: [Option<u32>; 8],
    /// Paired slots cleared together with slots_e0.
    pub slots_4c: [Option<u32>; 8],
    /// Queue gate result (the 0x40c query).
    pub queue_gate: bool,
    /// Original object's field24.
    pub original_field24: i32,
    /// Original is the compatible kind.
    pub original_compatible: bool,
    /// Original refcount.
    pub original_refs: i32,
    /// Manager add result.
    pub manager_add_ok: bool,
    /// Base remove result (failure path).
    pub base_remove_ok: bool,
    /// Manager has a current object already (unk0C).
    pub has_current: bool,
    /// Target name count for the failure loop.
    pub target_count: u32,
}

/// 0x00461a70 trace.
pub fn load_sequence(s: &mut AnimLoader, queue: bool, log: &mut Vec<&'static str>) -> bool {
    if !s.has_group { return false; }
    if s.group_type == 0xff {
        if s.model_has_name { log.push("log_bad_group"); }
        return false;
    }
    log.push("mem_context_0x33");
    if !s.map_has_code {
        log.push("create_single_base");
        log.push("map_insert");
        s.map_has_code = true;
        s.base_is_single = true;
        s.base_has_seq = false;
    }
    if s.base_is_single && s.base_has_seq {
        if s.table_flag {
            log.push("map_erase");
            log.push("wrap_multiple_base");
            log.push("map_insert");
            s.base_is_single = false;
        } else {
            if s.seq_group_matches { return true; }
            let mut remove = true;
            if s.slot120_matches { remove = false; } else if s.slot124_matches { remove = false; }
            if remove {
                if s.current_token == Some(s.seq_token) { s.current_token = None; }
                log.push("manager_remove_seq");
            }
            let old = s.seq_token;
            for i in 0..8 {
                if s.slots_e0[i] == Some(old) {
                    s.slots_e0[i] = None;
                    s.slots_4c[i] = None;
                }
            }
            if s.current_token == Some(s.seq_token) { s.current_token = None; }
            log.push("base_add_null");
        }
    }
    if queue && !s.queue_gate && s.group_type != 0x17 && s.group_type != 0 && s.group_type != 0xa5 {
        log.push("inc_model_refs");
        log.push("enqueue_model");
    } else {
        if (3..=16).contains(&s.group_type) && s.original_field24 == 2 {
            log.push("map_erase");
            log.push("delete_base");
            return false;
        }
        log.push(if s.original_compatible && s.original_refs == 1 { "reuse_original" } else { "create_sequence" });
        log.push("base_add_seq");
        if !s.manager_add_ok {
            log.push("log_add_failed");
            log.push("counter_inc_clamp");
            for _ in 0..s.target_count {
                log.push("check_target_name");
                log.push("free_name");
            }
            log.push("counter_dec_clamp");
            if s.current_token == Some(s.seq_token) { s.current_token = None; }
            log.push("manager_remove_seq");
            if s.base_remove_ok {
                log.push("map_erase");
                log.push("delete_base");
            }
            return false;
        }
        if !s.has_current {
            log.push("set_current_from_manager");
            s.has_current = true;
        }
        log.push("notify_model_sequence");
    }
    true
}
