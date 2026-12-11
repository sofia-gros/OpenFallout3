pub fn g00432bd0_m_FUN_00432bd0_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64)), env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64)))).sqrt() as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
