pub fn g00773090_m_FUN_00773090_0(env: &mut Env, this_: u32, x: i32) -> i8 {
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 6 } else { 1 };
    }
    4 => {
    return env.fix::<i8>(it + 4);
    __pc = 2;
    }
    5 => {
    __pc = if ((it != PTR_NULL) && ((env.fix::<i32>(it + 0) as i32) == (x as i32))) { 4 } else { 2 };
    }
    6 => {
    it = env.fix::<u32>(n + 0);
    __pc = 5;
    }
    7 => {
    n = (this_ + 1972);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
