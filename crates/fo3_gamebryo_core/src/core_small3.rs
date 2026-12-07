//! Game-side small bodies from the audio, collision-viewer,
//! queued-file and AI clusters.

/// An audio-manager subobject: constructed on the base with the
/// literal 0, stores the value at offset 0x30, copies the data path
/// from value + 0x36 into a 0x104-byte buffer, sets up the buffer
/// and sets mode 3.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AudioManagerSub {
    pub pad_0x00: [u8; 0x30],
    pub value: i32,
}

pub fn new_audio_manager_sub(
    value: i32,
    base_ctor: &mut dyn FnMut(i32),
    copy_path: &mut dyn FnMut(i32, &mut [u8; 0x104], u32),
    setup_buffer: &mut dyn FnMut(&[u8; 0x104]),
    set_mode: &mut dyn FnMut(i32),
) -> AudioManagerSub {
    base_ctor(0);
    let mut object = AudioManagerSub::default();
    object.value = value;
    let mut buffer = [0u8; 0x104];
    copy_path(object.value + 0x36, &mut buffer, 0x104);
    setup_buffer(&buffer);
    set_mode(3);
    object
}

/// The collision object's viewer-string list: the parent fills its
/// strings first, then this object adds the RTTI name string and
/// the velocity-use flag string.
pub fn collision_viewer_strings(
    strings: usize,
    parent_fill: &mut dyn FnMut(usize),
    add: &mut dyn FnMut(usize, usize),
    rtti_name: usize,
    flags: u16,
    make_flag_string: &mut dyn FnMut(&str, bool) -> usize,
) {
    parent_fill(strings);
    add(strings, rtti_name);
    let use_vel = (flags & 0x20) != 0 && ((flags >> 6) & 1) == 0;
    let entry = make_flag_string("bUseVel", use_vel);
    add(strings, entry);
}

/// The rigid-body wrapper's transform setter: with a body present,
/// run the pre-call, then set position and rotation on the body.
pub fn rigid_body_set_transform(
    body: usize,
    point: usize,
    quaternion: usize,
    pre_call: &mut dyn FnMut(),
    set: &mut dyn FnMut(usize, usize, usize),
) {
    if body != 0 {
        pre_call();
        set(body, point, quaternion);
    }
}

/// A queued-file object: base constructed with task type 2, the
/// stream's two tail words zeroed by its own construction, then
/// the filename is set and the archive entry looked up with 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QueuedFileState {
    pub pad_0x00: [u8; 0x5c0],
    pub stream_word_0x5c4: i32,
    pub stream_word_0x5c8: i32,
}

pub fn new_queued_file(
    filename: usize,
    base_ctor: &mut dyn FnMut(i32),
    set_filename: &mut dyn FnMut(usize),
    lookup: &mut dyn FnMut(i32),
) -> QueuedFileState {
    base_ctor(2);
    let object = QueuedFileState::default();
    set_filename(filename);
    lookup(0);
    object
}

/// Forwards the timestep to the controller update.
pub fn actor_controller_update(object: usize, dt: f32, update: &mut dyn FnMut(usize, f32)) {
    update(object, dt);
}

/// A middle object under construction: the class table comes from
/// the shared global, the spawn attaches at context + 4 (or null),
/// and the global counter increments.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MiddleObjectState {
    pub class_table: usize,
    pub pad_0x04: [u8; 0x08],
    pub initialized_0x0c: i32,
}

pub fn new_middle_object(
    context: usize,
    class_table_value: usize,
    spawn_and_attach: &mut dyn FnMut(usize),
    counter: &mut i32,
) -> MiddleObjectState {
    let object = MiddleObjectState { class_table: class_table_value, ..Default::default() };
    spawn_and_attach(if context != 0 { context + 4 } else { 0 });
    *counter += 1;
    object
}

/// オブジェクト自身に対する引数 0 の述語呼び出しでアクティブフラグを
/// 読み、オブジェクトの先頭バイトへ格納して返す。
pub fn combat_controller_active(object: &mut [u8], predicate: &mut dyn FnMut(usize, i32) -> i32) -> u8 {
    let receiver = object.as_ptr() as usize;
    let active = (predicate(receiver, 0) != 0) as u8;
    object[0] = active;
    active
}

/// Zeroes the first word, looks the value up on the global manager
/// with both arguments, and passes it to the setup member at +4.
pub fn creature_setup(
    object: &mut [u8; 8],
    first: i32,
    second: i32,
    lookup: &mut dyn FnMut(i32, i32) -> usize,
    setup: &mut dyn FnMut(usize, usize),
) {
    object[0..4].copy_from_slice(&0i32.to_le_bytes());
    let value = lookup(first, second);
    let base = object as *mut u8 as usize;
    setup(base + 4, value);
}

/// Builds a local object and calls the worker with it, the second
/// argument and a trailing zero.
pub fn creature_local_call(
    a1: usize,
    a2: usize,
    make_local: &mut dyn FnMut() -> usize,
    worker: &mut dyn FnMut(usize, usize, usize, i32) -> i32,
) -> i32 {
    let local = make_local();
    worker(a1, local, a2, 0)
}

/// Queues the work-items routine with the argument on the task
/// queue.
pub fn task_queue_run(
    queue: usize,
    work_items: usize,
    argument: i32,
    enqueue: &mut dyn FnMut(usize, usize, i32),
) {
    enqueue(queue, work_items, argument);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_flag_string() {
        use std::cell::RefCell;
        let added = RefCell::new(Vec::new());
        let mut parent = |_: usize| added.borrow_mut().push(0);
        let mut add = |_: usize, v: usize| added.borrow_mut().push(v);
        let mut mk = |_: &str, b: bool| if b { 111 } else { 222 };
        collision_viewer_strings(0, &mut parent, &mut add, 55, 0x20, &mut mk);
        assert_eq!(*added.borrow(), [0, 55, 111]);
    }

    #[test]
    fn middle_object_counter() {
        let mut counter = 0;
        let mut spawn = |_: usize| {};
        let o = new_middle_object(0, 77, &mut spawn, &mut counter);
        assert_eq!(o.class_table, 77);
        assert_eq!(counter, 1);
    }
}

impl Default for AudioManagerSub {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for QueuedFileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
