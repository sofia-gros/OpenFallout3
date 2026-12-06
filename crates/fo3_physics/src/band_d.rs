// 0x0094faa0 (build strip shape from source geometry) and
// 0x0094a330 (load a ragdoll-style constraint from a stream).
use crate::common::Vec4;

// ---- 0x0094faa0 ----

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tri {
    pub v0: u16,
    pub v1: u16,
    pub v2: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Item {
    pub unk00: i32,
    pub num_verts: u32,
    pub unk08: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strip {
    pub num_verts: u32,
    pub verts: Vec<f32>,
    pub num_tris: u32,
    pub indices: Vec<u16>,
    pub extra: Option<(i32, i32)>, // (unk00, unk08) in Init order stored as (first, second)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeOut {
    pub count: u32,
    pub strips: Vec<Strip>,
    pub f08: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
}

pub struct Source94faa0 {
    pub num_tris: u16,
    pub tris: Vec<Tri>,
    pub verts: Vec<[f32; 3]>,
    pub items: Vec<Item>,
    pub f08: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
}

// The index array with canon SetAt/Add/RemoveAll semantics (u16 counters).
#[derive(Clone, Debug, Default)]
pub struct UShortArray {
    pub base: Vec<u16>,
    pub max_size: u16,
    pub size: u16,
    pub esize: u16,
    pub grow_by: u16,
}

impl UShortArray {
    pub fn new() -> Self {
        UShortArray { base: Vec::new(), max_size: 0, size: 0, esize: 0, grow_by: 1 }
    }
    fn set_size(&mut self, new_size: u32) {
        if new_size == self.max_size as u32 {
            return;
        }
        if new_size < self.size as u32 {
            for i in new_size as usize..self.size as usize {
                if self.base[i] != 0 {
                    self.base[i] = 0;
                    self.esize -= 1;
                }
            }
            self.size = new_size as u16;
        }
        let old = std::mem::take(&mut self.base);
        self.max_size = new_size as u16;
        if new_size > 0 {
            let mut nb = vec![0u16; new_size as usize];
            nb[..self.size as usize].copy_from_slice(&old[..self.size as usize]);
            self.base = nb;
        }
    }
    pub fn set_at(&mut self, index: u32, element: u16) {
        if index >= self.size as u32 {
            self.size = (index + 1) as u16;
            if element != 0 {
                self.esize += 1;
            }
        } else if element != 0 {
            if self.base[index as usize] == 0 {
                self.esize += 1;
            }
        } else if self.base[index as usize] != 0 {
            self.esize -= 1;
        }
        self.base[index as usize] = element;
    }
    pub fn add(&mut self, element: u16) -> u32 {
        let index = self.size as u32;
        if index >= self.max_size as u32 {
            self.set_size(index + self.grow_by as u32);
        }
        self.set_at(index, element);
        index
    }
    pub fn remove_all(&mut self) {
        for v in self.base.iter_mut().take(self.size as usize) {
            *v = 0;
        }
        self.size = 0;
        self.esize = 0;
    }
}

pub fn build_shape_94faa0(src: Option<&Source94faa0>) -> Option<ShapeOut> {
    let src = src?;
    let mut vert_base: u16 = 0;
    let mut tri_cursor: u16 = 0;
    let mut strips: Vec<Strip> = Vec::new();
    let mut count: u32 = src.items.len() as u32;
    let mut indices = UShortArray::new();

    for i in 0..src.items.len() {
        let item = &src.items[i];
        let mut ui_tris: u32 = 0;
        let mut done = tri_cursor >= src.num_tris;
        while !done {
            let tri = src.tris[tri_cursor as usize];
            if tri.v0 as u32 >= item.num_verts + vert_base as u32 {
                break;
            }
            indices.add(tri.v0.wrapping_sub(vert_base));
            indices.add(tri.v1.wrapping_sub(vert_base));
            indices.add(tri.v2.wrapping_sub(vert_base));
            tri_cursor += 1;
            ui_tris += 1;
            done = tri_cursor >= src.num_tris;
        }
        let mut num_verts: u16 = 0;
        if ui_tris > 0 {
            num_verts = item.num_verts as u16;
            let mut verts: Vec<f32> = Vec::new();
            let mut k = vert_base;
            while k < vert_base + num_verts {
                let v = src.verts[k as usize];
                verts.push(v[0]);
                verts.push(v[1]);
                verts.push(v[2]);
                k += 1;
            }
            let idx: Vec<u16> = indices.base[..indices.size as usize].to_vec();
            strips.push(Strip {
                num_verts: num_verts as u32,
                verts,
                num_tris: ui_tris,
                indices: idx,
                extra: Some((item.unk00, item.unk08)),
            });
        } else {
            count -= 1;
            // canon leaves the strip slot default-constructed
            strips.push(Strip::default());
        }
        indices.remove_all();
        vert_base += num_verts;
    }

    Some(ShapeOut {
        count,
        strips,
        f08: src.f08,
        f10: src.f10,
        f14: src.f14,
        f18: src.f18,
        f1c: src.f1c,
    })
}

// ---- 0x0094a330 ----

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintInfo {
    pub pivot_a: Vec4,
    pub pivot_b: Vec4,
    pub plane_a: Vec4,
    pub plane_b: Vec4,
    pub twist_a: Vec4,
    pub twist_b: Vec4,
    pub cone_max_angle: f32,
    pub plane_min_angle: f32,
    pub plane_max_angle: f32,
    pub twist_min_angle: f32,
    pub twist_max_angle: f32,
    pub max_friction: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintData {
    pub ta_translation: Vec4,
    pub ta_cols: [Vec4; 3],
    pub tb_translation: Vec4,
    pub tb_cols: [Vec4; 3],
    pub cone_max_angle: f32,
    pub plane_min_angle: f32,
    pub plane_max_angle: f32,
    pub twist_min_angle: f32,
    pub twist_max_angle: f32,
    pub max_friction_torque: f32,
}

pub struct ConstraintLoadInput {
    pub pivot_a: Vec4,
    pub plane_a: Vec4,
    pub twist_a: Vec4,
    pub pivot_b: Vec4,
    pub plane_b: Vec4,
    pub twist_b: Vec4,
    pub scalars: [f32; 6], // cone, planeMin, planeMax, twistMin, twistMax, friction
    pub endian: u8,
    pub read_log: Vec<&'static str>,
}

fn swap_vec4(v: &mut Vec4) {
    v.x = f32::from_bits(v.x.to_bits().swap_bytes());
    v.y = f32::from_bits(v.y.to_bits().swap_bytes());
    v.z = f32::from_bits(v.z.to_bits().swap_bytes());
    v.w = f32::from_bits(v.w.to_bits().swap_bytes());
}

pub fn load_constraint_94a330(
    info_supplied: bool,
    input: &ConstraintLoadInput,
    default_info: &ConstraintInfo,
    log: &mut Vec<&'static str>,
) -> ConstraintData {
    let mut info: ConstraintInfo = if info_supplied {
        default_info.clone()
    } else {
        log.push("load_binary_info");
        default_info.clone()
    };
    // reads land in this order regardless of the supplied/default path
    info.pivot_a = input.pivot_a;
    info.plane_a = input.plane_a;
    info.twist_a = input.twist_a;
    info.pivot_b = input.pivot_b;
    info.plane_b = input.plane_b;
    info.twist_b = input.twist_b;
    info.cone_max_angle = input.scalars[0];
    info.plane_min_angle = input.scalars[1];
    info.plane_max_angle = input.scalars[2];
    info.twist_min_angle = input.scalars[3];
    info.twist_max_angle = input.scalars[4];
    info.max_friction = input.scalars[5];
    log.extend(input.read_log.iter().copied());

    if input.endian != 1 {
        swap_vec4(&mut info.pivot_a);
        swap_vec4(&mut info.plane_a);
        swap_vec4(&mut info.twist_a);
        swap_vec4(&mut info.pivot_b);
        swap_vec4(&mut info.plane_b);
        swap_vec4(&mut info.twist_b);
    }

    let perp_a = info.plane_a.cross(&info.twist_a);
    let perp_b = info.plane_b.cross(&info.twist_b);

    let mut data = ConstraintData {
        ta_translation: info.pivot_a,
        ta_cols: [info.twist_a, info.plane_a, perp_a],
        tb_translation: info.pivot_b,
        tb_cols: [info.twist_b, info.plane_b, perp_b],
        cone_max_angle: info.cone_max_angle,
        plane_min_angle: info.plane_min_angle,
        plane_max_angle: info.plane_max_angle,
        twist_min_angle: info.twist_min_angle,
        twist_max_angle: info.twist_max_angle,
        max_friction_torque: info.max_friction,
    };
    if data.max_friction_torque == 0.0 {
        data.max_friction_torque = 100.0;
    }
    data.ta_cols[1] = data.ta_cols[1].normalize3();
    data.ta_cols[0] = data.ta_cols[0].normalize3();
    data.ta_cols[2] = data.ta_cols[2].normalize3();
    data.tb_cols[1] = data.tb_cols[1].normalize3();
    data.tb_cols[0] = data.tb_cols[0].normalize3();
    data.tb_cols[2] = data.tb_cols[2].normalize3();
    data
}
