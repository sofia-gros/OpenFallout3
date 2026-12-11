pub fn g004d4690_m_GetChild_1(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 160) + ((index as u32) * 4));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((index as u32) >= (env.fix::<u16>(this_ + 166) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g004d4690_m_FUN_004d4690_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g004d4690_m_GetChild_1(env, this_, (0 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
