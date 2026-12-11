pub fn g006c83c0_m_FUN_006c83c0_0(env: &mut Env, this_: u32, skip: i8) -> i32 {
    let mut n: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if ((!(p != PTR_NULL)) || (!(env.fix::<i32>(p + 0) != 0))) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 0);
    __pc = 3;
    }
    5 => {
    let __t1 = env.fix::<u32>(n + 4);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 4;
    }
    6 => {
    return 0;
    __pc = 5;
    }
    7 => {
    __pc = if (!(n != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    __pc = if (skip != 0) { 7 } else { 4 };
    }
    9 => {
    let __t2 = n;
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 8;
    }
    10 => {
    n = env.fix::<u32>(this_ + 4);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
