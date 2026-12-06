// 0x0057bac0: sky near/far clip values with water, provider and fallback paths.
pub struct ClipInputs {
    pub water_flags: (bool, bool),
    pub has_water: bool,
    pub player_z: f32,
    pub cell_height: f32,
    pub water_level_global: f32,
    pub water_rate: f32,
    pub water_samples: ([u32; 4], [f32; 4]),
    pub water_pair: (f32, f32),
    pub first_present: bool,
    pub mode: i32,
    pub time: f32,
    pub phase_times: (f32, f32, f32, f32), // a, b, c, d from seams
    pub first_vals: [f32; 6],
    pub second_vals: Option<[f32; 6]>,
    pub amount: f32,
    pub provider: Option<(f32, f32, f32)>, // far, near, fog
    pub ratio_const: f32,
    pub tail_enabled: bool, // canon: tail runs when the global flag is clear
    pub camera_height: f32,
    pub fog_q: f32,
    pub child_count: usize,
}
pub struct ClipOutputs {
    pub near: f32,
    pub far: f32,
    pub fog: f32,
    pub visible: Option<bool>,
    pub visible_targets: usize,
    pub water_color: Option<[f32; 3]>,
}

pub fn compute_clip(
    inp: &ClipInputs,
    blend: &dyn Fn([u32; 4], [f32; 4]) -> [f32; 3],
) -> ClipOutputs {
    let mut out = ClipOutputs { near: 0.0, far: 0.0, fog: 0.0, visible: None, visible_targets: 0, water_color: None };
    if inp.water_flags.0 || inp.water_flags.1 {
        let z = inp.player_z;
        if inp.has_water && (inp.water_flags.1 || z < inp.cell_height) {
            out.near = inp.water_pair.0;
            out.far = inp.water_pair.1;
            out.fog = 1.0;
            let mut level = inp.water_level_global;
            if z < inp.cell_height {
                level = inp.cell_height;
            }
            let mut t = (level - z) * inp.water_rate;
            if t > 1.0 {
                t = 1.0;
            }
            let (samples, _) = inp.water_samples;
            let weights = [1.0 - t, t, 0.0, 0.0];
            out.water_color = Some(blend(samples, weights));
            if inp.mode == 3 || inp.mode == 2 {
                let on = t > 0.5;
                out.visible = Some(on);
                out.visible_targets = inp.child_count + 4;
            }
            return out;
        }
    }
    if inp.first_present && (inp.mode == 3 || inp.mode == 2) {
        let (a, b, c, d) = inp.phase_times;
        let time = inp.time;
        let f = if a < time && time < b {
            (time - a) / (b - a)
        } else if time >= b && time <= c {
            1.0
        } else if time > c && time < d {
            (d - time) / (d - c)
        } else {
            0.0
        };
        let g = 1.0 - f;
        let v = &inp.first_vals;
        out.near = v[2] * g + v[0] * f;
        out.far = v[3] * g + v[1] * f;
        out.fog = v[5] * g + v[4] * f;
        if let Some(s) = &inp.second_vals {
            let amt = inp.amount;
            out.near = out.near * amt + (1.0 - amt) * (s[2] * g + s[0] * f);
            out.far = out.far * amt + (1.0 - amt) * (s[3] * g + s[1] * f);
            out.fog = out.fog * amt + (1.0 - amt) * (s[5] * g + s[4] * f);
        }
    } else if inp.mode == 1 {
        match inp.provider {
            Some((far0, near0, fog0)) => {
                let mut v = far0;
                if v <= 0.0 || v > 163840.0 {
                    v = 163840.0;
                }
                let mut w = near0;
                if w <= 0.0 || v < w {
                    w = v * inp.ratio_const;
                }
                out.near = w;
                out.far = v;
                out.fog = fog0;
            }
            None => {
                out.near = 163840.0;
                out.far = 163840.0;
                out.fog = 1.0;
            }
        }
    } else {
        out.near = 163840.0;
        out.far = 163840.0;
        out.fog = 1.0;
    }
    if inp.tail_enabled {
        let s = inp.camera_height;
        let q = inp.fog_q;
        let r = (out.far - s) / (out.far - q);
        out.near = out.near - (out.near - q) * r;
        out.far = s;
        if out.near > s {
            out.near = s;
        }
    }
    out
}
