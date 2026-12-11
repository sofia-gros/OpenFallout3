pub fn g00570fb0_m_Find_1(env: &mut Env, this_: u32, kind: u32) -> u32 {
    let mut node: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return node;
    __pc = 0;
    }
    2 => {
    __pc = if (node != PTR_NULL) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if ((env.fix::<u32>(node + 12) as u32) == (kind as u32)) { 4 } else { 3 };
    }
    6 => {
    node = env.fix::<u32>(this_ + 32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00570fb0_m_FUN_00570fb0_0(env: &mut Env, this_: u32, argument: u32, kind: u32) -> bool {
    let mut node: u32 = 0;
    let mut key: u32 = 0;
    let mut total: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (total as i32)) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((key as u32) == (env.fix::<u32>((env.fix::<u32>(node + 16) + ((i as u32) * 8)) + 0) as u32)) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    7 => {
    total = env.fix::<i32>(node + 20);
    __pc = 6;
    }
    8 => {
    key = env.fix::<u32>(argument + 12);
    __pc = 7;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if (!(node != PTR_NULL)) { 9 } else { 8 };
    }
    11 => {
    node = g00570fb0_m_Find_1(env, this_, kind);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return false;
}
