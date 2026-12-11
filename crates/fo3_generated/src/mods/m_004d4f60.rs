pub fn g004d4f60_m_FUN_004c0160_1(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(this_ + 60);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g004d4f60_m_FUN_004d4f60_0(env: &mut Env, this_: u32) -> f32 {
    let mut flags: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 68) + 36);
    __pc = 0;
    }
    2 => {
    return g004d4f60_m_FUN_004c0160_1(env, env.fix::<u32>(this_ + 216));
    __pc = 1;
    }
    3 => {
    __pc = if (((((flags as i32) & (1 as i32)) as i32) != (0 as i32)) && (env.fix::<u32>(this_ + 216) != 0)) { 2 } else { 1 };
    }
    4 => {
    flags = (((env.fix::<u32>(this_ + 220) as u32) >> ((8) as u32)) as u8);
    __pc = 3;
    }
    5 => {
    return 1.0f32;
    __pc = 4;
    }
    6 => {
    __pc = if (((((env.fix::<u8>((this_ as u32) + ((36 as u32) * 1)) as i32) & (1 as i32)) as i32) == (0 as i32)) || (env.fix::<u32>(this_ + 68) == 0)) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
