pub fn g00d277f0_fn_0(env: &mut Env, a: u32) -> u32 {
    let mut p: u32 = 0;
    let mut n: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return p;
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<u16>(n + 0) as i32) >= (23 as i32)) { 4 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(n + 20);
    n = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = n;
    p = __t2;
    __pc = 3;
    }
    5 => {
    return p;
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<u16>(n + 0) as i32) < (23 as i32)) { 5 } else { 4 };
    }
    7 => {
    n = env.fix::<u32>(p + 20);
    __pc = 6;
    }
    8 => {
    return p;
    __pc = 7;
    }
    9 => {
    __pc = if (!(p != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    p = env.fix::<u32>(a + 16);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
