pub fn g004c8f80_m_FUN_004d3450_1(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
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
    return env.fix::<i32>(env.fix::<u32>(this_ + 68) + 4);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u32>(this_ + 36) as u32) & (1 as u32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004c8f80_m_FUN_004c8f80_0(env: &mut Env, this_: u32) -> f32 {
    let mut v: i32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((v as i32) << ((12) as u32)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>(env.fix::<u32>(this_ + 40) + 156);
    v = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = g004c8f80_m_FUN_004d3450_1(env, env.fix::<u32>(this_ + 32));
    v = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = 0;
    v = __t3;
    __pc = 1;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 3 } else { 4 };
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 40) != PTR_NULL) { 2 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
