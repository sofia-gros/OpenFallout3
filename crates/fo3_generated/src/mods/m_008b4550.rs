pub fn g008b4550_m_FindLinkIndex_0(env: &mut Env, this_: u32, arName: u32) -> u16 {
    let mut us: u16 = 0;
    let mut inner: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u16>(8);
    __pc = 0;
    }
    2 => {
    us = ((us) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((us as u16) < (env.fix::<u16>((this_ as u32) + 56) as u16)) { 6 } else { 1 };
    }
    4 => {
    return us;
    __pc = 2;
    }
    5 => {
    __pc = if ((inner != PTR_NULL) && (env.fix::<u32>(inner + 8) == env.fix::<u32>(arName + 0))) { 4 } else { 2 };
    }
    6 => {
    inner = env.fix::<u32>(env.fix::<u32>(env.fix::<u32>((this_ as u32) + 60) + ((us as u32) * 4)) + 4);
    __pc = 5;
    }
    7 => {
    let __t1 = (0 as u16);
    us = __t1;
    __pc = 3;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
