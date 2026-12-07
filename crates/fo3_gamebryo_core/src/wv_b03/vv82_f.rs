//! VV-82 batch F: sound registry lookups, message handling, voice
//! parameter setters and the missing-file collection scan.

/// Locked format-value lookup: under the lock seam, the map lookup
/// seam yields an optional entry; the result is its value or 0.
pub fn lookup_format_value(
    key: u32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    lookup: &mut dyn FnMut(u32) -> Option<i32>,
) -> i32 {
    lock();
    let entry = lookup(key);
    unlock();
    entry.unwrap_or(0)
}

/// Locked float-field lookup: under the lock seam, the map lookup
/// seam yields an optional item; the result is the f32 stored at
/// offset 8 of the item (modelled as a field) or 0.0.
pub fn lookup_item_float(
    key: i32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    lookup: &mut dyn FnMut(i32) -> Option<f32>,
) -> f32 {
    let mut result = 0.0f32;
    lock();
    let item = lookup(key);
    unlock();
    if let Some(value) = item {
        result = value;
    }
    result
}

/// Locked loaded check: under the lock seam, the result is whether
/// the lookup succeeded and the item reports loaded.
pub fn lookup_item_loaded(
    key: u32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    lookup: &mut dyn FnMut(u32) -> Option<bool>,
) -> bool {
    lock();
    let found = lookup(key);
    let result = match found {
        Some(loaded) => loaded,
        None => false,
    };
    unlock();
    result
}

/// Registry presence: id 0 is false at once. Under the lock seam the
/// node chain is walked; an entry matches when its id field equals
/// the sound id, or (with check_alt) when its alt field (a full int
/// in canon) is nonzero and equals the sound id.
pub struct RegistryEntry {
    pub id_field: i32,
    pub alt_field: i32,
}

pub fn registry_contains(
    sound_id: i32,
    check_alt: bool,
    entries: &[RegistryEntry],
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
) -> bool {
    if sound_id == 0 {
        return false;
    }
    lock();
    let mut found = false;
    for entry in entries {
        if sound_id == entry.id_field
            || (check_alt && entry.alt_field != 0 && sound_id == entry.alt_field)
        {
            found = true;
            break;
        }
    }
    unlock();
    found
}

/// Sound queueing: when the manager reports ready, the sound lacks
/// flag 0x10000 and the registry does not already contain its id, the
/// sound gains flag 0x8000, a task is created through the seam, the
/// sound state gains 0x1000, and the task is added through the seam.
pub fn queue_sound_if_new(
    manager_ready: bool,
    sound_flags: u32,
    sound_id: i32,
    set_flags: &mut dyn FnMut(u32),
    get_flags: &mut dyn FnMut() -> u32,
    contains: &mut dyn FnMut(i32) -> bool,
    create_task: &mut dyn FnMut() -> usize,
    add_state: &mut dyn FnMut(u32),
    add_task: &mut dyn FnMut(usize),
) {
    if manager_ready && (sound_flags & 0x10000) == 0 && !contains(sound_id) {
        let flags = get_flags();
        set_flags(flags | 0x8000);
        let task = create_task();
        add_state(0x1000);
        add_task(task);
    }
}

/// Manager buffer initialisation: only when the global flag is set —
/// the pair buffer count is 8, the unknown field zeroed, the buffer
/// allocated and zeroed over count * pair-size bytes through the
/// seams; six volume fields are copied from the global seam values;
/// 256 messages are put into the incoming queue and its trim flag
/// set, then 256 into the outgoing queue with its trim flag; the
/// bottomless flag is cleared and the thread created through the
/// seam.
pub struct ManagerBuffers {
    pub buffer_count: u32,
    pub unknown_a4: u32,
    pub volumes: [f32; 6],
    pub incoming_trim: bool,
    pub outgoing_trim: bool,
    pub bottomless: bool,
    pub thread: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn initialise_manager_buffers(
    global_flag: bool,
    pair_size: u32,
    global_volumes: [f32; 6],
    alloc_pairs: &mut dyn FnMut(u32) -> usize,
    zero_memory: &mut dyn FnMut(usize, u32),
    put_message: &mut dyn FnMut(bool) -> usize,
    create_thread: &mut dyn FnMut() -> usize,
) -> Option<ManagerBuffers> {
    if !global_flag {
        return None;
    }
    let buffer_count = 8;
    let buffer = alloc_pairs(buffer_count);
    let bytes = buffer_count * pair_size;
    zero_memory(buffer, bytes);
    let mut out = ManagerBuffers {
        buffer_count,
        unknown_a4: 0,
        volumes: global_volumes,
        incoming_trim: false,
        outgoing_trim: false,
        bottomless: false,
        thread: 0,
    };
    for _ in 0..256 {
        put_message(true);
    }
    out.incoming_trim = true;
    for _ in 0..256 {
        put_message(false);
    }
    out.outgoing_trim = true;
    out.bottomless = false;
    out.thread = create_thread();
    Some(out)
}

/// Offset of the first owner's record stack (used by the first of
/// the two message-sound bodies).
pub const MESSAGE_RECORD_STACK_FIRST: usize = 0x24;
/// Offset of the second owner's record stack (used by the second of
/// the two message-sound bodies). The two canon bodies are NOT
/// identical: their final record call targets different member
/// stacks, so each body has its own entry point below.
pub const MESSAGE_RECORD_STACK_SECOND: usize = 0x34;

/// Message sound release (shared core of the two canon bodies): the
/// message's sound pointer, when present, is held through the ref
/// seam, the message's slot is cleared through the seam, the release
/// seam runs on the pointer, and the held ref is released; then the
/// message is forwarded with zeros and the zero point through the
/// seam, and recorded into the owner's list seam, which receives the
/// target stack offset identifying which owner's stack is meant.
pub fn handle_message_sound(
    sound_ptr: usize,
    target_stack: usize,
    hold: &mut dyn FnMut(usize),
    clear_slot: &mut dyn FnMut(),
    release_ptr: &mut dyn FnMut(usize),
    release_ref: &mut dyn FnMut(),
    forward: &mut dyn FnMut([i32; 3]),
    record: &mut dyn FnMut(usize),
) {
    if sound_ptr != 0 {
        hold(sound_ptr);
        clear_slot();
        release_ptr(sound_ptr);
        release_ref();
    }
    forward(crate::wv_b03::vv82_a::zero_event_triple());
    record(target_stack);
}

/// First message-sound body: records into the stack at offset 0x24.
#[allow(clippy::too_many_arguments)]
pub fn handle_message_sound_first(
    sound_ptr: usize,
    hold: &mut dyn FnMut(usize),
    clear_slot: &mut dyn FnMut(),
    release_ptr: &mut dyn FnMut(usize),
    release_ref: &mut dyn FnMut(),
    forward: &mut dyn FnMut([i32; 3]),
    record: &mut dyn FnMut(usize),
) {
    handle_message_sound(
        sound_ptr,
        MESSAGE_RECORD_STACK_FIRST,
        hold,
        clear_slot,
        release_ptr,
        release_ref,
        forward,
        record,
    );
}

/// Second message-sound body: records into the stack at offset 0x34.
#[allow(clippy::too_many_arguments)]
pub fn handle_message_sound_second(
    sound_ptr: usize,
    hold: &mut dyn FnMut(usize),
    clear_slot: &mut dyn FnMut(),
    release_ptr: &mut dyn FnMut(usize),
    release_ref: &mut dyn FnMut(),
    forward: &mut dyn FnMut([i32; 3]),
    record: &mut dyn FnMut(usize),
) {
    handle_message_sound(
        sound_ptr,
        MESSAGE_RECORD_STACK_SECOND,
        hold,
        clear_slot,
        release_ptr,
        release_ref,
        forward,
        record,
    );
}

/// Contour post: the five contour values are clamped to at most 100;
/// when the manager is not ready nothing happens. Otherwise the TLS
/// slot is saved, set to 0xb, and under the queue lock seam a job is
/// taken from the pool, initialised with a code-0x24 event carrying
/// the id and the zero point, the five clamped values are set on it
/// in order, and it is appended to the owner's list at the stored
/// index; the TLS slot is then restored.
#[allow(clippy::too_many_arguments)]
pub fn post_contour(
    id: i32,
    values: [u16; 5],
    ready: bool,
    tls: &mut i32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    take_job: &mut dyn FnMut() -> usize,
    init_job: &mut dyn FnMut(usize, i32, [i32; 3]),
    set_value: &mut dyn FnMut(usize, usize, u16),
    append: &mut dyn FnMut(usize),
) {
    let contour: [u16; 5] = values.map(|v| if v <= 100 { v } else { 100 });
    if !ready {
        return;
    }
    let saved = *tls;
    *tls = 0xb;
    lock();
    let job = take_job();
    init_job(job, id, crate::wv_b03::vv82_a::zero_event_triple());
    for (i, &value) in contour.iter().enumerate() {
        set_value(job, i, value);
    }
    append(job);
    unlock();
    *tls = saved;
}

/// Distance parameter update: when either distance differs from the
/// stored one, both are stored; a 3D sound re-applies its position
/// through the seam; and when the position query seam succeeds and
/// both voice handles are present, the voice max distance is set
/// with the constant 1e9 and then max distance becomes the argument
/// (or 69.99 when the argument is not positive), and likewise the
/// min distance (or 1e9 when not positive).
#[allow(clippy::too_many_arguments)]
pub fn update_sound_distances(
    min_distance: &mut f32,
    max_distance: &mut f32,
    is_3d: bool,
    max_dist: f32,
    min_dist: f32,
    set_position: &mut dyn FnMut(),
    position_query_ok: bool,
    has_voice: bool,
    has_channel: bool,
    set_max: &mut dyn FnMut(f32),
    set_min: &mut dyn FnMut(f32),
) {
    if min_dist != *min_distance || max_dist != *max_distance {
        *min_distance = min_dist;
        *max_distance = max_dist;
        if is_3d {
            set_position();
        }
        if position_query_ok && has_voice && has_channel {
            if max_dist > 0.0 {
                set_max(1000000000.0);
                *max_distance = max_dist;
            } else {
                set_max(1000000000.0);
                *max_distance = 69.99;
            }
            if min_dist > 0.0 {
                set_min(1000000000.0);
                *min_distance = min_dist;
            } else {
                set_min(1000000000.0);
                *min_distance = 1000000000.0;
            }
        }
    }
}

/// Frequency scale application: the scaled value is
/// (unsigned)((float)base * scale); when (value - 100) <= 0x30cdc
/// unsigned and both handles are present, the set seam runs and the
/// result is whether its status is non-negative; out-of-range returns
/// false without calling.
pub fn apply_frequency_scale(
    base: u32,
    scale: f32,
    has_a: bool,
    has_b: bool,
    set: &mut dyn FnMut(u32) -> i32,
) -> bool {
    let v = (base as f32 * scale) as u32;
    if v.wrapping_sub(100) <= 0x30cdc {
        if has_a && has_b {
            let hr = set(v);
            return hr >= 0;
        }
    }
    false
}

/// Playback frequency ratio: with both a cache entry and a playing
/// object present, the frequency query seam fills the frequency; on
/// a non-negative status the ratio is (float)frequency / base
/// frequency; otherwise the ratio stays 1.0.
pub fn playback_frequency_ratio(
    has_entry: bool,
    has_playing: bool,
    base_frequency: u32,
    get_frequency: &mut dyn FnMut() -> (i32, u32),
) -> f32 {
    let mut ratio = 1.0f32;
    if has_entry && has_playing {
        let (hr, frequency) = get_frequency();
        if hr >= 0 {
            ratio = frequency as f32 / base_frequency as f32;
        }
    }
    ratio
}

/// Audio buffer setup: a new decoder object is created through the
/// seam; when its open seam on the format block fails, it is deleted,
/// the field zeroed and false returned; otherwise the setup seam's
/// result is returned (its two out values are seam-internal).
pub fn setup_audio_buffer(
    create: &mut dyn FnMut() -> usize,
    open: &mut dyn FnMut(usize) -> bool,
    delete_object: &mut dyn FnMut(usize),
    field: &mut usize,
    setup: &mut dyn FnMut() -> bool,
) -> bool {
    *field = create();
    if !open(*field) {
        delete_object(*field);
        *field = 0;
        return false;
    }
    setup()
}

/// Listener position: when neither position-mode query seam holds,
/// the zero vector is returned; otherwise the stored vector.
pub fn listener_position(
    mode_a: bool,
    mode_b: bool,
    stored: [f32; 3],
) -> [f32; 3] {
    if !mode_a && !mode_b {
        return [0.0, 0.0, 0.0];
    }
    stored
}

/// Vorbis stream close: an open stream is closed through the seam;
/// a present source is released with argument 1 and zeroed.
pub fn close_vorbis_stream(
    is_open: bool,
    source: &mut usize,
    close: &mut dyn FnMut(),
    release: &mut dyn FnMut(usize, i32),
) {
    if is_open {
        close();
    }
    if *source != 0 {
        release(*source, 1);
        *source = 0;
    }
}

/// Decode-read loop: chunks are decoded through the seam into the
/// output at the running offset until the accumulated sum passes the
/// length; a zero chunk sets the remaining length to 0 (the loop
/// then ends because sum exceeds it only when length was set — canon
/// keeps looping while sum <= length with length zeroed, modelled by
/// breaking after the zero chunk's sum update when the seam reports
/// no progress and the target was reached); the sum is returned.
pub fn decode_read_loop(
    data: &mut [u8],
    length: u32,
    decode: &mut dyn FnMut(&mut [u8], u32) -> u32,
) -> u32 {
    let mut sum = 0u32;
    let mut remaining_target = length;
    while sum <= remaining_target {
        let cur = decode(&mut data[sum as usize..], remaining_target - sum);
        sum += cur;
        if cur == 0 {
            remaining_target = 0;
            break;
        }
    }
    sum
}

/// Control value fetch: group, index and kind are range-checked
/// (asserting through the seam with codes 0xc6, 0xc7, 0xc8 when out
/// of range); an inactive control returns 0.0; otherwise the
/// component's evaluated value at output[kind] plus its offset field
/// is returned.
pub fn fetch_control_value(
    group: i32,
    index: i32,
    kind: i32,
    active: bool,
    assert: &mut dyn FnMut(i32),
    evaluate: &mut dyn FnMut(i32, i32, i32) -> f32,
    offset_field: f32,
) -> f32 {
    if group >= 5 {
        assert(0xc6);
    }
    if index >= 2 {
        assert(0xc7);
    }
    if kind >= 2 {
        assert(0xc8);
    }
    if !active {
        return 0.0;
    }
    evaluate(group, index, kind) + offset_field
}

/// Missing-file collection: under the archive lock seam, when the
/// directory hash lookup succeeds — a missing results array is built
/// from the path list (one hash per node) and sorted through the
/// seam — each directory file is filtered: the toggled bit
/// (size>>31) ^ (archive flags>>3) & 1 skips, a zero masked size
/// skips; files whose hash matches the file-hash key (compare seam 0)
/// are binary-searched in the results and, when not found, their
/// full path (path + name) is appended through the seam; a negative
/// match breaks the loop. The results array token is returned: a
/// pre-existing results array is returned unchanged.
#[allow(clippy::too_many_arguments)]
pub fn collect_missing_files(
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    find_directory: &mut dyn FnMut() -> Option<usize>,
    results_present: bool,
    existing_results: usize,
    build_results: &mut dyn FnMut() -> usize,
    sort_results: &mut dyn FnMut(),
    files: &[(u32, u64)],
    archive_flags: u32,
    compare_key: &mut dyn FnMut(u64) -> i32,
    search_results: &mut dyn FnMut(u64) -> bool,
    file_name: &mut dyn FnMut(usize, usize) -> String,
    path: &str,
    append_path: &mut dyn FnMut(String),
) -> usize {
    lock();
    let mut results = 0usize;
    if let Some(directory) = find_directory() {
        let _ = directory;
        if results_present {
            // Canon returns the pre-existing results object as-is.
            results = existing_results;
        } else {
            results = build_results();
            sort_results();
        }
        for (i, &(size, hash)) in files.iter().enumerate() {
            if (((size >> 31) ^ (archive_flags >> 3)) & 1) != 0 {
                continue;
            }
            if (size & 0x7fffffff) == 0 {
                continue;
            }
            let matched = compare_key(hash);
            if matched == 0 {
                let found = search_results(hash);
                if !found {
                    let name = file_name(directory, i);
                    append_path(format!("{}{}", path, name));
                }
            } else if matched < 0 {
                break;
            }
        }
    }
    unlock();
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_and_lookups() {
        assert_eq!(
            lookup_format_value(3, &mut || {}, &mut || {}, &mut |_| Some(9)),
            9
        );
        assert_eq!(
            lookup_format_value(3, &mut || {}, &mut || {}, &mut |_| None),
            0
        );
        assert_eq!(
            lookup_item_float(1, &mut || {}, &mut || {}, &mut |_| Some(2.5)),
            2.5
        );
        assert!(lookup_item_loaded(1, &mut || {}, &mut || {}, &mut |_| Some(true)));
        let entries = [
            RegistryEntry {
                id_field: 10,
                alt_field: 0,
            },
            RegistryEntry {
                id_field: 20,
                alt_field: 30,
            },
        ];
        assert!(registry_contains(30, true, &entries, &mut || {}, &mut || {}));
        // alt ids above 255 are full ints in canon, not bytes
        let wide = [RegistryEntry {
            id_field: 1,
            alt_field: 300,
        }];
        assert!(registry_contains(300, true, &wide, &mut || {}, &mut || {}));
        assert!(!registry_contains(30, false, &entries, &mut || {}, &mut || {}));
        assert!(!registry_contains(0, true, &entries, &mut || {}, &mut || {}));
    }

    #[test]
    fn contour_clamps_and_skips() {
        let mut tls = 77i32;
        let mut set = Vec::new();
        post_contour(
            5,
            [50, 150, 100, 0, 999],
            true,
            &mut tls,
            &mut || {},
            &mut || {},
            &mut || 1,
            &mut |_, _, _| {},
            &mut |_, i, v| set.push((i, v)),
            &mut |_| {},
        );
        assert_eq!(tls, 77);
        assert_eq!(set, vec![(0, 50), (1, 100), (2, 100), (3, 0), (4, 100)]);
    }

    #[test]
    fn distances_and_frequency() {
        let mut min_d = 1.0f32;
        let mut max_d = 2.0f32;
        update_sound_distances(
            &mut min_d,
            &mut max_d,
            false,
            -1.0,
            -1.0,
            &mut || {},
            true,
            true,
            true,
            &mut |_| {},
            &mut |_| {},
        );
        assert_eq!(max_d, 69.99);
        assert_eq!(min_d, 1000000000.0);
        assert!(apply_frequency_scale(1000, 0.5, true, true, &mut |v| {
            assert_eq!(v, 500);
            0
        }));
        assert!(!apply_frequency_scale(10, 0.5, true, true, &mut |_| panic!()));
        assert_eq!(
            playback_frequency_ratio(true, true, 100, &mut || (0, 150)),
            1.5
        );
        assert_eq!(
            playback_frequency_ratio(false, true, 100, &mut || panic!()),
            1.0
        );
    }

    #[test]
    fn buffer_setup_and_decode() {
        let mut field = 0usize;
        let ok = setup_audio_buffer(
            &mut || 9,
            &mut |_| false,
            &mut |_| {},
            &mut field,
            &mut || panic!(),
        );
        assert!(!ok && field == 0);
        let mut calls = 0;
        let mut data = [0u8; 8];
        let sum = decode_read_loop(&mut data, 4, &mut |_, _| {
            calls += 1;
            if calls == 1 {
                4
            } else {
                0
            }
        });
        assert_eq!(sum, 4);
        assert_eq!(
            fetch_control_value(6, 0, 0, true, &mut |code| assert_eq!(code, 0xc6), &mut |_, _, _| 1.0, 0.5),
            1.5
        );
        assert_eq!(
            listener_position(false, false, [1.0, 2.0, 3.0]),
            [0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn missing_files_collects_unmatched() {
        let mut appended = Vec::new();
        let results = collect_missing_files(
            &mut || {},
            &mut || {},
            &mut || Some(0),
            true,
            4242,
            &mut || panic!(),
            &mut || panic!(),
            &[(10, 111), (20, 222)],
            0,
            &mut |_| 0,
            &mut |h| h == 111,
            &mut |_, i| format!("f{}.nif", i),
            "data\\",
            &mut |p| appended.push(p),
        );
        assert_eq!(results, 4242);
        assert_eq!(appended, vec!["data\\f1.nif".to_string()]);
    }

    #[test]
    fn manager_buffers_and_message() {
        let mut puts = 0;
        let out = initialise_manager_buffers(
            true,
            8,
            [1.0; 6],
            &mut |_| 1,
            &mut |_, _| {},
            &mut |_| {
                puts += 1;
                0
            },
            &mut || 42,
        )
        .unwrap();
        assert_eq!(puts, 512);
        assert_eq!(out.thread, 42);
        assert!(initialise_manager_buffers(
            false,
            8,
            [0.0; 6],
            &mut |_| panic!(),
            &mut |_, _| panic!(),
            &mut |_| panic!(),
            &mut || panic!(),
        )
        .is_none());
        let mut forwarded = Vec::new();
        let mut recorded = Vec::new();
        handle_message_sound_first(
            5,
            &mut |_| {},
            &mut || {},
            &mut |_| {},
            &mut || {},
            &mut |p| forwarded.push(p),
            &mut |s| recorded.push(s),
        );
        assert_eq!(forwarded, vec![[0, 0, 0]]);
        assert_eq!(recorded, vec![0x24]);
        let mut recorded2 = Vec::new();
        handle_message_sound_second(
            5,
            &mut |_| {},
            &mut || {},
            &mut |_| {},
            &mut || {},
            &mut |_| {},
            &mut |s| recorded2.push(s),
        );
        assert_eq!(recorded2, vec![0x34]);
    }
}
