pub fn g0055f610_m_Head_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 168);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0055f610_m_FUN_0055f610_0(env: &mut Env, this_: u32, id: u32) -> u32 {
    let mut node: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 7 } else { 1 };
    }
    4 => {
    return env.fix::<u32>(node + 0);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u32>(env.fix::<u32>(node + 0) + 12) as u32) == (id as u32)) { 4 } else { 2 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(env.fix::<u32>(node + 0) != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    node = g0055f610_m_Head_1(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
