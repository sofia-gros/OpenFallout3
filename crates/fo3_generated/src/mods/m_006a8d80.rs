pub fn g006a8d80_m_IsFlag5_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 8) as u32) >> ((5) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006a8d80_m_FUN_006a8d80_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i32>(this_ + 164) as i32) == (2 as i32)) || g006a8d80_m_IsFlag5_1(env, this_)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
