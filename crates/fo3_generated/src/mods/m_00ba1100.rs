pub fn g00ba1100_m_FUN_00ba1100_0(env: &mut Env, this_: u32, o: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<f32>(this_ + 0) as f64) != (env.fix::<f32>(o + 0) as f64)) || ((env.fix::<f32>(this_ + 4) as f64) != (env.fix::<f32>(o + 4) as f64))) || ((env.fix::<f32>(this_ + 8) as f64) != (env.fix::<f32>(o + 8) as f64)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
