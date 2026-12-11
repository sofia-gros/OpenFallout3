pub fn g007566c0_m_FUN_007566c0_0(env: &mut Env, this_: u32, a: i32, b: i32, c: i8) -> i8 {
    let mut found: i8 = 0;
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 8 } else { 1 };
    }
    4 => {
    let __t1 = (1 as i8);
    found = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((((env.fix::<i8>(it + 12) as i8) == (c as i8)) && ((env.fix::<i32>(it + 0) as i32) == (a as i32))) && ((b as i32) == (env.fix::<i32>(it + 4) as i32))) { 4 } else { 2 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if ((!(it != PTR_NULL)) || (found != 0)) { 6 } else { 5 };
    }
    8 => {
    it = env.fix::<u32>(n + 0);
    __pc = 7;
    }
    9 => {
    n = env.fix::<u32>(this_ + 560);
    __pc = 3;
    }
    10 => {
    found = (0 as i8);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
