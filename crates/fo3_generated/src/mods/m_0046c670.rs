pub fn g0046c670_m_FUN_0046c670_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(this_ + 28) as f64)), env.x87_mul((env.fix::<f32>(this_ + 24) as f64), (env.fix::<f32>(this_ + 24) as f64))), env.x87_mul((env.fix::<f32>(this_ + 32) as f64), (env.fix::<f32>(this_ + 32) as f64)))).sqrt() as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
