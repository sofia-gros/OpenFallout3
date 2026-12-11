pub fn g00a2d4a0_m_ForwardAndSyncState_0(env: &mut Env, this_: u32, first: u32, second: u32) -> u8 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u8>(env.fix::<u32>(this_ + 8) + 4);
    env.set_fix::<u8>(this_ + 4, __t1);
    return __t1;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a2d4a0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> u8 {
    let __v = env.fix::<u32>(obj);

    0
}
