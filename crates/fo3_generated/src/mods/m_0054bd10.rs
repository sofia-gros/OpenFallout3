pub fn g0054bd10_m_FUN_0054bd10_0(env: &mut Env, this_: u32) -> f32 {
    let mut square: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((square as f64)).sqrt() as f32);
    __pc = 0;
    }
    2 => {
    square = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(this_ + 28) as f64)), env.x87_mul((env.fix::<f32>(this_ + 32) as f64), (env.fix::<f32>(this_ + 32) as f64))), env.x87_mul((env.fix::<f32>(this_ + 36) as f64), (env.fix::<f32>(this_ + 36) as f64))) as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
