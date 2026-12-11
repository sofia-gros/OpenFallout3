pub fn g00cdeac0_m_FUN_00cdeac0_0(env: &mut Env, this_: u32, pOut: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pOut;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u8>(this_ + 162);
    env.set_fix::<u8>(pOut, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
