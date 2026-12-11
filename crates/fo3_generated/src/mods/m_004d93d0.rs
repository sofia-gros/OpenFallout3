pub fn g004d93d0_m_FUN_004d93d0_0(env: &mut Env, this_: u32) -> i32 {
    let mut p: u32 = 0;
    let mut m: u32 = 0;
    let mut __pc: u32 = 6;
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
    return env.fix::<i32>(env.fix::<u32>(m + 160) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if (m != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    m = env.fix::<u32>(p + 0);
    __pc = 3;
    }
    5 => {
    __pc = if (p != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    p = env.fix::<u32>(this_ + 196);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
