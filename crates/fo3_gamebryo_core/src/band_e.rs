//! Band E: decal setup 0x005b7c10 and debug decal build 0x005b6bd0.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub fn sub(self, b: Point3) -> Point3 {
        Point3 {
            x: self.x - b.x,
            y: self.y - b.y,
            z: self.z - b.z,
        }
    }
    pub fn mul(self, s: f32) -> Point3 {
        Point3 {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }
    pub fn dot(self, b: Point3) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Color4 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// Row-major 3x3. The product formula and the matrix-times-point formula
/// are both spelled out in the canon bodies, so they are implemented
/// here rather than seamed.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Matrix3 {
    pub m: [[f32; 3]; 3],
}

impl Matrix3 {
    pub fn multiply(self, b: Matrix3) -> Matrix3 {
        let mut prd = Matrix3::default();
        for i in 0..3 {
            for j in 0..3 {
                prd.m[i][j] =
                    self.m[i][0] * b.m[0][j] + self.m[i][1] * b.m[1][j] + self.m[i][2] * b.m[2][j];
            }
        }
        prd
    }
    pub fn apply(self, p: Point3) -> Point3 {
        Point3 {
            x: self.m[0][0] * p.x + self.m[0][1] * p.y + self.m[0][2] * p.z,
            y: self.m[1][0] * p.x + self.m[1][1] * p.y + self.m[1][2] * p.z,
            z: self.m[2][0] * p.x + self.m[2][1] * p.y + self.m[2][2] * p.z,
        }
    }
    pub fn z_rotation(sin: f32, cos: f32) -> Matrix3 {
        Matrix3 {
            m: [[cos, sin, 0.0], [-sin, cos, 0.0], [0.0, 0.0, 1.0]],
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Plane {
    pub normal: Point3,
    pub constant: f32,
}

// ---- 0x005b7c10: decal frame/plane setup ---------------------------------
// Trace: non-matching kind sets the failed byte, returns false. Local
// direction = inverse-rotated direction field (zero matrix when the
// invert routine fails); local position = raw position when attached,
// else (position - world translate) * (1 / world scale). Sizes scaled
// by 1 / world scale in both modes; six planes from the frame axes;
// strip build seam; empty triangle count -> failed byte, optional
// report, false. Else per-vertex UVs (halved, then mode switch),
// finalize seam, render object creation (buffers cleared when it
// exists), done byte set, true returned.
pub trait DecalSetupSeams {
    fn is_kind(&mut self, geometry: u32) -> bool;
    fn local_rotate(&mut self, geometry: u32) -> Matrix3;
    fn world_rotate(&mut self, geometry: u32) -> Matrix3;
    fn world_translate(&mut self, geometry: u32) -> Point3;
    fn world_scale(&mut self, geometry: u32) -> f32;
    fn try_invert(&mut self, m: &Matrix3) -> Option<Matrix3>;
    fn apply_matrix(&mut self, m: &Matrix3, p: Point3) -> Point3;
    fn transform_center(&mut self, inverse: &Matrix3, local_position: Point3) -> Point3;
    fn basis_from_direction(&mut self, direction: Point3) -> Matrix3;
    fn sin_cos(&mut self, angle: f32) -> (f32, f32);
    fn build_strip(&mut self, geometry: u32);
    fn show_warnings(&mut self) -> bool;
    fn report_empty(&mut self, owner_name: &str);
    fn finalize_geometry(&mut self);
    fn create_render_object(&mut self) -> bool;
}

pub struct DecalSetup {
    pub failed: u8, // +0x18
    pub done: u8,   // +0x19
    pub flip_u: bool, // +0x2c
    pub position: Point3, // +0x34
    pub direction: Point3, // +0x40
    pub center: Point3, // +0x4c
    pub local_dir: Point3, // +0x58
    pub planes: [Plane; 6], // +0x64..
    pub vertex_count: i32,
    pub triangle_count: i32,
    pub positions: Vec<Point3>,
    pub texcoords: Vec<(f32, f32)>,
    pub angle: f32, // +0x114
    pub width: f32, // +0x118
    pub height: f32, // +0x11c
    pub depth: f32, // +0x120
    pub mode: u8,   // +0x124
    pub attach: bool, // +0x140
    pub buffers_present: [bool; 5],
    pub owner_name: String,
}

impl DecalSetup {
    // 0x005b7c10
    pub fn setup<S: DecalSetupSeams>(&mut self, geometry: u32, seams: &mut S) -> bool {
        if !seams.is_kind(geometry) {
            self.failed = 1;
            return false;
        }
        let rotate = if self.attach {
            seams.local_rotate(geometry)
        } else {
            seams.world_rotate(geometry)
        };
        let inverse = match seams.try_invert(&rotate) {
            Some(inv) => inv,
            None => Matrix3::default(),
        };
        let local_direction = seams.apply_matrix(&inverse, self.direction);
        let mut position = self.position;
        let local_position = if self.attach {
            self.position
        } else {
            position = position.sub(seams.world_translate(geometry));
            position.mul(1.0f32 / seams.world_scale(geometry))
        };
        let center = seams.transform_center(&inverse, local_position);
        let inv_scale = 1.0f32 / seams.world_scale(geometry);
        self.width *= inv_scale;
        self.height *= inv_scale;
        self.depth *= inv_scale;
        self.center = center;
        self.local_dir = local_direction;
        let mut frame = seams.basis_from_direction(local_direction);
        let (sin, cos) = seams.sin_cos(self.angle);
        let spin = Matrix3::z_rotation(sin, cos);
        frame = spin.multiply(frame);
        let axis_u = Point3 {
            x: frame.m[0][0],
            y: frame.m[0][1],
            z: frame.m[0][2],
        };
        let axis_v = Point3 {
            x: frame.m[1][0],
            y: frame.m[1][1],
            z: frame.m[1][2],
        };
        let mut dot = self.center.dot(axis_u);
        self.planes[0] = Plane {
            normal: axis_u,
            constant: -(self.width * 0.5 - dot),
        };
        self.planes[1] = Plane {
            normal: Point3 {
                x: -axis_u.x,
                y: -axis_u.y,
                z: -axis_u.z,
            },
            constant: -(self.width * 0.5 + dot),
        };
        dot = self.center.dot(axis_v);
        self.planes[2] = Plane {
            normal: axis_v,
            constant: -(self.height * 0.5 - dot),
        };
        self.planes[3] = Plane {
            normal: Point3 {
                x: -axis_v.x,
                y: -axis_v.y,
                z: -axis_v.z,
            },
            constant: -(self.height * 0.5 + dot),
        };
        dot = self.center.dot(self.local_dir);
        self.planes[4] = Plane {
            normal: Point3 {
                x: -self.local_dir.x,
                y: -self.local_dir.y,
                z: -self.local_dir.z,
            },
            constant: -(dot + self.depth),
        };
        self.planes[5] = Plane {
            normal: self.local_dir,
            constant: -(self.depth - dot),
        };
        seams.build_strip(geometry);
        if self.triangle_count == 0 {
            self.failed = 1;
            if seams.show_warnings() {
                let name = self.owner_name.clone();
                seams.report_empty(&name);
            }
            return false;
        }
        let inv_width = 1.0f32 / self.width;
        let inv_height = 1.0f32 / self.height;
        for i in 0..self.vertex_count as usize {
            let diff = self.positions[i].sub(self.center);
            let mut u = diff.dot(axis_u) * inv_width + 0.5;
            let mut v = diff.dot(axis_v) * inv_height + 0.5;
            let mode = self.mode;
            u /= 2.0;
            v /= 2.0;
            match mode {
                0 => {}
                1 => u += 0.5,
                2 => v += 0.5,
                3 => {
                    u += 0.5;
                    v += 0.5;
                }
                _ => {
                    u *= 2.0;
                    v *= 2.0;
                }
            }
            if self.flip_u {
                self.texcoords[i] = (1.0f32 - u, v);
            } else {
                self.texcoords[i] = (u, v);
            }
        }
        seams.finalize_geometry();
        if seams.create_render_object() {
            self.buffers_present = [false; 5];
        }
        self.done = 1;
        true
    }
}

