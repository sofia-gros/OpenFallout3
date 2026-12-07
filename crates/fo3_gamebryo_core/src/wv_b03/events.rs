//! Event-queue posts: each function forwards fixed event codes and
//! argument layouts to the queue's post operation (the seam), together
//! with an empty reference handle and the shared default triple that the
//! caller supplies.

/// Post operation seam: (type, arg, value, extra, handle, triple).
/// The handle is an opaque token; `None` is the empty handle.
/// Returns the post result for the variants whose original returns it.
pub type PostSink<'a> =
    &'a mut dyn FnMut(i32, i32, i32, i32, Option<usize>, [i32; 3]) -> bool;

/// Posts event 0x2a with the two values in the value/extra slots.
pub fn post_event_2a(post: PostSink, triple: [i32; 3], first: i32, second: i32) {
    post(0x2a, 0, first, second, None, triple);
}

/// Posts event 0x27 carrying a referenced object handle.
pub fn post_event_27(post: PostSink, triple: [i32; 3], arg: i32, handle: usize) {
    post(0x27, arg, 0, 0, Some(handle), triple);
}

/// Posts event 0x41 with two values.
pub fn post_event_41(post: PostSink, triple: [i32; 3], first: i32, second: i32) {
    post(0x41, first, second, 0, None, triple);
}

/// Posts event 0x14 and always reports failure.
pub fn post_event_14(post: PostSink, triple: [i32; 3], first: i32, second: u8) -> bool {
    post(0x14, first, second as i32, 0, None, triple);
    false
}

/// Posts the three-event sequence 7, 1, 0xb for one subject.
pub fn post_event_sequence(post: PostSink, triple: [i32; 3], first: i32, second: i32) {
    post(7, first, 0, 0, None, triple);
    post(1, first, 0, 0, None, triple);
    post(0xb, first, 0, second, None, triple);
}

/// Posts 0x1c when enabled, 0x1a when not, with the id in the value slot.
pub fn post_enabled_event(post: PostSink, triple: [i32; 3], id: i32, enabled: bool) {
    if enabled {
        post(0x1c, 0, id, 0, None, triple);
    } else {
        post(0x1a, 0, id, 0, None, triple);
    }
}

/// Posts event 0x26 and always reports success.
pub fn post_event_26(post: PostSink, triple: [i32; 3], arg: i32) -> bool {
    post(0x26, arg, 0, 0, None, triple);
    true
}

/// Posts event 0x21 with the value truncated to an unsigned short and
/// clamped to 10000; always returns false.
pub fn post_event_21_clamped(post: PostSink, triple: [i32; 3], arg: i32, value: u32) -> bool {
    let truncated = value as u16;
    let v = if truncated > 10000 { 10000 } else { truncated };
    post(0x21, arg, v as i32, 0, None, triple);
    false
}

/// Posts event 0x22 with an unsigned-short value.
pub fn post_event_22(post: PostSink, triple: [i32; 3], arg: i32, value: u16) {
    post(0x22, arg, value as i32, 0, None, triple);
}

/// Conditional double post: when the extra flag is set, event 0x2d is
/// posted first; event 1 always follows. Always returns true.
pub fn post_conditional_then_always(post: PostSink, triple: [i32; 3], arg: i32, extra: bool) -> bool {
    if extra {
        post(0x2d, arg, 0, 0, None, triple);
    }
    post(1, arg, 0, 0, None, triple);
    true
}

/// Posts event 0x40 and returns the post result.
pub fn post_event_40(post: PostSink, triple: [i32; 3], a: i32, b: bool) -> bool {
    post(0x40, a, b as i32, 0, None, triple)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capture() -> (Vec<(i32, i32, i32, i32, Option<usize>)>,) {
        (Vec::new(),)
    }

    #[test]
    fn sequence_posts_three_in_order() {
        let mut log = Vec::new();
        {
            let mut sink = |t: i32, a: i32, v: i32, e: i32, h: Option<usize>, _tr: [i32; 3]| {
                log.push((t, a, v, e, h));
                true
            };
            post_event_sequence(&mut sink, [9, 9, 9], 5, 7);
        }
        assert_eq!(
            log,
            vec![
                (7, 5, 0, 0, None),
                (1, 5, 0, 0, None),
                (0xb, 5, 0, 7, None)
            ]
        );
        let _ = capture();
    }

    #[test]
    fn enabled_switch_and_fixed_returns() {
        let mut log = Vec::new();
        {
            let mut sink = |t: i32, a: i32, v: i32, e: i32, h: Option<usize>, _tr: [i32; 3]| {
                log.push((t, a, v, e, h));
                true
            };
            post_enabled_event(&mut sink, [0; 3], 42, true);
            post_enabled_event(&mut sink, [0; 3], 42, false);
            assert!(!post_event_14(&mut sink, [0; 3], 3, 200));
            assert!(post_event_26(&mut sink, [0; 3], 8));
            assert!(post_event_40(&mut sink, [0; 3], 1, true));
        }
        assert_eq!(log[0], (0x1c, 0, 42, 0, None));
        assert_eq!(log[1], (0x1a, 0, 42, 0, None));
        assert_eq!(log[2], (0x14, 3, 200, 0, None));
        assert_eq!(log[3], (0x26, 8, 0, 0, None));
        assert_eq!(log[4], (0x40, 1, 1, 0, None));
    }

    #[test]
    fn handle_post_carries_token() {
        let mut seen = None;
        {
            let mut sink = |_t: i32, _a: i32, _v: i32, _e: i32, h: Option<usize>, _tr: [i32; 3]| {
                seen = h;
                true
            };
            post_event_27(&mut sink, [0; 3], 4, 77);
        }
        assert_eq!(seen, Some(77));
    }
}
