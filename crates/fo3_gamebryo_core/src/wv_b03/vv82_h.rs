//! VV-82 batch H: remaining audio-manager operations and the
//! archive-side scans (plugin loading, name resolution, inflate
//! reading, stale-entry collection).

/// Sound creation through the resolver: when the manager is not
/// ready the result is the default (empty) state. The resolver
/// callback fills the path, file flags and extra; failure returns the
/// default. Flag adjustments in order: file-flag bit0 with request
/// bit1 moves the request from bit1 to bit0; file-flag bit 0x8000000
/// sets request bits 0x8000000 and 1 and clears 2; file-flag
/// 0x2000000 sets that bit and clears request bit 0x10, else
/// file-flag 0x4000000 does the same with its bit. The create seam
/// then runs with the adjusted flags and its result is returned.
pub fn create_sound_via_resolver(
    ready: bool,
    sound_id: u32,
    mut ui_flags: u32,
    resolve: Option<&mut dyn FnMut(u32, &mut u32, &mut u32) -> Option<String>>,
    create: &mut dyn FnMut(String, u32, u32) -> usize,
) -> usize {
    if !ready {
        return 0;
    }
    let resolve = match resolve {
        None => return 0,
        Some(r) => r,
    };
    let mut file_flags = 0u32;
    let mut extra = 0u32;
    let path = match resolve(sound_id, &mut file_flags, &mut extra) {
        None => return 0,
        Some(p) => p,
    };
    if (file_flags & 1) != 0 && (ui_flags & 2) != 0 {
        ui_flags &= !2;
        ui_flags |= 1;
    }
    if (file_flags & 0x8000000) != 0 {
        ui_flags |= 0x8000000;
        ui_flags |= 1;
        ui_flags &= !2;
    }
    if (file_flags & 0x2000000) != 0 {
        ui_flags |= 0x2000000;
        ui_flags &= !0x10;
    } else if (file_flags & 0x4000000) != 0 {
        ui_flags |= 0x4000000;
        ui_flags &= !0x10;
    }
    create(path, ui_flags, extra)
}

/// Sound creation with metadata: a non-multithreaded instance
/// returns the -1 handle result. The id is the post-incremented
/// counter; a sound without flag bits 1 or 2 logs the warning seam
/// and gains bit 0. The sound object is created through the seam,
/// its fields take the flags and id, its frequency is set to
/// (unsigned)(volume * 1000.0); the instance's object, when present,
/// is linked through the seam. A message is created and inserted
/// under the lock seams. The metadata callback, when both its
/// argument and the callback exist, fills a result and an out value
/// (the sound's meta field takes the out value); result bit
/// 0x8000000 clears flag bit1, sets bits 0 and 0x8000000; result bits
/// 0x10/0x2000000/0x4000000 replace the matching request bits. The
/// post seam (code 0x25) carries the sound; the metadata callback
/// is then called a second time with no out pointer; and a second
/// callback pass may set the sound's pair fields. Returns the id
/// result.
#[allow(clippy::too_many_arguments)]
pub fn create_sound_with_metadata(
    is_multithreaded: bool,
    counter: &mut u32,
    name: &str,
    mut flags: i32,
    has_arg: bool,
    volume: f32,
    warn: &mut dyn FnMut(&str),
    make_sound: &mut dyn FnMut() -> usize,
    set_sound_fields: &mut dyn FnMut(usize, i32, u32),
    set_frequency: &mut dyn FnMut(usize, u32),
    link_object: Option<&mut dyn FnMut(usize)>,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    insert_message: &mut dyn FnMut(u32),
    metadata: Option<&mut dyn FnMut(&mut i32, Option<&mut u32>)>,
    set_meta: &mut dyn FnMut(usize, u32),
    post: &mut dyn FnMut(usize),
    pair_callback: Option<&mut dyn FnMut(&mut u32, &mut u32) -> bool>,
    set_pair: &mut dyn FnMut(usize, u32, u32),
) -> i32 {
    if !is_multithreaded {
        return -1;
    }
    let id = *counter;
    *counter += 1;
    if (flags & 1) == 0 && (flags & 2) == 0 {
        warn(name);
        flags |= 1;
    }
    let sound = make_sound();
    set_sound_fields(sound, flags, id);
    set_frequency(sound, (volume as f64 * 1000.0) as u32);
    if let Some(link) = link_object {
        link(sound);
    }
    lock();
    insert_message(id);
    unlock();
    let mut result_flags = 0i32;
    let mut out_value = 0u32;
    let mut metadata = metadata;
    if has_arg {
        if let Some(meta) = metadata.as_deref_mut() {
            meta(&mut result_flags, Some(&mut out_value));
        }
    }
    set_meta(sound, out_value);
    if result_flags != 0 {
        if (result_flags & 0x8000000) != 0 {
            flags &= !2;
            flags |= 1;
            flags |= 0x8000000;
        }
        if (result_flags & 0x10) != 0
            || (result_flags & 0x2000000) != 0
            || (result_flags & 0x4000000) != 0
        {
            flags &= !0x6000010;
            flags |= result_flags & 0x6000010;
        }
        set_sound_fields(sound, flags, id);
    }
    post(sound);
    // Canon calls the metadata callback a SECOND time after the
    // post, with no out pointer, storing the result over the first
    // result variable (which has no further use).
    if has_arg {
        if let Some(meta) = metadata.as_deref_mut() {
            let mut second_result = 0i32;
            meta(&mut second_result, None);
            result_flags = second_result;
        }
    }
    let _ = result_flags;
    if has_arg {
        if let Some(cb) = pair_callback {
            let mut a = 0u32;
            let mut b = 0u32;
            if cb(&mut a, &mut b) {
                set_pair(sound, a, b);
            }
        }
    }
    id as i32
}

/// Load-task execution: the loop flag is whether the sound's audio
/// flags have bit 0x8000. When the sound's id is 0 and its 148 field
/// is nonzero it is initialised with true. When the registry contains
/// the id: a looping sound returns at once, otherwise the sound is
/// unpaused and stopped and the call returns. A looping sound whose
/// id equals the global last id and whose elapsed time is under 1000
/// returns. The load seam's result is kept; a looping sound that
/// loaded records the id and tick through the seams and posts code
/// 0x33 with the sound and the zero point.
#[allow(clippy::too_many_arguments)]
pub fn run_sound_load_task(
    audio_flags: u32,
    sound_id: u32,
    field148: u32,
    last_global_id: u32,
    elapsed: u32,
    init: &mut dyn FnMut(bool),
    registry_contains: &mut dyn FnMut(u32) -> bool,
    set_paused: &mut dyn FnMut(bool),
    set_stopped: &mut dyn FnMut(bool),
    load: &mut dyn FnMut() -> bool,
    record_id: &mut dyn FnMut(u32),
    record_tick: &mut dyn FnMut(),
    post: &mut dyn FnMut(u32, [i32; 3]),
) {
    let looping = (audio_flags & 0x8000) != 0;
    if sound_id == 0 && field148 != 0 {
        init(true);
    }
    if registry_contains(sound_id) {
        if looping {
            return;
        }
        set_paused(false);
        set_stopped(true);
        return;
    }
    if looping && last_global_id == sound_id && elapsed < 1000 {
        return;
    }
    let result = load();
    if looping && result {
        record_id(sound_id);
        record_tick();
        post(0x33, crate::wv_b03::vv82_a::zero_event_triple());
    }
}

/// Cache insertion: under the lock seam — when the global cache flag
/// is clear, a nonempty cache is drained item by item through the
/// seams. Otherwise, for an acceptable sound (size within the limit
/// shifted by 10, no 0x10000 flag), a duplicate hash in the cache
/// returns at once (unlocking first); a copy is created, its flags
/// taken from the sound, copied with mode 0, then flags gain 0x8000,
/// and it is appended; when the sound lacks 0x20000000 the total
/// grows by the copy size and the eviction loop runs while over
/// budget: items are taken from the tail seam; a removable item
/// (not protected by 0x20000000 and not by 0x20000, or iteration
/// over 30) subtracts its size, otherwise it is re-appended.
#[allow(clippy::too_many_arguments)]
pub fn insert_into_sound_cache(
    cache_disabled: bool,
    cache_items: Vec<usize>,
    sound: Option<(u32, u32, u32)>,
    size_limit_shifted: u32,
    existing_hashes: &[u32],
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    drain_item: &mut dyn FnMut(usize),
    create_copy: &mut dyn FnMut() -> usize,
    copy_from: &mut dyn FnMut(usize),
    append: &mut dyn FnMut(usize),
    total: &mut u32,
    over_budget: &mut dyn FnMut() -> bool,
    take_tail: &mut dyn FnMut() -> Option<(usize, u32, u32)>,
) {
    lock();
    if cache_disabled {
        if !cache_items.is_empty() {
            for item in cache_items {
                if item != 0 {
                    drain_item(item);
                }
            }
        }
        unlock();
        return;
    }
    if let Some((size, flags, hash)) = sound {
        if size <= size_limit_shifted && (flags & 0x10000) == 0 {
            if existing_hashes.contains(&hash) {
                unlock();
                return;
            }
            let copy = create_copy();
            copy_from(copy);
            append(copy);
            if (flags & 0x20000000) == 0 {
                *total += size;
                let mut i = 0i32;
                while over_budget() {
                    match take_tail() {
                        Some((item, item_size, item_flags)) => {
                            let remove = ((item_flags & 0x20000000) == 0
                                && (item_flags & 0x20000) == 0)
                                || i > 30;
                            if remove {
                                *total -= item_size;
                            } else {
                                append(item);
                            }
                        }
                        None => break,
                    }
                    i += 1;
                }
            }
        }
    }
    unlock();
}

/// Cache fetch: with a directory hash and no sound hash the search
/// randomises. Under the lock seam the cache is scanned: an exact
/// sound-hash match creates the result (flags applied, copied with
/// mode 1, flags reapplied), removes the entry, and re-appends it
/// unless it is protected by 0x20000000 (then it returns at once);
/// a directory match tracks the close match and its position, with
/// a 1-in-3 random swap to the previous close match when
/// randomising. After the scan, a randomised alternate may replace
/// the close match (1-in-2), and a close match is removed,
/// re-appended, and copied into a fresh result the same way.
/// Returns the result token (0 when nothing matched).
#[allow(clippy::too_many_arguments)]
pub fn fetch_from_sound_cache(
    sound_hash: u32,
    directory_hash: u32,
    flags_to_apply: u32,
    entries: &[(u32, u32, u32)],
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    new_sound: &mut dyn FnMut() -> usize,
    copy_from: &mut dyn FnMut(usize, usize, bool),
    remove_at: &mut dyn FnMut(usize),
    append: &mut dyn FnMut(usize),
    random_below: &mut dyn FnMut(u32) -> u32,
) -> usize {
    let randomize = directory_hash != 0 && sound_hash == 0;
    lock();
    let mut last_match = 0usize;
    let mut alt_match = 0usize;
    let mut result = 0usize;
    let mut close_match: Option<usize> = None;
    let mut close_alternate: Option<usize> = None;
    for (index, &(sh, dh, flags)) in entries.iter().enumerate() {
        if sound_hash == sh {
            result = new_sound();
            copy_from(result, index, true);
            remove_at(index);
            if (flags & 0x20000000) == 0 {
                append(index);
            } else {
                unlock();
                return result;
            }
        } else if directory_hash == dh && dh != 0 {
            if close_match.is_some() && randomize && random_below(3) == 0 {
                close_alternate = close_match;
                alt_match = last_match;
            }
            close_match = Some(index);
            last_match = index;
        }
    }
    if randomize && close_alternate.is_some() && close_match.is_some() && random_below(2) == 0 {
        close_match = close_alternate;
        last_match = alt_match;
    }
    if let Some(close) = close_match {
        remove_at(last_match);
        append(close);
        result = new_sound();
        copy_from(result, close, true);
    }
    unlock();
    result
}

/// Resource copy: the two leading ints are copied; the sound at the
/// source offset 0x36 is set-name-initialised with resolve false
/// through the seam; the global counter is read, incremented, and
/// the old value stored into this field 04; then the remaining
/// fields are copied in canon order (10, 0c, 14, the four shorts at
/// 18..1e, the three floats at 24..2c, int 30, short 34, float 13c,
/// ints 14c, 174, 178, 164, 168, 16c, 170).
pub struct ResourceFields {
    pub f144: i32,
    pub f148: i32,
    pub f04: i32,
    pub f10: i32,
    pub f0c: i32,
    pub f14: i32,
    pub shorts18: [u16; 4],
    pub floats24: [f32; 3],
    pub f30: i32,
    pub short34: u16,
    pub float13c: f32,
    pub f14c: i32,
    pub f174: i32,
    pub f178: i32,
    pub f164: i32,
    pub f168: i32,
    pub f16c: i32,
    pub f170: i32,
}

pub fn copy_resource_fields(
    dest: &mut ResourceFields,
    src: &ResourceFields,
    counter: &mut i32,
    init_sound_name: &mut dyn FnMut(),
) {
    dest.f144 = src.f144;
    dest.f148 = src.f148;
    init_sound_name();
    let value = *counter;
    *counter = value + 1;
    dest.f04 = value;
    dest.f10 = src.f10;
    dest.f0c = src.f0c;
    dest.f14 = src.f14;
    dest.shorts18 = src.shorts18;
    dest.floats24 = src.floats24;
    dest.f30 = src.f30;
    dest.short34 = src.short34;
    dest.float13c = src.float13c;
    dest.f14c = src.f14c;
    dest.f174 = src.f174;
    dest.f178 = src.f178;
    dest.f164 = src.f164;
    dest.f168 = src.f168;
    dest.f16c = src.f16c;
    dest.f170 = src.f170;
}

/// Sound play: with a buffer and channel — a random-start sound
/// seeks to rand() % (n - 1) and forces looping; else, with flag bits
/// 0x10 or 0x6000000 set and (no ready check or state not 5), looping
/// is forced and, with the 0x6000000 bits and a storage whose head
/// exists and state is not 1 or 2, the buffer is repositioned and
/// filled from the head (and body when the head is smaller than the
/// buffer) through the fill seam, updating storage position/state.
/// Looping plays with mode 1, otherwise mode 0 (the 3D buffer
/// follows with the same mode); the callback dispatch seam runs;
/// a non-negative status sets state bits (clear 0x40, set 0x20).
/// The volume seam applies OUTSIDE the buffer/channel block, so it
/// runs unconditionally; the result is status >= 0.
#[allow(clippy::too_many_arguments)]
pub fn play_sound(
    has_buffer: bool,
    has_channel: bool,
    random_start: bool,
    random_span: u32,
    random_value: u32,
    flags08: u32,
    storage: Option<&mut (u32, u32, u32)>,
    buffer_size: u32,
    seek: &mut dyn FnMut(u32),
    fill: &mut dyn FnMut(u32, u32, bool),
    play: &mut dyn FnMut(i32) -> i32,
    play_3d: &mut dyn FnMut(i32),
    has_3d: bool,
    dispatch: &mut dyn FnMut(),
    state: &mut u32,
    apply_volume: &mut dyn FnMut(),
    ready_check: &mut dyn FnMut() -> bool,
) -> bool {
    let mut hr = 0x80004005u32 as i32;
    let mut looping = false;
    if has_buffer && has_channel {
        if random_start {
            seek(random_value % (random_span - 1));
            looping = true;
        } else if (flags08 & 0x10) != 0 || (flags08 & 0x6000000) != 0 {
            if !ready_check() || storage.as_deref().map(|s| s.0).unwrap_or(0) != 5 {
                looping = true;
                if (flags08 & 0x6000000) != 0 {
                    if let Some(st) = storage {
                        let (st_state, head_size, _) = *st;
                        if head_size != 0 && st_state != 1 && st_state != 2 {
                            seek(0);
                            if head_size > buffer_size {
                                fill(0, buffer_size, true);
                                st.2 = buffer_size;
                                st.0 = 1;
                            } else {
                                let rest = buffer_size - head_size;
                                fill(0, head_size, true);
                                fill(head_size, rest, false);
                                st.2 = head_size + rest;
                                st.0 = 2;
                            }
                        }
                    }
                }
            }
        }
        if looping {
            hr = play(1);
            if has_3d {
                play_3d(1);
            }
        } else {
            hr = play(0);
            if has_3d {
                play_3d(0);
            }
        }
        dispatch();
        if hr >= 0 {
            *state = (*state & !0x40) | 0x20;
        }
    }
    // The volume application sits OUTSIDE the buffer/channel block
    // in canon: it runs even when there is no buffer or channel.
    apply_volume();
    hr >= 0
}

/// Effect buffer creation: the guard requires none of: flags bit
/// 0x20, effects disabled, missing device/source/output, an output
/// count of zero, the output probe seam, or the limit already
/// reached (limit <= global count).
/// The descriptor (size 0x24) takes flags 0x40 when flags bit0, else
/// 0x30010, then gains 0x2a0; its byte count is
/// size_field - (uint)((float)size_field * -0.25); a 0x12-byte format
/// block is allocated and filled by the source through the format
/// seam; the global count then increments; device creation failure
/// frees the format and returns
/// false; the created object is queried for the buffer (missing
/// buffer frees and returns false); the effect descriptor (size
/// 0x20) is applied and the object fetched; a non-negative status
/// with a positive output count sets count-1 on the effect; the
/// buffer is locked (failure frees and returns false); a successful
/// source lock zeroes and copies the data and unlocks the source;
/// the buffer unlocks, the format is freed, and true is returned.
#[allow(clippy::too_many_arguments)]
pub fn create_effect_buffer(
    flags: u32,
    effects_enabled: bool,
    has_device: bool,
    has_source: bool,
    has_output: bool,
    output_count: u32,
    probe_ok: bool,
    limit: u32,
    global_count: &mut u32,
    size_field: u32,
    data_len: u32,
    alloc: &mut dyn FnMut(u32) -> usize,
    fill_format: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
    create_device: &mut dyn FnMut(u32, u32) -> i32,
    query_buffer: &mut dyn FnMut() -> bool,
    apply_effect: &mut dyn FnMut() -> i32,
    set_effect_count: &mut dyn FnMut(u32),
    lock_buffer: &mut dyn FnMut() -> i32,
    lock_source: &mut dyn FnMut() -> i32,
    copy_data: &mut dyn FnMut(u32, u32),
    unlock_source: &mut dyn FnMut(),
    unlock_buffer: &mut dyn FnMut(),
) -> bool {
    if (flags & 0x20) != 0
        || !effects_enabled
        || !has_device
        || !has_source
        || !has_output
        || output_count == 0
        || probe_ok
        || limit <= *global_count
    {
        return false;
    }
    let desc_flags = if (flags & 1) != 0 { 0x40 } else { 0x30010 } | 0x2a0;
    let bytes = size_field - ((size_field as f32 * -0.25) as u32);
    let _ = desc_flags;
    let format = alloc(0x12);
    // The source fills the format block (0x12 bytes) before the
    // global creation count is incremented.
    fill_format(format);
    *global_count += 1;
    if create_device(desc_flags, bytes) < 0 {
        free(format);
        return false;
    }
    if !query_buffer() {
        free(format);
        return false;
    }
    let mut hr = apply_effect();
    if hr >= 0 {
        let mut count = output_count;
        if count > 0 {
            count -= 1;
            hr = {
                set_effect_count(count);
                hr
            };
        }
    }
    if lock_buffer() < 0 {
        free(format);
        return false;
    }
    if lock_source() >= 0 {
        copy_data(bytes, data_len);
        unlock_source();
    }
    unlock_buffer();
    free(format);
    let _ = hr;
    true
}

/// Position update pump: no interface returns. The interface pumps;
/// the value map is iterated: for each key the sound is looked up;
/// the ref count is the current value's count or 0. A present sound
/// that is active or has flag17 bit0, with a current value of refs
/// over 2, has its position set (z raised by the fixed 200.0 when
/// the sound's flags have bit 2) and the iteration continues. An
/// absent sound removes the key and releases the entry's CURRENT
/// value token (not the key). Otherwise a value with refs over 2 is
/// skipped; else the stop post (code 9, sound id, 0, 1000, retained
/// handle, the fixed sentinel point (38.0, 0.0, 0.0)) is sent, the
/// key removed and the current value released.
#[allow(clippy::too_many_arguments)]
/// Z raise applied to flagged sounds' positions: a fixed f64
/// constant of the original binary, not a caller input.
pub const POSITION_Z_RAISE: f64 = 200.0;
/// Sentinel point used for the stop post: a fixed point whose x is
/// the constant 38.0 and whose other components are 0.
pub const STOP_SENTINEL_POINT: [f32; 3] = [38.0, 0.0, 0.0];

pub fn pump_sound_positions(
    has_interface: bool,
    entries: Vec<(u32, Option<usize>, usize, u32, [f32; 3], bool, bool, u32)>,
    pump: &mut dyn FnMut(),
    remove_key: &mut dyn FnMut(u32),
    release: &mut dyn FnMut(usize),
    set_position: &mut dyn FnMut(usize, [f32; 3]),
    post_stop: &mut dyn FnMut(u32, [f32; 3]),
) {
    if !has_interface {
        return;
    }
    pump();
    for (key, sound, current, refs, position, active, flag17, sound_flags) in entries {
        match sound {
            Some(s) => {
                if (active || flag17) && refs > 2 {
                    let mut position = position;
                    if (sound_flags & 4) != 0 {
                        position[2] = (position[2] as f64 + POSITION_Z_RAISE) as f32;
                    }
                    set_position(s, position);
                    continue;
                }
            }
            None => {
                remove_key(key);
                if current != 0 {
                    release(current);
                }
                continue;
            }
        }
        if refs > 2 {
            continue;
        }
        if let Some(s) = sound {
            post_stop(s as u32, STOP_SENTINEL_POINT);
        }
        remove_key(key);
        if current != 0 {
            release(current);
        }
    }
}

/// Manager update: in single-threaded mode the menu pump seam runs
/// three times. Both info queues are drained head by head through the
/// seam; a present field118 is zeroed; the message map is iterated,
/// each message removed by its id and released through the seams;
/// the first map is cleared; the second map is iterated with the same
/// removal dance against the first map; the second map is cleared;
/// the cache flag is saved, cleared, the cache prune seam runs with
/// 0, the flag is restored, and the tail object is freed.
#[allow(clippy::too_many_arguments)]
pub fn update_audio_manager(
    multithreaded: bool,
    menu_pump: &mut dyn FnMut(),
    drain_queue: &mut dyn FnMut(bool),
    field118: &mut usize,
    iterate_messages: &mut dyn FnMut(&mut dyn FnMut(u32)),
    remove_message: &mut dyn FnMut(u32),
    clear_map: &mut dyn FnMut(bool),
    cache_flag: &mut bool,
    prune_cache: &mut dyn FnMut(usize),
    free_tail: &mut dyn FnMut(),
) {
    if !multithreaded {
        menu_pump();
        menu_pump();
        menu_pump();
    }
    drain_queue(true);
    drain_queue(false);
    if *field118 != 0 {
        *field118 = 0;
    }
    iterate_messages(&mut |id| remove_message(id));
    clear_map(true);
    iterate_messages(&mut |id| remove_message(id));
    clear_map(false);
    let saved = *cache_flag;
    *cache_flag = false;
    prune_cache(0);
    *cache_flag = saved;
    free_tail();
}

/// Control matrix application: a group at/past 5 asserts through the
/// seam (code 266). An inactive control returns. The lower and upper
/// bound pairs are the fixed constants [15.0, -4.0] / [65.0, 4.0];
/// each input is clamped into its bounds and reduced by the fetched
/// control value; the transform
/// seam maps the pair; each output slot is written through the seam
/// with the component's transformed delta.
/// Clamp bounds for the control matrix: fixed float constants of
/// the original binary, not caller inputs.
pub const CONTROL_CLAMP_LOWER: [f32; 2] = [15.0, -4.0];
/// Upper clamp bounds (companion to CONTROL_CLAMP_LOWER).
pub const CONTROL_CLAMP_UPPER: [f32; 2] = [65.0, 4.0];

pub fn apply_control_matrix(
    group: i32,
    kind: i32,
    active: bool,
    input: [f32; 2],
    assert: &mut dyn FnMut(i32),
    fetch: &mut dyn FnMut(i32) -> f32,
    transform: &mut dyn FnMut([f32; 2]) -> [f32; 2],
    write_output: &mut dyn FnMut(usize, f32),
) {
    if group >= 5 {
        assert(266);
    }
    if !active {
        return;
    }
    let mut value = [0.0f32; 2];
    for i in 0..2 {
        let mut v = input[i];
        if v < CONTROL_CLAMP_LOWER[i] {
            v = CONTROL_CLAMP_LOWER[i];
        }
        if v > CONTROL_CLAMP_UPPER[i] {
            v = CONTROL_CLAMP_UPPER[i];
        }
        value[i] = v - fetch(i as i32);
    }
    let delta = transform(value);
    for i in 0..2 {
        write_output(i, delta[i]);
    }
}

/// Vorbis file open: the path is lowercased in place (first 259
/// characters); without ".ogg" present, ".mp3" or ".wav" must be
/// present (else false) and its extension is rewritten to "ogg" in
/// place (letters o, g, g at positions 1..3). The file is opened
/// through the seam (mode 0, buffer 0x2800, type 0x10); no file is
/// false. An opened file runs the decoder init seam with the
/// callback table; failure closes the file through its first method
/// seam and returns false. The ready flag is set, info is fetched;
/// more than one channel logs the error seam and returns false; the
/// sample-count seam's success stores the count and returns true;
/// otherwise the file is closed and false returned.
#[allow(clippy::too_many_arguments)]
pub fn open_vorbis_file(
    file_name: &str,
    open_file: &mut dyn FnMut(String) -> Option<usize>,
    file_opened: &mut dyn FnMut(usize) -> bool,
    decoder_init: &mut dyn FnMut(usize) -> bool,
    close_file: &mut dyn FnMut(usize),
    channels: &mut dyn FnMut() -> u32,
    log_error: &mut dyn FnMut(String),
    sample_count: &mut dyn FnMut() -> Option<i32>,
    ready: &mut bool,
    stored_count: &mut i32,
) -> bool {
    let mut path: Vec<u8> = file_name.bytes().collect();
    for i in 0..259.min(path.len()) {
        path[i] = (path[i] as char).to_ascii_lowercase() as u8;
    }
    let text = String::from_utf8_lossy(&path).into_owned();
    let mut text = text;
    if !text.contains(".ogg") {
        let ext = text.find(".mp3").or_else(|| text.find(".wav"));
        match ext {
            None => return false,
            Some(at) => {
                let mut bytes = text.into_bytes();
                bytes[at + 1] = b'o';
                bytes[at + 2] = b'g';
                bytes[at + 3] = b'g';
                text = String::from_utf8_lossy(&bytes).into_owned();
            }
        }
    }
    let file = match open_file(text) {
        None => return false,
        Some(f) => f,
    };
    if file_opened(file) {
        if !decoder_init(file) {
            close_file(file);
            return false;
        }
        *ready = true;
        if channels() > 1 {
            log_error(format!(
                "AUDIO: Voices may only contain 1 channel ({} contains > 1 channel)",
                file_name
            ));
            return false;
        }
        if let Some(count) = sample_count() {
            *stored_count = count;
            return true;
        }
        close_file(file);
        return false;
    }
    false
}

/// Matrix parser: for each of the 2x2 blocks, a count is read (a
/// failed read returns false), the vector is resized, and per
/// element a matrix is resized to (1, box value), its data read
/// (failure false), a name length read (failure false), the name
/// resized and its bytes read (failure false). All reads complete
/// returns true.
pub fn parse_matrix_blocks(
    box_values: [i32; 4],
    read_int: &mut dyn FnMut() -> Option<i32>,
    read_floats: &mut dyn FnMut(usize) -> bool,
    read_bytes: &mut dyn FnMut(usize) -> bool,
    resize_matrix: &mut dyn FnMut(usize, usize, i32),
    counts: &mut [[usize; 2]; 2],
) -> bool {
    for i in 0..2 {
        for j in 0..2 {
            let count = match read_int() {
                None => return false,
                Some(c) => c as usize,
            };
            counts[i][j] = count;
            for k in 0..count {
                resize_matrix(i * 2 + j, k, box_values[i * 2 + j]);
                if !read_floats(box_values[i * 2 + j] as usize) {
                    return false;
                }
                let len = match read_int() {
                    None => return false,
                    Some(l) => l as usize,
                };
                if !read_bytes(len) {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolver_flag_adjustments() {
        let out = create_sound_via_resolver(
            true,
            7,
            0x12,
            Some(&mut |_, ff, extra| {
                *ff = 0x2000001;
                *extra = 9;
                Some("x.wav".to_string())
            }),
            &mut |_, flags, _| flags as usize,
        );
        // bit1 cleared and bit0 set by ff bit0; 0x2000000 set, 0x10 cleared
        assert_eq!(out, 0x2000001);
    }

    #[test]
    fn metadata_callback_called_twice() {
        let mut counter = 5u32;
        let calls = std::cell::RefCell::new(Vec::new());
        let id = create_sound_with_metadata(
            true,
            &mut counter,
            "s.wav",
            1,
            true,
            1.0,
            &mut |_| {},
            &mut || 42,
            &mut |_, _, _| {},
            &mut |_, _| {},
            None,
            &mut || {},
            &mut || {},
            &mut |_| {},
            Some(&mut |result, out| {
                calls.borrow_mut().push(out.is_some());
                *result = 0;
                if let Some(o) = out {
                    *o = 3;
                }
            }),
            &mut |_, _| {},
            &mut |_| {},
            None,
            &mut |_, _, _| {},
        );
        assert_eq!(id, 5);
        // first call with an out pointer, second (after the post)
        // with none
        assert_eq!(*calls.borrow(), vec![true, false]);
    }

    #[test]
    fn cache_fetch_and_insert() {
        let entries = [(111u32, 5u32, 0u32), (222, 5, 0)];
        let got = fetch_from_sound_cache(
            222,
            0,
            0x40,
            &entries,
            &mut || {},
            &mut || {},
            &mut || 900,
            &mut |_, _, _| {},
            &mut |_| {},
            &mut |_| {},
            &mut |_| panic!(),
        );
        assert_eq!(got, 900);
        let mut total = 0u32;
        insert_into_sound_cache(
            false,
            vec![],
            Some((50, 0, 42)),
            1000,
            &[],
            &mut || {},
            &mut || {},
            &mut |_| panic!(),
            &mut || 1,
            &mut |_| {},
            &mut |_| {},
            &mut total,
            &mut || false,
            &mut || None,
        );
        assert_eq!(total, 50);
    }

    #[test]
    fn resource_copy_counter() {
        let src = ResourceFields {
            f144: 1,
            f148: 2,
            f04: 0,
            f10: 3,
            f0c: 4,
            f14: 5,
            shorts18: [6, 7, 8, 9],
            floats24: [1.0, 2.0, 3.0],
            f30: 10,
            short34: 11,
            float13c: 4.0,
            f14c: 12,
            f174: 13,
            f178: 14,
            f164: 15,
            f168: 16,
            f16c: 17,
            f170: 18,
        };
        let mut dest = ResourceFields {
            f144: 0,
            f148: 0,
            f04: 0,
            f10: 0,
            f0c: 0,
            f14: 0,
            shorts18: [0; 4],
            floats24: [0.0; 3],
            f30: 0,
            short34: 0,
            float13c: 0.0,
            f14c: 0,
            f174: 0,
            f178: 0,
            f164: 0,
            f168: 0,
            f16c: 0,
            f170: 0,
        };
        let mut counter = 41i32;
        copy_resource_fields(&mut dest, &src, &mut counter, &mut || {});
        assert_eq!(counter, 42);
        assert_eq!(dest.f04, 41);
        assert_eq!(dest.f170, 18);
    }

    #[test]
    fn play_random_start() {
        let mut state = 0u32;
        let mut sought = Vec::new();
        let ok = play_sound(
            true,
            true,
            true,
            101,
            250,
            0,
            None,
            0,
            &mut |p| sought.push(p),
            &mut |_, _, _| panic!(),
            &mut |mode| {
                assert_eq!(mode, 1);
                0
            },
            &mut |_| {},
            false,
            &mut || {},
            &mut state,
            &mut || {},
            &mut || true,
        );
        assert!(ok);
        assert_eq!(sought, vec![50]);
        assert_eq!(state, 0x20);
    }

    #[test]
    fn effect_buffer_guard_and_format_order() {
        // output_count == 0 must fail the guard before any allocation
        let mut count = 0u32;
        let denied = create_effect_buffer(
            0, true, true, true, true, 0, false, 10, &mut count, 100, 10,
            &mut |_| panic!(),          // alloc
            &mut |_| panic!(),          // fill_format
            &mut |_| panic!(),          // free
            &mut |_, _| panic!(),       // create_device
            &mut || panic!(),           // query_buffer
            &mut || panic!(),           // apply_effect
            &mut |_| panic!(),          // set_effect_count
            &mut || panic!(),           // lock_buffer
            &mut || panic!(),           // lock_source
            &mut |_, _| panic!(),       // copy_data
            &mut || panic!(),           // unlock_source
            &mut || panic!(),           // unlock_buffer
        );
        assert!(!denied);
        // happy path: format fill happens before the count increment
        // is observable at device creation
        let mut count2 = 0u32;
        let order = std::cell::RefCell::new(Vec::new());
        let ok = create_effect_buffer(
            0, true, true, true, true, 2, false, 10, &mut count2, 100, 10,
            &mut |n| {
                assert_eq!(n, 0x12);
                55
            },
            &mut |f| order.borrow_mut().push(("format", f)),
            &mut |f| order.borrow_mut().push(("free", f)),
            &mut |_, _| {
                order.borrow_mut().push(("device", 0));
                0
            },
            &mut || true,
            &mut || 0,
            &mut |_| {},
            &mut || 0,
            &mut || 0,
            &mut |_, _| {},
            &mut || {},
            &mut || {},
        );
        assert!(ok);
        assert_eq!(count2, 1);
        assert_eq!(
            *order.borrow(),
            vec![("format", 55), ("device", 0), ("free", 55)]
        );
    }

    #[test]
    fn play_volume_applies_without_buffer() {
        let mut state = 0u32;
        let mut applied = false;
        let ok = play_sound(
            false,
            false,
            false,
            0,
            0,
            0,
            None,
            0,
            &mut |_| panic!(),
            &mut |_, _, _| panic!(),
            &mut |_| panic!(),
            &mut |_| panic!(),
            false,
            &mut || panic!(),
            &mut state,
            &mut || applied = true,
            &mut || panic!(),
        );
        assert!(!ok);
        assert!(applied);
    }

    #[test]
    fn vorbis_extension_rewrite() {
        let mut opened = Vec::new();
        let mut ready = false;
        let mut count = 0i32;
        let ok = open_vorbis_file(
            "Voice.MP3",
            &mut |p| {
                opened.push(p);
                Some(1)
            },
            &mut |_| true,
            &mut |_| true,
            &mut |_| panic!(),
            &mut || 1,
            &mut |_| panic!(),
            &mut || Some(1234),
            &mut ready,
            &mut count,
        );
        assert!(ok);
        assert_eq!(opened, vec!["voice.ogg".to_string()]);
        assert_eq!(count, 1234);
    }

    #[test]
    fn pump_positions_constants_and_current_release() {
        let mut released = Vec::new();
        let mut positions = Vec::new();
        let mut stops = Vec::new();
        pump_sound_positions(
            true,
            vec![
                // active, refs>2, flag bit2: z raised by 200.0
                (10, Some(100), 900, 3, [1.0, 2.0, 3.0], true, false, 4),
                // absent sound: key removed, CURRENT token released
                (11, None, 901, 0, [0.0; 3], false, false, 0),
                // present but inactive, refs<=2: stop post with the
                // sentinel, key removed, current released
                (12, Some(102), 902, 1, [0.0; 3], false, false, 0),
            ],
            &mut || {},
            &mut |_| {},
            &mut |c| released.push(c),
            &mut |s, pos| positions.push((s, pos)),
            &mut |id, pt| stops.push((id, pt)),
        );
        assert_eq!(positions, vec![(100, [1.0, 2.0, 203.0])]);
        assert_eq!(released, vec![901, 902]);
        assert_eq!(stops, vec![(102, [38.0, 0.0, 0.0])]);
    }

    #[test]
    fn matrix_parse_and_control() {
        let mut ints = vec![Some(0), Some(0), Some(0), Some(0)].into_iter();
        let mut counts = [[0usize; 2]; 2];
        assert!(parse_matrix_blocks(
            [1; 4],
            &mut || ints.next().flatten(),
            &mut |_| true,
            &mut |_| true,
            &mut |_, _, _| {},
            &mut counts,
        ));
        let mut written = Vec::new();
        apply_control_matrix(
            0,
            0,
            true,
            [10.0, -10.0],
            &mut |_| panic!(),
            &mut |_| 1.0,
            &mut |v| v,
            &mut |i, v| written.push((i, v)),
        );
        // clamped to the fixed bounds: 10 -> 15 (lower), -10 -> -4
        // (lower); each minus the fetched 1.0
        assert_eq!(written, vec![(0, 14.0), (1, -5.0)]);
    }
}
