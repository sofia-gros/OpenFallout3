pub fn g007745e0_m_FUN_007745e0_0(env: &mut Env, this_: u32) -> i32 {
    let mut n: i32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return n;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    n = ((n) + 1);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<i32>(p + 0) != 0) { 4 } else { 2 };
    }
    6 => {
    p = (this_ + 1392);
    __pc = 3;
    }
    7 => {
    n = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
