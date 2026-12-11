pub fn g004e6ad0_m_FlagBit15_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 8) as u32) >> ((15) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g004e6ad0_m_FUN_004e6ad0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 28) != PTR_NULL) && g004e6ad0_m_FlagBit15_1(env, env.fix::<u32>(this_ + 28))) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if (((env.fix::<u32>(this_ + 8) as u32) & (32768 as u32)) != 0) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
