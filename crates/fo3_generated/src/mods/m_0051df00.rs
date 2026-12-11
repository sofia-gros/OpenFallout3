pub fn g0051df00_m_FUN_0051df00_0(env: &mut Env, this_: u32, index: u32) -> f64 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((if ((index as u32) < (env.fix::<u32>(this_ + 16) as u32)) { env.fix::<f32>(env.fix::<u32>(this_ + 12) + ((index as u32) * 4)) } else { 0.0f32 }) as f64);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
