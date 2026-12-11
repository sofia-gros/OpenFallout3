pub fn g004c8f20_m_FUN_004d3450_1(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004c8f20_m_FUN_004c8f20_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 5;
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
    return g004c8f20_m_FUN_004d3450_1(env, env.fix::<u32>(this_ + 32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 40) + 156);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 40) != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
