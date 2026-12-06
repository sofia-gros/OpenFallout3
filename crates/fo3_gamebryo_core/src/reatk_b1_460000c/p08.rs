//! p08: split from m08 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x00475f70: segment vs rectangle intersection ----

/// Rectangle (long fields in canon; compared after float promotion).
pub struct RectL {
    /// Left.
    pub left: i32,
    /// Top.
    pub top: i32,
    /// Right.
    pub right: i32,
    /// Bottom.
    pub bottom: i32,
}

/// Point for the segment test (z is carried but zeroed in outputs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pt5 {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
}

impl Pt5 {
    /// Construct.
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    fn sub(self, o: Pt5) -> Pt5 {
        Pt5::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    fn add(self, o: Pt5) -> Pt5 {
        Pt5::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    fn normalize(&mut self) {
        let len = self.length();
        if len != 0.0 {
            self.x /= len;
            self.y /= len;
            self.z /= len;
        }
    }
}

/// 0x00475f70: segment/rectangle intersection with the canon test
/// order: degenerate rect (left >= right or bottom >= top) -> false;
/// both points strictly on one side -> false; both points strictly
/// inside -> false. Axis-aligned segments resolve to the entry edge
/// point (a single point inside the closed rect hits at itself).
/// Diagonal segments collect border intersections in the order left,
/// top, right, bottom (at most two); with two, a strictly-inside start
/// picks by the normalized direction test, otherwise the nearer
/// intersection wins; with one, it is the answer.
pub fn segment_rect_hit(rect: &RectL, start: &Pt5, end: &Pt5, out: &mut Pt5) -> bool {
    let (left, right, top, bottom) = (
        rect.left as f32,
        rect.right as f32,
        rect.top as f32,
        rect.bottom as f32,
    );
    let mut hit = false;
    if left >= right {
        return false;
    }
    if bottom >= top {
        return false;
    }
    if start.x < left && end.x < left {
        return false;
    }
    if start.y < bottom && end.y < bottom {
        return false;
    }
    if start.x > right && end.x > right {
        return false;
    }
    if start.y > top && end.y > top {
        return false;
    }
    if start.x > left && start.x < right && start.y > bottom && start.y < top
        && end.x > left && end.x < right && end.y > bottom && end.y < top
    {
        return false;
    }
    if end.x == start.x || end.y == start.y {
        if end.x == start.x && end.y == start.y {
            if start.x <= right && start.x >= left && start.y <= top && start.y >= bottom {
                hit = true;
                *out = *start;
            }
        } else if end.x == start.x {
            if start.x <= right && start.x >= left {
                hit = true;
                if start.y > end.y {
                    *out = Pt5::new(start.x, top, 0.0);
                } else {
                    *out = Pt5::new(start.x, bottom, 0.0);
                }
            }
        } else if end.y == start.y {
            if start.y <= top && start.y >= bottom {
                hit = true;
                if start.x > end.x {
                    *out = Pt5::new(right, start.y, 0.0);
                } else {
                    *out = Pt5::new(left, start.y, 0.0);
                }
            }
        }
    } else {
        let mut found = 0;
        let mut i1 = Pt5::new(f32::MAX, f32::MAX, f32::MAX);
        let mut i2 = Pt5::new(f32::MAX, f32::MAX, f32::MAX);
        let slope = (end.y - start.y) / (end.x - start.x);
        let intercept = end.y - end.x * slope;
        if found < 2 {
            let y = left * slope + intercept;
            if y <= top && y >= bottom {
                if found == 0 {
                    i1 = Pt5::new(left, y, 0.0);
                } else {
                    i2 = Pt5::new(left, y, 0.0);
                }
                found += 1;
            }
        }
        if found < 2 {
            let x = (top - intercept) / slope;
            if x <= right && x >= left {
                if found == 0 {
                    i1 = Pt5::new(x, top, 0.0);
                } else {
                    i2 = Pt5::new(x, top, 0.0);
                }
                found += 1;
            }
        }
        if found < 2 {
            let y = right * slope + intercept;
            if y <= top && y >= bottom {
                if found == 0 {
                    i1 = Pt5::new(right, y, 0.0);
                } else {
                    i2 = Pt5::new(right, y, 0.0);
                }
                found += 1;
            }
        }
        if found < 2 {
            let x = (bottom - intercept) / slope;
            if x <= right && x >= left {
                if found == 0 {
                    i1 = Pt5::new(x, bottom, 0.0);
                } else {
                    i2 = Pt5::new(x, bottom, 0.0);
                }
                found += 1;
            }
        }
        if found > 0 {
            hit = true;
            if found == 2 {
                if start.x > left && start.x < right && start.y > bottom && start.y < top {
                    let mut line = end.sub(*start);
                    let mut iv = i1.sub(*start);
                    line.z = 0.0;
                    iv.z = 0.0;
                    line.normalize();
                    iv.normalize();
                    if line.add(iv).length() > 1.0 {
                        *out = i1;
                    } else {
                        *out = i2;
                    }
                } else {
                    let d1 = i1.sub(*start);
                    let d2 = i2.sub(*start);
                    let distance1 = d1.length();
                    if d2.length() > distance1 {
                        *out = i1;
                    } else {
                        *out = i2;
                    }
                }
            } else {
                *out = i1;
            }
        }
    }
    hit
}


/// Re-export of the split part (400-line module rule).
pub use super::q08::*;
