pub fn g006f73e0_m_FUN_006f73e0_0(env: &mut Env, this_: u32, which: i32) -> bool {
    let mut form: u32 = 0;
    let mut result: bool = false;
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
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((8) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 3 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t2 = true;
    result = __t2;
    __pc = 5;
    }
    7 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((7) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t3 = true;
    result = __t3;
    __pc = 8;
    }
    10 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((6) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 9 } else { 8 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    let __t4 = true;
    result = __t4;
    __pc = 11;
    }
    13 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((5) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 12 } else { 11 };
    }
    14 => {
    __pc = 1;
    }
    15 => {
    let __t5 = true;
    result = __t5;
    __pc = 14;
    }
    16 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((4) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 15 } else { 14 };
    }
    17 => {
    __pc = 1;
    }
    18 => {
    let __t6 = true;
    result = __t6;
    __pc = 17;
    }
    19 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((2) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 18 } else { 17 };
    }
    20 => {
    __pc = 1;
    }
    21 => {
    let __t7 = true;
    result = __t7;
    __pc = 20;
    }
    22 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((1) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 21 } else { 20 };
    }
    23 => {
    __pc = 1;
    }
    24 => {
    let __t8 = true;
    result = __t8;
    __pc = 23;
    }
    25 => {
    __pc = if (!((((((env.fix::<u16>(form + 34) as i32) >> ((0) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 24 } else { 23 };
    }
    26 => {
    let __sw: i64 = ((which as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 25 } else if __sw == ((1 as i64) as i64) { 22 } else if __sw == ((2 as i64) as i64) { 19 } else if __sw == ((4 as i64) as i64) { 16 } else if __sw == ((5 as i64) as i64) { 13 } else if __sw == ((6 as i64) as i64) { 10 } else if __sw == ((7 as i64) as i64) { 7 } else if __sw == ((8 as i64) as i64) { 4 } else { 1 };
    }
    27 => {
    return false;
    __pc = 26;
    }
    28 => {
    __pc = if (!((((((env.fix::<u32>(form + 28) as u32) >> ((12) as u32)) as u8) as i32) & (1 as i32)) != 0)) { 27 } else { 26 };
    }
    29 => {
    __pc = if (form != PTR_NULL) { 28 } else { 1 };
    }
    30 => {
    result = false;
    __pc = 29;
    }
    31 => {
    form = g006f73e0_vdisp_1(env, env.fix::<u32>(this_ + 96));
    __pc = 30;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006f73e0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
