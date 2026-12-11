pub fn g005ab0d0_m_Value_2(env: &mut Env, this_: u32, kind: u8) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<u8>(this_ + 0) as u8) == (kind as u8)) { env.fix::<i32>(this_ + 8) } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005ab0d0_m_Common_3(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((env.fix::<u8>(this_ + 0) as i32) != (255 as i32)) && ((env.fix::<u8>(this_ + 0) as i32) != (1 as i32))) { env.fix::<i32>(this_ + 4) } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005ab0d0_m_FUN_005acf30_1(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 15;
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
    __pc = if ((g005ab0d0_m_Value_2(env, this_, (5 as u8)) as i32) != (g005ab0d0_m_Value_2(env, other, (5 as u8)) as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((g005ab0d0_m_Value_2(env, this_, (4 as u8)) as i32) != (g005ab0d0_m_Value_2(env, other, (4 as u8)) as i32)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((g005ab0d0_m_Value_2(env, this_, (1 as u8)) as i32) != (g005ab0d0_m_Value_2(env, other, (1 as u8)) as i32)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if ((g005ab0d0_m_Value_2(env, this_, (0 as u8)) as i32) != (g005ab0d0_m_Value_2(env, other, (0 as u8)) as i32)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((g005ab0d0_m_Common_3(env, this_) as i32) != (g005ab0d0_m_Common_3(env, other) as i32)) { 10 } else { 9 };
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<u8>(this_ + 0) as u8) != (env.fix::<u8>(other + 0) as u8)) { 12 } else { 11 };
    }
    14 => {
    return true;
    __pc = 13;
    }
    15 => {
    __pc = if (!(other != PTR_NULL)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005ab0d0_m_FUN_005ab0d0_0(env: &mut Env, this_: u32, value: u32) -> bool {
    let mut other: u32 = 0;
    let mut __pc: u32 = 9;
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
    __pc = if g005ab0d0_m_FUN_005acf30_1(env, env.fix::<u32>(this_ + 4), (env.fix::<u32>(other + 4) as u32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 1;
    }
    5 => {
    __pc = if (env.fix::<u32>(other + 4) != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 3 } else { 5 };
    }
    7 => {
    return true;
    __pc = 6;
    }
    8 => {
    __pc = if (!(other != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    other = (({ let __p = value; if __p == PTR_NULL { PTR_NULL } else { let __v = env.fix::<u32>(__p); if __v == 0x00dfeab0 { __p } else { PTR_NULL } } }) as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}
