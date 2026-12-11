pub fn g006c83f0_m_FUN_006c83f0_0(env: &mut Env, this_: u32, index: i32) -> i32 {
    let mut n: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(n + 0) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t1 = n;
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (n != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    i = ((i) + 1);
    let _ = ((i) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if (n != PTR_NULL) { 9 } else { 5 };
    }
    8 => {
    __pc = 5;
    }
    9 => {
    __pc = if ((i as i32) >= (index as i32)) { 8 } else { 6 };
    }
    10 => {
    let __t3 = env.fix::<u32>(n + 4);
    n = __t3;
    __pc = 7;
    }
    11 => {
    __pc = if (n != PTR_NULL) { 10 } else { 1 };
    }
    12 => {
    i = 0;
    __pc = 11;
    }
    13 => {
    n = env.fix::<u32>(this_ + 4);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0;
}
