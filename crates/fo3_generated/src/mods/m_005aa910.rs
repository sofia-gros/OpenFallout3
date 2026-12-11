pub fn g005aa910_m_Value_2(env: &mut Env, this_: u32, kind: u8) -> i32 {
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

pub fn g005aa910_m_Common_3(env: &mut Env, this_: u32) -> i32 {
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

pub fn g005aa910_m_FUN_005acf30_1(env: &mut Env, this_: u32, other: u32) -> bool {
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
    __pc = if ((g005aa910_m_Value_2(env, this_, (5 as u8)) as i32) != (g005aa910_m_Value_2(env, other, (5 as u8)) as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((g005aa910_m_Value_2(env, this_, (4 as u8)) as i32) != (g005aa910_m_Value_2(env, other, (4 as u8)) as i32)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((g005aa910_m_Value_2(env, this_, (1 as u8)) as i32) != (g005aa910_m_Value_2(env, other, (1 as u8)) as i32)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if ((g005aa910_m_Value_2(env, this_, (0 as u8)) as i32) != (g005aa910_m_Value_2(env, other, (0 as u8)) as i32)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((g005aa910_m_Common_3(env, this_) as i32) != (g005aa910_m_Common_3(env, other) as i32)) { 10 } else { 9 };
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

pub fn g005aa910_m_FUN_005aa910_0(env: &mut Env, this_: u32, data: u32) -> bool {
    let mut r: u32 = 0;
    let mut different: bool = false;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return different;
    __pc = 0;
    }
    2 => {
    different = ((env.fix::<i32>(this_ + 8) as i32) != (env.fix::<i32>(r + 8) as i32));
    __pc = 1;
    }
    3 => {
    return true;
    __pc = 2;
    }
    4 => {
    __pc = if g005aa910_m_FUN_005acf30_1(env, env.fix::<u32>(this_ + 4), (env.fix::<u32>(r + 4) as u32)) { 3 } else { 2 };
    }
    5 => {
    return true;
    __pc = 2;
    }
    6 => {
    __pc = if (env.fix::<u32>(r + 4) != PTR_NULL) { 5 } else { 2 };
    }
    7 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 4 } else { 6 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if (!(r != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    r = (data as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return false;
}
