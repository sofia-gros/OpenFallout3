pub fn g0055f5e0_m_FUN_0055f5e0_0(env: &mut Env, this_: u32, key: i32) -> u32 {
    let mut n: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    __pc = if ((n != PTR_NULL) && (env.fix::<u32>(n + 0) != PTR_NULL)) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 2;
    }
    4 => {
    return env.fix::<u32>(n + 0);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(n + 0) + 12) as i32) == (key as i32)) { 4 } else { 3 };
    }
    6 => {
    n = (this_ + 140);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
