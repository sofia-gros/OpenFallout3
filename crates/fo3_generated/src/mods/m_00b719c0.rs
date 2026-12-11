pub fn g00b719c0_fn_0(env: &mut Env, dA: f64, dB: f64) -> f64 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((dA as f64) < (dB as f64)) { dA } else { dB });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
