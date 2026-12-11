pub fn g004d4f20_m_FUN_004c0150_1(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(this_ + 40);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g004d4f20_m_FUN_004d4f20_0(env: &mut Env, this_: u32) -> f32 {
    let mut bits: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 68) + 16);
    __pc = 1;
    }
    3 => {
    return g004d4f20_m_FUN_004c0150_1(env, env.fix::<u32>(this_ + 216));
    __pc = 2;
    }
    4 => {
    __pc = if (((((bits as u8) as i32) & (1 as i32)) != 0) && (env.fix::<u32>(this_ + 216) != PTR_NULL)) { 3 } else { 2 };
    }
    5 => {
    let __t1 = ((bits as u32) >> ((4) as u32));
    bits = __t1;
    __pc = 4;
    }
    6 => {
    bits = env.fix::<u32>(this_ + 220);
    __pc = 5;
    }
    7 => {
    __pc = if ((((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
