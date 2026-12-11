pub fn g0055cbd0_m_Head_1(env: &mut Env, this_: u32) -> u32 {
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

pub fn g0055cbd0_m_FUN_0055cbd0_0(env: &mut Env, this_: u32, key: u8) -> u32 {
    let mut node: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 7;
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
    __pc = if (node != PTR_NULL) { 6 } else { 1 };
    }
    4 => {
    return entry;
    __pc = 2;
    }
    5 => {
    __pc = if ((entry != PTR_NULL) && ((env.fix::<u8>(entry + 0) as u8) == (key as u8))) { 4 } else { 2 };
    }
    6 => {
    entry = env.fix::<u32>(node + 0);
    __pc = 5;
    }
    7 => {
    node = g0055cbd0_m_Head_1(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
