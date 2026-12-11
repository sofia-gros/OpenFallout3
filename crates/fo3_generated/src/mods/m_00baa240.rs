pub fn g00baa240_fn_0(env: &mut Env, n: u32) -> f32 {
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add((t as f64), env.x87_mul(env.x87_sub((1.0f32 as f64), (t as f64)), (env.fix::<f32>(n + 4) as f64))) as f32);
    __pc = 0;
    }
    2 => {
    t = g00baa240_fn_0(env, env.fix::<u32>(n + 0));
    __pc = 1;
    }
    3 => {
    return 0.0f32;
    __pc = 2;
    }
    4 => {
    __pc = if ((n == 0) || (env.fix::<u32>(n + 0) == 0)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
