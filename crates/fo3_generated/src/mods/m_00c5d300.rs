pub fn g00c5d300_fn_0(env: &mut Env, afFactor: f32, afStart: f32, afEnd: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_mul((afFactor as f64), env.x87_sub((afEnd as f64), (afStart as f64))), (afStart as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
