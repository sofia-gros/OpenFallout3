//! Chunk payload handlers for 0x004d0b80 (normals / colors / heights).
use crate::reatk_b1_4c0000d2::m05::{HeightRecord, LandSeams, LandState};
use crate::reatk_b1_4c0000d2::{push, Ev};

pub fn apply_normals(
    land: &mut LandState,
    normals: &[[i8; 3]; 1089],
    seams: &mut LandSeams,
    ev: &mut Ev,
) {
    push(ev, "read_normals".into());
    let data = land.data.as_mut().unwrap();
    for q in 0..4usize {
        let row_base = (q / 2 * 33 + q % 2) * 16;
        let mut i = 0usize;
        let mut offset = 0usize;
        while offset < 0xd8c {
            let row_start = (i / 17) * 16 + row_base;
            let src = normals[row_start + i];
            let mut n = [
                (src[0] as f32 as f64 / 127.0) as f32,
                (src[1] as f32 as f64 / 127.0) as f32,
                (src[2] as f32 as f64 / 127.0) as f32,
            ];
            (seams.normalize)(&mut n);
            data.normals[q][offset / 12] = n;
            i += 1;
            offset += 12;
        }
    }
    push(ev, "normals_done".into());
}

pub fn apply_colors(land: &mut LandState, colors: &[[u8; 3]; 1089], ev: &mut Ev) {
    push(ev, "read_colors".into());
    let data = land.data.as_mut().unwrap();
    for q in 0..4usize {
        let row_base = (q / 2 * 33 + q % 2) * 16;
        let mut i = 0usize;
        let mut offset = 0usize;
        while offset < 0x1210 {
            let row_start = (i / 17) * 16 + row_base;
            let src = colors[row_start + i];
            data.colors[q][offset / 16] = [
                (src[0] as f64 / 255.0) as f32,
                (src[1] as f64 / 255.0) as f32,
                (src[2] as f64 / 255.0) as f32,
                1.0,
            ];
            i += 1;
            offset += 16;
        }
    }
    push(ev, "colors_done".into());
}

pub fn apply_heights(
    land: &mut LandState,
    rec: &HeightRecord,
    endian_swap: bool,
    seams: &mut LandSeams,
    heights: &mut [f32; 1089],
    ev: &mut Ev,
) {
    push(ev, "read_heights".into());
    let mut base_offset = rec.base_offset;
    if endian_swap {
        base_offset = f32::from_bits(crate::reatk_b1_4c0000d2::m05::swap32(base_offset.to_bits()));
    }
    let data = land.data.as_mut().unwrap();
    data.extents = (3.4028234663852886e38f32, -3.4028234663852886e38f32);
    let mut previous = base_offset;
    let mut idx = 0usize;
    loop {
        let h = rec.deltas[idx] as f32 + previous;
        heights[idx] = h;
        if (idx + 1) % 33 == 0 {
            previous = heights[idx - 32];
        } else {
            previous = h;
        }
        idx += 1;
        if idx >= 1089 {
            break;
        }
    }
    for q in 0..4usize {
        let base = (q / 2 * 33 + q % 2) * 16;
        let mut i = 0usize;
        let mut offset = 0usize;
        while offset < 0xd8c {
            let row = i / 17;
            let col = i - row * 17;
            let value = heights[base + row * 33 + col];
            let h = (seams.ftoi)(value);
            let z = (h * 8) as f32;
            let x = (col << 7) as f32 + land.tables_a8[q];
            let y = (row << 7) as f32 + land.tables_98[q];
            data.vertices[q][offset / 12] = [x, y, z];
            if z < data.extents.0 {
                data.extents.0 = z;
            } else if z > data.extents.1 {
                data.extents.1 = z;
            }
            i += 1;
            offset += 12;
        }
    }
    data.base_height = ((data.extents.1 as f64 + data.extents.0 as f64) * 0.5) as f32;
    let base_height = data.base_height;
    for q in 0..4usize {
        for v in data.vertices[q].iter_mut() {
            v[2] -= base_height;
        }
    }
    push(ev, "heights_done".into());
}
