pub fn g004227d0_m_FUN_004227d0_0(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u16>(this_ + 14) as u16) != (env.fix::<u16>(other + 14) as u16))) as u8);
    __pc = 0;
    }
    2 => {
    return ((true) as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(this_ + 12) as u8) != (env.fix::<u8>(other + 12) as u8)) { 2 } else { 1 };
    }
    4 => {
    return ((true) as u8);
    __pc = 3;
    }
    5 => {
    __pc = if g004227d0_vdisp_1(env, this_, other) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004227d0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
