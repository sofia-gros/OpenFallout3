pub fn g00798350_m_FUN_00798350_0(env: &mut Env, this_: u32) -> f32 {
    let mut t: f64 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((if ((t as f64) > (1000.0f64 as f64)) { 1000.0f64 } else { t }) as f32);
    __pc = 0;
    }
    2 => {
    t = env.x87_sub((env.g::<f32>(25) as f64), (env.fix::<f32>(this_ + 0) as f64));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
