pub fn g00a42070_fn_0(env: &mut Env, param_1: f32, param_2: f32, param_3: f32, param_4: f32, param_5: f32) -> f32 {
    let mut fTerm1: f32 = 0.0;
    let mut fTerm2: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add((param_2 as f64), env.x87_mul(env.x87_add(env.x87_mul(env.x87_add(env.x87_mul((param_1 as f64), (fTerm1 as f64)), (fTerm2 as f64)), (param_1 as f64)), (param_3 as f64)), (param_1 as f64))) as f32);
    __pc = 0;
    }
    2 => {
    fTerm2 = (env.x87_sub(env.x87_mul(env.x87_sub((param_4 as f64), (param_2 as f64)), (3.0f32 as f64)), env.x87_add(env.x87_mul((param_3 as f64), (2.0f32 as f64)), (param_5 as f64))) as f32);
    __pc = 1;
    }
    3 => {
    fTerm1 = (env.x87_sub(env.x87_add((param_5 as f64), (param_3 as f64)), env.x87_mul(env.x87_sub((param_4 as f64), (param_2 as f64)), (2.0f32 as f64))) as f32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
