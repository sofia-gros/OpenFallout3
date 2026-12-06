//! 0x004c7dd0 (429 lines): blend two effect data sets by t and push the
//! results to the effect manager. Null data pointers fall back to the
//! shared default data set (modelled by the caller passing it in).
use crate::reatk_b1_4c0000d2::{push, Ev};

#[derive(Clone)]
pub struct EffectData {
    pub band: [[f32; 2]; 21],
    pub color1: [f32; 4],
    pub color2: [f32; 4],
    pub f4fc: f32,
    pub f514: f32,
    pub f574: f32,
    pub f58c: f32,
    pub f5a4: f32,
    pub f5bc: f32,
    pub f5d4: f32,
    pub f5ec: f32,
    pub f604: f32,
    pub f61c: f32,
    pub f634: f32,
    pub use_source_uv: bool,
    pub uv: [f32; 2],
    pub use_source_pos: bool,
    pub pos_flag: bool,
}

pub struct SourceInfo {
    pub context_token: i32,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn fmt4(c: [f32; 4]) -> String {
    format!("{},{},{},{}", c[0], c[1], c[2], c[3])
}

#[allow(clippy::too_many_arguments)]
pub fn blend_effects(
    t: f32,
    pa: &EffectData,
    pb: &EffectData,
    fc: f32,
    fd: f32,
    source_a: Option<(&SourceInfo, &str)>,
    source_b: Option<(&SourceInfo, &str)>,
    ev: &mut Ev,
) {
    let scale = lerp(fc, fd, t);
    for k in 0..21usize {
        let mut vals = [0.0f32; 2];
        for j in 0..2usize {
            let a2 = pa.band[k][j];
            let b2 = pb.band[k][j];
            vals[j] = a2 + (b2 - a2) * t;
        }
        if k <= 13 {
            push(ev, format!("send_band:1:{k}:{},{}:{}", vals[0], vals[1], scale));
        }
        if (k as u32).wrapping_sub(14) <= 2 {
            push(ev, format!("send_band:0:{}:{},{}:{}", k - 14, vals[0], vals[1], scale));
        }
        if (k as u32).wrapping_sub(17) <= 3 {
            push(ev, format!("send_band:3:{}:{},{}:{}", k - 17, vals[0], vals[1], scale));
        }
    }

    let mut color = [
        lerp(pa.color1[0], pb.color1[0], t),
        lerp(pa.color1[1], pb.color1[1], t),
        lerp(pa.color1[2], pb.color1[2], t),
        lerp(pa.color1[3], pb.color1[3], t),
    ];
    color[3] *= scale;
    if color[3] > 1.0 {
        color[3] = 1.0;
    } else if color[3] < 0.0 {
        color[3] = 0.0;
    }
    push(ev, format!("set_color1:{}", fmt4(color)));

    let mut color2 = [
        lerp(pa.color2[0], pb.color2[0], t),
        lerp(pa.color2[1], pb.color2[1], t),
        lerp(pa.color2[2], pb.color2[2], t),
        lerp(pa.color2[3], pb.color2[3], t),
    ];
    color2[3] *= scale;
    if color2[3] > 1.0 {
        color2[3] = 1.0;
    } else if color2[3] < 0.0 {
        color2[3] = 0.0;
    }
    push(ev, format!("set_color2:{}", fmt4(color2)));

    let f4fc = lerp(pa.f4fc, pb.f4fc, t);
    let f514 = lerp(pa.f514, pb.f514, t);
    let f574 = lerp(pa.f574, pb.f574, t);
    let f58c = lerp(pa.f58c, pb.f58c, t);
    let f5a4 = lerp(pa.f5a4, pb.f5a4, t);
    let f5bc = lerp(pa.f5bc, pb.f5bc, t);
    let f5d4 = lerp(pa.f5d4, pb.f5d4, t);
    let f5ec = lerp(pa.f5ec, pb.f5ec, t);
    let fa604 = pa.f604;
    let fb604 = pb.f604;
    let fa61c = pa.f61c;
    let fb61c = pb.f61c;
    let f634 = lerp(pa.f634, pb.f634, t);

    let mut v4fc = f4fc * scale;
    if v4fc > 7.0 {
        v4fc = 7.0;
    } else if v4fc < 0.0 {
        v4fc = 0.0;
    }
    push(ev, format!("set_f4fc:{v4fc}"));
    push(ev, format!("set_f514:{}", f514 * scale));

    let mut uva = [0.5f32, 0.5];
    let mut uvb = [0.5f32, 0.5];
    if pa.use_source_uv {
        if let Some((src, name)) = source_a {
            push(ev, format!("prepare:{name}"));
            push(ev, format!("uv_from_ctx:{}", src.context_token));
            uva = [src.context_token as f32, src.context_token as f32];
        }
    }
    if pb.use_source_uv {
        if let Some((src, _name)) = source_b {
            // Canon quirk, preserved: the second block prepares source A
            // again, but reads the context of source B.
            if let Some((_, name_a)) = source_a {
                push(ev, format!("prepare:{name_a}"));
            }
            push(ev, format!("uv_from_ctx:{}", src.context_token));
            uvb = [src.context_token as f32, src.context_token as f32];
        }
    }
    if !pa.use_source_uv {
        uva = pa.uv;
    }
    if !pb.use_source_uv {
        uvb = pb.uv;
    }
    let uv = [lerp(uva[0], uvb[0], t), lerp(uva[1], uvb[1], t)];
    push(ev, format!("set_uv:{},{},{},{},{}:{},{}", f574 * scale, f58c, f5a4, f5bc, f5d4, uv[0], uv[1]));

    let mut pa2 = [0.0f32, 0.0];
    let mut pb2 = [0.0f32, 0.0];
    if pa.use_source_pos {
        if let Some((src, name)) = source_a {
            push(ev, format!("prepare:{name}"));
            push(ev, format!("pos_from_ctx:{}", src.context_token));
            pa2 = [src.context_token as f32, src.context_token as f32];
        }
    }
    if pb.use_source_pos {
        if let Some((src, name)) = source_b {
            push(ev, format!("prepare:{name}"));
            push(ev, format!("pos_from_ctx:{}", src.context_token));
            pb2 = [src.context_token as f32, src.context_token as f32];
        }
    }
    if !pa.use_source_pos {
        pa2 = [fa604, fa61c];
    }
    if !pb.use_source_pos {
        pb2 = [fb604, fb61c];
    }
    let p = [lerp(pa2[0], pb2[0], t), lerp(pa2[1], pb2[1], t)];
    let flag = if t < 0.5 { pa.pos_flag } else { pb.pos_flag };
    push(ev, format!("set_pos:{},{},{},{},{}", f5ec * scale, flag as i32, 0.0, p[0], p[1]));
    push(ev, format!("set_f634:{f634}"));
}
