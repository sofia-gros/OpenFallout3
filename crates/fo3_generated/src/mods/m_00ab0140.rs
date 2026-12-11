pub fn g00ab0140_m_FUN_00ab0140_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((if ((((env.fix::<f32>(this_ + 0) as f64) == (env.fix::<f32>(other + 0) as f64)) && ((env.fix::<f32>(this_ + 4) as f64) == (env.fix::<f32>(other + 4) as f64))) && ((env.fix::<f32>(this_ + 8) as f64) == (env.fix::<f32>(other + 8) as f64))) { 1 } else { 0 }) != 0) && ((env.fix::<u8>(this_ + 14) as u8) == (env.fix::<u8>(other + 14) as u8))) && ((env.fix::<u16>(this_ + 12) as u16) == (env.fix::<u16>(other + 12) as u16)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
