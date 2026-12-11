pub fn g0073bb90_m_FUN_0073bb90_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<f32>(this_ + 1072) as f64) > (env.fix::<f32>(this_ + 564) as f64)) { env.fix::<f32>(this_ + 1072) } else { env.fix::<f32>(this_ + 564) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
