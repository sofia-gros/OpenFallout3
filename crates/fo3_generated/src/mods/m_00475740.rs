pub fn g00475740_fn_0(env: &mut Env, param_1: f32, param_2: f32, param_3: f32, param_4: f32, param_5: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_mul(env.x87_sub((param_2 as f64), (param_1 as f64)), env.x87_div(env.x87_sub((param_5 as f64), (param_3 as f64)), env.x87_sub((param_4 as f64), (param_3 as f64)))), (param_1 as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
