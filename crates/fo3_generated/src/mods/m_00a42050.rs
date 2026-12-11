pub fn g00a42050_fn_0(env: &mut Env, afT: f32, afFrom: f32, afTo: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_mul((afFrom as f64), env.x87_sub((1.0f32 as f64), (afT as f64))), env.x87_mul((afTo as f64), (afT as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
