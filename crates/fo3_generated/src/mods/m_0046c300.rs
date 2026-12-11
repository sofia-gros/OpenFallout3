pub fn g0046c300_m_SqrLength_1(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0046c300_fn_0(env: &mut Env, self_: u32, arg1: i32, p: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_mul((env.fix::<f32>(self_ + 24) as f64), (env.fix::<f32>(self_ + 24) as f64)) > (g0046c300_m_SqrLength_1(env, p) as f64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
