// 0x0057b1b0: weighted blend of four packed samples into an RGB color.
pub struct BlendInput {
    pub samples: [u32; 4],
    pub weights: [f32; 4],
}

pub fn blend_color(
    samples: &BlendInput,
    amount_in: f32,
    byte_scale: f64,
    ambient: Option<[u8; 3]>,
    normalize: &mut dyn FnMut(&mut [f32; 3]),
) -> [f32; 3] {
    let mut amount = amount_in;
    let mut r = 0.0f32;
    r += samples.weights[0] * (samples.samples[0] & 0xff) as f32;
    r += (samples.samples[1] & 0xff) as f32 * samples.weights[1];
    r += (samples.samples[2] & 0xff) as f32 * samples.weights[2];
    r += (samples.samples[3] & 0xff) as f32 * samples.weights[3];
    let mut out = [0.0f32; 3];
    out[0] = (r as f64 * byte_scale) as f32;
    let mut g = 0.0f32;
    g += ((samples.samples[0] >> 8) & 0xff) as f32 * samples.weights[0];
    g += ((samples.samples[1] >> 8) & 0xff) as f32 * samples.weights[1];
    g += ((samples.samples[2] >> 8) & 0xff) as f32 * samples.weights[2];
    g += ((samples.samples[3] >> 8) & 0xff) as f32 * samples.weights[3];
    out[1] = (g as f64 * byte_scale) as f32;
    let mut b = 0.0f32;
    b += ((samples.samples[0] >> 16) & 0xff) as f32 * samples.weights[0];
    b += ((samples.samples[1] >> 16) & 0xff) as f32 * samples.weights[1];
    b += ((samples.samples[2] >> 16) & 0xff) as f32 * samples.weights[2];
    b += ((samples.samples[3] >> 16) & 0xff) as f32 * samples.weights[3];
    let bk = (b as f64 * byte_scale) as f32;
    out[2] = bk;
    if 1.0f32 < amount {
        amount = 1.0;
    } else if amount > 0.0 {
    } else {
        normalize(&mut out);
        return out;
    }
    out[0] += amount;
    out[1] += amount;
    out[2] = bk + amount;
    match ambient {
        Some(amb) => {
            for c in 0..3 {
                let max_c = (amb[c] as f64 * byte_scale) as f32; // lerp(0,1,t) = t
                if out[c] > max_c {
                    out[c] = max_c;
                } else if out[c] < 0.0 {
                    out[c] = 0.0;
                }
            }
        }
        None => normalize(&mut out),
    }
    out
}
