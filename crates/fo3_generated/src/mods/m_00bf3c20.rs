pub fn g00bf3c20_m_FUN_00bf3c20_0(env: &mut Env, this_: u32, n: i32) -> i32 {
    let mut p: u32 = 0;
    let mut i: i32 = 0;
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
    return env.fix::<i32>(p + 0);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) < (n as i32)) { 8 } else { 3 };
    }
    6 => {
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 4;
    }
    7 => {
    __pc = 3;
    }
    8 => {
    __pc = if (!(p != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    i = 0;
    __pc = 5;
    }
    10 => {
    p = (this_ + 32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
