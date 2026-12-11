pub fn g0055ca80_m_Head_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 68);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0055ca80_m_FUN_0055ca80_0(env: &mut Env, this_: u32) -> () {
    let mut best: u8 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = best;
    env.set_fix::<u8>(this_ + 96, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((best as u8) > (env.fix::<u8>(this_ + 96) as u8)) { 1 } else { 0 };
    }
    3 => {
    let __t3 = env.fix::<u32>(node + 4);
    node = __t3;
    __pc = 4;
    }
    4 => {
    __pc = if ((node != PTR_NULL) && ((env.fix::<u32>(node + 4) != PTR_NULL) || (env.fix::<u32>(node + 0) != PTR_NULL))) { 6 } else { 2 };
    }
    5 => {
    let __t2 = env.fix::<u8>(env.fix::<u32>(node + 0) + 0);
    best = __t2;
    __pc = 3;
    }
    6 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(node + 0) + 1) != 0) && ((env.fix::<u8>(env.fix::<u32>(node + 0) + 0) as u8) > (best as u8))) { 5 } else { 3 };
    }
    7 => {
    node = g0055ca80_m_Head_1(env, this_);
    __pc = 4;
    }
    8 => {
    best = (0 as u8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
