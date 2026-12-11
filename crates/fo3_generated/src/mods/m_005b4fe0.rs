pub fn g005b4fe0_fn_0(env: &mut Env, value: f64, minimum: f32) -> f64 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((value as f64) > (minimum as f64)) { value } else { (minimum as f64) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
