//! Band D: decal geometry building 0x005b7340 and 0x005b78d0.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn sub(self, b: Vec3) -> Vec3 {
        Vec3 {
            x: self.x - b.x,
            y: self.y - b.y,
            z: self.z - b.z,
        }
    }
    pub fn cross(self, b: Vec3) -> Vec3 {
        Vec3 {
            x: self.y * b.z - self.z * b.y,
            y: self.z * b.x - self.x * b.z,
            z: self.x * b.y - self.y * b.x,
        }
    }
    pub fn dot(self, b: Vec3) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn magnitude(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Color4 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

// ---- 0x005b7340: append a point strip to the decal builder ---------------
// Trace: refuse when used_vertices + point_count >= 512. Buffers are
// allocated lazily on first use (512 vertices; corner map sized
// triangle_count*3 shorts, filled with -1). The global fade constant is
// a seam parameter. Per point: a non-negative source index reuses the
// corner-mapped vertex or creates one; a -1 source searches the spatial
// records for a point within 0.01 on every axis (in that axis order) and
// reuses its vertex, else creates a vertex plus a record. Alpha is
// (direction . normal / |normal| - fade) * (1 / (1 - fade)), clamped
// below at 0 only in the sense of `alpha > 0 ? alpha : 0`. Finally the
// fan triangles (0, i-1, i) for i in 2..point_count are written at
// 3*used_triangles and used_triangles grows by point_count - 2.
pub trait BuilderSeams {
    fn fade_constant(&mut self) -> f32;
    fn source_triangle_count(&mut self) -> usize;
}

#[derive(Clone, Copy)]
pub struct SpatialRecord {
    pub position: Vec3,
    pub vertex_index: i16,
}

pub struct DecalBuilder {
    pub direction: Vec3,
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub used_vertices: i32,
    pub used_triangles: i32,
    pub allocated: bool,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub colors: Vec<Color4>,
    pub triangles: Vec<u16>,
    pub corner_map: Vec<i16>,
    pub records: Vec<SpatialRecord>,
    pub records_capacity: usize,
}

impl DecalBuilder {
    pub fn new(direction: Vec3, red: f32, green: f32, blue: f32) -> Self {
        DecalBuilder {
            direction,
            red,
            green,
            blue,
            used_vertices: 0,
            used_triangles: 0,
            allocated: false,
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            triangles: Vec::new(),
            corner_map: Vec::new(),
            records: Vec::new(),
            records_capacity: 0,
        }
    }

    fn append_record(&mut self, record: SpatialRecord) {
        if self.records.len() == self.records_capacity {
            if self.records_capacity == 0 {
                self.records_capacity = 4;
            } else if self.records_capacity > 1024 {
                self.records_capacity += 1024;
            } else {
                self.records_capacity *= 2;
            }
        }
        self.records.push(record);
    }

    // 0x005b7340
    pub fn append_strip<S: BuilderSeams>(
        &mut self,
        indices: &mut [i32],
        points: &[Vec3],
        normals: &[Vec3],
        seams: &mut S,
    ) -> bool {
        let point_count = indices.len() as i32;
        let mut vertex = self.used_vertices as i64;
        if vertex + point_count as i64 >= 512 {
            return false;
        }
        if !self.allocated {
            self.positions = vec![Vec3::default(); 512];
            self.normals = vec![Vec3::default(); 512];
            self.colors = vec![Color4::default(); 512];
            self.triangles = vec![0u16; 512 * 6];
            let corners = seams.source_triangle_count() * 3;
            self.corner_map = vec![-1i16; corners];
            self.allocated = true;
        }
        let fade = seams.fade_constant();
        let scale = 1.0f32 / (1.0f32 - fade);
        for i in 0..indices.len() {
            let mut source = indices[i];
            if source != -1 {
                let mapped = self.corner_map[source as usize];
                if mapped != -1 {
                    indices[i] = mapped as i32;
                } else {
                    let v = vertex as usize;
                    self.positions[v] = points[i];
                    self.corner_map[source as usize] = vertex as i16;
                    self.normals[v] = normals[i];
                    let n = self.normals[v];
                    let alpha = (self.direction.dot(n) / n.magnitude() - fade) * scale;
                    self.colors[v] = Color4 {
                        r: self.red,
                        g: self.green,
                        b: self.blue,
                        a: if alpha > 0.0 { alpha } else { 0.0 },
                    };
                    indices[i] = vertex as i32;
                    vertex += 1;
                }
            } else {
                let mut found = -1i32;
                for rec in &self.records {
                    let p = points[i];
                    if (p.x - rec.position.x).abs() <= 0.01
                        && (p.y - rec.position.y).abs() <= 0.01
                        && (p.z - rec.position.z).abs() <= 0.01
                    {
                        found = rec.vertex_index as i32;
                        break;
                    }
                }
                source = found;
                if source != -1 {
                    indices[i] = source;
                } else {
                    let v = vertex as usize;
                    self.positions[v] = points[i];
                    let record = SpatialRecord {
                        position: self.positions[v],
                        vertex_index: vertex as i16,
                    };
                    self.append_record(record);
                    self.normals[v] = normals[i];
                    let n = self.normals[v];
                    let alpha = (self.direction.dot(n) / n.magnitude() - fade) * scale;
                    self.colors[v] = Color4 {
                        r: self.red,
                        g: self.green,
                        b: self.blue,
                        a: if alpha > 0.0 { alpha } else { 0.0 },
                    };
                    indices[i] = vertex as i32;
                    vertex += 1;
                }
            }
        }
        let out_base = 3 * self.used_triangles as usize;
        self.used_triangles += point_count - 2;
        let mut out = out_base;
        for i in 2..indices.len() {
            self.triangles[out] = indices[0] as u16;
            self.triangles[out + 1] = indices[i - 1] as u16;
            self.triangles[out + 2] = indices[i] as u16;
            out += 3;
        }
        self.used_vertices = vertex as i32;
        true
    }
}

// ---- 0x005b78d0: walk a triangle strip and feed the builder --------------
// Trace: the geometry data pointer is dereferenced BEFORE its null check
// in canon (UB when absent; the draft returns early and records it).
// When vertices exist but normals do not, a report is emitted and the
// function returns. The strip loop reads strip[i], strip[i+1],
// strip[i+2]; degenerate triples are skipped; odd i swaps the first two
// indices; the face is kept when cross . direction > |cross| * fade
// (fade is a seam constant). Kept faces go through the clip seam; a
// nonzero clip result feeds the append seam and a false append breaks
// the loop.
pub trait StripSeams {
    fn fade_constant(&mut self) -> f32;
    fn report_missing_normals(&mut self, name: &str);
    fn triangle_count(&mut self) -> i32;
    fn strip(&mut self) -> Vec<u16>;
    fn clip(
        &mut self,
        indices: &mut [u32; 9],
        positions: &mut [Vec3; 9],
        normals: &mut [Vec3; 9],
    ) -> i32;
    fn append(&mut self, count: i32, indices: &mut [u32; 9], positions: &mut [Vec3; 9], normals: &mut [Vec3; 9]) -> bool;
}

pub struct StripInput {
    pub name: String,
    pub has_geometry: bool,
    pub vertices: Option<Vec<Vec3>>,
    pub normals: Option<Vec<Vec3>>,
}

pub fn strip_walk<S: StripSeams>(input: &StripInput, direction: Vec3, seams: &mut S) {
    if !input.has_geometry {
        return; // canon dereferences first (UB); draft divergence recorded
    }
    if input.vertices.is_some() && input.normals.is_none() {
        seams.report_missing_normals(&input.name);
        return;
    }
    // Canon proceeds with a null vertex array here (UB); the draft
    // returns instead.
    let vertices: &[Vec3] = match input.vertices.as_deref() {
        Some(v) => v,
        None => return,
    };
    let normals: &[Vec3] = input.normals.as_deref().unwrap_or(&[]);
    let count = seams.triangle_count();
    let strip = seams.strip();
    for i in 0..count {
        let iu = i as usize;
        let b = strip[iu + 1];
        let a = strip[iu];
        if a == b {
            continue;
        }
        let c = strip[iu + 2];
        if a == c || b == c {
            continue;
        }
        let (i0, i1, i2): (u16, u16, u32);
        if i & 1 == 0 {
            i0 = a;
            i1 = b;
            i2 = c as u32;
        } else {
            i0 = b;
            i1 = a;
            i2 = c as u32;
        }
        let u = vertices[i1 as usize].sub(vertices[i0 as usize]);
        let v = vertices[i2 as usize].sub(vertices[i0 as usize]);
        let n = u.cross(v);
        let d = n.dot(direction);
        let length = n.dot(n).sqrt();
        if d > length * seams.fade_constant() {
            let mut indices = [0u32; 9];
            let mut positions = [Vec3::default(); 9];
            let mut ns = [Vec3::default(); 9];
            indices[0] = i0 as u32;
            indices[1] = i1 as u32;
            indices[2] = i2;
            positions[0] = vertices[i0 as usize];
            positions[1] = vertices[i1 as usize];
            positions[2] = vertices[i2 as usize];
            ns[0] = normals[i0 as usize];
            ns[1] = normals[i1 as usize];
            ns[2] = normals[i2 as usize];
            let num = seams.clip(&mut indices, &mut positions, &mut ns);
            if num != 0 && !seams.append(num, &mut indices, &mut positions, &mut ns) {
                break;
            }
        }
    }
}
