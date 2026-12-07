//! Sound-handle forwards: each handle method checks its id against -1
//! and forwards to the audio manager (seam) with the handle's id; a few
//! set the handle state word first. Manager obtain is a seam too.

pub struct SoundHandle {
    pub id: i32,
    pub state: i32,
}

/// id == -1 yields false; otherwise returns the manager result for
/// (id, value).
pub fn handle_set_value(
    handle: &SoundHandle,
    value: i32,
    manager: &mut dyn FnMut(i32, i32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    manager(handle.id, value)
}

/// Sets state to 1 first, then forwards (id, value) like above.
pub fn handle_set_value_state1(
    handle: &mut SoundHandle,
    value: i32,
    manager: &mut dyn FnMut(i32, i32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    handle.state = 1;
    manager(handle.id, value)
}

/// Sets state to 3 first, then asks the manager about the id.
pub fn handle_query_state3(
    handle: &mut SoundHandle,
    manager: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    handle.state = 3;
    manager(handle.id)
}

/// Sets state to 2 first, then asks the manager about the id.
pub fn handle_query_state2(
    handle: &mut SoundHandle,
    manager: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    handle.state = 2;
    manager(handle.id)
}

/// Plain id query forward.
pub fn handle_query(
    handle: &SoundHandle,
    manager: &mut dyn FnMut(i32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    manager(handle.id)
}

/// Float value forward.
pub fn handle_set_float(
    handle: &SoundHandle,
    value: f32,
    manager: &mut dyn FnMut(i32, f32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    manager(handle.id, value)
}

/// Three-float position forward (two manager variants share the shape).
pub fn handle_set_position(
    handle: &SoundHandle,
    x: f32,
    y: f32,
    z: f32,
    manager: &mut dyn FnMut(i32, f32, f32, f32) -> bool,
) -> bool {
    if handle.id == -1 {
        return false;
    }
    manager(handle.id, x, y, z)
}

/// Two-float forward, only when the id is valid; no result.
pub fn handle_set_pair(
    handle: &SoundHandle,
    a: f32,
    b: f32,
    manager: &mut dyn FnMut(i32, f32, f32),
) {
    if handle.id != -1 {
        manager(handle.id, a, b);
    }
}

/// Five-int forward, only when the id is valid; no result.
pub fn handle_set_five(
    handle: &SoundHandle,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    manager: &mut dyn FnMut(i32, i32, i32, i32, i32, i32),
) {
    if handle.id != -1 {
        manager(handle.id, a, b, c, d, e);
    }
}

/// Void value forward: only with a valid id does the manager seam
/// run with (id, value).
pub fn handle_forward_value(
    handle: &SoundHandle,
    value: i32,
    manager: &mut dyn FnMut(i32, i32),
) {
    if handle.id != -1 {
        manager(handle.id, value);
    }
}

/// Void pair forward: only with a valid id does the manager seam run
/// with (id, a, b).
pub fn handle_forward_pair(
    handle: &SoundHandle,
    a: i32,
    b: i32,
    manager: &mut dyn FnMut(i32, i32, i32),
) {
    if handle.id != -1 {
        manager(handle.id, a, b);
    }
}

/// Forward to the delayed-post entry: only with a valid id, the
/// event-0x40 post runs with (id, value converted to bool); its
/// result is discarded, as in the original's void wrapper.
pub fn handle_forward_delayed_post(
    handle: &SoundHandle,
    value: i32,
    post: crate::wv_b03::events::PostSink,
    triple: [i32; 3],
) {
    if handle.id != -1 {
        crate::wv_b03::events::post_event_40(post, triple, handle.id, value != 0);
    }
}

/// Manager-object handle: a -1 handle yields false; otherwise the
/// object for (handle, param, kind 0x26) is obtained and triggered,
/// the handle is invalidated, and the result is true.
pub struct ObjectHandle {
    pub handle: i32,
}

pub fn handle_trigger_and_invalidate(
    handle: &mut ObjectHandle,
    param: i32,
    obtain: &mut dyn FnMut(i32, i32, i32) -> usize,
    trigger: &mut dyn FnMut(usize),
) -> bool {
    if handle.handle == -1 {
        return false;
    }
    let object = obtain(handle.handle, param, 0x26);
    trigger(object);
    handle.handle = -1;
    true
}

/// Value-keyed forward: when the stored value is not -1, the object
/// obtained for (value, param) is triggered.
pub struct ValueHandle {
    pub value: i32,
}

pub fn value_trigger(
    handle: &ValueHandle,
    param: i32,
    obtain: &mut dyn FnMut(i32, i32) -> usize,
    trigger: &mut dyn FnMut(usize),
) {
    if handle.value != -1 {
        let result = obtain(handle.value, param);
        trigger(result);
    }
}

/// Id-keyed forward with context: when the id is not -1, the target
/// obtained for (id, context) is triggered.
pub fn id_trigger(
    id: i32,
    context: i32,
    obtain: &mut dyn FnMut(i32, i32) -> usize,
    trigger: &mut dyn FnMut(usize),
) {
    if id != -1 {
        let target = obtain(id, context);
        trigger(target);
    }
}

/// Destructor: when the referenced object token is present, the
/// release-entry seam runs with it.
pub fn release_referenced_object(object: Option<usize>, release: &mut dyn FnMut(usize)) {
    if let Some(object) = object {
        release(object);
    }
}

/// Construction forward: the source pointer token goes to the
/// initialise seam unchanged.
pub fn construct_from_source(source: usize, initialise: &mut dyn FnMut(usize)) {
    initialise(source);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_id_blocks_forward() {
        let h = SoundHandle { id: -1, state: 0 };
        let mut called = false;
        let r = handle_set_value(&h, 5, &mut |_, _| {
            called = true;
            true
        });
        assert!(!r);
        assert!(!called);
    }

    #[test]
    fn state_setting_variants() {
        let mut h = SoundHandle { id: 7, state: 0 };
        assert!(handle_set_value_state1(&mut h, 1, &mut |id, v| id == 7 && v == 1));
        assert_eq!(h.state, 1);
        assert!(handle_query_state3(&mut h, &mut |_| true));
        assert_eq!(h.state, 3);
        assert!(handle_query_state2(&mut h, &mut |_| true));
        assert_eq!(h.state, 2);
    }

    #[test]
    fn trigger_and_invalidate() {
        let mut h = ObjectHandle { handle: 4 };
        use std::cell::RefCell;
        let got = RefCell::new(Vec::new());
        let r = handle_trigger_and_invalidate(
            &mut h,
            9,
            &mut |handle, param, kind| {
                got.borrow_mut().push((handle, param, kind));
                55
            },
            &mut |obj| got.borrow_mut().push((obj as i32, 0, 0)),
        );
        assert!(r);
        assert_eq!(h.handle, -1);
        assert_eq!(got.borrow()[0], (4, 9, 0x26));
        assert_eq!(got.borrow()[1], (55, 0, 0));
        let mut h2 = ObjectHandle { handle: -1 };
        assert!(!handle_trigger_and_invalidate(&mut h2, 9, &mut |_, _, _| 0, &mut |_| {}));
    }
}
