//! Slot-7 symmetric agent wrappers (six identical canon bodies: 009c1fd0, 009c45e0,
//! 009c6d80, 009c9640, 009d30d0, 009d4380). Trace: remember collector end + tail distance;
//! call the inner agent with (b, a, c); flip every NEW contact point; if the tail distance
//! changed: negate tail normal xyz, swap packed nibbles, swap counts, swap
//! features[0]<->features[countA+countB-1], and if (countA & countB) == 2 swap features[1]<->features[2].
use crate::b103_vec4::Vec4;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint { pub position: Vec4, pub separating_normal: Vec4 }
impl ContactPoint {
    /// canon flip(): position.addMul4(normal, normal.getSimdAt3()); normal.setNeg3(normal)
    pub fn flip(&mut self) {
        let d = self.separating_normal.get_simd_at(3);
        self.position.add_mul4(&self.separating_normal, d);
        let n = self.separating_normal; self.separating_normal.set_neg3(&n);
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tail { pub normal: Vec4, pub distance: f32, pub features: [u16; 4], pub count_a: u8, pub count_b: u8, pub packed_low: u8, pub packed_high: u8 }
#[derive(Clone, Debug)]
pub struct Collector { pub points: Vec<ContactPoint>, pub tail: Tail }
pub fn slot7_wrap(collector: &mut Collector, inner: &mut dyn FnMut(&mut Collector)) {
    let start = collector.points.len();
    let previous = collector.tail.distance;
    inner(collector);
    for i in start..collector.points.len() { collector.points[i].flip(); }
    if previous != collector.tail.distance {
        let t = &mut collector.tail;
        t.normal.x = -t.normal.x; t.normal.y = -t.normal.y; t.normal.z = -t.normal.z;
        std::mem::swap(&mut t.packed_low, &mut t.packed_high);
        std::mem::swap(&mut t.count_a, &mut t.count_b);
        let last = (t.count_a as usize + t.count_b as usize - 1) as usize;
        t.features.swap(0, last);
        if (t.count_a & t.count_b) == 2 { t.features.swap(1, 2); }
    }
}
pub fn f_009c1fd0(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
pub fn f_009c45e0(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
pub fn f_009c6d80(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
pub fn f_009c9640(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
pub fn f_009d30d0(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
pub fn f_009d4380(c: &mut Collector, i: &mut dyn FnMut(&mut Collector)) { slot7_wrap(c, i); }
#[cfg(test)]
mod tests {
    use super::*;
    fn col() -> Collector { Collector { points: vec![], tail: Tail { normal: Vec4::new(1.0, 2.0, 3.0, 4.0), distance: 0.5, features: [10, 11, 12, 13], count_a: 1, count_b: 2, packed_low: 3, packed_high: 4 } } }
    #[test] fn flip_new_points_and_tail_on_distance_change() {
        let mut c = col();
        f_009c1fd0(&mut c, &mut |cc: &mut Collector| { cc.points.push(ContactPoint { position: Vec4::new(0.0, 0.0, 0.0, 0.0), separating_normal: Vec4::new(0.0, 0.0, 1.0, 2.0) }); cc.tail.distance = 0.75; });
        assert_eq!(c.points[0].position, Vec4::new(0.0, 0.0, 2.0, 4.0));
        assert_eq!(c.points[0].separating_normal, Vec4::new(0.0, 0.0, -1.0, 2.0));
        assert_eq!(c.tail.normal, Vec4::new(-1.0, -2.0, -3.0, 4.0));
        assert_eq!((c.tail.count_a, c.tail.count_b), (2, 1)); assert_eq!((c.tail.packed_low, c.tail.packed_high), (4, 3));
        assert_eq!(c.tail.features, [12, 11, 10, 13]); // last = 2+1-1 = 2; (2&1)!=2 so no 1<->2 swap
    }
    #[test] fn no_tail_change_when_distance_same() {
        let mut c = col();
        f_009c45e0(&mut c, &mut |cc: &mut Collector| { cc.points.push(ContactPoint { position: Vec4::new(1.0, 1.0, 1.0, 1.0), separating_normal: Vec4::new(1.0, 0.0, 0.0, 0.0) }); });
        assert_eq!(c.tail.normal, Vec4::new(1.0, 2.0, 3.0, 4.0)); assert_eq!(c.tail.features, [10, 11, 12, 13]);
    }
}
