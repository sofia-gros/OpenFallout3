// 0x0057b700: sky color table update.
pub type Rgb = [f32; 3];
pub struct SkyColors {
    pub colors: [Rgb; 10],
    pub saved: Rgb,
    pub aux: Vec<Rgb>,
}
pub struct WeatherColors {
    pub colors: [[u32; 2]; 10], // packed samples per index at (first, second) columns pre-resolved by seam caller
}

pub fn update_sky_colors(
    mode: i32,
    provider_present: bool,
    saved_global: Rgb,
    amount: f32,
    const_a: f32,
    const_b: f32,
    first: Option<&dyn Fn(usize) -> ([u32; 4], [f32; 4])>,
    other_present: bool,
    provider_fill: &mut dyn FnMut(usize) -> Rgb,
    blend: &dyn Fn([u32; 4], [f32; 4], f32) -> Rgb,
    sky: &mut SkyColors,
) {
    if mode == 0 {
        sky.colors[4] = [0.95, 0.85, 0.85];
        sky.colors[3] = [0.35, 0.35, 0.43];
        for c in sky.aux.iter_mut() {
            *c = [0.1, 0.1, 0.1];
        }
        sky.saved = saved_global;
        sky.colors[7] = sky.saved;
        sky.colors[1] = sky.saved;
        sky.colors[0] = sky.saved;
        sky.colors[5] = sky.saved;
        sky.colors[8] = sky.saved;
        return;
    }
    if mode == 1 && provider_present {
        sky.colors[4] = provider_fill(4);
        sky.colors[3] = provider_fill(3);
        sky.colors[1] = provider_fill(1);
        sky.colors[7] = sky.colors[1];
        sky.colors[0] = sky.colors[1];
        sky.colors[5] = sky.colors[1];
        sky.colors[8] = sky.colors[1];
        sky.saved = sky.colors[1];
        for c in sky.aux.iter_mut() {
            *c = sky.colors[1];
        }
        return;
    }
    let sample_of = first.expect("sample seam required in weather path");
    for i in 0..10 {
        let (samples, weights) = sample_of(i);
        let mut blend_amt = 0.0f32;
        if !other_present {
            if i == 4 {
                blend_amt = amount * const_a;
            } else if i == 3 {
                blend_amt = amount * const_b;
            }
        }
        sky.colors[i] = blend(samples, weights, blend_amt);
    }
    for i in 0..sky.aux.len() {
        let (samples, weights) = sample_of(100 + i);
        let blend_amt = if !other_present && i == 0 { amount } else { 0.0 };
        sky.aux[i] = blend(samples, weights, blend_amt);
    }
    sky.saved = sky.colors[4];
}
