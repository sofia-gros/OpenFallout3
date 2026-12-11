pub fn g004361d0_m_FUN_004361d0_0(env: &mut Env, this_: u32, key: i32) -> i16 {
    let mut p: u32 = 0;
    let mut n: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i16);
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 2;
    }
    4 => {
    return env.fix::<i16>(n + 4);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(n + 0) as i32) == (key as i32)) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(n != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    n = env.fix::<u32>(p + 0);
    __pc = 7;
    }
    9 => {
    __pc = if (p != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    p = (this_ + 156);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
