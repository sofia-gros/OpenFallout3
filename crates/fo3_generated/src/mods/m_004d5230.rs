pub fn g004d5230_m_FUN_004d5230_0(env: &mut Env, this_: u32) -> i32 {
    let mut ptr: u32 = 0;
    let mut result: i32 = 0;
    let mut __pc: u32 = 5;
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
    let __t1 = env.fix::<i32>(ptr);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (ptr != 0) { 2 } else { 1 };
    }
    4 => {
    result = 0;
    __pc = 3;
    }
    5 => {
    ptr = env.fix::<u32>(this_ + 196);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
