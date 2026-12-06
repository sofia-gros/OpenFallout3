// ---- 0x005b5110: clip a polygon against a plane ---------------------------------
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ClipPoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl ClipPoint {
    fn sub(self, o: ClipPoint) -> ClipPoint {
        ClipPoint { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    fn add(self, o: ClipPoint) -> ClipPoint {
        ClipPoint { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
    fn mul(self, f: f32) -> ClipPoint {
        ClipPoint { x: f * self.x, y: f * self.y, z: f * self.z }
    }
    fn dot_f32(self, o: ClipPoint) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    fn dot_f64(self, o: ClipPoint) -> f64 {
        self.x as f64 * o.x as f64 + self.y as f64 * o.y as f64 + self.z as f64 * o.z as f64
    }
}

pub struct ClipPlane {
    pub normal: ClipPoint,
    pub constant: f32,
}

impl ClipPlane {
    fn which_side(&self, pt: ClipPoint) -> i32 {
        let distance = (self.normal.dot_f64(pt) - self.constant as f64) as f32;
        if distance < 0.0 {
            2
        } else if distance > 0.0 {
            1
        } else {
            0
        }
    }
}

pub struct ClipOutput {
    pub indices: Vec<i32>,
    pub positions: Vec<ClipPoint>,
    pub attributes: Vec<ClipPoint>,
}

// 0x005b5110. Canon uses a fixed outside[10] array; counts above 10 are a
// canon buffer overflow (UB, not reproduced) — the draft uses a Vec.
pub fn clip_polygon_to_plane(
    plane: &ClipPlane,
    indices: &[i32],
    positions: &[ClipPoint],
    attributes: &[ClipPoint],
) -> ClipOutput {
    let count = indices.len();
    let mut outside = vec![false; count];
    let mut rejected = 0usize;
    for i in 0..count {
        if plane.which_side(positions[i]) == 2 {
            outside[i] = true;
            rejected += 1;
        }
    }
    let mut out = ClipOutput { indices: vec![], positions: vec![], attributes: vec![] };
    if rejected == count {
        return out;
    }
    for current in 0..count {
        let previous = if current != 0 { current - 1 } else { count - 1 };
        if outside[current] {
            if !outside[previous] {
                let start = positions[previous];
                let end = positions[current];
                let edge = start.sub(end);
                let normal = plane.normal;
                let mut fraction =
                    (normal.dot_f32(start) + (-plane.constant)) / normal.dot_f32(edge);
                if fraction > 1.0 && fraction <= 1.0001 {
                    fraction = 1.0;
                }
                if fraction < 0.0 {
                    fraction = 0.0;
                } else if fraction > 1.0 {
                    fraction = 1.0;
                }
                out.indices.push(-1);
                out.positions.push(start.mul(1.0 - fraction).add(end.mul(fraction)));
                let start_attr = attributes[previous];
                let end_attr = attributes[current];
                out.attributes.push(end_attr.mul(1.0 - fraction).add(start_attr.mul(fraction)));
            }
        } else {
            if outside[previous] {
                let start = positions[current];
                let end = positions[previous];
                let edge = start.sub(end);
                let normal = plane.normal;
                let mut fraction =
                    (normal.dot_f32(start) + (-plane.constant)) / normal.dot_f32(edge);
                if fraction < 0.0 {
                    fraction = 0.0;
                } else if fraction > 1.0 {
                    fraction = 1.0;
                }
                out.indices.push(-1);
                out.positions.push(start.mul(1.0 - fraction).add(end.mul(fraction)));
                let start_attr = attributes[current];
                let end_attr = attributes[previous];
                out.attributes.push(end_attr.mul(1.0 - fraction).add(start_attr.mul(fraction)));
            }
            out.indices.push(indices[current]);
            out.positions.push(positions[current]);
            out.attributes.push(attributes[current]);
        }
    }
    out
}

