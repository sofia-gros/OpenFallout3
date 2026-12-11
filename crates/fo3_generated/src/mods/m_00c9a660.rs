pub fn g00c9a660_m_NotEqual_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut r: i32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (!((r as i8) != 0));
    __pc = 0;
    }
    2 => {
    r = (if ((((env.fix::<f32>(this_ + 0) as f64) == (env.fix::<f32>(other + 0) as f64)) && ((env.fix::<f32>(this_ + 4) as f64) == (env.fix::<f32>(other + 4) as f64))) && ((env.fix::<f32>(this_ + 8) as f64) == (env.fix::<f32>(other + 8) as f64))) { 1 } else { 0 });
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
