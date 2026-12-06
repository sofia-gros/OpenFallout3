//! Global counter decrements with a notification seam, and the
//! aspect-ratio extent computations driven by the shared frame size.

/// Canon: counter -= amount, then notify(0, 0, 255, 0).
pub fn decrement_and_notify_a<F: FnMut(u32, u32, u32, u32)>(counter: &mut i32, amount: i32, mut notify: F) {
    *counter -= amount;
    notify(0, 0, 255, 0);
}

/// Canon: counter -= value, then notify(0, 0, 0).
pub fn decrement_and_notify_b<F: FnMut(i32, i32, i32)>(counter: &mut i32, value: i32, mut notify: F) {
    *counter -= value;
    notify(0, 0, 0);
}

/// Canon: counter -= count, then notify(255, 0).
pub fn decrement_and_notify_c<F: FnMut(i32, i32)>(counter: &mut i32, count: i32, mut notify: F) {
    *counter -= count;
    notify(255, 0);
}

/// Canon: counter -= amount, then notify(0, 1, 0).
pub fn decrement_and_notify_d<F: FnMut(i32, i32, i32)>(counter: &mut i32, amount: i32, mut notify: F) {
    *counter -= amount;
    notify(0, 1, 0);
}

/// Canon: width and height are the shared frame size as floats; when
/// width > height return (width / height) * 960.0 computed in double,
/// otherwise return 1280.0.
pub fn aspect_extent_wide(frame_width: i32, frame_height: i32) -> f32 {
    let width = frame_width as f32;
    let height = frame_height as f32;
    if width > height {
        return (((width / height) as f64) * 960.0) as f32;
    }
    1280.0f32
}

/// Canon: when second > first return (second / first) * 1280.0 computed
/// in double, otherwise return the shared fallback constant.
pub fn aspect_extent_tall(frame_width: i32, frame_height: i32, fallback: f32) -> f32 {
    let first = frame_width as f32;
    let second = frame_height as f32;
    if second > first {
        return (((second / first) as f64) * 1280.0) as f32;
    }
    fallback
}

/// Canon: extent is (width / height) * 960.0 in double when width >
/// height, else 1280.0; the return value is half the extent.
pub fn aspect_half_extent(frame_width: i32, frame_height: i32) -> f32 {
    let width = frame_width as f32;
    let height = frame_height as f32;
    let extent: f32 = if width > height {
        (((width / height) as f64) * 960.0) as f32
    } else {
        1280.0f32
    };
    let half = extent * 0.5;
    half
}

/// Canon: extent follows the wide/tall rule with caller-supplied
/// constants (wide scale in double, tall extent as float); the return
/// value is the negated half extent.
pub fn aspect_negative_half_extent(
    frame_width: i32,
    frame_height: i32,
    wide_scale: f64,
    tall_extent: f32,
) -> f32 {
    let width = frame_width as f32;
    let height = frame_height as f32;
    let extent: f32 = if width > height {
        ((width / height) as f64 * wide_scale) as f32
    } else {
        tall_extent
    };
    (-extent * 0.5) as f32
}

/// Canon: when the second size exceeds the first, result is
/// second / first * 1280.0 in double, else 960.0; return -result * 0.5.
pub fn aspect_negative_half_swapped(first_size: i32, second_size: i32) -> f32 {
    let a = first_size as f32;
    let b = second_size as f32;
    let r: f32 = if b > a {
        ((b / a) as f64 * 1280.0) as f32
    } else {
        960.0f32
    };
    -r * 0.5
}

/// Canon: a static value computed once as (float)(provider() / height),
/// returned on every call. Modelled with an explicit cache slot: the
/// first call computes and stores, later calls return the stored value.
pub fn cached_ratio<F: FnMut() -> f64>(
    cache: &mut Option<f32>,
    frame_height: i32,
    mut provider: F,
) -> f32 {
    if let Some(v) = *cache {
        return v;
    }
    let v = (provider() / frame_height as f64) as f32;
    *cache = Some(v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn decrements_notify_in_order() {
        let mut c = 100;
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        decrement_and_notify_a(&mut c, 30, |a, b, d, e| seen.set((a, b, d, e)));
        assert_eq!(c, 70);
        assert_eq!(seen.get(), (0, 0, 255, 0));
        decrement_and_notify_c(&mut c, 5, |a, b| assert_eq!((a, b), (255, 0)));
        assert_eq!(c, 65);
        decrement_and_notify_d(&mut c, 5, |a, b, d| assert_eq!((a, b, d), (0, 1, 0)));
        decrement_and_notify_b(&mut c, 5, |a, b, d| assert_eq!((a, b, d), (0, 0, 0)));
        assert_eq!(c, 55);
    }

    #[test]
    fn aspect_rules() {
        assert_eq!(aspect_extent_wide(1920, 1080), (((1920.0f32 / 1080.0f32) as f64) * 960.0) as f32);
        assert_eq!(aspect_extent_wide(1080, 1920), 1280.0);
        assert_eq!(aspect_extent_tall(1080, 1920, 960.0), (((1920.0f32 / 1080.0f32) as f64) * 1280.0) as f32);
        assert_eq!(aspect_extent_tall(1920, 1080, 960.0), 960.0);
        assert_eq!(aspect_half_extent(1080, 1920), 640.0);
        assert_eq!(aspect_negative_half_extent(1080, 1920, 960.0, 1280.0), -640.0);
        assert_eq!(aspect_negative_half_swapped(1080, 1920), -(((1920.0f32 / 1080.0f32) as f64 * 1280.0) as f32) * 0.5);
        assert_eq!(aspect_negative_half_swapped(1920, 1080), -480.0);
    }

    #[test]
    fn cached_ratio_computes_once() {
        let calls = Cell::new(0);
        let mut cache = None;
        let v1 = cached_ratio(&mut cache, 100, || { calls.set(calls.get() + 1); 250.0 });
        let v2 = cached_ratio(&mut cache, 100, || { calls.set(calls.get() + 1); 999.0 });
        assert_eq!(v1, 2.5);
        assert_eq!(v2, 2.5);
        assert_eq!(calls.get(), 1);
    }
}
