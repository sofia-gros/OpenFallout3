// 0x00569d60: scaled segment query.
pub const SEGMENT_SCALE: f64 = 0.1428767293691635;
pub fn segment_query(
    c: f32,
    chain_present: bool,
    p_present: bool,
    a: [f32; 3],
    b: [f32; 3],
    field_target: &mut Option<f32>,
    counter: &mut i32,
    f04: &mut f32,
    call: &mut dyn FnMut([f32; 3], [f32; 3], &mut i32),
    events: &mut Vec<String>,
) -> i32 {
    if c != 0.0 && chain_present {
        *field_target = Some((c as f64 * SEGMENT_SCALE) as f32);
    }
    events.push("init:39:157462:0".into());
    *f04 = 3.40282e38;
    *counter = 0;
    if p_present {
        let sa = [
            (a[0] as f64 * SEGMENT_SCALE) as f32,
            (a[1] as f64 * SEGMENT_SCALE) as f32,
            (a[2] as f64 * SEGMENT_SCALE) as f32,
        ];
        let sb = [
            (b[0] as f64 * SEGMENT_SCALE) as f32,
            (b[1] as f64 * SEGMENT_SCALE) as f32,
            (b[2] as f64 * SEGMENT_SCALE) as f32,
        ];
        call(sa, sb, counter);
    }
    *counter
}
