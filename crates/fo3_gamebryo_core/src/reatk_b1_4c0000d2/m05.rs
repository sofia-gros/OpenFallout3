//! 0x004d0b80 (487 lines): load a land record from a subrecord file,
//! dispatching on chunk tags. Chunk payload handlers live in m06.
use crate::reatk_b1_4c0000d2::{push, Ev};
use std::collections::VecDeque;

pub const TAG_DATA: u32 = 0x4154_4144;
pub const TAG_MPDC: u32 = 0x4443_504d;
pub const TAG_VNML: u32 = 0x4c4d_4e56;
pub const TAG_VCLR: u32 = 0x524c_4356;
pub const TAG_VHGT: u32 = 0x5447_4856;
pub const TAG_VTEX: u32 = 0x5458_5456;
pub const TAG_BTXT: u32 = 0x5458_5442;
pub const TAG_ATXT: u32 = 0x5458_5441;

pub fn swap32(x: u32) -> u32 { x.swap_bytes() }
pub fn swap16(x: u16) -> u16 { x.swap_bytes() }

#[derive(Clone)]
pub struct HeightRecord {
    pub base_offset: f32,
    pub deltas: [i8; 1089],
}
#[derive(Clone)]
pub struct TexChunk {
    pub form_id: u32,
    pub quadrant: u8,
    pub flags: u8,
    pub layer: u16,
}
#[derive(Clone)]
pub struct Chunk {
    pub tag: u32,
    pub has_next: bool,
    pub data_flags: Option<u32>,
    pub heights: Option<HeightRecord>,
    pub normals: Option<[[i8; 3]; 1089]>,
    pub colors: Option<[[u8; 3]; 1089]>,
    pub weights: Vec<(u16, f32)>,
    pub tex: Option<TexChunk>,
    pub new_collision: Option<u32>,
}
pub struct LandFile {
    pub first_byte: u8,
    pub endian_swap: bool,
    pub record_size: i32,
    pub filename: String,
    pub chunks: Vec<Chunk>,
}
#[derive(Clone)]
pub struct LandData {
    pub collision: Option<u32>,
    pub normals: [[[f32; 3]; 289]; 4],
    pub colors: [[[f32; 4]; 289]; 4],
    pub vertices: [[[f32; 3]; 289]; 4],
    pub extents: (f32, f32),
    pub base_height: f32,
    pub def_textures: [Option<u32>; 4],
    pub quad_textures: [[Option<u32>; 16]; 4],
}
impl Default for LandData {
    fn default() -> Self {
        LandData {
            collision: None,
            normals: [[[0.0; 3]; 289]; 4],
            colors: [[[0.0; 4]; 289]; 4],
            vertices: [[[0.0; 3]; 289]; 4],
            extents: (0.0, 0.0),
            base_height: 0.0,
            def_textures: [None; 4],
            quad_textures: [[None; 16]; 4],
        }
    }
}
pub struct LandState {
    pub land_flags: u32,
    pub data: Option<LandData>,
    pub holder_exists: bool,
    pub tables_a8: [f32; 4],
    pub tables_98: [f32; 4],
    pub default_texture: Option<u32>,
}
pub struct LandSeams {
    pub has_records: bool,
    pub global_flag: bool,
    pub lookups: VecDeque<Option<u32>>,
    pub grid: (i32, i32),
    pub parent_grid: (i32, i32),
    pub ftoi: fn(f32) -> i32,
    pub normalize: fn(&mut [f32; 3]),
}
impl Default for LandSeams {
    fn default() -> Self {
        LandSeams {
            has_records: false,
            global_flag: false,
            lookups: VecDeque::new(),
            grid: (0, 0),
            parent_grid: (0, 0),
            ftoi: |v| v as i32,
            normalize: |_| {},
        }
    }
}

pub fn grid_x(land: &LandState, seams: &LandSeams) -> i32 {
    if land.data.is_some() { seams.grid.0 } else { seams.parent_grid.0 }
}
pub fn grid_y(land: &LandState, seams: &LandSeams) -> i32 {
    if land.data.is_some() { seams.grid.1 } else { seams.parent_grid.1 }
}

pub fn load_land_record(
    land: &mut LandState,
    file: &LandFile,
    seams: &mut LandSeams,
    ev: &mut Ev,
) -> bool {
    push(ev, "ctx_enter:27".into());
    let result = load_inner(land, file, seams, ev);
    push(ev, "ctx_exit".into());
    result
}

fn load_inner(
    land: &mut LandState,
    file: &LandFile,
    seams: &mut LandSeams,
    ev: &mut Ev,
) -> bool {
    if file.first_byte != 0x42 {
        return false;
    }
    push(ev, "load_header".into());
    let mut layer: i32 = -1;
    let mut quad: i32 = -1;
    let mut loaded = false;
    push(ev, "has_records".into());
    let more = seams.has_records;
    push(ev, "global_flag".into());
    if more || seams.global_flag {
        if (land.land_flags & 0x400) == 0 {
            loaded = true;
            push(ev, "init_data".into());
            if land.data.is_none() {
                land.data = Some(LandData::default());
            }
        }
    }
    let mut heights = [0.0f32; 1089];
    let mut has_error = false;
    for chunk in &file.chunks {
        match chunk.tag {
            TAG_DATA => {
                let keep_bit = (land.land_flags >> 10) & 1;
                if let Some(payload) = chunk.data_flags {
                    land.land_flags = payload;
                }
                push(ev, "read_flags".into());
                if file.endian_swap {
                    land.land_flags = swap32(land.land_flags);
                }
                land.land_flags &= !8u32;
                if keep_bit != 0 {
                    land.land_flags |= 0x400;
                } else {
                    land.land_flags &= !0x400u32;
                }
            }
            TAG_MPDC => {
                if loaded {
                    let byte_count = file.record_size;
                    push(ev, format!("alloc:{byte_count}"));
                    push(ev, "read_mesh".into());
                    let data = land.data.as_mut().unwrap();
                    if data.collision.is_some() {
                        push(ev, "collision_remove_ref".into());
                        data.collision = None;
                    }
                    push(ev, "build_collision".into());
                    data.collision = chunk.new_collision;
                    if data.collision.is_some() {
                        push(ev, "collision_add_ref".into());
                        land.land_flags |= 0x800;
                    }
                    push(ev, "free_bytes".into());
                }
            }
            TAG_VNML => {
                if loaded && (land.land_flags & 1) != 0 {
                    if let Some(normals) = &chunk.normals {
                        crate::reatk_b1_4c0000d2::m06::apply_normals(land, normals, seams, ev);
                    }
                }
            }
            TAG_VCLR => {
                if loaded && (land.land_flags & 2) != 0 {
                    if let Some(colors) = &chunk.colors {
                        crate::reatk_b1_4c0000d2::m06::apply_colors(land, colors, ev);
                    }
                }
            }
            TAG_VHGT => {
                if loaded && (land.land_flags & 1) != 0 {
                    if let Some(rec) = &chunk.heights {
                        crate::reatk_b1_4c0000d2::m06::apply_heights(land, rec, file.endian_swap, seams, &mut heights, ev);
                    }
                }
            }
            TAG_VTEX => {
                if loaded {
                    if quad >= 0 && layer >= 0 {
                        let byte_count = file.record_size;
                        if (byte_count & 7) == 0 {
                            push(ev, format!("alloc:{byte_count}"));
                            for (vertex, value) in &chunk.weights {
                                let mut vtx = *vertex;
                                let mut val = *value;
                                if file.endian_swap {
                                    vtx = swap16(vtx);
                                    val = f32::from_bits(swap32(val.to_bits()));
                                }
                                if val > 1.0 {
                                    val = (val as f64 / 100.0) as f32;
                                }
                                push(ev, format!("weight:{quad}:{vtx}:{}:{}", layer, val));
                            }
                            push(ev, "free_weights".into());
                        } else {
                            push(ev, format!("report_vtex_size:{}:{}:{}", seams.grid.0, seams.grid.1, file.filename));
                            has_error = true;
                        }
                    }
                    quad = -1;
                    layer = -1;
                }
            }
            TAG_BTXT => {
                if loaded {
                    if let Some(tex) = &chunk.tex {
                        let mut rec = tex.clone();
                        push(ev, "read_tex:8".into());
                        if file.endian_swap {
                            rec.form_id = swap32(rec.form_id);
                            rec.layer = swap16(rec.layer);
                        }
                        push(ev, format!("resolve_form:{}", rec.form_id));
                        let texture = seams.lookups.pop_front().unwrap_or(None);
                        let q = rec.quadrant as usize;
                        land.data.as_mut().unwrap().def_textures[q] = texture;
                        if texture.is_none() {
                            push(ev, format!("report_base_tex:{}:{}:{}:{}", grid_x(land, seams), grid_y(land, seams), rec.form_id, rec.quadrant));
                            has_error = true;
                        } else {
                            if !land.holder_exists {
                                push(ev, "holder_new:5".into());
                                land.holder_exists = true;
                            }
                            push(ev, format!("tex_register:{}", texture.unwrap()));
                        }
                    }
                }
            }
            TAG_ATXT => {
                if loaded {
                    if let Some(tex) = &chunk.tex {
                        let mut rec = tex.clone();
                        push(ev, "read_tex:8".into());
                        if file.endian_swap {
                            rec.form_id = swap32(rec.form_id);
                            rec.layer = swap16(rec.layer);
                        }
                        if rec.layer > 5 {
                            push(ev, format!("report_clamp:{}:{}:{}:{}", grid_x(land, seams), grid_y(land, seams), rec.layer, rec.quadrant));
                            rec.layer = 5;
                            has_error = true;
                        }
                        let texture: Option<u32>;
                        if rec.form_id != 0 {
                            push(ev, format!("resolve_form:{}", rec.form_id));
                            texture = seams.lookups.pop_front().unwrap_or(None);
                            if texture.is_none() {
                                push(ev, format!("report_add_tex:{}:{}:{}:{}", grid_x(land, seams), grid_y(land, seams), rec.form_id, rec.quadrant));
                                has_error = true;
                            }
                        } else {
                            texture = land.default_texture;
                        }
                        let q = rec.quadrant as usize;
                        let l = rec.layer as usize;
                        land.data.as_mut().unwrap().quad_textures[q][l] = texture;
                        if let Some(t) = texture {
                            if !land.holder_exists {
                                push(ev, "holder_new:5".into());
                                land.holder_exists = true;
                            }
                            push(ev, format!("tex_register:{t}"));
                        }
                        quad = rec.quadrant as i32;
                        layer = rec.layer as i32;
                    }
                }
            }
            _ => {}
        }
        if !chunk.has_next {
            break;
        }
    }
    if has_error {
        push(ev, "cleanup".into());
    }
    if loaded {
        land.land_flags |= 8;
    } else {
        land.land_flags &= !8u32;
    }
    true
}
