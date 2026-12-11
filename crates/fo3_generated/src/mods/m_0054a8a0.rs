pub fn g0054a8a0_m_Flag18_1(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 52) as u32) >> ((18) as u32)) as u32) & (1 as u32)) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0054a8a0_m_Flag4_2(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 52) as u32) >> ((4) as u32)) as u32) & (1 as u32)) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0054a8a0_m_Flag0_3(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u32>(this_ + 52) as u32) & (1 as u32)) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0054a8a0_m_FUN_0054a8a0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u8>(this_ + 4) as i32) == (43 as i32)) && (g0054a8a0_m_Flag18_1(env, this_) != 0)) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((!(g0054a8a0_m_Flag4_2(env, this_) != 0)) && (!(g0054a8a0_m_Flag0_3(env, this_) != 0))) { 4 } else { 3 };
    }
    6 => {
    __pc = if ((env.fix::<u8>(this_ + 4) as i32) == (43 as i32)) { 5 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
