pub fn g005bb800_m_FUN_005b8620_1(env: &mut Env, this_: u32, a2: u32, a3: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((a2 as u32) + (a3 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005bb800_m_FUN_005bb800_0(env: &mut Env, this_: u32, a2: u32, a3: i8) -> u32 {
    let mut result: u32 = 0;
    let mut newPtr: u32 = 0;
    let mut rp: u32 = 0;
    let mut __pc: u32 = 31;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = a2;
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = a2;
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = g005bb800_m_FUN_005b8620_1(env, this_, a2, env.fix::<u32>(this_ + 8));
    result = __t3;
    __pc = 3;
    }
    5 => {
    return newPtr;
    __pc = 4;
    }
    6 => {
    let __t4 = newPtr;
    rp = __t4;
    __pc = 5;
    }
    7 => {
    let __t5 = a2;
    env.set_fix::<u32>(this_ + 8, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = a2;
    env.set_fix::<u32>(this_ + 12, __t6);
    __pc = 7;
    }
    9 => {
    rp = env.fix::<u32>(this_ + 4);
    __pc = 8;
    }
    10 => {
    newPtr = g005bb800_vdisp_2(env, this_, a2);
    __pc = 9;
    }
    11 => {
    __pc = if ((result as u32) == (0 as u32)) { 10 } else { 4 };
    }
    12 => {
    return result;
    __pc = 2;
    }
    13 => {
    let __t7 = a2;
    env.set_fix::<u32>(this_ + 12, __t7);
    __pc = 12;
    }
    14 => {
    let __t8 = g005bb800_m_FUN_005b8620_1(env, this_, a2, a2);
    result = __t8;
    __pc = 13;
    }
    15 => {
    __pc = if ((a2 as u32) <= (result as u32)) { 14 } else { 12 };
    }
    16 => {
    let __t9 = ((result as u32) >> ((2) as u32));
    result = __t9;
    __pc = 15;
    }
    17 => {
    __pc = if ((a3 as i32) != (0 as i32)) { 16 } else { 12 };
    }
    18 => {
    let __t10 = a2;
    env.set_fix::<u32>(this_ + 8, __t10);
    __pc = 17;
    }
    19 => {
    __pc = if ((a2 as u32) < (env.fix::<u32>(this_ + 8) as u32)) { 18 } else { 2 };
    }
    20 => {
    __pc = if ((a2 as u32) > (result as u32)) { 11 } else { 19 };
    }
    21 => {
    let __t11 = env.fix::<u32>(this_ + 12);
    result = __t11;
    __pc = 20;
    }
    22 => {
    return result;
    __pc = 21;
    }
    23 => {
    let __t12 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t12);
    __pc = 22;
    }
    24 => {
    let __t13 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t13);
    __pc = 23;
    }
    25 => {
    let __t14 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t14);
    __pc = 24;
    }
    26 => {
    let __t15 = g005bb800_vdisp_3(env, this_, env.fix::<u32>(this_ + 4));
    result = __t15;
    __pc = 25;
    }
    27 => {
    __pc = if ((a3 as i32) != (0 as i32)) { 26 } else { 23 };
    }
    28 => {
    __pc = if ((result as u32) != (0 as u32)) { 27 } else { 22 };
    }
    29 => {
    let __t16 = env.fix::<u32>(this_ + 4);
    result = __t16;
    __pc = 28;
    }
    30 => {
    __pc = if ((a2 as u32) == (0 as u32)) { 29 } else { 21 };
    }
    31 => {
    __pc = 30;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005bb800_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g005bb800_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
