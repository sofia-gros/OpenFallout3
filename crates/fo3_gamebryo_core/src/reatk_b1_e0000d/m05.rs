//! Group 5: scale setter (0x004ebb30), ref update (0x004ed420), report
//! write (0x004f2280) and report read (0x004f2340).

#[derive(Default)]
pub struct ScaleState {
    pub has_bound_base: bool,
    pub base_type: u8,
    pub object_scale: f32,
    pub is_player: bool,
    pub node_true: bool,
    pub node_false: bool,
    pub node_default: bool,
    pub is_actor: bool,
    pub controller_present: bool,
    pub ctrl_saved: (f32, f32),
    pub process_present: bool,
}

/// 0x004ebb30: set object scale. Bound-base refs of type != 4 return at
/// once. The scale is rounded through a "%.2f" format/parse round-trip,
/// clamped to [0.01, 10], stored and marked (change flag 16); the scene
/// node is rescaled, and actors save/restore their controller values
/// around the physics refresh. Buffer allocation/free are seam logs.
pub fn set_scale(s: &mut ScaleState, scale_in: f32, log: &mut Vec<String>) {
    if s.has_bound_base && s.base_type != 4 {
        return;
    }
    log.push("alloc_buf".to_string());
    let mut scale: f32 = format!("{:.2}", scale_in).parse().unwrap_or(0.0);
    if scale < 0.01f32 {
        scale = 0.01;
    }
    if scale > 10.0 {
        scale = 10.0;
    }
    s.object_scale = scale;
    log.push("mark:16".to_string());
    let scale = s.object_scale;
    let node: bool;
    if s.is_player {
        if s.node_true {
            log.push(format!("node_scale:{}", scale));
            log.push("node_update".to_string());
        }
        node = s.node_false;
    } else {
        node = s.node_default;
    }
    if node {
        log.push(format!("node_scale:{}", scale));
        log.push("node_update".to_string());
        if s.is_actor {
            let (first, second) = if s.controller_present { s.ctrl_saved } else { (0.0, 0.0) };
            log.push("refresh_physics".to_string());
            if s.process_present {
                log.push("reset_idle".to_string());
            }
            log.push("update_controller".to_string());
            if s.controller_present {
                log.push(format!("restore:{}:{}", first, second));
            }
            if s.is_player {
                log.push("player_call".to_string());
            }
        }
    }
    log.push("free_buf".to_string());
}

#[derive(Default)]
pub struct UpdateRefState {
    pub form_present: bool,
    pub form_is_x: bool,
    pub form_type: u8,
    pub has_rec: bool,
    pub flags: u32,
    pub mgr_pred: bool,
    pub has_ai: bool,
    pub mgr244_bit1: bool,
    pub list_nonempty: bool,
}

/// 0x004ed420: per-ref update. The first block (registration / AI /
/// collection) runs only when the record/AI/manager/flag gates pass and
/// the base form does not force a skip; the second block drives the
/// record update with AI-dependent call pairs.
pub fn update_ref(s: &mut UpdateRefState, log: &mut Vec<String>) {
    let mut skip = false;
    if s.form_present && s.form_is_x && s.form_type != 0x1e {
        skip = true;
    }
    if (!s.has_rec || s.flags & 0x80000 != 0)
        && !s.mgr_pred
        && (s.flags >> 5) & 1 == 0
        && !skip
    {
        if (s.flags >> 11) & 1 == 0 {
            if s.has_ai {
                log.push("do240".to_string());
                log.push("tbl_f2d0".to_string());
            }
            log.push("mgr_28e90_key".to_string());
        } else if !s.mgr244_bit1 {
            log.push("collect1".to_string());
            log.push("collect2:4096".to_string());
        }
    }
    if s.has_rec {
        log.push("rec_update".to_string());
        let ai = s.has_ai;
        if ai {
            log.push("call_717b40".to_string());
            log.push("list_e010".to_string());
        }
        log.push("update1c4".to_string());
        if ai {
            log.push("call_6f6d20".to_string());
            log.push("call_70a7a0".to_string());
        } else {
            log.push("list_e010".to_string());
        }
    } else if s.list_nonempty {
        log.push("update1c4".to_string());
    }
}

#[derive(Default)]
pub struct ReportState {
    pub is_thread_ctx: bool,
    pub ctx_obj: Option<i32>,
    pub holder_parent: Option<i32>,
    pub rep04: i32,
    pub rep08: i32,
    pub is_actor: bool,
    pub process_present: bool,
    pub stream_flags: u8,
    pub stream_count: i32,
    pub unk0fc: i32,
    pub v22c: bool,
    pub v2e8: bool,
    pub v230: bool,
}

fn resolve_obj(s: &ReportState) -> Option<i32> {
    if s.is_thread_ctx {
        s.ctx_obj
    } else {
        s.holder_parent
    }
}

/// 0x004f2280: build the report for the resolved scene object, write its
/// flags byte and the summed counts, then run the counting traversal
/// (context kind 0x12, mode 1).
pub fn write_report(s: &mut ReportState, log: &mut Vec<String>) {
    if resolve_obj(s).is_none() {
        return;
    }
    log.push("build_report".to_string());
    log.push("write_flags:1:0".to_string());
    log.push(format!("write_total:{}", s.rep04 + s.rep08));
    log.push("traverse".to_string());
}

/// 0x004f2340: read the report stream for the resolved node. A count
/// mismatch logs the error and, for actors, resets the pose and returns;
/// otherwise the motion type (6 for mobile actors, else 1) is applied and
/// the traversal runs between two node updates. No node logs the second
/// error message.
pub fn read_report(s: &mut ReportState, log: &mut Vec<String>) {
    if resolve_obj(s).is_none() {
        log.push("error2".to_string());
        return;
    }
    log.push("build_report".to_string());
    let total = s.rep04 + s.rep08;
    if s.stream_count != total {
        log.push("error1".to_string());
        if s.is_actor {
            if s.process_present {
                log.push("proc_call:1".to_string());
            }
            log.push("reset_pose".to_string());
        }
        return;
    }
    let mut motion = 1;
    if s.is_actor && s.unk0fc != 3 && !s.v22c && !s.v2e8 && !s.v230 {
        motion = 6;
    }
    log.push(format!("apply_motion:{}", motion));
    log.push("node_update".to_string());
    log.push("traverse".to_string());
    log.push("node_update".to_string());
}
