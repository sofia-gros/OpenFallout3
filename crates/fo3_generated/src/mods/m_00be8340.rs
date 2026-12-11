pub fn g00be8340_fn_0(env: &mut Env, a_iType: i32) -> u32 {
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
