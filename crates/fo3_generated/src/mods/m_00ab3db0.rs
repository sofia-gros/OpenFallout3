pub fn g00ab3db0_m_FUN_00ab3db0_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 64) + ((index as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
