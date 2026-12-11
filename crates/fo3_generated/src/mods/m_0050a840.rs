pub fn g0050a840_m_Find_1(env: &mut Env, this_: u32, value: u32) -> i32 {
    let mut index: i32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 10;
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
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    index = ((index) + 1);
    __pc = 2;
    }
    4 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    5 => {
    return index;
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(node + 0) == value) { 5 } else { 4 };
    }
    7 => {
    return index;
    __pc = 6;
    }
    8 => {
    __pc = if ((!(env.fix::<u32>(node + 4) != PTR_NULL)) && (!(env.fix::<u32>(node + 0) != PTR_NULL))) { 7 } else { 6 };
    }
    9 => {
    node = this_;
    __pc = 2;
    }
    10 => {
    index = 0;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0050a840_m_FUN_0050a840_0(env: &mut Env, this_: u32, value: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g0050a840_m_Find_1(env, (this_ + 24), value);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
