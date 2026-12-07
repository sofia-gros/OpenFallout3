//! VV-82 batch G: audio runtime operations — sound creation and
//! loading, cache handling, queue draining, device initialisation
//! and parameter application. External objects are seams.

/// Wide line read from a file object: when the ready field is zero
/// the slot seam is called with (0, 0); characters are read one at a
/// time through the read seam (each call returns the count read);
/// a short read substitutes 0 and a total beyond max_len also forces
/// 0; characters accumulate in a 0x104 buffer whose flush writes a
/// terminating 0 at idx+1... canon writes buf[idx]=ch, and when
/// idx == 0x103 or ch == 0 it terminates, flushes through the assign
/// seam (first flush) or append seam (later flushes), and stops on
/// the 0 character. Returns the total counts read.
pub fn read_wide_line_from_file(
    ready: bool,
    max_len: u32,
    slot: &mut dyn FnMut(i32, i32),
    read_char: &mut dyn FnMut() -> (u32, u16),
    position: &mut u32,
    assign: &mut dyn FnMut(&[u16]),
    append: &mut dyn FnMut(&[u16]),
) -> u32 {
    if !ready {
        slot(0, 0);
    }
    let mut idx = 0usize;
    let mut out_len = 0u32;
    let mut total = 0u32;
    let mut buf = [0u16; 0x105];
    loop {
        let (got, raw) = read_char();
        *position += got;
        total += got;
        let mut ch = raw;
        if got != 1 {
            ch = 0;
        }
        if total > max_len {
            ch = 0;
        }
        buf[idx] = ch;
        idx += 1;
        if idx == 0x103 || ch == 0 {
            buf[idx] = 0;
            if out_len != 0 {
                append(&buf[..idx + 1]);
            } else {
                assign(&buf[..idx + 1]);
            }
            out_len += idx as u32;
            if ch == 0 {
                break;
            }
            idx = 0;
        }
    }
    total
}

/// Search-path factory: returns a newly allocated search-path object
/// through the seam.
pub fn create_search_path(alloc: &mut dyn FnMut() -> usize) -> usize {
    alloc()
}

/// Pending-sound flush: under the lock seam, when the pending map is
/// non-empty each (key, value) pair is processed: existing active
/// entries for the key are removed repeatedly; the old active value,
/// when present, is reset and freed; a value with a nonzero first
/// field is inserted into the active map, otherwise it is reset
/// (second form) and freed; the pending map is then cleared.
pub fn flush_pending_sounds(
    pending: Vec<(u32, usize, bool)>,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    remove_active: &mut dyn FnMut(u32) -> Option<usize>,
    reset: &mut dyn FnMut(usize, bool),
    free: &mut dyn FnMut(usize),
    insert_active: &mut dyn FnMut(u32, usize),
    clear_pending: &mut dyn FnMut(),
) {
    lock();
    if !pending.is_empty() {
        for (key, value, has_first_field) in pending {
            while let Some(old) = remove_active(key) {
                if old != 0 {
                    reset(old, false);
                    free(old);
                }
            }
            if has_first_field {
                insert_active(key, value);
            } else {
                reset(value, true);
                free(value);
            }
        }
        clear_pending();
    }
    unlock();
}

/// Queue drain: the pending-index list is taken; while it has items,
/// the head node is unlinked (head's previous cleared, or tail
/// cleared when empty), its item extracted and node recycled to the
/// free-list head through the seams; the count decrements; when the
/// process seam reports true for an item the whole call returns at
/// once; otherwise the item goes to the recycle queue. After the
/// loop, a nonempty-but-broken list is reset through the seam; then
/// under the critical seam the current/pending indices rotate
/// ((current+1)%2, (current+1)%2 — canon computes pending from the
/// already-updated current) and recycled items are handled through
/// the message seam until the recycle queue is empty.
pub fn drain_sound_queue(
    items: Vec<usize>,
    process: &mut dyn FnMut(usize) -> bool,
    recycle_put: &mut dyn FnMut(usize),
    list_reset: &mut dyn FnMut(),
    list_broken: bool,
    current: &mut u32,
    pending_index: &mut u32,
    enter: &mut dyn FnMut(),
    leave: &mut dyn FnMut(),
    take_recycled: &mut dyn FnMut() -> usize,
    handle_recycled: &mut dyn FnMut(usize),
) {
    let mut count = items.len();
    let mut iter = items.into_iter();
    while count > 0 {
        let item = iter.next().unwrap_or(0);
        count -= 1;
        if process(item) {
            return;
        }
        recycle_put(item);
    }
    if list_broken {
        list_reset();
    }
    enter();
    *current = (*current + 1) % 2;
    *pending_index = (*current + 1) % 2;
    loop {
        let item = take_recycled();
        if item == 0 {
            break;
        }
        handle_recycled(item);
    }
    leave();
}

/// Worker main loop: waits on the sync seam, clears the active flag,
/// then loops forever: when the global queue object exists, its queue
/// is pumped through the seam and, when the audio lock is acquired,
/// the drain and update seams run and the lock is released; each
/// iteration ends with the tick seam (1).
pub fn worker_main_loop(
    active: &mut bool,
    wait_sync: &mut dyn FnMut(),
    queue_present: &mut dyn FnMut() -> bool,
    pump_queue: &mut dyn FnMut(),
    try_lock: &mut dyn FnMut() -> bool,
    drain: &mut dyn FnMut(),
    update: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    tick: &mut dyn FnMut(i32),
) -> ! {
    wait_sync();
    *active = false;
    loop {
        if queue_present() {
            pump_queue();
            if try_lock() {
                drain();
                update();
                unlock();
            }
        }
        tick(1);
    }
}

/// Name hash: a null name yields 0; scanning starts at the second
/// character (pre-increment), and each step is
/// hash = ch + (hash << 6) + (hash << 16) - hash with wrapping u32
/// arithmetic and the byte taken as a signed char value.
pub fn hash_sound_name(name: Option<&[u8]>) -> u32 {
    let mut hash = 0u32;
    let name = match name {
        None => return hash,
        Some(n) => n,
    };
    let mut i = 1usize;
    while i < name.len() && name[i] != 0 {
        let ch = name[i] as i8 as i32 as u32;
        hash = ch
            .wrapping_add(hash << 6)
            .wrapping_add(hash << 16)
            .wrapping_sub(hash);
        i += 1;
    }
    hash
}

/// Owner shutdown sequence: the flag byte is zeroed; the teardown
/// forward seam runs; COM is uninitialised through the seam; a
/// present callback is called with 1 and cleared; the two release
/// objects, when present, have their slot-2 virtual called through
/// the seam and are cleared in order (3c first, then 38).
pub fn shutdown_audio_owner(
    flag: &mut u8,
    callback: &mut usize,
    obj3c: &mut usize,
    obj38: &mut usize,
    teardown: &mut dyn FnMut(),
    uninitialise: &mut dyn FnMut(),
    call_callback: &mut dyn FnMut(usize, i32),
    release_slot: &mut dyn FnMut(usize),
) {
    *flag = 0;
    teardown();
    uninitialise();
    if *callback != 0 {
        call_callback(*callback, 1);
        *callback = 0;
    }
    if *obj3c != 0 {
        release_slot(*obj3c);
        *obj3c = 0;
    }
    if *obj38 != 0 {
        release_slot(*obj38);
        *obj38 = 0;
    }
}

/// Listener position constant: the largest finite f32 value, read
/// from the original binary's data; it is a fixed constant, not a
/// caller input.
pub const LISTENER_POSITION_CONSTANT: f32 = f32::MAX;

/// Audio device initialisation: the window handle argument is stored
/// first of all; when the active flag is already set the call
/// returns. With the global present: COM is initialised through the
/// seam (with 0), the device is created through the seam (failure
/// returns), the cooperative level is set with the stored window
/// handle at level 2, caps are queried with size 0x60, a primary
/// buffer descriptor (size 0x24, flags 0x91) is created (failure
/// returns), the listener interface is queried (failure returns) and
/// a listener created. A present listener is positioned at the
/// constant point (the listener constant repeated) and scaled by
/// 1.0. Both flags are set, the manager initialise seam and the
/// final seam (0) run.
#[allow(clippy::too_many_arguments)]
pub fn initialise_audio_device(
    active: &mut bool,
    flag_b4: &mut bool,
    global_present: bool,
    window_handle: usize,
    stored_window_handle: &mut usize,
    co_initialise: &mut dyn FnMut(i32),
    create_device: &mut dyn FnMut() -> i32,
    set_cooperative: &mut dyn FnMut(usize, i32),
    get_caps: &mut dyn FnMut(u32),
    create_primary: &mut dyn FnMut() -> i32,
    query_listener: &mut dyn FnMut() -> i32,
    make_listener: &mut dyn FnMut(),
    has_listener: bool,
    set_listener_position: &mut dyn FnMut([f32; 3]),
    set_listener_scale: &mut dyn FnMut(f32),
    initialise_manager: &mut dyn FnMut(),
    finish: &mut dyn FnMut(i32),
) {
    *stored_window_handle = window_handle;
    if *active {
        return;
    }
    if global_present {
        co_initialise(0);
        if create_device() < 0 {
            return;
        }
        set_cooperative(*stored_window_handle, 2);
        get_caps(0x60);
        if create_primary() < 0 {
            return;
        }
        if query_listener() < 0 {
            return;
        }
        make_listener();
    }
    if has_listener {
        set_listener_position([LISTENER_POSITION_CONSTANT; 3]);
        set_listener_scale(1.0);
    }
    *active = true;
    *flag_b4 = true;
    initialise_manager();
    finish(0);
}

/// Device query: the status starts at the failure code 0x80004005;
/// when both objects are present the first is queried (its status
/// replaces the failure code) and the third, when present, is also
/// queried (result discarded); on a non-negative status the flags
/// word gains 0x40 and loses 0x20; returns status >= 0.
pub fn query_device_state(
    has_a: bool,
    has_b: bool,
    has_c: bool,
    flags: &mut u32,
    query_a: &mut dyn FnMut() -> i32,
    query_c: &mut dyn FnMut() -> i32,
) -> bool {
    let mut hr = 0x80004005u32 as i32;
    if has_a && has_b {
        hr = query_a();
        if has_c {
            query_c();
        }
    }
    if hr >= 0 {
        *flags |= 0x40;
        *flags &= !0x20;
    }
    hr >= 0
}

/// Seek by index: no object or an index at/past the count returns;
/// an 18-byte zeroed record is fetched through the seam; the seconds
/// value is (float)record_field / 1000.0 in f64, truncated to int,
/// and the seek seam is called with that times the index.
pub fn seek_sound_by_index(
    has_object: bool,
    index: u32,
    count: u32,
    fetch_record: &mut dyn FnMut() -> i32,
    seek: &mut dyn FnMut(i32),
) {
    if !has_object {
        return;
    }
    if index >= count {
        return;
    }
    let field = fetch_record();
    let seconds = (field as f32 as f64) / 1000.0;
    let n = seconds as i32;
    seek(n * index as i32);
}

/// Buffer fill from source: the buffer lock seam (failing with a
/// negative status returns false) yields a destination; a present
/// source is copied from source+source_offset for bytes, otherwise
/// the destination is zeroed for bytes; the unlock seam runs and
/// true is returned.
pub fn fill_sound_buffer(
    offset: u32,
    bytes: u32,
    source: Option<(&[u8], usize)>,
    lock: &mut dyn FnMut(u32, u32) -> Result<usize, i32>,
    copy_to: &mut dyn FnMut(usize, &[u8]),
    zero_to: &mut dyn FnMut(usize, u32),
    unlock: &mut dyn FnMut(usize),
) -> bool {
    let dest = match lock(offset, bytes) {
        Err(_) => return false,
        Ok(d) => d,
    };
    match source {
        Some((src, source_offset)) => {
            copy_to(dest, &src[source_offset..source_offset + bytes as usize]);
        }
        None => zero_to(dest, bytes),
    }
    unlock(dest);
    true
}

/// Sound load request: a null path or a service with a zero ready
/// field returns. The id is taken from the post-incremented counter;
/// a request record is built (flag false, field 0, path copied); the
/// service name-normalise seam rewrites the request copy and returns
/// it; the hash is computed over the normalised copy with the
/// name-hash function; when the registry already contains the hash
/// (alt check true) the call returns. The sound is created through
/// the seam from the original path, its fields 08 and 04 take a2 and
/// the id, it is initialised with false, the optional extra callback
/// fills two out values that land in fields 174/178 only when it
/// exists and returns true, field 0c takes the first callback's out
/// value unconditionally, and the sound is queued through the seam.
#[allow(clippy::too_many_arguments)]
pub fn request_sound_load(
    path: Option<String>,
    service_ready: bool,
    counter: &mut u32,
    a2: u32,
    a3: u32,
    normalise: &mut dyn FnMut(&str) -> String,
    registry_contains: &mut dyn FnMut(u32, bool) -> bool,
    create_sound: &mut dyn FnMut(&str) -> usize,
    set_fields: &mut dyn FnMut(usize, u32, u32),
    init_sound: &mut dyn FnMut(usize, bool),
    extra_callback: Option<&mut dyn FnMut(u32, &mut u32, &mut u32) -> bool>,
    first_callback: Option<&mut dyn FnMut(&mut u32, u32, &mut u32)>,
    set_extra_fields: &mut dyn FnMut(usize, Option<(u32, u32)>, u32),
    queue: &mut dyn FnMut(usize),
) {
    let path = match path {
        None => return,
        Some(p) => p,
    };
    if !service_ready {
        return;
    }
    let id = *counter;
    *counter += 1;
    let mut id_copy = id;
    // The normalise seam rewrites the request's own path copy and
    // returns it: the hash is computed over the NORMALISED path,
    // while the sound creation uses the ORIGINAL path argument.
    let normalised = normalise(&path);
    let hash = hash_sound_name(Some(normalised.as_bytes()));
    if registry_contains(hash, true) {
        return;
    }
    let sound = create_sound(&path);
    set_fields(sound, a2, id);
    init_sound(sound, false);
    let mut out1 = 0u32;
    if let Some(cb) = first_callback {
        cb(&mut id_copy, a3, &mut out1);
    }
    // The two extra fields are stored ONLY when the second callback
    // exists and returns true; the first callback's out value is
    // stored unconditionally.
    let mut extra = None;
    if let Some(cb) = extra_callback {
        let mut f_v = 0u32;
        let mut g_v = 0u32;
        if cb(a3, &mut f_v, &mut g_v) {
            extra = Some((f_v, g_v));
        }
    }
    set_extra_fields(sound, extra, out1);
    queue(sound);
}

/// Resolved sound creation: the resolved flags start as the given
/// flags; when the manager is disabled, has no resolver, or the
/// resolver fails on (id, path, resolved flags, extra), the call
/// returns; otherwise the flags are OR-ed with the resolved flags
/// and the load request seam runs with (path, flags, extra).
pub fn create_resolved_sound(
    sound_id: u32,
    flags: u32,
    enabled: bool,
    resolve: Option<&mut dyn FnMut(u32, &mut u32, &mut u32) -> Option<String>>,
    load: &mut dyn FnMut(String, u32, u32),
) {
    let mut resolved_flags = flags;
    let mut extra = 0u32;
    let resolve = match resolve {
        None => return,
        Some(r) => r,
    };
    if !enabled {
        return;
    }
    let path = match resolve(sound_id, &mut resolved_flags, &mut extra) {
        None => return,
        Some(p) => p,
    };
    load(path, flags | resolved_flags, extra);
}

/// Menu sound pump: when the byte at 0x110 is clear, the ten menu
/// sounds are forwarded through the seam in canon order and the byte
/// is set; the pending flush seam runs; when the manager's field06
/// is clear, its queue is pumped and, under the try-lock seam, the
/// drain and update seams run.
pub fn pump_menu_sounds(
    initialised: &mut bool,
    forward: &mut dyn FnMut(&str, u32),
    flush: &mut dyn FnMut(),
    field06_clear: bool,
    pump_queue: &mut dyn FnMut(),
    try_lock: &mut dyn FnMut() -> bool,
    drain: &mut dyn FnMut(),
    update: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
) {
    if !*initialised {
        forward("UIMenuMode", 0);
        forward("UIMenuFocus", 0x20000);
        forward("UIMenuCancel", 0x20001);
        forward("UIMenuTab", 0x20000);
        forward("UIMenuOK", 0x20001);
        forward("UIMenuPrevNext", 1);
        forward("WPNRifleAssaultFire3D", 0x102);
        forward("FXBulletImpactConc", 0x102);
        forward("UILoadScreenMicroFiche01", 0x101);
        forward("UILoadScreenInitial", 0x101);
        *initialised = true;
    }
    flush();
    if field06_clear {
        pump_queue();
        if try_lock() {
            drain();
            update();
            unlock();
        }
    }
}

/// Sound set-name: a null filename returns false with the result
/// preset true discarded. When the stored name pointer differs, the
/// name is copied (260) and the random-generator seam runs over it;
/// the length's last character decides directory-ness; a directory
/// with a zero parameter3 stores the name hash there; a resolve with
/// a directory and a callback invokes the callback and re-runs the
/// generator seam; a directory without resolve makes the result
/// false; the parameter12 field takes the name hash when not a
/// directory or resolving, else 0. Returns the result.
#[allow(clippy::too_many_arguments)]
pub fn set_sound_filename(
    filename: Option<String>,
    stored_name: &mut String,
    param3: &mut u32,
    param12: &mut u32,
    resolve: bool,
    generator: &mut dyn FnMut(&str),
    callback: Option<&mut dyn FnMut(&str)>,
) -> bool {
    let mut result = true;
    let filename = match filename {
        None => return false,
        Some(f) => f,
    };
    let mut callback = callback;
    if *stored_name != filename {
        *stored_name = filename.clone();
        generator(stored_name);
        let is_directory = stored_name.ends_with('\\') || stored_name.ends_with('/');
        if is_directory && *param3 == 0 {
            *param3 = hash_sound_name(Some(stored_name.as_bytes()));
        }
        if resolve && is_directory {
            if let Some(cb) = callback.as_deref_mut() {
                cb(stored_name);
                generator(stored_name);
            }
        } else if is_directory && !resolve {
            result = false;
        }
        if !is_directory || resolve {
            *param12 = hash_sound_name(Some(stored_name.as_bytes()));
        } else {
            *param12 = 0;
        }
    }
    result
}

/// Sound stop: with a buffer and a channel present — when the big
/// flag bits (0x4000000 or 0x2000000) are set and a status pointer
/// exists with value neither 5 nor 6, the status becomes 4; else
/// when the bits are clear or there is no status pointer, the buffer
/// is stopped and repositioned to 0, and a 3D buffer (only when one
/// exists) likewise; on a non-negative status the state loses 0x20.
/// A set 0x40 bit is cleared afterwards on EVERY path through the
/// outer check, including the status-rewrite path. Returns
/// status >= 0.
#[allow(clippy::too_many_arguments)]
pub fn stop_sound(
    has_buffer: bool,
    has_channel: bool,
    has_3d: bool,
    flags: u32,
    status: Option<&mut u32>,
    state: &mut u32,
    stop_buffer: &mut dyn FnMut() -> i32,
    stop_3d: &mut dyn FnMut(),
) -> bool {
    let mut hr = 0x80004005u32 as i32;
    let mut status = status;
    if has_buffer && has_channel {
        let big = (flags & 0x4000000) != 0 || (flags & 0x2000000) != 0;
        let status_blocks = big
            && matches!(status.as_deref(), Some(&v) if v != 5 && v != 6);
        if status_blocks {
            if let Some(s) = status.as_deref_mut() {
                *s = 4;
            }
        } else if !big || status.is_none() {
            hr = stop_buffer();
            if has_3d {
                stop_3d();
            }
            if hr >= 0 {
                *state &= !0x20;
            }
        }
        // The 0x40 clear sits OUTSIDE the if/else above in canon: it
        // runs on every path through the outer buffer/channel check,
        // including the status-rewrite path.
        if (*state & 0x40) != 0 {
            *state &= !0x40;
        }
    }
    hr >= 0
}

/// Volume application: the value is stored; the ratio is
/// base100 / 100.0 in f64. With a channel present the value is
/// clamped to [0, 1]; the gain query seam yields v; when the flag
/// bits say (bit9 clear, bit16 set, bit12 of the other word clear) v
/// becomes 1e-5, else a smaller v is raised to 1e-5; v becomes
/// (float)log(v) (natural log in f64, cast to f32); the amount is
/// (int)(v * -2000.0); damage starts at -field20 minus amount minus
/// field1c minus field18, minus field1e when either mode query seam
/// holds, minus (short)(global * 100.0) when the flag bit 0x80000 is
/// set; damage clamps to [-10000, -1]; the other value is damage
/// minus (uint)(ratio * 10000.0) clamped likewise; when bit10 is
/// clear and a second channel exists it applies the other value;
/// The tail is nested inside the channel check: with bit10 clear
/// the second channel (when present) applies the other value and the
/// first channel applies damage, returning its status >= 0; with
/// bit10 set both apply -10000 in the same shape. Without a channel
/// nothing is applied and the result is false.
#[allow(clippy::too_many_arguments)]
pub fn apply_sound_volume(
    stored: &mut f32,
    value: f32,
    base100: u32,
    has_channel: bool,
    has_second: bool,
    flags10: u32,
    flags08: u32,
    field20: u32,
    field1c: u32,
    field18: u32,
    field1e: u32,
    global_level: f32,
    gain_query: &mut dyn FnMut(f32) -> f32,
    mode_a: bool,
    mode_b: bool,
    apply_second: &mut dyn FnMut(i32),
    apply_first: &mut dyn FnMut(i32) -> i32,
) -> bool {
    *stored = value;
    // The ratio is an f32 local in canon: the division is computed in
    // f64 from the unsigned-short field and then truncated to f32.
    let ratio = (base100 as f64 / 100.0) as f32;
    if has_channel {
        let mut value = value;
        if value > 1.0 {
            value = 1.0;
        } else if value < 0.0 {
            value = 0.0;
        }
        let mut v = gain_query(value);
        if ((flags10 >> 9) & 1) == 0 && ((flags10 >> 16) & 1) != 0 && ((flags08 >> 12) & 1) == 0 {
            v = 1e-5;
        } else if v < 1e-5 {
            v = 1e-5;
        }
        v = (v as f64).ln() as f32;
        let amount = (v as f64 * -2000.0) as i32;
        let mut damage = -(field20 as i32);
        damage -= amount;
        damage -= field1c as i32;
        damage -= field18 as i32;
        if mode_a || mode_b {
            damage -= field1e as i32;
        }
        if (flags08 & 0x80000) != 0 {
            // The product is computed in f64, then truncated to an
            // unsigned short.
            damage -= (global_level as f64 * 100.0) as u16 as i32;
        }
        if damage <= -10000 {
            damage = -10000;
        } else if damage >= -1 {
            damage = -1;
        }
        let mut other = damage - (ratio as f64 * 10000.0) as u32 as i32;
        if other <= -10000 {
            other = -10000;
        } else if other >= -1 {
            other = -1;
        }
        // Canon tail, nested inside the channel check: with bit10
        // clear, the second channel (when present) applies `other`
        // and the first applies `damage`; with bit10 set, both
        // apply -10000 through the same nested shape. When there is
        // no channel at all, nothing is applied and the result is
        // false (the outer block below is only reached with one).
        if ((flags10 >> 10) & 1) == 0 {
            if has_second {
                apply_second(other);
            }
            return apply_first(damage) >= 0;
        }
        if has_second {
            apply_second(-10000);
        }
        return apply_first(-10000) >= 0;
    }
    false
}

/// Table token stored by the first of the three scalar-deleting
/// destroy bodies (its own table address in the original binary).
pub const DESTROY_TABLE_TOKEN_A: usize = 0x00ea8998;
/// Table token stored by the second of the three bodies.
pub const DESTROY_TABLE_TOKEN_B: usize = 0x00ea8424;
/// Table token stored by the third of the three bodies.
pub const DESTROY_TABLE_TOKEN_C: usize = 0x00ea8564;

/// Scalar-deleting destroys with a preceding base seam: the object's
/// table is set to the row's own table token, which is handed to the
/// base seam; when flags bit 0 is set the free seam runs; the token
/// is returned. The three canon bodies differ in BOTH their base
/// call and their table token, so each has its own entry point
/// below fixing its token.
pub fn scalar_deleting_destroy_with_base(
    token: usize,
    table_token: usize,
    flags: u32,
    base: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    base(table_token);
    if flags & 1 != 0 {
        free(token);
    }
    token
}

/// First destroy body: table token A.
pub fn scalar_deleting_destroy_a(
    token: usize,
    flags: u32,
    base: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    scalar_deleting_destroy_with_base(token, DESTROY_TABLE_TOKEN_A, flags, base, free)
}

/// Second destroy body: table token B.
pub fn scalar_deleting_destroy_b(
    token: usize,
    flags: u32,
    base: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    scalar_deleting_destroy_with_base(token, DESTROY_TABLE_TOKEN_B, flags, base, free)
}

/// Third destroy body: table token C.
pub fn scalar_deleting_destroy_c(
    token: usize,
    flags: u32,
    base: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    scalar_deleting_destroy_with_base(token, DESTROY_TABLE_TOKEN_C, flags, base, free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_skips_first_character() {
        assert_eq!(hash_sound_name(None), 0);
        assert_eq!(hash_sound_name(Some(b"a")), 0);
        // "ab": only 'b' (98) contributes: 98 + 0 + 0 - 0 = 98
        assert_eq!(hash_sound_name(Some(b"ab")), 98);
        // "abc": step1 98; step2: 99 + (98<<6) + (98<<16) - 98
        let expect = 99u32
            .wrapping_add(98 << 6)
            .wrapping_add(98 << 16)
            .wrapping_sub(98);
        assert_eq!(hash_sound_name(Some(b"abc")), expect);
    }

    #[test]
    fn query_and_seek() {
        let mut flags = 0u32;
        assert!(query_device_state(true, true, false, &mut flags, &mut || 0, &mut || panic!()));
        assert_eq!(flags, 0x40);
        let mut sought = Vec::new();
        seek_sound_by_index(true, 3, 10, &mut || 2500, &mut |n| sought.push(n));
        assert_eq!(sought, vec![6]);
    }

    #[test]
    fn fill_and_stop() {
        let src = [1u8, 2, 3, 4];
        let mut copied = Vec::new();
        assert!(fill_sound_buffer(
            0,
            2,
            Some((&src, 1)),
            &mut |_, _| Ok(77),
            &mut |_, data| copied = data.to_vec(),
            &mut |_, _| panic!(),
            &mut |_| {},
        ));
        assert_eq!(copied, vec![2, 3]);
        let mut state = 0x60u32;
        let mut status = 5u32;
        // status 5 with the big flag bits set: neither canon branch
        // runs, the failure status remains and the result is false
        assert!(!stop_sound(
            true,
            true,
            false,
            0x4000000,
            Some(&mut status),
            &mut state,
            &mut || panic!(),
            &mut || panic!(),
        ));
        assert_eq!(status, 5);
        // status 3: the status is rewritten to 4, still failure-based
        let mut status3 = 3u32;
        assert!(!stop_sound(
            true,
            true,
            false,
            0x4000000,
            Some(&mut status3),
            &mut state,
            &mut || panic!(),
            &mut || panic!(),
        ));
        assert_eq!(status3, 4);
        // the 0x40 bit is cleared even on the status-rewrite path,
        // and stop_3d is not called when there is no 3D buffer
        let mut state2 = 0x40u32;
        let mut status4 = 3u32;
        assert!(!stop_sound(
            true,
            true,
            false,
            0x4000000,
            Some(&mut status4),
            &mut state2,
            &mut || panic!(),
            &mut || panic!(),
        ));
        assert_eq!(state2, 0);
    }

    #[test]
    fn menu_pump_and_filename() {
        let mut init = false;
        let mut names = Vec::new();
        pump_menu_sounds(
            &mut init,
            &mut |n, _| names.push(n.to_string()),
            &mut || {},
            false,
            &mut || {},
            &mut || false,
            &mut || {},
            &mut || {},
            &mut || {},
        );
        assert_eq!(names.len(), 10);
        assert!(init);
        let mut stored = String::new();
        let mut p3 = 0u32;
        let mut p12 = 0u32;
        assert!(set_sound_filename(
            Some("data\\".to_string()),
            &mut stored,
            &mut p3,
            &mut p12,
            true,
            &mut |_| {},
            None,
        ));
        assert_ne!(p3, 0);
        assert_ne!(p12, 0);
    }

    #[test]
    fn load_request_and_resolved() {
        let mut counter = 10u32;
        let mut queued = Vec::new();
        request_sound_load(
            Some("a.wav".to_string()),
            true,
            &mut counter,
            1,
            2,
            &mut |s| s.to_string(),
            &mut |_, _| false,
            &mut |_| 55,
            &mut |_, _, _| {},
            &mut |_, _| {},
            None,
            None,
            &mut |_, _, _| {},
            &mut |s| queued.push(s),
        );
        assert_eq!(counter, 11);
        assert_eq!(queued, vec![55]);
        let mut loaded = Vec::new();
        create_resolved_sound(
            1,
            0x10,
            true,
            Some(&mut |_, rf, extra| {
                *rf = 0x1;
                *extra = 3;
                Some("p.wav".to_string())
            }),
            &mut |p, f, e| loaded.push((p, f, e)),
        );
        assert_eq!(loaded, vec![("p.wav".to_string(), 0x11, 3)]);
    }

    #[test]
    fn load_request_hashes_normalised_and_creates_original() {
        let mut counter = 0u32;
        let mut hashed = Vec::new();
        let mut created = Vec::new();
        let mut extra_seen = Vec::new();
        request_sound_load(
            Some("ab".to_string()),
            true,
            &mut counter,
            1,
            2,
            &mut |_| "ac".to_string(),
            &mut |h, _| {
                hashed.push(h);
                false
            },
            &mut |p| {
                created.push(p.to_string());
                55
            },
            &mut |_, _, _| {},
            &mut |_, _| {},
            Some(&mut |_, f, g| {
                *f = 8;
                *g = 9;
                false // callback fails: extra fields must NOT be stored
            }),
            Some(&mut |_, _, out| *out = 77),
            &mut |_, extra, out1| extra_seen.push((extra, out1)),
            &mut |_| {},
        );
        // hash of normalised "ac" (only 'c' counts: 99), not of "ab" (98)
        assert_eq!(hashed, vec![99]);
        assert_eq!(created, vec!["ab".to_string()]);
        // extra is None (callback returned false), out value stored
        assert_eq!(extra_seen, vec![(None, 77)]);
    }

    #[test]
    fn destroy_variants_pass_their_own_table_tokens() {
        let mut seen = Vec::new();
        scalar_deleting_destroy_a(9, 0, &mut |tk| seen.push(tk), &mut |_| panic!());
        scalar_deleting_destroy_b(9, 0, &mut |tk| seen.push(tk), &mut |_| panic!());
        scalar_deleting_destroy_c(9, 0, &mut |tk| seen.push(tk), &mut |_| panic!());
        assert_eq!(seen, vec![0x00ea8998, 0x00ea8424, 0x00ea8564]);
    }

    #[test]
    fn volume_tail_paths() {
        // bit10 set, channel present: second applies -10000 and the
        // result is the FIRST channel's -10000 apply, not damage.
        let mut stored = 0.0f32;
        let mut second = Vec::new();
        let mut first = Vec::new();
        let ok = apply_sound_volume(
            &mut stored,
            0.5,
            100,
            true,
            true,
            1 << 10,
            0,
            0,
            0,
            0,
            0,
            0.0,
            &mut |_| 1.0,
            false,
            false,
            &mut |v| second.push(v),
            &mut |v| {
                first.push(v);
                0
            },
        );
        assert!(ok);
        assert_eq!(second, vec![-10000]);
        assert_eq!(first, vec![-10000]);
        // no channel: nothing is applied at all, result false
        let mut applied_second = false;
        let mut applied_first = false;
        let ok2 = apply_sound_volume(
            &mut stored,
            0.5,
            100,
            false,
            true,
            0,
            0,
            0,
            0,
            0,
            0,
            0.0,
            &mut |_| panic!(),
            false,
            false,
            &mut |_| applied_second = true,
            &mut |_| {
                applied_first = true;
                0
            },
        );
        assert!(!ok2);
        assert!(!applied_second && !applied_first);
    }

    #[test]
    fn device_init_order_and_listener_constant() {
        let mut active = false;
        let mut flag = false;
        let mut stored = 0usize;
        let order = std::cell::RefCell::new(Vec::new());
        initialise_audio_device(
            &mut active,
            &mut flag,
            true,
            1234,
            &mut stored,
            &mut |v| order.borrow_mut().push(format!("co{v}")),
            &mut || {
                order.borrow_mut().push("dev".to_string());
                0
            },
            &mut |h, lvl| order.borrow_mut().push(format!("coop{h}/{lvl}")),
            &mut |size| order.borrow_mut().push(format!("caps{size:#x}")),
            &mut || {
                order.borrow_mut().push("prim".to_string());
                0
            },
            &mut || {
                order.borrow_mut().push("query".to_string());
                0
            },
            &mut || order.borrow_mut().push("listener".to_string()),
            true,
            &mut |pos| {
                assert_eq!(pos, [f32::MAX; 3]);
                order.borrow_mut().push("pos".to_string());
            },
            &mut |_| {},
            &mut || {},
            &mut |_| {},
        );
        assert_eq!(stored, 1234);
        assert_eq!(
            *order.borrow(),
            vec!["co0", "dev", "coop1234/2", "caps0x60", "prim", "query", "listener", "pos"]
        );
    }

    #[test]
    fn volume_clamps() {
        let mut stored = 0.0f32;
        let ok = apply_sound_volume(
            &mut stored,
            0.5,
            100,
            true,
            false,
            0,
            0,
            0,
            0,
            0,
            0,
            0.0,
            &mut |_| 1.0,
            false,
            false,
            &mut |_| panic!(),
            &mut |d| {
                assert!(d <= -1 && d >= -10000);
                0
            },
        );
        assert!(ok);
        assert_eq!(stored, 0.5);
    }
}
