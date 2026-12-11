pub fn g00629ee0_m_Head_1(env: &mut Env, this_: u32) -> u32 {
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

pub fn g00629ee0_m_FUN_00629ee0_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 7;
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
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    result = ((result) + 1);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(node + 0) != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    node = g00629ee0_m_Head_1(env, this_);
    __pc = 3;
    }
    7 => {
    result = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
