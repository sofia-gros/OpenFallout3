pub fn g005ab520_m_Value_2(env: &mut Env, this_: u32, kind: u8) -> i32 {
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

pub fn g005ab520_m_Common_3(env: &mut Env, this_: u32) -> i32 {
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

pub fn g005ab520_m_FUN_005acf30_1(env: &mut Env, this_: u32, other: u32) -> bool {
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
    __pc = if ((g005ab520_m_Value_2(env, this_, (5 as u8)) as i32) != (g005ab520_m_Value_2(env, other, (5 as u8)) as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((g005ab520_m_Value_2(env, this_, (4 as u8)) as i32) != (g005ab520_m_Value_2(env, other, (4 as u8)) as i32)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((g005ab520_m_Value_2(env, this_, (1 as u8)) as i32) != (g005ab520_m_Value_2(env, other, (1 as u8)) as i32)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if ((g005ab520_m_Value_2(env, this_, (0 as u8)) as i32) != (g005ab520_m_Value_2(env, other, (0 as u8)) as i32)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((g005ab520_m_Common_3(env, this_) as i32) != (g005ab520_m_Common_3(env, other) as i32)) { 10 } else { 9 };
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

pub fn g005ab520_m_FUN_005ad7d0_4(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut second: u8 = 0;
    let mut first: u8 = 0;
    let mut firstValue: i32 = 0;
    let mut secondValue: i32 = 0;
    let mut __pc: u32 = 37;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u8);
    __pc = 0;
    }
    2 => {
    return (1 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 12) as f64) != (env.fix::<f32>(other + 12) as f64)) { 2 } else { 1 };
    }
    4 => {
    return (1 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 8) as i32) != (env.fix::<i32>(other + 8) as i32)) { 4 } else { 3 };
    }
    6 => {
    return (1 as u8);
    __pc = 5;
    }
    7 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 6 } else { 5 };
    }
    8 => {
    let __t1 = env.fix::<i32>(other + 4);
    secondValue = __t1;
    __pc = 7;
    }
    9 => {
    let __t2 = 0;
    secondValue = __t2;
    __pc = 7;
    }
    10 => {
    __pc = if ((second as i32) == (2 as i32)) { 8 } else { 9 };
    }
    11 => {
    let __t3 = env.fix::<i32>(this_ + 4);
    firstValue = __t3;
    __pc = 10;
    }
    12 => {
    let __t4 = 0;
    firstValue = __t4;
    __pc = 10;
    }
    13 => {
    __pc = if ((first as i32) == (2 as i32)) { 11 } else { 12 };
    }
    14 => {
    return (1 as u8);
    __pc = 13;
    }
    15 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 14 } else { 13 };
    }
    16 => {
    let __t5 = env.fix::<i32>(other + 4);
    secondValue = __t5;
    __pc = 15;
    }
    17 => {
    let __t6 = 0;
    secondValue = __t6;
    __pc = 15;
    }
    18 => {
    __pc = if ((second as i32) == (1 as i32)) { 16 } else { 17 };
    }
    19 => {
    let __t7 = env.fix::<i32>(this_ + 4);
    firstValue = __t7;
    __pc = 18;
    }
    20 => {
    let __t8 = 0;
    firstValue = __t8;
    __pc = 18;
    }
    21 => {
    __pc = if ((first as i32) == (1 as i32)) { 19 } else { 20 };
    }
    22 => {
    return (1 as u8);
    __pc = 21;
    }
    23 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 22 } else { 21 };
    }
    24 => {
    let __t9 = env.fix::<i32>(other + 4);
    secondValue = __t9;
    __pc = 23;
    }
    25 => {
    let __t10 = 0;
    secondValue = __t10;
    __pc = 23;
    }
    26 => {
    __pc = if ((second as i32) == (0 as i32)) { 24 } else { 25 };
    }
    27 => {
    let __t11 = env.fix::<i32>(this_ + 4);
    firstValue = __t11;
    __pc = 26;
    }
    28 => {
    let __t12 = 0;
    firstValue = __t12;
    __pc = 26;
    }
    29 => {
    __pc = if ((first as i32) == (0 as i32)) { 27 } else { 28 };
    }
    30 => {
    __pc = 29;
    }
    31 => {
    __pc = 30;
    }
    32 => {
    return (1 as u8);
    __pc = 31;
    }
    33 => {
    __pc = if ((first as u8) != (second as u8)) { 32 } else { 31 };
    }
    34 => {
    first = env.fix::<u8>(this_ + 0);
    __pc = 33;
    }
    35 => {
    second = env.fix::<u8>(other + 0);
    __pc = 34;
    }
    36 => {
    return (1 as u8);
    __pc = 35;
    }
    37 => {
    __pc = if (other == 0) { 36 } else { 35 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005ab520_m_FUN_005ab520_0(env: &mut Env, this_: u32, data: u32) -> bool {
    let mut other: u32 = 0;
    let mut d: f32 = 0.0;
    let mut e: f32 = 0.0;
    let mut __pc: u32 = 42;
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
    __pc = if ((e as f64) > (0.01f64 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (e).abs();
    e = __t1;
    __pc = 3;
    }
    5 => {
    e = (env.x87_sub((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(other + 28) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((d as f64) > (0.01f64 as f64)) { 6 } else { 5 };
    }
    8 => {
    let __t2 = (d).abs();
    d = __t2;
    __pc = 7;
    }
    9 => {
    d = (env.x87_sub((env.fix::<f32>(this_ + 24) as f64), (env.fix::<f32>(other + 24) as f64)) as f32);
    __pc = 8;
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u16>(this_ + 22) as u16) != (env.fix::<u16>(other + 22) as u16)) { 10 } else { 9 };
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<u16>(this_ + 20) as u16) != (env.fix::<u16>(other + 20) as u16)) { 12 } else { 11 };
    }
    14 => {
    return true;
    __pc = 13;
    }
    15 => {
    __pc = if ((env.fix::<u16>(this_ + 18) as u16) != (env.fix::<u16>(other + 18) as u16)) { 14 } else { 13 };
    }
    16 => {
    return true;
    __pc = 15;
    }
    17 => {
    __pc = if ((env.fix::<u8>(this_ + 17) as u8) != (env.fix::<u8>(other + 17) as u8)) { 16 } else { 15 };
    }
    18 => {
    return true;
    __pc = 17;
    }
    19 => {
    __pc = if ((env.fix::<u8>(this_ + 16) as u8) != (env.fix::<u8>(other + 16) as u8)) { 18 } else { 17 };
    }
    20 => {
    return true;
    __pc = 19;
    }
    21 => {
    __pc = if ((env.fix::<u8>(this_ + 15) as u8) != (env.fix::<u8>(other + 15) as u8)) { 20 } else { 19 };
    }
    22 => {
    return true;
    __pc = 21;
    }
    23 => {
    __pc = if ((env.fix::<u8>(this_ + 14) as u8) != (env.fix::<u8>(other + 14) as u8)) { 22 } else { 21 };
    }
    24 => {
    return true;
    __pc = 23;
    }
    25 => {
    __pc = if ((env.fix::<u8>(this_ + 13) as u8) != (env.fix::<u8>(other + 13) as u8)) { 24 } else { 23 };
    }
    26 => {
    return true;
    __pc = 25;
    }
    27 => {
    __pc = if ((env.fix::<u8>(this_ + 12) as u8) != (env.fix::<u8>(other + 12) as u8)) { 26 } else { 25 };
    }
    28 => {
    return true;
    __pc = 27;
    }
    29 => {
    __pc = if g005ab520_m_FUN_005acf30_1(env, env.fix::<u32>(this_ + 8), (env.fix::<u32>(other + 8) as u32)) { 28 } else { 27 };
    }
    30 => {
    return true;
    __pc = 27;
    }
    31 => {
    __pc = if (env.fix::<u32>(other + 8) != PTR_NULL) { 30 } else { 27 };
    }
    32 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 29 } else { 31 };
    }
    33 => {
    return true;
    __pc = 32;
    }
    34 => {
    __pc = if (g005ab520_m_FUN_005ad7d0_4(env, env.fix::<u32>(this_ + 4), (env.fix::<u32>(other + 4) as u32)) != 0) { 33 } else { 32 };
    }
    35 => {
    return true;
    __pc = 32;
    }
    36 => {
    __pc = if (env.fix::<u32>(other + 4) != PTR_NULL) { 35 } else { 32 };
    }
    37 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 34 } else { 36 };
    }
    38 => {
    return true;
    __pc = 37;
    }
    39 => {
    __pc = if ((env.fix::<u32>(this_ + 32) as u32) != (env.fix::<u32>(other + 32) as u32)) { 38 } else { 37 };
    }
    40 => {
    return true;
    __pc = 39;
    }
    41 => {
    __pc = if (!(other != PTR_NULL)) { 40 } else { 39 };
    }
    42 => {
    other = (data as u32);
    __pc = 41;
    }
    _ => { break; }
    }
    }
    return false;
}
