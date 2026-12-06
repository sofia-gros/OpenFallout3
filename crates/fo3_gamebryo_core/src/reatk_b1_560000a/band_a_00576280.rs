// 0x00576280: sky/weather per-frame update (accumulation core).
pub struct WeatherView {
    pub count: i32,
    pub opacities: [u8; 4],
}
impl WeatherView {
    pub fn opacity(&self, i: i32) -> u8 {
        let mut value = 0x33u8;
        if self.count > 0 {
            let mut idx = i;
            if idx >= self.count {
                idx = 0;
            }
            value = self.opacities[idx as usize];
        }
        value
    }
}
pub fn sky_accumulate(
    count: u16,
    sources_present: &[bool],
    material_opacity_max: f32,
    current: Option<&WeatherView>,
    previous: Option<&WeatherView>,
    mode: i32,
    scale: f32,
    blend: f32,
    delta: f32,
    accum: &mut [f32; 4],
) -> bool {
    let current = match current {
        None => return false,
        Some(c) => c,
    };
    for i in 0..count {
        if !sources_present[i as usize] {
            return false;
        }
    }
    if mode == 3 || mode == 2 {
        for i in 0..count {
            let mut value = (material_opacity_max as f64
                * (current.opacity(i as i32) as f64 * 0.003921568859368563))
                as f32;
            if let Some(prev) = previous {
                value *= blend;
                let prev_lerp = (material_opacity_max as f64
                    * (prev.opacity(i as i32) as f64 * 0.003921568859368563))
                    as f32;
                value += prev_lerp * (1.0f32 - blend);
            }
            value *= scale * delta;
            if i < 4 {
                accum[i as usize] += value;
            }
        }
    }
    true
}
