pub fn g0047f9c0_m_FUN_0047f9c0_0(env: &mut Env, this_: u32, key: i32, item: u32) -> i32 {
    let mut node: u32 = 0;
    let mut group: u32 = 0;
    let mut index: i32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 14 } else { 2 };
    }
    4 => {
    return (-1);
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<u32>(it + 4);
    it = __t2;
    __pc = 6;
    }
    6 => {
    __pc = if (it != PTR_NULL) { 9 } else { 4 };
    }
    7 => {
    let __t1 = index;
    index = ((__t1) + 1);
    __pc = 5;
    }
    8 => {
    return index;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u32>(it + 0) != PTR_NULL) && (env.fix::<u32>(it + 0) == item)) { 8 } else { 7 };
    }
    10 => {
    it = env.fix::<u32>(group + 0);
    __pc = 6;
    }
    11 => {
    index = 0;
    __pc = 10;
    }
    12 => {
    __pc = if ((group != PTR_NULL) && ((env.fix::<i32>(group + 8) as i32) == (key as i32))) { 11 } else { 3 };
    }
    13 => {
    let __t3 = env.fix::<u32>(node + 4);
    node = __t3;
    __pc = 12;
    }
    14 => {
    group = env.fix::<u32>(node + 0);
    __pc = 13;
    }
    15 => {
    node = env.fix::<u32>(this_ + 0);
    __pc = 14;
    }
    16 => {
    __pc = if (((key != 0) && (item != PTR_NULL)) && (env.fix::<u32>(this_ + 0) != PTR_NULL)) { 15 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
