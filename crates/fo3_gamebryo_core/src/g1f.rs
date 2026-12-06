// Group g1f: emitter / bounds helpers.
// Evidence: 0x00ba1720, 0x00baa550, 0x00ba9e40, 0x00baf000, 0x00bac610.

pub trait SubmitHost {
    fn point_distance(&self, a: [f32; 3], b: [f32; 3]) -> f32; // seam: point distance helper
    fn submit(&mut self, id: i32, center: [f32; 3], radius: f32, buffer: Option<(u32, usize)>); // seam: bounds submit; buffer = (id, byte offset)
}

// 0x00ba1720: submit bounds for the first two vertices.
pub fn bounds_submit_1720<H: SubmitHost>(
    host: &mut H,
    first: i32,
    flag60: i32,
    has_obj: bool,
    vertices: &[[f32; 3]],
    buffer: Option<u32>,
) {
    if first == 0 {
        return;
    }
    if flag60 == 0 {
        return;
    }
    if !has_obj {
        return;
    }
    let p0 = vertices[0];
    let p1 = vertices[1];
    let dist = host.point_distance(p0, p1);
    let radius = dist * 0.5;
    let center = [
        (p0[0] + p1[0]) * 0.5,
        (p0[1] + p1[1]) * 0.5,
        (p0[2] + p1[2]) * 0.5,
    ];
    // canon passes (char*)buffer + 0x34 (byte offset, element size 1)
    let buf = buffer.map(|id| (id, 0x34usize));
    host.submit(first, center, radius, buf);
    host.submit(flag60, center, radius, buf);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RadiusRec {
    pub lo: f32,
    pub hi: f32,
}

pub trait BoxHost {
    fn box_count(&self, boxes: &[Box3]) -> usize; // seam: box count helper
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Box3 {
    pub pos: [f32; 3],
}

// 0x00baa550: true iff no box centre lies strictly inside the scaled radius cube.
pub fn box_free_a550<H: BoxHost>(host: &H, recs: &[RadiusRec], scale: f32, center: [f32; 3], index: usize, boxes: &[Box3]) -> bool {
    let mut result = true;
    if !recs.is_empty() {
        let r = &recs[index];
        let mut rad = if r.lo > r.hi { r.lo } else { r.hi };
        rad = scale * rad;
        for i in 0..host.box_count(boxes) {
            if !result {
                break;
            }
            let p = boxes[i].pos;
            if center[0] < p[0] + rad && center[0] > p[0] - rad
                && center[1] < p[1] + rad && center[1] > p[1] - rad
                && center[2] < p[2] + rad && center[2] > p[2] - rad
            {
                result = false;
            }
        }
    } else {
        result = false;
    }
    result
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub next: Option<usize>,
    pub value: f32,
}

pub trait GateHost {
    fn link_count(&self) -> i32; // seam: global link count
    fn threshold(&self) -> f32; // seam: global threshold
    fn upper(&self) -> f32; // seam: global upper bound
    fn rng_unit(&mut self) -> f32; // seam: random in [0,1] via range helper (0,1)
}

// 0x00ba9e40: probability gate over a link chain.
pub fn prob_gate_9e40<H: GateHost>(host: &mut H, links: &[Link], head: Option<usize>, input: f32) -> bool {
    let mut result = false;
    let mut value = input;
    if host.link_count() == 0 {
        let mut current = 1i32;
        let mut index = head;
        while let Some(ix) = index {
            match links[ix].next {
                Some(nx) if current < host.link_count() => {
                    index = Some(nx);
                    current += 1;
                }
                _ => break,
            }
        }
        if let Some(ix) = index {
            value = links[ix].value;
        }
    }
    if value > host.threshold() {
        if host.rng_unit() <= host.upper() {
            result = true;
        }
    }
    result
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Mat4 {
    pub x: [f32; 4],
    pub y: [f32; 4],
    pub z: [f32; 4],
    pub t: [f32; 4],
}

impl Mat4 {
    pub fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        [
            self.x[0] * p[0] + self.y[0] * p[1] + self.z[0] * p[2] + self.t[0],
            self.x[1] * p[0] + self.y[1] * p[1] + self.z[1] * p[2] + self.t[1],
            self.x[2] * p[0] + self.y[2] * p[1] + self.z[2] * p[2] + self.t[2],
        ]
    }
}

// 0x00baf000: transform position triples in place (count truncated to u16).
pub fn transform_points_f000(positions: &mut [f32], secondary: &mut [f32], transform_secondary: bool, m: &Mat4) {
    let count = (positions.len() / 3) as u16;
    for i in 0..count as usize {
        let dst = [positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2]];
        let r = m.apply(dst);
        positions[i * 3] = r[0];
        positions[i * 3 + 1] = r[1];
        positions[i * 3 + 2] = r[2];
        if transform_secondary && !secondary.is_empty() {
            let o = [secondary[i * 3], secondary[i * 3 + 1], secondary[i * 3 + 2]];
            let r2 = m.apply(o);
            secondary[i * 3] = r2[0];
            secondary[i * 3 + 1] = r2[1];
            secondary[i * 3 + 2] = r2[2];
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CreationValues {
    pub angle: f32,
    pub spread: f32,
    pub forward: f32,
    pub vertical: f32,
    pub magnitude: f32,
    pub sideways: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CreationSettings {
    pub count: i32,
    pub interval: f32,
    pub spread: f32,
    pub deviation: f32,
    pub forward: f32,
    pub tilt: f32,
    pub sideways: f32,
    pub vertical: f32,
    pub vertical_range: f32,
    pub vertical_deviation: f32,
}

pub trait BurstHost {
    fn rand_int(&self) -> i32; // seam: raw random integer source
    fn rand_divisor(&self) -> f64; // seam constant at 0x00dc8dc8
    fn wrap(&self) -> f32; // seam constant at 0x01068b40
    fn degrees_divisor(&self) -> f64; // seam constant at 0x00e31f80
    fn push_values(&mut self, v: &CreationValues); // seam: creation channel append
}

fn rand_range<H: BurstHost>(host: &H, lower: f32, upper: f32) -> f32 {
    let fraction = host.rand_int() as f64 / host.rand_divisor();
    let range = upper - lower;
    (fraction as f32) * range + lower
}

// 0x00bac610: emitter burst creation.
pub fn burst_610<H: BurstHost>(host: &mut H, s: &CreationSettings) {
    if s.count != 0 {
        let wrap = host.wrap();
        let initial = rand_range(host, 0.0, wrap);
        let per_step = (wrap as f64 / s.count as f32 as f64) as f32;
        for i in 0..s.count {
            let mut values = CreationValues::default();
            values.angle = rand_range(host, per_step * s.interval, per_step) * i as f32 + initial;
            if values.angle > wrap {
                values.angle -= wrap;
            }
            values.forward = s.forward;
            values.magnitude = s.vertical_deviation;
            let spread_raw = rand_range(host, s.spread - s.deviation, s.spread + s.deviation);
            values.spread = (spread_raw as f64 / host.degrees_divisor()) as f32;
            values.vertical = rand_range(host, s.vertical - s.vertical_range, s.vertical + s.vertical_range);
            values.sideways = rand_range(host, s.tilt - s.sideways, s.tilt + s.sideways);
            host.push_values(&values);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SH {
        calls: Vec<(i32, [f32; 3], f32, Option<(u32, usize)>)>,
    }
    impl SubmitHost for SH {
        fn point_distance(&self, _a: [f32; 3], _b: [f32; 3]) -> f32 { 2.0 }
        fn submit(&mut self, id: i32, center: [f32; 3], radius: f32, buffer: Option<(u32, usize)>) {
            self.calls.push((id, center, radius, buffer));
        }
    }

    #[test]
    fn bounds_submit_trace() {
        let mut h = SH { calls: vec![] };
        bounds_submit_1720(&mut h, 5, 9, true, &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]], Some(77));
        assert_eq!(h.calls.len(), 2);
        assert_eq!(h.calls[0], (5, [1.0, 0.0, 0.0], 1.0, Some((77, 0x34))));
        assert_eq!(h.calls[1].0, 9);
        let mut h2 = SH { calls: vec![] };
        bounds_submit_1720(&mut h2, 0, 9, true, &[[0.0; 3], [2.0, 0.0, 0.0]], None);
        assert!(h2.calls.is_empty());
    }

    struct BH;
    impl BoxHost for BH {
        fn box_count(&self, boxes: &[Box3]) -> usize { boxes.len() }
    }

    #[test]
    fn box_free_cases() {
        let recs = vec![RadiusRec { lo: 1.0, hi: 3.0 }];
        let inside = vec![Box3 { pos: [5.0, 0.0, 0.0] }];
        assert!(!box_free_a550(&BH, &recs, 2.0, [0.0, 0.0, 0.0], 0, &inside));
        let far = vec![Box3 { pos: [50.0, 0.0, 0.0] }];
        assert!(box_free_a550(&BH, &recs, 2.0, [0.0, 0.0, 0.0], 0, &far));
        assert!(!box_free_a550(&BH, &[], 2.0, [0.0; 3], 0, &far));
    }

    struct GH {
        count: i32,
    }
    impl GateHost for GH {
        fn link_count(&self) -> i32 { self.count }
        fn threshold(&self) -> f32 { 3.0 }
        fn upper(&self) -> f32 { 0.7 }
        fn rng_unit(&mut self) -> f32 { 0.5 }
    }

    #[test]
    fn gate_cases() {
        let links = vec![
            Link { next: Some(1), value: 5.0 },
            Link { next: Some(2), value: 9.0 },
            Link { next: None, value: 1.0 },
        ];
        // count==0: walk block entered but its loop condition (current < 0) never
        // advances; value = head value (5) > 3, rng 0.5 <= 0.7 -> true
        assert!(prob_gate_9e40(&mut GH { count: 0 }, &links, Some(0), 0.0));
        // count==2: walk block not entered; value = input (0) -> false
        assert!(!prob_gate_9e40(&mut GH { count: 2 }, &links, Some(0), 0.0));
        // count==3 with input used? no: count!=0 so input value used directly
        assert!(!prob_gate_9e40(&mut GH { count: 3 }, &links, Some(0), 1.0));
    }

    #[test]
    fn transform_translation() {
        let m = Mat4 { x: [1.0, 0.0, 0.0, 0.0], y: [0.0, 1.0, 0.0, 0.0], z: [0.0, 0.0, 1.0, 0.0], t: [10.0, 20.0, 30.0, 0.0] };
        let mut pos = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut sec = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        transform_points_f000(&mut pos, &mut sec, true, &m);
        assert_eq!(pos, vec![11.0, 22.0, 33.0, 14.0, 25.0, 36.0]);
        assert_eq!(sec, vec![10.0, 20.0, 30.0, 11.0, 21.0, 31.0]);
    }

    struct BurstH {
        pushed: Vec<CreationValues>,
    }
    impl BurstHost for BurstH {
        fn rand_int(&self) -> i32 { 50 }
        fn rand_divisor(&self) -> f64 { 100.0 }
        fn wrap(&self) -> f32 { 360.0 }
        fn degrees_divisor(&self) -> f64 { 57.295780181884766 }
        fn push_values(&mut self, v: &CreationValues) { self.pushed.push(*v); }
    }

    #[test]
    fn burst_trace() {
        let mut h = BurstH { pushed: vec![] };
        let s = CreationSettings { count: 2, interval: 1.0, spread: 10.0, deviation: 2.0, forward: 7.0, tilt: 1.0, sideways: 0.5, vertical: 3.0, vertical_range: 1.0, vertical_deviation: 9.0 };
        burst_610(&mut h, &s);
        assert_eq!(h.pushed.len(), 2);
        // fraction = 0.5 for every draw: initial = 180; perStep = 180
        // i=0: angle = rand(180,180)*0+180 = 180; i=1: angle = 180*1+180 = 360 (not > 360)
        assert_eq!(h.pushed[0].angle, 180.0);
        assert_eq!(h.pushed[1].angle, 360.0);
        assert_eq!(h.pushed[0].forward, 7.0);
        assert_eq!(h.pushed[0].magnitude, 9.0);
        // spread draw = rand(8,12) = 10 -> radians = 10/57.29578
        assert!((h.pushed[0].spread - 0.174533).abs() < 1e-5);
        // vertical = rand(2,4) = 3; sideways = rand(0.5,1.5) = 1
        assert_eq!(h.pushed[0].vertical, 3.0);
        assert_eq!(h.pushed[0].sideways, 1.0);
    }
}
