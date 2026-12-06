// ---- 0x005a1a10: scaled value with per-index factors ---------------------
// Constants are identified in the canon body comments:
// 1.0, 0.0, 2.0, 1.5, 0.5, 2.0, 5.0 (in order of appearance below).
pub struct ScaleSeams<'a> {
    pub manager_flag: &'a dyn Fn() -> bool,
    pub manager_mode: i32,
    pub manager_magnitude: &'a dyn Fn() -> f32,
}

pub fn scaled_value(index: i32, a: f32, b: i8, c: f32, d: i8, seams: &ScaleSeams) -> f32 {
    let mut v = a;
    let i = index;
    if !(i < 0 || i > 8) {
        if c > 0.0f32 {
            if (seams.manager_flag)() || seams.manager_mode == 2 {
                let m = (seams.manager_magnitude)();
                let t = c / m * 1.0f32 + 0.0f32;
                v = t * 2.0f32 + a;
            }
        }
        if d != 0 {
            match index {
                0 | 1 | 2 => v *= 1.5f32,
                3 | 4 | 5 | 6 => v *= 2.0f32,
                _ => {}
            }
        }
        if b != 0 {
            match index {
                0 | 1 | 2 => v *= 5.0f32,
                _ => {}
            }
        }
    }
    match b {
        0 => v *= 0.5f32,
        _ => {}
    }
    v
}

