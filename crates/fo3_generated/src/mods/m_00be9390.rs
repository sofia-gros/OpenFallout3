pub fn g00be9390_m_FUN_00be8340_1(env: &mut Env, this_: u32, a_iType: i32) -> u32 {
    let mut uiFlag: u32 = 0;
    let mut __pc: u32 = 31;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return uiFlag;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = (32768 as u32);
    uiFlag = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = (16384 as u32);
    uiFlag = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = (8192 as u32);
    uiFlag = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = (4096 as u32);
    uiFlag = __t4;
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    let __t5 = (512 as u32);
    uiFlag = __t5;
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    let __t6 = (256 as u32);
    uiFlag = __t6;
    __pc = 12;
    }
    14 => {
    __pc = 1;
    }
    15 => {
    let __t7 = (128 as u32);
    uiFlag = __t7;
    __pc = 14;
    }
    16 => {
    __pc = 1;
    }
    17 => {
    let __t8 = (64 as u32);
    uiFlag = __t8;
    __pc = 16;
    }
    18 => {
    __pc = 1;
    }
    19 => {
    let __t9 = (32 as u32);
    uiFlag = __t9;
    __pc = 18;
    }
    20 => {
    __pc = 1;
    }
    21 => {
    let __t10 = (16 as u32);
    uiFlag = __t10;
    __pc = 20;
    }
    22 => {
    __pc = 1;
    }
    23 => {
    let __t11 = (8 as u32);
    uiFlag = __t11;
    __pc = 22;
    }
    24 => {
    __pc = 1;
    }
    25 => {
    let __t12 = (4 as u32);
    uiFlag = __t12;
    __pc = 24;
    }
    26 => {
    __pc = 1;
    }
    27 => {
    let __t13 = (2 as u32);
    uiFlag = __t13;
    __pc = 26;
    }
    28 => {
    __pc = 1;
    }
    29 => {
    let __t14 = (1 as u32);
    uiFlag = __t14;
    __pc = 28;
    }
    30 => {
    let __sw: i64 = ((a_iType as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 29 } else if __sw == ((2 as i64) as i64) { 27 } else if __sw == ((5 as i64) as i64) { 25 } else if __sw == ((4 as i64) as i64) { 23 } else if __sw == ((6 as i64) as i64) { 21 } else if __sw == ((7 as i64) as i64) { 19 } else if __sw == ((8 as i64) as i64) { 17 } else if __sw == ((9 as i64) as i64) { 15 } else if __sw == ((15 as i64) as i64) { 13 } else if __sw == ((14 as i64) as i64) { 11 } else if __sw == ((10 as i64) as i64) { 9 } else if __sw == ((11 as i64) as i64) { 7 } else if __sw == ((12 as i64) as i64) { 5 } else if __sw == ((13 as i64) as i64) { 3 } else { 1 };
    }
    31 => {
    uiFlag = (0 as u32);
    __pc = 30;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00be9390_m_FUN_00be9390_0(env: &mut Env, this_: u32, param1: i32, param2: i32) -> i32 {
    let mut bSuccess9: bool = false;
    let mut uFlags6: u32 = 0;
    let mut uiAcValue: u32 = 0;
    let mut uiBcValue: u32 = 0;
    let mut __pc: u32 = 64;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((bSuccess9) as i32);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    bSuccess9 = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if ((env.g::<u8>(359) as u8) != (env.g::<u8>(422) as u8)) { 3 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t2 = true;
    bSuccess9 = __t2;
    __pc = 5;
    }
    7 => {
    __pc = if (((env.g::<u8>(359) as i32) == (0 as i32)) && ((env.g::<u8>(422) as i32) > (0 as i32))) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t3 = true;
    bSuccess9 = __t3;
    __pc = 8;
    }
    10 => {
    __pc = if (((env.g::<u8>(359) as i32) > (0 as i32)) && ((env.g::<u8>(422) as i32) == (0 as i32))) { 9 } else { 8 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    let __t4 = true;
    bSuccess9 = __t4;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.g::<u8>(359) as i32) > (0 as i32)) { 12 } else { 11 };
    }
    14 => {
    let __sw: i64 = ((param2 as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 13 } else if __sw == ((1 as i64) as i64) { 10 } else if __sw == ((2 as i64) as i64) { 7 } else if __sw == ((3 as i64) as i64) { 4 } else { 1 };
    }
    15 => {
    __pc = 1;
    }
    16 => {
    let __t5 = true;
    bSuccess9 = __t5;
    __pc = 15;
    }
    17 => {
    __pc = if ((env.g::<u8>(360) as u8) != (env.g::<u8>(423) as u8)) { 16 } else { 15 };
    }
    18 => {
    __pc = 1;
    }
    19 => {
    let __t6 = true;
    bSuccess9 = __t6;
    __pc = 18;
    }
    20 => {
    __pc = if (((env.g::<u8>(360) as i32) == (0 as i32)) && ((env.g::<u8>(423) as i32) > (0 as i32))) { 19 } else { 18 };
    }
    21 => {
    __pc = 1;
    }
    22 => {
    let __t7 = true;
    bSuccess9 = __t7;
    __pc = 21;
    }
    23 => {
    __pc = if (((env.g::<u8>(360) as i32) > (0 as i32)) && ((env.g::<u8>(423) as i32) == (0 as i32))) { 22 } else { 21 };
    }
    24 => {
    __pc = 1;
    }
    25 => {
    let __t8 = true;
    bSuccess9 = __t8;
    __pc = 24;
    }
    26 => {
    __pc = if ((env.g::<u8>(360) as i32) > (0 as i32)) { 25 } else { 24 };
    }
    27 => {
    let __sw: i64 = ((param2 as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 26 } else if __sw == ((1 as i64) as i64) { 23 } else if __sw == ((2 as i64) as i64) { 20 } else if __sw == ((3 as i64) as i64) { 17 } else { 1 };
    }
    28 => {
    __pc = 1;
    }
    29 => {
    let __t9 = true;
    bSuccess9 = __t9;
    __pc = 28;
    }
    30 => {
    __pc = if ((uiAcValue as u32) != (uiBcValue as u32)) { 29 } else { 28 };
    }
    31 => {
    __pc = 1;
    }
    32 => {
    let __t10 = true;
    bSuccess9 = __t10;
    __pc = 31;
    }
    33 => {
    __pc = if (((uiAcValue as u32) == (0 as u32)) && ((uiBcValue as u32) != (0 as u32))) { 32 } else { 31 };
    }
    34 => {
    __pc = 1;
    }
    35 => {
    let __t11 = true;
    bSuccess9 = __t11;
    __pc = 34;
    }
    36 => {
    __pc = if (((uiBcValue as u32) == (0 as u32)) && ((uiAcValue as u32) != (0 as u32))) { 35 } else { 34 };
    }
    37 => {
    __pc = 1;
    }
    38 => {
    let __t12 = true;
    bSuccess9 = __t12;
    __pc = 37;
    }
    39 => {
    __pc = if ((uiAcValue as u32) != (0 as u32)) { 38 } else { 37 };
    }
    40 => {
    let __sw: i64 = ((param2 as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 39 } else if __sw == ((1 as i64) as i64) { 36 } else if __sw == ((2 as i64) as i64) { 33 } else if __sw == ((3 as i64) as i64) { 30 } else { 1 };
    }
    41 => {
    uiBcValue = ((env.g::<i32>(424) as u32) & (uFlags6 as u32));
    __pc = 40;
    }
    42 => {
    uiAcValue = ((env.g::<i32>(365) as u32) & (uFlags6 as u32));
    __pc = 41;
    }
    43 => {
    __pc = if (!bSuccess9) { 42 } else { 1 };
    }
    44 => {
    __pc = if ((param1 as i32) == (17 as i32)) { 27 } else { 43 };
    }
    45 => {
    __pc = if ((param1 as i32) == (16 as i32)) { 14 } else { 44 };
    }
    46 => {
    __pc = 45;
    }
    47 => {
    let __t13 = g00be9390_m_FUN_00be8340_1(env, this_, param1);
    uFlags6 = __t13;
    __pc = 46;
    }
    48 => {
    __pc = 45;
    }
    49 => {
    let __t14 = true;
    bSuccess9 = __t14;
    __pc = 48;
    }
    50 => {
    __pc = if ((env.g::<i16>(361) as i32) < ((-7849) as i32)) { 49 } else { 48 };
    }
    51 => {
    __pc = 45;
    }
    52 => {
    let __t15 = true;
    bSuccess9 = __t15;
    __pc = 51;
    }
    53 => {
    __pc = if ((env.g::<i16>(361) as i32) > (7849 as i32)) { 52 } else { 51 };
    }
    54 => {
    __pc = 45;
    }
    55 => {
    let __t16 = true;
    bSuccess9 = __t16;
    __pc = 54;
    }
    56 => {
    __pc = if ((env.g::<i16>(362) as i32) < ((-7849) as i32)) { 55 } else { 54 };
    }
    57 => {
    __pc = 45;
    }
    58 => {
    let __t17 = true;
    bSuccess9 = __t17;
    __pc = 57;
    }
    59 => {
    __pc = if ((env.g::<i16>(362) as i32) > (7849 as i32)) { 58 } else { 57 };
    }
    60 => {
    let __sw: i64 = ((param1 as i64) as i64);
    __pc = if __sw == ((19 as i64) as i64) { 59 } else if __sw == ((20 as i64) as i64) { 56 } else if __sw == ((22 as i64) as i64) { 53 } else if __sw == ((23 as i64) as i64) { 50 } else { 47 };
    }
    61 => {
    uFlags6 = (0 as u32);
    __pc = 60;
    }
    62 => {
    bSuccess9 = false;
    __pc = 61;
    }
    63 => {
    return 0;
    __pc = 62;
    }
    64 => {
    __pc = if (!env.g::<bool>(276)) { 63 } else { 62 };
    }
    _ => { break; }
    }
    }
    return 0;
}
