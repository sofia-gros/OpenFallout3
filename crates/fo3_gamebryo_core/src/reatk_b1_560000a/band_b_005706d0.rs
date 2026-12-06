// 0x005706d0: pick a point inside a loaded object's bound.
pub fn pick_bound_point(
    box_a: [f64; 3],
    box_b: [f64; 3],
    bound_scale: f64,
    min_seam: &dyn Fn(f32, f32) -> f32,
) -> [f32; 3] {
    let mut a = [0.0f32; 3];
    let mut b = [0.0f32; 3];
    for i in 0..3 {
        a[i] = (box_a[i] * bound_scale) as f32;
        b[i] = (box_b[i] * bound_scale) as f32;
    }
    let mut picked = [0.0f32; 3];
    for i in 0..3 {
        let p = b[i] * 0.55 + a[i] * 0.45;
        let q = b[i] * 0.45 + a[i] * 0.55;
        picked[i] = min_seam(q, p);
    }
    picked
}
