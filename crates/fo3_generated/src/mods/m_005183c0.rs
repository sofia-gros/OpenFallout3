pub fn g005183c0_m_Find_1(env: &mut Env, this_: u32, key: i32) -> u32 {
    let mut node: u32 = 0;
    let mut found: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    __pc = if (node != PTR_NULL) { 10 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = item;
    found = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(item + 0) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    return item;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<i32>(item + 0) as i32) == (key as i32)) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (!(item != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    item = env.fix::<u32>(node + 0);
    __pc = 9;
    }
    11 => {
    found = (0 as u32);
    __pc = 2;
    }
    12 => {
    return (0 as u32);
    __pc = 11;
    }
    13 => {
    __pc = if (!(node != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    node = env.fix::<u32>(this_ + 8);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g005183c0_m_FUN_005183c0_0(env: &mut Env, this_: u32, key: i32, flags: u32) -> bool {
    let mut result: bool = false;
    let mut node: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let _ = entry;
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    result = __t1;
    __pc = 1;
    }
    4 => {
    let __t2 = ((env.fix::<u32>(entry + 4) as u32) | (flags as u32));
    env.set_fix::<u32>(entry + 4, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (entry != PTR_NULL) { 2 } else { 4 };
    }
    6 => {
    entry = g005183c0_m_Find_1(env, this_, 0);
    __pc = 5;
    }
    7 => {
    let _ = entry;
    __pc = 6;
    }
    8 => {
    let __t3 = true;
    result = __t3;
    __pc = 6;
    }
    9 => {
    let __t4 = ((env.fix::<u32>(entry + 4) as u32) | (flags as u32));
    env.set_fix::<u32>(entry + 4, __t4);
    __pc = 8;
    }
    10 => {
    __pc = if (entry != PTR_NULL) { 7 } else { 9 };
    }
    11 => {
    entry = g005183c0_m_Find_1(env, this_, key);
    __pc = 10;
    }
    12 => {
    return result;
    __pc = 11;
    }
    13 => {
    __pc = if (!(node != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    node = env.fix::<u32>(this_ + 8);
    __pc = 13;
    }
    15 => {
    result = false;
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return false;
}
