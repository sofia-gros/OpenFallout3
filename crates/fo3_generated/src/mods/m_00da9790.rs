pub fn g00da9790_m_FUN_00da9790_0(env: &mut Env, this_: u32, pDest: u32) -> () {
    let mut iCount1: i32 = 0;
    let mut v0: u16 = 0;
    let mut v1: u16 = 0;
    let mut iSwaps1: i32 = 0;
    let mut tmp: u16 = 0;
    let mut v2: u16 = 0;
    let mut iCount2: i32 = 0;
    let mut u0: u16 = 0;
    let mut u1: u16 = 0;
    let mut iSwaps2: i32 = 0;
    let mut u2: u16 = 0;
    let mut __pc: u32 = 50;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = u0;
    env.set_fix::<u16>(((pDest + 0) + ((env.fix::<i32>(this_ + 0) as u32) * 2)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = u1;
    env.set_fix::<u16>(((pDest + 0) + ((((env.fix::<i32>(this_ + 0) as i32) + (1 as i32)) as u32) * 2)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = u2;
    env.set_fix::<u16>(((pDest + 0) + ((((env.fix::<i32>(this_ + 0) as i32) + (2 as i32)) as u32) * 2)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = tmp;
    u1 = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = u1;
    u2 = __t5;
    __pc = 4;
    }
    6 => {
    tmp = u2;
    __pc = 5;
    }
    7 => {
    __pc = if ((iSwaps2 as i32) == (1 as i32)) { 6 } else { 3 };
    }
    8 => {
    let __t6 = iSwaps2;
    iSwaps2 = ((__t6) + 1);
    __pc = 7;
    }
    9 => {
    let __t7 = tmp;
    u0 = __t7;
    __pc = 8;
    }
    10 => {
    let __t8 = u0;
    u2 = __t8;
    __pc = 9;
    }
    11 => {
    tmp = u2;
    __pc = 10;
    }
    12 => {
    __pc = if ((u2 as u16) > (u0 as u16)) { 11 } else { 7 };
    }
    13 => {
    u2 = env.fix::<u16>(((this_ + 224) + ((2 as u32) * 16)) + 12);
    __pc = 12;
    }
    14 => {
    __pc = if ((iCount2 as i32) > (2 as i32)) { 13 } else { 2 };
    }
    15 => {
    let __t9 = 1;
    iSwaps2 = __t9;
    __pc = 14;
    }
    16 => {
    let __t10 = tmp;
    u0 = __t10;
    __pc = 15;
    }
    17 => {
    let __t11 = u0;
    u1 = __t11;
    __pc = 16;
    }
    18 => {
    tmp = u1;
    __pc = 17;
    }
    19 => {
    __pc = if ((u1 as u16) > (u0 as u16)) { 18 } else { 14 };
    }
    20 => {
    iSwaps2 = 0;
    __pc = 19;
    }
    21 => {
    u1 = env.fix::<u16>(((this_ + 224) + ((1 as u32) * 16)) + 12);
    __pc = 20;
    }
    22 => {
    __pc = if ((iCount2 as i32) >= (2 as i32)) { 21 } else { 1 };
    }
    23 => {
    u0 = env.fix::<u16>(((this_ + 224) + ((0 as u32) * 16)) + 12);
    __pc = 22;
    }
    24 => {
    iCount2 = env.fix::<i32>(this_ + 4);
    __pc = 23;
    }
    25 => {
    let __t12 = v0;
    env.set_fix::<u16>(((pDest + 0) + ((0 as u32) * 2)), __t12);
    __pc = 24;
    }
    26 => {
    let __t13 = v1;
    env.set_fix::<u16>(((pDest + 0) + ((1 as u32) * 2)), __t13);
    __pc = 25;
    }
    27 => {
    let __t14 = v2;
    env.set_fix::<u16>(((pDest + 0) + ((2 as u32) * 2)), __t14);
    __pc = 26;
    }
    28 => {
    let __t15 = tmp;
    v1 = __t15;
    __pc = 27;
    }
    29 => {
    let __t16 = v1;
    v2 = __t16;
    __pc = 28;
    }
    30 => {
    tmp = v2;
    __pc = 29;
    }
    31 => {
    __pc = if ((iSwaps1 as i32) == (1 as i32)) { 30 } else { 27 };
    }
    32 => {
    let __t17 = iSwaps1;
    iSwaps1 = ((__t17) + 1);
    __pc = 31;
    }
    33 => {
    let __t18 = tmp;
    v0 = __t18;
    __pc = 32;
    }
    34 => {
    let __t19 = v0;
    v2 = __t19;
    __pc = 33;
    }
    35 => {
    tmp = v2;
    __pc = 34;
    }
    36 => {
    __pc = if ((v2 as u16) > (v0 as u16)) { 35 } else { 31 };
    }
    37 => {
    v2 = env.fix::<u16>(((this_ + 32) + ((2 as u32) * 16)) + 12);
    __pc = 36;
    }
    38 => {
    __pc = if ((iCount1 as i32) > (2 as i32)) { 37 } else { 26 };
    }
    39 => {
    let __t20 = 1;
    iSwaps1 = __t20;
    __pc = 38;
    }
    40 => {
    let __t21 = tmp;
    v0 = __t21;
    __pc = 39;
    }
    41 => {
    let __t22 = v0;
    v1 = __t22;
    __pc = 40;
    }
    42 => {
    tmp = v1;
    __pc = 41;
    }
    43 => {
    __pc = if ((v1 as u16) > (v0 as u16)) { 42 } else { 38 };
    }
    44 => {
    iSwaps1 = 0;
    __pc = 43;
    }
    45 => {
    v1 = env.fix::<u16>(((this_ + 32) + ((1 as u32) * 16)) + 12);
    __pc = 44;
    }
    46 => {
    __pc = if ((iCount1 as i32) >= (2 as i32)) { 45 } else { 25 };
    }
    47 => {
    v0 = env.fix::<u16>(((this_ + 32) + ((0 as u32) * 16)) + 12);
    __pc = 46;
    }
    48 => {
    iCount1 = env.fix::<i32>(this_ + 0);
    __pc = 47;
    }
    49 => {
    let __t23 = (env.fix::<i32>(this_ + 4) as u8);
    env.set_fix::<u8>(pDest + 9, __t23);
    __pc = 48;
    }
    50 => {
    let __t24 = (env.fix::<i32>(this_ + 0) as u8);
    env.set_fix::<u8>(pDest + 8, __t24);
    __pc = 49;
    }
    _ => { break; }
    }
    }
}
