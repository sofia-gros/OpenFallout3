pub fn g00564270_m_GetAt_1(env: &mut Env, this_: u32, i: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((i as u32) < (env.fix::<u32>(this_ + 16) as u32)) { env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4)) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00564270_m_Head_2(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 44);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00564270_m_FUN_00564270_0(env: &mut Env, this_: u32, value: u32) -> u32 {
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 15;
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
    __pc = 3;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 14 } else { 1 };
    }
    4 => {
    i = ((i) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as u32) < (count as u32)) { 7 } else { 2 };
    }
    6 => {
    return item;
    __pc = 4;
    }
    7 => {
    __pc = if (g00564270_m_GetAt_1(env, item, i) == value) { 6 } else { 4 };
    }
    8 => {
    i = (0 as u32);
    __pc = 5;
    }
    9 => {
    __pc = if (count != 0) { 8 } else { 2 };
    }
    10 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 9;
    }
    11 => {
    count = env.fix::<u32>(item + 16);
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    __pc = if (!(item != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    item = env.fix::<u32>(node + 0);
    __pc = 13;
    }
    15 => {
    node = g00564270_m_Head_2(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
