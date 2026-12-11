pub fn g00571be0_fn_0(env: &mut Env, value: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((value as f64) > (0.0f32 as f64)) { 1.0f32 } else { ((if ((value as f64) < (0.0f32 as f64)) { (-(1.0f32 as f64)) } else { (0.0f32 as f64) }) as f32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
