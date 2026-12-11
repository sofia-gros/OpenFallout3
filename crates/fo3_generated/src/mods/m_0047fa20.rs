pub fn g0047fa20_m_FUN_0047fa20_0(env: &mut Env, this_: u32, key: i32, index: i32) -> u32 {
    let mut node: u32 = 0;
    let mut group: u32 = 0;
    let mut next: u32 = 0;
    let mut inner: u32 = 0;
    let mut i: i32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 20;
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
    __pc = if (node != PTR_NULL) { 16 } else { 1 };
    }
    3 => {
    let __t1 = next;
    node = __t1;
    __pc = 2;
    }
    4 => {
    return (0 as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (inner != PTR_NULL) { 10 } else { 4 };
    }
    6 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 5;
    }
    7 => {
    let __t3 = env.fix::<u32>(inner + 4);
    inner = __t3;
    __pc = 6;
    }
    8 => {
    return item;
    __pc = 7;
    }
    9 => {
    __pc = if ((i as i32) == (index as i32)) { 8 } else { 7 };
    }
    10 => {
    item = env.fix::<u32>(inner + 0);
    __pc = 9;
    }
    11 => {
    __pc = if (inner != PTR_NULL) { 10 } else { 4 };
    }
    12 => {
    i = 0;
    __pc = 11;
    }
    13 => {
    inner = env.fix::<u32>(group + 0);
    __pc = 12;
    }
    14 => {
    __pc = if ((group != PTR_NULL) && ((env.fix::<i32>(group + 8) as i32) == (key as i32))) { 13 } else { 3 };
    }
    15 => {
    next = env.fix::<u32>(node + 4);
    __pc = 14;
    }
    16 => {
    group = env.fix::<u32>(node + 0);
    __pc = 15;
    }
    17 => {
    __pc = if (node != PTR_NULL) { 16 } else { 1 };
    }
    18 => {
    node = env.fix::<u32>(this_ + 0);
    __pc = 17;
    }
    19 => {
    return (0 as u32);
    __pc = 18;
    }
    20 => {
    __pc = if (((key as i32) == (0 as i32)) || ((index as i32) == ((-1) as i32))) { 19 } else { 18 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
