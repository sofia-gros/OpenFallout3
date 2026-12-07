//! VV-82 batch D: audio-manager forwards, event posts (using the
//! shared zero point from batch A), slot tables and small state
//! helpers. The manager object itself is reached through seams.

/// Post-message seam shape used by the audio event forwards:
/// (code, a, b, c, handle token, point).
pub type PostFn<'a> = &'a mut dyn FnMut(u32, u32, i32, i32, usize, [f32; 3]);

/// Float field update on the manager: the value is stored into the
/// field at 0x11c and the refresh seam runs.
pub fn set_manager_float(field: &mut f32, value: f32, refresh: &mut dyn FnMut()) {
    *field = value;
    refresh();
}

/// Owner teardown forward: only when active — the stop seam runs
/// first when flag6 is set, flag5 is cleared, and the update seam
/// runs last.
pub fn owner_teardown_forward(
    active: bool,
    flag6: bool,
    flag5: &mut bool,
    stop: &mut dyn FnMut(),
    update: &mut dyn FnMut(),
) {
    if active {
        if flag6 {
            stop();
        }
        *flag5 = false;
        update();
    }
}

/// Flag toggle forward: only when f04 is set and (the global flag is
/// set or the value is false) — a true value with f06 clear runs the
/// start seam, a false value with f06 set runs the stop seam; f06 is
/// then assigned the value in both sub-cases.
pub fn flag_toggle_forward(
    f04: bool,
    global_flag: bool,
    value: bool,
    f06: &mut bool,
    start: &mut dyn FnMut(),
    stop: &mut dyn FnMut(),
) {
    if f04 && (global_flag || !value) {
        if value {
            if !*f06 {
                start();
            }
        } else if *f06 {
            stop();
        }
        *f06 = value;
    }
}

/// Sound creation forward: under a context scope of kind 0xb the
/// manager create seam's result is returned unchanged.
pub fn create_sound_forward<R>(create: &mut dyn FnMut() -> R) -> R {
    create()
}

/// Create-with-param forward: the manager seam is called with
/// (name, flags, param) and its result returned unchanged.
pub fn create_with_param_forward<R>(
    name: &str,
    flags: u32,
    param: usize,
    create: &mut dyn FnMut(&str, u32, usize) -> R,
) -> R {
    create(name, flags, param)
}

/// Handle creation with position: the manager creates a handle for
/// (form, flags); the handle's position seam receives the three
/// components and its flag seam receives true; the handle is
/// returned.
pub fn create_handle_at_position(
    form: u32,
    flags: u32,
    pos: [f32; 3],
    create: &mut dyn FnMut(u32, u32) -> usize,
    set_position: &mut dyn FnMut(usize, f32, f32, f32),
    set_flag: &mut dyn FnMut(usize, bool),
) -> usize {
    let h = create(form, flags);
    set_position(h, pos[0], pos[1], pos[2]);
    set_flag(h, true);
    h
}

/// File forward: under a scope of kind 11 the manager load seam
/// receives (file, size).
pub fn forward_file_to_manager(file: &str, size: u32, load: &mut dyn FnMut(&str, u32)) {
    load(file, size);
}

/// Handle activation: a handle of -1 returns false; otherwise the
/// flag byte is set to 1 and the manager (reached with handle, a, b)
/// has its activate seam called; the canon body then falls off the
/// end, modelled as returning the flag value true path — the traced
/// body shows no explicit return after the call, so the result is the
/// success of reaching the call.
pub fn activate_handle(
    handle: i32,
    flag: &mut u8,
    a: i32,
    b: i32,
    activate: &mut dyn FnMut(i32, i32, i32),
) -> bool {
    if handle == -1 {
        return false;
    }
    *flag = 1;
    activate(handle, a, b);
    true
}

/// Slot allocation: the first slot with state 0 takes state 1 for a
/// primary resource or 2 otherwise, stores the resource and the call
/// returns true; a full table returns false.
pub struct Slot {
    pub state: u16,
    pub resource: usize,
}

pub fn allocate_slot(slots: &mut [Slot], data: usize, primary: bool) -> bool {
    for slot in slots.iter_mut() {
        if slot.state == 0 {
            slot.state = if primary { 1 } else { 2 };
            slot.resource = data;
            return true;
        }
    }
    false
}

/// Entry release by key: the first entry whose key matches and whose
/// state is 2 (when one == 0) or 1 (when one != 0) is cleared
/// (state 0, key 0) and true returned; otherwise false.
pub struct KeyedEntry {
    pub key: i32,
    pub state: u32,
}

pub fn release_entry_by_key(entries: &mut [KeyedEntry], key: i32, one: u8) -> bool {
    for entry in entries.iter_mut() {
        if entry.key == key
            && ((one == 0 && entry.state == 2) || (one != 0 && entry.state == 1))
        {
            entry.state = 0;
            entry.key = 0;
            return true;
        }
    }
    false
}

/// Value-current check: 1 when the argument equals the stored value
/// and the stored value is not 0, else 0.
pub fn value_is_current(stored: i32, value: i32) -> i32 {
    if value == stored && stored != 0 {
        1
    } else {
        0
    }
}

/// Worker start: no worker returns at once. A worker with a zero
/// handle is created through the seam (stack 0x8000, token argument),
/// the handle stored; the first registration seam receives the
/// global runtime token (not the handle), the second receives the
/// shared table token, and the registration-completion seam receives
/// (handle, shared token) — the handle is passed only to the last
/// one. Afterwards, a worker that is enabled has its signal posted.
pub struct WorkerState {
    pub present: bool,
    pub handle: usize,
    pub enabled: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn start_worker(
    worker: &mut WorkerState,
    global_token: usize,
    shared_token: usize,
    create: &mut dyn FnMut() -> usize,
    register_a: &mut dyn FnMut(usize),
    register_b: &mut dyn FnMut(usize),
    complete: &mut dyn FnMut(usize, usize),
    post_signal: &mut dyn FnMut(),
) {
    if !worker.present {
        return;
    }
    if worker.handle == 0 {
        worker.handle = create();
        let h = worker.handle;
        register_a(global_token);
        register_b(shared_token);
        complete(h, shared_token);
    }
    if worker.enabled {
        post_signal();
    }
}

/// Position store with flag: the flags word gains 0x8000 and the
/// three components are stored in order.
pub fn store_position_flagged(flags: &mut u32, out: &mut [i32; 3], x: i32, y: i32, z: i32) {
    *flags |= 0x8000;
    out[0] = x;
    out[1] = y;
    out[2] = z;
}

/// Timed object event post: code 0x29, second argument 0, the delay
/// is (int)(seconds * 1000.0) computed in f64, then the extra value,
/// the object handle and the zero point.
pub fn post_timed_object(post: PostFn, object: usize, seconds: f32, extra: i32) {
    let point = crate::wv_b03::vv82_a::zero_event_triple();
    post(
        0x29,
        0,
        (seconds as f64 * 1000.0) as i32,
        extra,
        object,
        [point[0] as f32, point[1] as f32, point[2] as f32],
    );
}

/// Delayed sound post: code 19 with the id, the delay
/// (int)(seconds * 1000.0) in f64, 0, an empty handle and the zero
/// point; always returns false.
pub fn post_delayed_sound(post: PostFn, id: u32, seconds: f32) -> bool {
    let point = crate::wv_b03::vv82_a::zero_event_triple();
    post(
        19,
        id,
        (seconds as f64 * 1000.0) as i32,
        0,
        0,
        [point[0] as f32, point[1] as f32, point[2] as f32],
    );
    false
}

/// Positioned sound post: code 31 with the id, zeros, an empty handle
/// and the position built from the three components; always returns
/// false.
pub fn post_positioned_sound(post: PostFn, id: u32, x: f32, y: f32, z: f32) -> bool {
    post(31, id, 0, 0, 0, [x, y, z]);
    false
}

/// State-change post: only when the value differs from the stored
/// state is the state stored and code 0x37 posted with zeros, an
/// empty handle and the zero point.
pub fn post_state_change(post: PostFn, state: &mut u8, value: u8) {
    if value != *state {
        *state = value;
        let point = crate::wv_b03::vv82_a::zero_event_triple();
        post(
            0x37,
            0,
            0,
            0,
            0,
            [point[0] as f32, point[1] as f32, point[2] as f32],
        );
    }
}

/// Thread release forward: a present thread is released and its
/// counter incremented through the seam; code 0x35 is posted with
/// zeros, an empty handle and the zero point; a present thread then
/// waits through the seam.
pub fn release_thread_forward(
    post: PostFn,
    has_thread: bool,
    release: &mut dyn FnMut(),
    wait: &mut dyn FnMut(),
) {
    if has_thread {
        release();
    }
    let point = crate::wv_b03::vv82_a::zero_event_triple();
    post(
        0x35,
        0,
        0,
        0,
        0,
        [point[0] as f32, point[1] as f32, point[2] as f32],
    );
    if has_thread {
        wait();
    }
}

/// Thread stop forward: a present thread is signalled; code 0x34 is
/// posted with zeros, an empty handle and the zero point; a present
/// thread then waits for completion and is closed through the seams.
pub fn stop_thread_forward(
    post: PostFn,
    has_thread: bool,
    signal: &mut dyn FnMut(),
    wait_done: &mut dyn FnMut(),
    close: &mut dyn FnMut(),
) {
    if has_thread {
        signal();
    }
    let point = crate::wv_b03::vv82_a::zero_event_triple();
    post(
        0x34,
        0,
        0,
        0,
        0,
        [point[0] as f32, point[1] as f32, point[2] as f32],
    );
    if has_thread {
        wait_done();
        close();
    }
}

/// Callback dispatch: a present callback is invoked with the object's
/// context and the id field; context and callback are then cleared.
pub struct CallbackObject {
    pub callback: usize,
    pub context: usize,
    pub id_field: i32,
}

pub fn dispatch_callback(obj: &mut CallbackObject, invoke: &mut dyn FnMut(usize, usize, i32)) {
    if obj.callback != 0 {
        let id = obj.id_field;
        invoke(obj.callback, obj.context, id);
        obj.context = 0;
        obj.callback = 0;
    }
}

/// Member-destroy owner: the table token is installed (identity seam,
/// not modelled) and the member destroy seam runs.
pub fn destroy_member_owner(member_destroy: &mut dyn FnMut()) {
    member_destroy();
}

/// Scalar-deleting destroy with a member: the member destroy seam
/// runs first; when flags bit 0 is set the storage free seam runs;
/// the object token is returned.
pub fn scalar_deleting_destroy_with_member(
    token: usize,
    flags: u32,
    member_destroy: &mut dyn FnMut(),
    free: &mut dyn FnMut(usize),
) -> usize {
    member_destroy();
    if flags & 1 != 0 {
        free(token);
    }
    token
}

/// Audio object construction: the base seam runs, three fields are
/// zeroed (38, 3c, a0), the table token is installed (returned for
/// verification), and the 0x60-byte block at offset 0x40 is zeroed
/// through the seam.
pub struct AudioObjectState {
    pub field38: u32,
    pub field3c: u32,
    pub fielda0: u32,
    pub table_token: usize,
}

pub fn construct_audio_object(
    table_token: usize,
    base: &mut dyn FnMut(),
    zero_block: &mut dyn FnMut(u32),
) -> AudioObjectState {
    base();
    let out = AudioObjectState {
        field38: 0,
        field3c: 0,
        fielda0: 0,
        table_token,
    };
    zero_block(0x60);
    out
}

/// Factory: returns a newly created object through the seam with the
/// given value.
pub fn create_object_with_value(value: u32, create: &mut dyn FnMut(u32) -> usize) -> usize {
    create(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_and_posts() {
        let mut field = 0.0f32;
        let mut refreshed = false;
        set_manager_float(&mut field, 2.5, &mut || refreshed = true);
        assert_eq!(field, 2.5);
        assert!(refreshed);
        let posts = std::cell::RefCell::new(Vec::<(u32, u32, i32, i32, usize, [f32; 3])>::new());
        let mut post = |c: u32, a: u32, b: i32, d: i32, h: usize, p: [f32; 3]| {
            posts.borrow_mut().push((c, a, b, d, h, p))
        };
        assert!(!post_delayed_sound(&mut post, 9, 1.5));
        assert_eq!(posts.borrow()[0].0, 19);
        assert_eq!(posts.borrow()[0].2, 1500);
        assert_eq!(posts.borrow()[0].5, [0.0, 0.0, 0.0]);
        assert!(!post_positioned_sound(&mut post, 3, 1.0, 2.0, 3.0));
        assert_eq!(posts.borrow()[1].5, [1.0, 2.0, 3.0]);
        let mut state = 0u8;
        post_state_change(&mut post, &mut state, 0);
        assert_eq!(posts.borrow().len(), 2);
        post_state_change(&mut post, &mut state, 7);
        assert_eq!(posts.borrow().len(), 3);
        assert_eq!(posts.borrow()[2].0, 0x37);
    }

    #[test]
    fn slots_and_entries() {
        let mut slots = [
            Slot {
                state: 1,
                resource: 0,
            },
            Slot {
                state: 0,
                resource: 0,
            },
        ];
        assert!(allocate_slot(&mut slots, 55, false));
        assert_eq!(slots[1].state, 2);
        assert!(!allocate_slot(&mut slots, 55, true));
        let mut entries = [KeyedEntry { key: 4, state: 2 }];
        assert!(release_entry_by_key(&mut entries, 4, 0));
        assert_eq!((entries[0].key, entries[0].state), (0, 0));
        assert_eq!(value_is_current(5, 5), 1);
        assert_eq!(value_is_current(0, 0), 0);
    }

    #[test]
    fn toggle_and_worker() {
        let mut f06 = false;
        let mut started = false;
        flag_toggle_forward(
            true,
            true,
            true,
            &mut f06,
            &mut || started = true,
            &mut || panic!(),
        );
        assert!(started && f06);
        let mut worker = WorkerState {
            present: true,
            handle: 0,
            enabled: true,
        };
        let order = std::cell::RefCell::new(Vec::new());
        start_worker(
            &mut worker,
            111,
            222,
            &mut || 77,
            &mut |h| order.borrow_mut().push(("a", h)),
            &mut |h| order.borrow_mut().push(("b", h)),
            &mut |h, s| {
                order.borrow_mut().push(("c", h));
                order.borrow_mut().push(("c2", s));
            },
            &mut || order.borrow_mut().push(("post", 0)),
        );
        assert_eq!(worker.handle, 77);
        // register_a gets the global token, register_b the shared
        // token, complete gets (handle, shared token); the handle
        // (77) must not reach register_a/register_b.
        assert_eq!(
            *order.borrow(),
            vec![("a", 111), ("b", 222), ("c", 77), ("c2", 222), ("post", 0)]
        );
    }

    #[test]
    fn callback_and_destroy() {
        let mut obj = CallbackObject {
            callback: 10,
            context: 20,
            id_field: 30,
        };
        let mut seen = Vec::new();
        dispatch_callback(&mut obj, &mut |cb, ctx, id| seen.push((cb, ctx, id)));
        assert_eq!(seen, vec![(10, 20, 30)]);
        assert_eq!((obj.callback, obj.context), (0, 0));
        let mut freed = Vec::new();
        let token = scalar_deleting_destroy_with_member(
            5,
            1,
            &mut || {},
            &mut |t| freed.push(t),
        );
        assert_eq!(token, 5);
        assert_eq!(freed, vec![5]);
        let mut flag = 0u8;
        assert!(!activate_handle(-1, &mut flag, 0, 0, &mut |_, _, _| panic!()));
        assert!(activate_handle(3, &mut flag, 1, 2, &mut |_, _, _| {}));
        assert_eq!(flag, 1);
    }
}
