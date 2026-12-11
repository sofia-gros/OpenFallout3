pub fn g00a291a0_fn_0(env: &mut Env, mut uiValue: u32) -> i32 {
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (uiValue as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 2 } else { 3 };
    }
    5 => {
    let __t3 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t3;
    __pc = 4;
    }
    6 => {
    let __t4 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t4;
    __pc = 4;
    }
    7 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 5 } else { 6 };
    }
    8 => {
    let __t5 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t5;
    __pc = 7;
    }
    9 => {
    let __t6 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t6;
    __pc = 7;
    }
    10 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 8 } else { 9 };
    }
    11 => {
    let __t7 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t7;
    __pc = 10;
    }
    12 => {
    let __t8 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t8;
    __pc = 10;
    }
    13 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 11 } else { 12 };
    }
    14 => {
    let __t9 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t9;
    __pc = 13;
    }
    15 => {
    let __t10 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t10;
    __pc = 13;
    }
    16 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 14 } else { 15 };
    }
    17 => {
    let __t11 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t11;
    __pc = 16;
    }
    18 => {
    let __t12 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t12;
    __pc = 16;
    }
    19 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 17 } else { 18 };
    }
    20 => {
    let __t13 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t13;
    __pc = 19;
    }
    21 => {
    let __t14 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t14;
    __pc = 19;
    }
    22 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 20 } else { 21 };
    }
    23 => {
    let __t15 = (((((uiValue as u32) >> ((1) as u32)) as i64) ^ (3988292384 as i64)) as u32);
    uiValue = __t15;
    __pc = 22;
    }
    24 => {
    let __t16 = ((uiValue as u32) >> ((1) as u32));
    uiValue = __t16;
    __pc = 22;
    }
    25 => {
    __pc = if (((uiValue as u32) & (1 as u32)) != 0) { 23 } else { 24 };
    }
    _ => { break; }
    }
    }
    return 0;
}
