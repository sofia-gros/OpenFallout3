pub fn g00be81c0_m_FUN_00be81c0_0(env: &mut Env, this_: u32, a: i32, b: i32) -> i32 {
    let mut result: i32 = 0;
    let mut flags: u32 = 0;
    let mut idx: u32 = 0;
    let mut __pc: u32 = 38;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 6956) as i32) > (result as i32)) { 2 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 1;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 6956) as i32) < (result as i32)) { 4 } else { 1 };
    }
    6 => {
    __pc = if ((a as i32) == (8 as i32)) { 3 } else { 5 };
    }
    7 => {
    return result;
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = 7;
    }
    10 => {
    let __t1 = 1;
    result = __t1;
    __pc = 9;
    }
    11 => {
    __pc = if (((idx as u32) <= (7 as u32)) && ((env.fix::<u8>(flags + ((((7000 as u32) + (idx as u32)) as u32) * 1)) as i32) != (0 as i32))) { 10 } else { 9 };
    }
    12 => {
    __pc = 7;
    }
    13 => {
    let __t2 = 1;
    result = __t2;
    __pc = 12;
    }
    14 => {
    __pc = if (((((env.fix::<u8>(flags + ((((6980 as u32) + (idx as u32)) as u32) * 1)) as u8) ^ (env.fix::<u8>(flags + ((((6960 as u32) + (idx as u32)) as u32) * 1)) as u8)) as i32) & (128 as i32)) != 0) { 13 } else { 12 };
    }
    15 => {
    __pc = 7;
    }
    16 => {
    let __t3 = 1;
    result = __t3;
    __pc = 15;
    }
    17 => {
    __pc = if (((env.fix::<u8>(flags + ((((6980 as u32) + (idx as u32)) as u32) * 1)) as i32) & (128 as i32)) != 0) { 16 } else { 15 };
    }
    18 => {
    __pc = 7;
    }
    19 => {
    __pc = if (((env.fix::<u8>(flags + ((((6960 as u32) + (idx as u32)) as u32) * 1)) as i32) & (128 as i32)) != 0) { 18 } else { 17 };
    }
    20 => {
    __pc = 7;
    }
    21 => {
    let __t4 = 1;
    result = __t4;
    __pc = 20;
    }
    22 => {
    __pc = if (((env.fix::<u8>(flags + ((((6960 as u32) + (idx as u32)) as u32) * 1)) as i32) & (128 as i32)) != 0) { 21 } else { 20 };
    }
    23 => {
    __pc = 7;
    }
    24 => {
    __pc = if (((env.fix::<u8>(flags + ((((6980 as u32) + (idx as u32)) as u32) * 1)) as i32) & (128 as i32)) != 0) { 23 } else { 22 };
    }
    25 => {
    __pc = 7;
    }
    26 => {
    let __t5 = 1;
    result = __t5;
    __pc = 25;
    }
    27 => {
    __pc = if (((env.fix::<u8>(flags + ((((6960 as u32) + (idx as u32)) as u32) * 1)) as i32) & (128 as i32)) != 0) { 26 } else { 25 };
    }
    28 => {
    let __sw: i64 = ((b as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 27 } else if __sw == ((1 as i64) as i64) { 24 } else if __sw == ((2 as i64) as i64) { 19 } else if __sw == ((3 as i64) as i64) { 14 } else if __sw == ((4 as i64) as i64) { 11 } else { 8 };
    }
    29 => {
    let __t6 = (1 as u32);
    idx = __t6;
    __pc = 28;
    }
    30 => {
    __pc = if ((env.fix::<u32>(this_ + 6988) as u32) != (result as u32)) { 29 } else { 28 };
    }
    31 => {
    let __t7 = (0 as u32);
    idx = __t7;
    __pc = 28;
    }
    32 => {
    __pc = if ((env.fix::<u32>(this_ + 6988) as u32) != (result as u32)) { 31 } else { 28 };
    }
    33 => {
    __pc = if ((a as i32) == (1 as i32)) { 32 } else { 28 };
    }
    34 => {
    __pc = if ((a as i32) == (0 as i32)) { 30 } else { 33 };
    }
    35 => {
    idx = (a as u32);
    __pc = 34;
    }
    36 => {
    flags = (this_ as u32);
    __pc = 35;
    }
    37 => {
    __pc = if (((a as i32) != (8 as i32)) && ((a as i32) != (9 as i32))) { 36 } else { 6 };
    }
    38 => {
    result = 0;
    __pc = 37;
    }
    _ => { break; }
    }
    }
    return 0;
}
