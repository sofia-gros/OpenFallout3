pub fn g00cf8710_m_FUN_00cf8710_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<f32>(this_ + 24) as f64) == (env.fix::<f32>(this_ + 20) as f64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
