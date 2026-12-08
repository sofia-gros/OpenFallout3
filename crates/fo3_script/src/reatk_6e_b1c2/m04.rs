//! Global passes expressed as ordered event logs (side-effect order is the trace).

// VA 0x006e5ae0: when the global gate is set, save the flag word, set it to 1, run the
// shadow branch (bit 11 clear AND (no settings OR settings bit 1 set)) or the clear
// branch, restore the saved word. Then, unconditionally, for stage = current+1 while
// stage < 17: emit the pair of stage calls in order.
pub struct ShadowPass {
    pub gate: bool,
    pub word: i32,
    pub bit11: bool,
    pub settings_bit1: Option<bool>, // None = no settings object
    pub shadow_flag: bool,
    pub current_stage: i32,
}

pub fn shadow_stage_pass(state: &mut ShadowPass, log: &mut Vec<String>) {
    if state.gate {
        let saved = state.word;
        state.word = 1;
        log.push("word=1".to_string());
        if !state.bit11 && state.settings_bit1.map(|b| b).unwrap_or(true) {
            let previous = state.shadow_flag;
            state.shadow_flag = true;
            log.push("shadow_render".to_string());
            state.shadow_flag = previous;
        } else {
            log.push("clear:global_a".to_string());
            log.push("stage_count=0".to_string());
            log.push("clear:flag167".to_string());
            log.push("clear:global_b".to_string());
            log.push("clear:global_c".to_string());
        }
        state.word = saved;
        log.push(format!("word_restore:{saved}"));
    }
    let mut stage = state.current_stage + 1;
    while stage < 17 {
        log.push(format!("stage_off:{stage}"));
        log.push(format!("stage_on:{stage}"));
        stage += 1;
    }
}

// VA 0x006eab10: startup sequence. The do/while runs slots 1..=16 (body first, then
// increment-and-test), then the fixed tail order below. Booleans are seams for the
// original global / callee tests, evaluated at the same points.
pub struct StartupSeams {
    pub has_reset_source: bool,
    pub reset_flag: bool,
    pub has_a3c0: bool,
    pub concurrent: bool,
    pub count_gt1: bool,
    pub has_scene: bool,
    pub has_ef94: bool,
    pub skip: bool,
    pub has_active: bool,
    pub has_argument: bool,
    pub scene_resource: u32,
    pub scene_retained: u32,
}

pub fn startup_sequence(seams: &StartupSeams, scene_state: &mut (u32, u32), log: &mut Vec<String>) {
    if seams.has_reset_source {
        if seams.reset_flag {
            log.push("reset_call".to_string());
        }
        log.push("notify3".to_string());
    }
    let mut slot = 1;
    loop {
        log.push(format!("stage_off:{slot}"));
        log.push(format!("stage_on:{slot}"));
        slot += 1;
        if slot >= 17 {
            break;
        }
    }
    log.push("pre_init".to_string());
    log.push("present".to_string());
    if seams.has_a3c0 {
        log.push("prof_on7".to_string());
        log.push("prof_on0".to_string());
        log.push("manager_call".to_string());
        log.push("counter_a_dec".to_string());
        log.push("prof_off0".to_string());
        log.push("counter_b_dec".to_string());
        log.push("prof_off7".to_string());
    }
    if seams.count_gt1 {
        log.push("flag_call_false".to_string());
    }
    log.push("stage_off:21".to_string());
    log.push("stage_on:21".to_string());
    if seams.has_scene {
        log.push("scene_attach".to_string());
        scene_state.0 = seams.scene_resource;
        scene_state.1 = seams.scene_retained;
        log.push("post_a".to_string());
        log.push("post_b".to_string());
    } else {
        log.push("stage_off:22".to_string());
        log.push("stage_on:22".to_string());
    }
    log.push("render_pass".to_string());
    if seams.has_ef94 && !seams.skip {
        log.push("finish_a".to_string());
        if seams.has_active {
            log.push("finish_b".to_string());
        }
    } else if seams.has_argument {
        log.push("cleanup".to_string());
    }
    log.push("finalize".to_string());
}