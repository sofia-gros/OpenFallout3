//! Whole-scene sequences and small state machines, recorded as ordered
//! event lists through seams.

/// An ordered event recorder seam.
pub trait Events {
    fn record(&mut self, event: &'static str);
    fn record_value(&mut self, event: &'static str, value: i64);
}

/// Construction: pass the shared object's flag byte to the base setup.
pub fn construct_with_shared_flag(shared_flag: u8, base_setup: &mut dyn FnMut(u8)) {
    base_setup(shared_flag);
}

/// Renderer enable sequence: when the flag is clear, enable and set the
/// global; always post the mode; when the flag is still clear, clear the
/// global and run the disable step twice.
pub fn renderer_enable_sequence(
    flag: &mut dyn FnMut() -> bool,
    global: &mut bool,
    events: &mut dyn Events,
) {
    if !flag() {
        events.record("enable");
        *global = true;
    }
    events.record_value("post_mode", 0x3002);
    if !flag() {
        *global = false;
        events.record("disable");
        events.record("disable");
    }
}

/// Renderer disable sequence: only when the global and the active flag are
/// both set, disable and clear the global; the mode post always runs.
pub fn renderer_disable_sequence(
    global: &mut bool,
    active: bool,
    events: &mut dyn Events,
) {
    if *global && active {
        events.record("disable");
        *global = false;
    }
    events.record_value("post_mode", 0x3002);
}

/// Session cleanup sequence, in canon order.
pub fn session_cleanup(
    mode: i32,
    events: &mut dyn Events,
    flags: &mut [u8; 3],
) {
    events.record("service_release");
    events.record("step_a");
    events.record("step_b");
    events.record_value("step_c", 0);
    events.record("owner_update");
    if mode > 1 {
        events.record("step_d");
    }
    flags[0] = 0;
    flags[1] = 0;
    flags[2] = 0;
    events.record("step_e");
    events.record("final_service");
}

/// Owner update gate: mode 1 runs the first core step; the main branch
/// (when not blocked) runs the gate/device steps only in mode 1 and the
/// core update always; the else branch runs the actor step when the pause
/// flag or the active flag is set.
#[allow(clippy::too_many_arguments)]
pub fn owner_update_gate(
    mode: i32,
    paused: bool,
    extra_a: bool,
    extra_b: bool,
    active: bool,
    events: &mut dyn Events,
) {
    if mode == 1 {
        events.record("core_first");
    }
    if (!paused || extra_a) && !extra_b && !active {
        if mode == 1 {
            events.record("gate");
            events.record("device");
        }
        events.record("core_update");
    } else if paused || active {
        events.record("actor");
    }
}

/// Guarded target refresh: when none of the three gates holds, forward the
/// player part to the target; when either target flag is set and it is not
/// blocked, run the player step and the target reset.
pub fn guarded_target_refresh(
    gate_a: bool,
    gate_b: bool,
    own_flag: bool,
    target_flag_a: bool,
    target_flag_b: bool,
    target_blocked: i32,
    events: &mut dyn Events,
) {
    if !gate_a && !gate_b && !own_flag {
        events.record("forward_part");
        if (target_flag_a || target_flag_b) && target_blocked == 0 {
            events.record("player_step");
            events.record("target_reset");
        }
    }
}

/// Toggle with a forced-on override: the value starts true, the argument
/// replaces it only when the override flag is clear; the service steps run
/// when a service exists; then the on/off toggle step; the value is stored.
pub fn apply_toggle(
    argument: bool,
    forced: bool,
    has_service: bool,
    events: &mut dyn Events,
) -> bool {
    let mut value = true;
    if !forced {
        value = argument;
    }
    if has_service {
        events.record("service_a");
        events.record("service_b");
        events.record("service_c");
    }
    if value {
        events.record("toggle_on");
    } else {
        events.record("toggle_off");
    }
    value
}

/// Render initialisation sequence with the five setup calls in order.
pub fn render_init_sequence(events: &mut dyn Events) {
    events.record("setup_a");
    events.record("setup_b");
    events.record("setup_c");
    events.record("setup_d");
    events.record("setup_e");
}

/// Clock query by mode: mode 3 returns the cached scalar; mode 2 divides
/// the tick count by the large constant when the pause query is false;
/// mode 1 returns the cached scalar under the same query; mode 0 multiplies
/// the timer by the small constant twice. The two constants are inputs:
/// their values live in the canon's data, not in the body. Anything else
/// returns 0.
pub fn clock_query(
    mode: i32,
    cached: f32,
    ticks: u32,
    timer_value: f64,
    large_constant: f64,
    small_constant: f64,
    paused_query: &mut dyn FnMut() -> bool,
) -> f32 {
    if mode == 3 {
        return cached;
    }
    if mode == 2 {
        if !paused_query() {
            return (ticks as f64 / large_constant) as f32;
        }
    } else if mode == 1 {
        if !paused_query() {
            return cached;
        }
    } else if mode == 0 {
        return (timer_value * small_constant * small_constant) as f32;
    }
    0.0
}

/// Snapshot the runtime option fields into the snapshot fields, in order,
/// and install the clock query as the active sample function (recorded).
pub fn snapshot_runtime_options(
    source: [f32; 2],
    source_flags: [bool; 2],
    snapshot: &mut [f32; 2],
    snapshot_flags: &mut [bool; 2],
    counter: &mut u32,
    events: &mut dyn Events,
) {
    snapshot[0] = source[0];
    snapshot[1] = source[1];
    *counter = 0;
    events.record("install_clock_query");
    snapshot_flags[0] = source_flags[0];
    snapshot_flags[1] = source_flags[1];
}

/// Frame scalar selection: the forced branch copies the first set; the
/// loader branch (queried twice, exactly as the canon) copies the second;
/// the player-base branch copies the third; otherwise all three become 1.
pub fn select_frame_scalars(
    forced: bool,
    loader_ready: &mut dyn FnMut() -> bool,
    loader_check: &mut dyn FnMut() -> bool,
    player_base_flag: Option<bool>,
    sets: [[f32; 3]; 3],
    out: &mut [f32; 3],
) {
    if forced {
        *out = sets[0];
        return;
    }
    if loader_ready() && loader_check() {
        *out = sets[1];
        return;
    }
    if let Some(flag) = player_base_flag {
        if flag {
            *out = sets[2];
            return;
        }
    }
    *out = [1.0, 1.0, 1.0];
}

/// Global flag reset sequence.
pub fn reset_global_flags(flags: &mut [u8; 3], events: &mut dyn Events) {
    flags[0] = 0;
    flags[1] = 0;
    flags[2] = 0;
    events.record("reset_step");
    events.record("manager_reset");
}

/// Shutdown sequence: the six steps in canon order.
pub fn shutdown_sequence(events: &mut dyn Events) {
    events.record("cleanup");
    events.record("first");
    events.record("extra");
    events.record("extra_b");
    events.record("extra_c");
    events.record_value("second", 1);
    events.record_value("third", 0);
}

/// Sample the four global values: each is the sample function applied to
/// its index when the function pointer exists, else 0.
pub fn sample_globals(mut sample: Option<&mut dyn FnMut(i32) -> f32>, out: &mut [f32; 4]) {
    for i in 0..4 {
        let value = match sample.as_deref_mut() {
            Some(f) => f(i as i32),
            None => 0.0,
        };
        out[i] = value;
    }
}

/// Manager creation under a heap scope: the scope is entered with id 0x14,
/// the manager is created, and the scope restores the previous id on exit
/// (modelled by the events and the returned previous id).
pub fn create_manager_scoped(
    slot: &mut i32,
    events: &mut dyn Events,
) -> i32 {
    let saved = *slot;
    *slot = 0x14;
    events.record("create_manager");
    *slot = saved;
    saved
}

/// Camera state save/restore around two steps: the flag byte is saved,
/// cleared, the camera is applied and the follow-up runs, then the flag is
/// restored.
pub fn camera_apply_with_flag(
    flag: &mut u8,
    events: &mut dyn Events,
) {
    let saved = *flag;
    *flag = 0;
    events.record("apply_camera");
    events.record("follow_up");
    *flag = saved;
}

/// Collection initialisation: six named lookups in order, then the derived
/// field (the fourth source's value divided by 24 plus the sixth's), then
/// the count is zeroed. Returns the derived value.
pub fn initialise_collection(
    lookup: &mut dyn FnMut(u32) -> u32,
    members: &mut [u32; 6],
    values: &mut [f32],
    count: &mut i32,
) {
    for (i, slot) in members.iter_mut().enumerate() {
        *slot = lookup(0x35 + i as u32);
    }
    let fourth = values[members[3] as usize];
    let fifth_slot = members[4] as usize;
    let fifth = values[fifth_slot];
    values[fifth_slot] = (fourth as f64 / 24.0 + fifth as f64) as f32;
    *count = 0;
}

/// Cleanup gate predicate: a global exists and its byte at offset 0x49 is
/// nonzero.
pub fn cleanup_gate(global: Option<&[u8]>) -> i32 {
    if let Some(bytes) = global {
        if bytes.get(0x49).copied().unwrap_or(0) != 0 {
            return 1;
        }
    }
    0
}