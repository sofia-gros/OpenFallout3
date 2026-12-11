pub fn g00a30cc0_m_Equals_0(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut a: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u8>(this_ + 13) as u8) == (env.fix::<u8>(other + 13) as u8))) as u8);
    __pc = 0;
    }
    2 => {
    return ((false) as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((((a != 0) && (env.fix::<u32>(other + 4) == 0)) || ((env.fix::<u32>(this_ + 4) == 0) && (env.fix::<u32>(other + 4) != 0))) || (((a != 0) && (env.fix::<u32>(other + 4) != 0)) && (!g00a30cc0_vdisp_1(env, a, (env.fix::<u32>(other + 4) as u32))))) { 2 } else { 1 };
    }
    4 => {
    a = env.fix::<u32>(this_ + 4);
    __pc = 3;
    }
    5 => {
    return ((false) as u8);
    __pc = 4;
    }
    6 => {
    __pc = if ((((env.fix::<u32>(this_ + 0) != 0) && (env.fix::<u32>(other + 0) == 0)) || ((env.fix::<u32>(this_ + 0) == 0) && (env.fix::<u32>(other + 0) != 0))) || (((env.fix::<u32>(this_ + 0) != 0) && (env.fix::<u32>(other + 0) != 0)) && (!g00a30cc0_vdisp_1(env, env.fix::<u32>(this_ + 0), (env.fix::<u32>(other + 0) as u32))))) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a30cc0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
