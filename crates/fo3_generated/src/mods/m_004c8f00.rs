pub fn g004c8f00_m_FUN_004d3430_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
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
    return env.fix::<u32>(env.fix::<u32>(this_ + 68) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004c8f00_m_FUN_004c8f00_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 5;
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
    return g004c8f00_m_FUN_004d3430_1(env, env.fix::<u32>(this_ + 32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 40) + 152);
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
