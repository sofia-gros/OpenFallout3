//! m10: 0x004637f0 (animation state stream load).
//! Stream reads are a seam queue: `reads` holds (size) requests in order and
//! the scripted values live in the state fields below.

/// Load state mirroring the source object's fields.
#[derive(Clone, Debug, Default)]
pub struct LoadState {
    /// Has a model (guard at entry).
    pub has_model: bool,
    /// Pending sequence queue (tokens), head first.
    pub pending: Vec<u32>,
    /// Actor is special or other.
    pub actor_special: bool,
    /// Mode query result (compared to 1).
    pub mode_value: i32,
    /// Initialized flag (read/written several times in source).
    pub initialized: bool,
    /// Actor is the player global.
    pub actor_is_player: bool,
    /// This is the player's first animation object.
    pub is_player_first: bool,
    /// Eight sequence clocks/frequencies.
    pub clocks: [f32; 8],
    /// Eight sequence frequencies.
    pub frequencies: [f32; 8],
    /// Sequence present per index.
    pub has_sequence: [bool; 8],
    /// Time value.
    pub time: f32,
    /// Old flag word (Has20 && !Has40).
    pub old_flag: bool,
    /// Blender present.
    pub has_blender: bool,
    /// Idle entry count from the stream.
    pub idle_count: u32,
    /// Idle read succeeds through the pointer path.
    pub idle_ptr_ok: bool,
    /// Idle form resolves.
    pub idle_resolves: bool,
    /// Idle task present.
    pub has_task: bool,
    /// Task state from the stream.
    pub task_state: i32,
    /// Task has a pending sequence.
    pub task_has_pending: bool,
    /// Channel mask byte from the stream.
    pub mask: u8,
    /// Per-index tag byte (0xfe skips the channel setup).
    pub tags: [u8; 8],
    /// Sequence id / index from the stream.
    pub sequence_index: i8,
    /// Task index from the stream.
    pub task_index: i8,
    /// Node present.
    pub has_node: bool,
    /// Read sizes in order (stream seam log).
    pub reads: Vec<u32>,
}

/// 0x004637f0 trace.
pub fn load_anim_state(s: &mut LoadState, log: &mut Vec<&'static str>) {
    if !s.has_model { return; }
    while !s.pending.is_empty() {
        let p = s.pending.remove(0);
        let _ = p;
        log.push("load_pending_sequence");
        log.push("release_sequence_ref");
        log.push("pop_pending_node");
    }
    log.push("attach_process");
    if s.actor_special {
        if s.mode_value != 1 {
            log.push("anim_call_7");
            if !s.initialized { log.push("anim_call_0"); }
        }
        log.push("anim_call_1");
        if s.mode_value != 1 { log.push("anim_call_2"); }
        log.push("anim_call_3"); log.push("anim_call_5"); log.push("anim_call_6");
        log.push("stop_anim_4");
        log.push("lookup_a5");
        // sequences[1] assignment is represented by has_sequence[1] seam input
        log.push("set_id_a5");
        s.time = 0.0;
    }
    let state = log.len(); // process state value is a seam; only its forwarding matters
    let _ = state;
    s.initialized = true;
    log.push(if s.actor_is_player { if s.is_player_first { "set_state_player_first" } else { "set_state_player_other" } } else { "set_state_actor" });
    log.push("process_notify_a");
    log.push("process_notify_b");
    log.push("process_select_minus1");
    for i in 0..8 {
        if s.has_sequence[i] {
            s.clocks[i] = s.frequencies[i] + s.clocks[i];
        }
    }
    log.push("apply_time_to_sequences");
    log.push("model_time_update_1");
    if s.old_flag { log.push("flag_clear"); }
    log.push("self_notify");
    if s.old_flag { log.push("flag_restore"); }
    if s.mode_value != 1 {
        log.push("anim_call_7_b");
        if !s.initialized { log.push("anim_call_0_b"); }
    }
    log.push("anim_call_1_b");
    if s.mode_value != 1 { log.push("anim_call_2_b"); }
    log.push("anim_call_3_b"); log.push("anim_call_5_b"); log.push("anim_call_6_b");
    log.push("stop_anim2_4");
    log.push("finalize_anim");
    if s.has_blender { log.push("blender_update"); }
    for size in [4u32, 4, 12, 4, 1, 4, 2] { s.reads.push(size); log.push("stream_read"); }
    log.push("stream_count");
    for _ in 0..s.idle_count {
        log.push("alloc_idle_entry");
        log.push("resolve_idle_form");
        log.push("stream_read_value");
        log.push("push_idle_entry");
    }
    if s.idle_ptr_ok {
        log.push("stream_skip_count");
    } else if s.idle_resolves {
        log.push("create_idle_task");
        log.push("stream_read_task_fields");
        if s.task_state == 0 { s.task_state = 1; }
        if s.task_state == 2 && s.task_has_pending { log.push("load_pending_sequence"); }
    } else {
        log.push("stream_skip_count");
    }
    s.reads.push(1); log.push("stream_read_mask");
    for index in 0..8usize {
        if s.mask & (1 << index) != 0 {
            for size in [2u32, 4, 2, 4, 4] { s.reads.push(size); }
            log.push("stream_read_channel");
            s.has_sequence[index] = false;
            s.reads.push(1); log.push("stream_read_tag");
            if s.tags[index] != 0xfe {
                s.initialized = true;
                log.push("setup_channel");
                log.push(if s.has_sequence[index] { "load_channel_sequence" } else { "load_channel_temporary" });
            }
        }
    }
    s.reads.push(1); log.push("stream_read_initialized");
    s.reads.push(2); s.reads.push(1); log.push("stream_read_sequence_select");
    if s.sequence_index != -1 && s.has_sequence[s.sequence_index as usize] {
        log.push("process_select_sequence");
    }
    s.reads.push(1); log.push("stream_read_task_index");
    if s.has_task {
        if s.task_index != -1 { log.push("set_task_sequence"); }
        if s.task_state == 1 {
            s.initialized = true;
            log.push("init_from_task");
        }
    }
    log.push("model_notify_with_time");
    if s.has_node { log.push("node_position_swap"); }
    log.push("model_time_update_2");
}
