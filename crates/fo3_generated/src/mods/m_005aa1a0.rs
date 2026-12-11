pub fn g005aa1a0_m_Value_2(env: &mut Env, this_: u32, kind: u8) -> i32 {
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

pub fn g005aa1a0_m_Common_3(env: &mut Env, this_: u32) -> i32 {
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

pub fn g005aa1a0_m_FUN_005acf30_1(env: &mut Env, this_: u32, other: u32) -> bool {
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
    __pc = if ((g005aa1a0_m_Value_2(env, this_, (5 as u8)) as i32) != (g005aa1a0_m_Value_2(env, other, (5 as u8)) as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((g005aa1a0_m_Value_2(env, this_, (4 as u8)) as i32) != (g005aa1a0_m_Value_2(env, other, (4 as u8)) as i32)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((g005aa1a0_m_Value_2(env, this_, (1 as u8)) as i32) != (g005aa1a0_m_Value_2(env, other, (1 as u8)) as i32)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if ((g005aa1a0_m_Value_2(env, this_, (0 as u8)) as i32) != (g005aa1a0_m_Value_2(env, other, (0 as u8)) as i32)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((g005aa1a0_m_Common_3(env, this_) as i32) != (g005aa1a0_m_Common_3(env, other) as i32)) { 10 } else { 9 };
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

pub fn g005aa1a0_m_FUN_005aa1a0_0(env: &mut Env, this_: u32, object: u32) -> bool {
    let mut other: u32 = 0;
    let mut __pc: u32 = 23;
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
    __pc = if ((env.fix::<i32>(this_ + 56) as i32) != (env.fix::<i32>(other + 56) as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(this_ + 52) as u8) != (env.fix::<u8>(other + 52) as u8)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u8>(this_ + 45) as u8) != (env.fix::<u8>(other + 45) as u8)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if g005aa1a0_m_FUN_005acf30_1(env, env.fix::<u32>(this_ + 40), (env.fix::<u32>(other + 40) as u32)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 7;
    }
    11 => {
    __pc = if (env.fix::<u32>(other + 40) != 0) { 10 } else { 7 };
    }
    12 => {
    __pc = if (env.fix::<u32>(this_ + 40) != 0) { 9 } else { 11 };
    }
    13 => {
    return true;
    __pc = 12;
    }
    14 => {
    __pc = if (env.fix::<u32>(this_ + 36) != env.fix::<u32>(other + 36)) { 13 } else { 12 };
    }
    15 => {
    return true;
    __pc = 14;
    }
    16 => {
    __pc = if ((env.fix::<u8>(this_ + 44) as u8) != (env.fix::<u8>(other + 44) as u8)) { 15 } else { 14 };
    }
    17 => {
    return true;
    __pc = 16;
    }
    18 => {
    __pc = if ((env.fix::<f32>(this_ + 48) as f64) != (env.fix::<f32>(other + 48) as f64)) { 17 } else { 16 };
    }
    19 => {
    return true;
    __pc = 18;
    }
    20 => {
    __pc = if ((env.fix::<f32>(this_ + 32) as f64) != (env.fix::<f32>(other + 32) as f64)) { 19 } else { 18 };
    }
    21 => {
    return true;
    __pc = 20;
    }
    22 => {
    __pc = if (other == 0) { 21 } else { 20 };
    }
    23 => {
    other = (((object as u32) as u32) as u32);
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return false;
}
