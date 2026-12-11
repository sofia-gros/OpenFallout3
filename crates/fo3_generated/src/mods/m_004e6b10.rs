pub fn g004e6b10_m_FUN_004e6b10_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((env.fix::<u32>(this_ + 8) as u32) & (1024 as u32)) != 0) { true } else { false });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
