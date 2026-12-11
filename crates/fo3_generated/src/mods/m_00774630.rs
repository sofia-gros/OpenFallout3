pub fn g00774630_m_FUN_00774630_0(env: &mut Env, this_: u32, x: i32) -> i32 {
    let mut n: u32 = 0;
    let mut __pc: u32 = 7;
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
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i32>(n + 0) as i32) == (x as i32)) { 4 } else { 2 };
    }
    6 => {
    n = (this_ + 1392);
    __pc = 3;
    }
    7 => {
    __pc = if (x != 0) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
