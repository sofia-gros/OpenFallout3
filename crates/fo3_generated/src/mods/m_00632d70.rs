pub fn g00632d70_m_Find_1(env: &mut Env, this_: u32, k: i32) -> i32 {
    let mut n: u32 = 0;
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
    __pc = if ((n != PTR_NULL) && (env.fix::<u32>(n + 0) != PTR_NULL)) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 2;
    }
    4 => {
    return env.fix::<i32>(env.fix::<u32>(n + 0) + 4);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(n + 0) + 0) as i32) == (k as i32)) { 4 } else { 3 };
    }
    6 => {
    n = (this_ + 4);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00632d70_m_FUN_00632d70_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00632d70_m_Find_1(env, this_, env.fix::<i32>(this_ + 16));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.fix::<i32>(this_ + 16) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
