// Group g1g: branch spawn step, particle spawn, system init, runtime ctor.
// Evidence: 0x00bac830, 0x00bac160, 0x00bbfa10, 0x00ba8300.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { V3 { x, y, z } }
    pub fn add(self, o: V3) -> V3 { V3::new(o.x + self.x, o.y + self.y, o.z + self.z) }
    pub fn scale(self, s: f32) -> V3 { V3::new(s * self.x, s * self.y, s * self.z) }
    pub fn sub(self, o: V3) -> V3 { V3::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn normalized(mut self) -> V3 {
        let ls = self.x * self.x + self.y * self.y + self.z * self.z;
        let inv = 1.0f32 / ls.sqrt();
        self.x *= inv;
        self.y *= inv;
        self.z *= inv;
        self
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - o.y * self.z,
            self.z * o.x - o.z * self.x,
            self.x * o.y - o.x * self.y,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [f32; 9],
}

impl Mat3 {
    pub fn identity() -> Self { Mat3 { m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } }
    // canon TransformVector: row form (v.z*m02 + (v.y*m01 + v.x*m00), ...)
    pub fn transform(&self, v: V3) -> V3 {
        let m = &self.m;
        V3::new(
            v.z * m[2] + (v.y * m[1] + v.x * m[0]),
            v.z * m[5] + (v.y * m[4] + v.x * m[3]),
            v.z * m[8] + (v.y * m[7] + v.x * m[6]),
        )
    }
    // canon RotateBy (transposed form): (m20*z + (m10*y + m00*x), ...)
    pub fn rotate_by(&self, v: V3) -> V3 {
        let m = &self.m;
        V3::new(
            m[6] * v.z + (m[3] * v.y + m[0] * v.x),
            m[7] * v.z + (m[4] * v.y + m[1] * v.x),
            m[8] * v.z + (m[5] * v.y + m[2] * v.x),
        )
    }
}

pub trait SpawnHost {
    fn curve_value(&self, config: usize, t: f32) -> f32; // seam: profile curve evaluation
    fn config_count(&self, config: usize) -> i32; // seam: profile sample count
    fn rng_range(&mut self, lo: f32, hi: f32) -> f32; // seam: random range
    fn angle_min(&self) -> f32; // seam constant at 0x00e00d60
    fn angle_max(&self) -> f32; // seam constant at 0x00de7c24
    fn fixed_angle(&self) -> f32; // seam constant at 0x00e05de4
    fn axis_angle(&self, m: &mut Mat3, angle: f32, axis: V3); // seam: matrix axis-angle post-multiply (0x00ba9890)
    fn yaw(&self, m: &mut Mat3, angle: f32); // seam: matrix yaw (0x00ba9700)
    fn forward_vector(&self) -> V3; // seam: global forward vector at 0x01068b44
    fn parent_depth(&self) -> i32; // seam: global parent-depth setting
    fn spawn_segment(&mut self, pos: V3, time: f32, forward: V3, toward: V3, speed: f32, mode: i32, flags: i32); // seam: segment spawn (0x00bac160)
}

#[derive(Clone, Copy, Debug)]
pub struct ParentNode {
    pub parent: Option<usize>,
    pub transform_pos: V3,
    pub enabled: i32,
}

// 0x00bac830: branch spawn step.
#[allow(clippy::too_many_arguments)]
pub fn spawn_step_830<H: SpawnHost>(
    host: &mut H,
    nodes: &[ParentNode],
    node: Option<usize>,
    amount: f32,
    index: usize,
    position: V3,
    time: f32,
    rotation: Mat3,
    axis: V3,
    flags: i32,
    speed: f32,
    mode: i32,
) {
    let distance = host.curve_value(index, time) * amount;
    let count = host.config_count(index);
    let step = (distance / count as f32).max(0.01f32);
    let random_angle = host.rng_range(host.angle_min(), host.angle_max());
    let rotated = rotation.transform(axis);
    let mut rot = rotation;
    host.axis_angle(&mut rot, random_angle, rotated);
    let fixed = host.fixed_angle();
    host.yaw(&mut rot, fixed);
    let forward0 = host.forward_vector();
    let mut from_pos = position;
    let mut from_rot = rot;
    let forward = from_rot.rotate_by(forward0);
    let mut other_pos = from_pos.add(forward.scale(step));
    // forward = normalize(other - from)
    let mut fwd = V3::new(other_pos.x - from_pos.x, other_pos.y - from_pos.y, other_pos.z - from_pos.z);
    // canon SetDifference(second, first) then normalize
    fwd = fwd.normalized();
    let mut toward;
    match node {
        None => toward = fwd,
        Some(ni) if nodes[ni].enabled == 0 => toward = fwd,
        Some(ni) => {
            let mut origin = nodes[ni].transform_pos;
            if host.parent_depth() != 0 {
                let mut level = 0;
                let mut parent = Some(ni);
                while let Some(p) = parent {
                    if level >= host.parent_depth() { break; }
                    parent = nodes[p].parent;
                    level += 1;
                }
                if let Some(p) = parent {
                    origin = nodes[p].transform_pos;
                }
            }
            toward = other_pos.sub(origin);
        }
    }
    toward = toward.normalized();
    let _ = &mut from_pos;
    let _ = &mut from_rot;
    host.spawn_segment(other_pos, time, fwd, toward, speed, mode, flags);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpawnInfo {
    pub f4: f32,
    pub f8: f32,
    pub fc: f32,
    pub f10: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Particle {
    pub variant: u8,
    pub id: i32,
    pub alpha: u8,
    pub position: V3,
    pub dir: V3,
    pub dir2: V3,
    pub side: V3,
    pub index: u8,
    pub unk44: f32,
    pub unk48: i32,
}

pub trait ParticleHost {
    fn info_count(&self) -> usize; // seam: global info count
    fn mode(&self) -> i32; // seam: global spawn mode
    fn blend_flag(&self) -> bool; // seam: global blend flag
    fn blend_value(&self) -> f32; // seam: global blend value
    fn count38(&self) -> i32; // seam: global variant count
    fn gate(&mut self, node: Option<usize>, t: f32) -> bool; // seam: probability gate (0x00ba9e40)
    fn clear_ok(&mut self, pos: V3, index: i32, list: u8) -> bool; // seam: clearance check (0x00baa550); list 0 = global, 1 = caller
    fn chain_factor(&self, node: Option<usize>) -> f32; // seam: recursive chain factor over node parents
    fn rng_range(&mut self, lo: f32, hi: f32) -> f32; // seam: random range
    fn rng_modulus(&self) -> f32; // seam constant at 0x00e09708
    fn special_list(&self) -> &[i32]; // seam: global special index list
    fn normal_list(&self) -> &[i32]; // seam: global normal index list
    fn normal_at(&self, i: usize) -> i32; // seam: checked list access
    fn info_at(&self, i: usize) -> SpawnInfo; // seam: info fetch
    fn append_particle(&mut self, p: &Particle, list: u8); // seam: list append (0 = caller list, 1 = global list)
    fn apply_offset(&mut self, p: &mut Particle, offset: V3, flag: bool); // seam: particle offset application
}

fn approx_len(v: V3) -> f32 {
    let d = v.x * v.x + v.y * v.y + v.z * v.z;
    f32::from_bits((d.to_bits() >> 1) + 0x1fc0_0000)
}

fn lerp3(a: V3, b: V3, f: f32) -> V3 {
    let d = V3::new(b.x - a.x, b.y - a.y, b.z - a.z);
    let s = V3::new(d.x * f, d.y * f, d.z * f);
    V3::new(a.x + s.x, s.y + a.y, a.z + s.z)
}

fn normalize_sqrt(mut v: V3) -> V3 {
    let len = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    let inv = 1.0f32 / len;
    v.x *= inv;
    v.y *= inv;
    v.z *= inv;
    v
}

// 0x00bac160: particle spawn.
#[allow(clippy::too_many_arguments)]
pub fn particle_spawn_160<H: ParticleHost>(
    host: &mut H,
    a0: V3,
    a1: f32,
    node: Option<usize>,
    a3: V3,
    a4: V3,
    a5: f32,
    a6: i32,
) {
    if host.info_count() == 0 {
        return;
    }
    let index: i32;
    let special = host.special_list().to_vec();
    if !special.is_empty() && host.gate(node, a1) {
        let mut i = 0usize;
        if special.len() > 1 {
            i = (host.rng_range(0.0, host.rng_modulus()) as u32 % special.len() as u32) as usize;
        }
        index = special[i];
    } else {
        let normal = host.normal_list().to_vec();
        if normal.len() > 1 {
            let r = host.rng_range(0.0, 1000000.0);
            let i = (r as u32 % normal.len() as u32) as usize;
            index = normal[i];
        } else if normal.is_empty() {
            return;
        } else {
            index = host.normal_at(0);
        }
    }
    let mut ok = true;
    match host.mode() {
        1 => ok = host.clear_ok(a0, index / 2, 0),
        2 => ok = host.clear_ok(a0, index / 2, 1),
        _ => {}
    }
    if !ok {
        return;
    }
    let mut alpha = 1.0f32;
    if host.blend_flag() {
        let mut t = host.chain_factor(node);
        t = t + (1.0f32 - t) * a1;
        t = t * t * t;
        alpha = t + (1.0f32 - t) * (1.0f32 - host.blend_value());
    }
    let variant = (host.rng_range(0.0, 10000.0) as i32 % host.count38()) as u8;
    let mut p = Particle {
        variant,
        id: -1,
        alpha: (alpha * 255.0) as i32 as u8,
        position: a0,
        dir: V3::default(),
        dir2: V3::default(),
        side: V3::default(),
        index: 0,
        unk44: a5,
        unk48: a6,
    };
    host.append_particle(&p, 0);
    if host.mode() == 1 {
        host.append_particle(&p, 1);
    }
    let info = host.info_at((index / 2) as usize);
    p.index = index as u8;
    let len = approx_len(a3);
    let dir = if len < 0.0001 { a4 } else { lerp3(a4, a3, info.f10) };
    let dir = normalize_sqrt(dir);
    p.dir = dir;
    p.dir2 = dir;
    let side = normalize_sqrt(dir.cross(dir));
    p.side = side;
    let r = host.rng_range(-info.f10, info.f10);
    let offset = V3::new(info.f4 + r, info.f8 + r, info.fc + r);
    host.apply_offset(&mut p, offset, true);
}

