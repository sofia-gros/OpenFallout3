pub fn g0047cda0_m_FUN_0047cda0_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u16>(this_ + 376) as f64) / (100.0f64 as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
