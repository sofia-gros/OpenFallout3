pub fn g00636fb0_m_Head_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 4);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00636fb0_m_FUN_00636fb0_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut node: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 12;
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
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    return env.fix::<u32>(env.fix::<u32>(node + 0) + 4);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(entry + 0) as u32) == (key as u32)) { 4 } else { 3 };
    }
    6 => {
    return (0 as u32);
    __pc = 5;
    }
    7 => {
    __pc = if (!(entry != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    entry = env.fix::<u32>(node + 0);
    __pc = 7;
    }
    9 => {
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    node = g00636fb0_m_Head_1(env, this_);
    __pc = 9;
    }
    11 => {
    return (0 as u32);
    __pc = 10;
    }
    12 => {
    __pc = if ((!(key != 0)) || (!(this_ != PTR_NULL))) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
