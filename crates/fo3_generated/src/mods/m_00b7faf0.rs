pub fn g00b7faf0_fn_0(env: &mut Env) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 32;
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
    __pc = 1;
    }
    4 => {
    let __t1 = (if env.g::<bool>(172) { 19 } else { 18 });
    result = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = 9;
    result = __t2;
    __pc = 3;
    }
    6 => {
    __pc = if env.g::<bool>(103) { 4 } else { 5 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    let __t3 = (if env.g::<bool>(172) { 17 } else { 16 });
    result = __t3;
    __pc = 7;
    }
    9 => {
    let __t4 = 7;
    result = __t4;
    __pc = 7;
    }
    10 => {
    __pc = if env.g::<bool>(103) { 8 } else { 9 };
    }
    11 => {
    let __t5 = (if env.g::<bool>(172) { 15 } else { 14 });
    result = __t5;
    __pc = 7;
    }
    12 => {
    let __t6 = 6;
    result = __t6;
    __pc = 7;
    }
    13 => {
    __pc = if env.g::<bool>(103) { 11 } else { 12 };
    }
    14 => {
    __pc = if env.g::<bool>(171) { 10 } else { 13 };
    }
    15 => {
    __pc = 1;
    }
    16 => {
    let __t7 = (if env.g::<bool>(172) { 13 } else { 12 });
    result = __t7;
    __pc = 15;
    }
    17 => {
    let __t8 = 4;
    result = __t8;
    __pc = 15;
    }
    18 => {
    __pc = if env.g::<bool>(103) { 16 } else { 17 };
    }
    19 => {
    let __t9 = (if env.g::<bool>(172) { 11 } else { 10 });
    result = __t9;
    __pc = 15;
    }
    20 => {
    let __t10 = 3;
    result = __t10;
    __pc = 15;
    }
    21 => {
    __pc = if env.g::<bool>(103) { 19 } else { 20 };
    }
    22 => {
    __pc = if env.g::<bool>(171) { 18 } else { 21 };
    }
    23 => {
    __pc = 1;
    }
    24 => {
    let __t11 = 8;
    result = __t11;
    __pc = 23;
    }
    25 => {
    __pc = 1;
    }
    26 => {
    let __t12 = 5;
    result = __t12;
    __pc = 25;
    }
    27 => {
    __pc = 1;
    }
    28 => {
    let __t13 = 2;
    result = __t13;
    __pc = 27;
    }
    29 => {
    __pc = 1;
    }
    30 => {
    let __t14 = 1;
    result = __t14;
    __pc = 29;
    }
    31 => {
    let __sw: i64 = ((env.g::<i32>(170) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 30 } else if __sw == ((2 as i64) as i64) { 28 } else if __sw == ((3 as i64) as i64) { 26 } else if __sw == ((4 as i64) as i64) { 24 } else if __sw == ((5 as i64) as i64) { 22 } else if __sw == ((6 as i64) as i64) { 14 } else if __sw == ((7 as i64) as i64) { 6 } else { 2 };
    }
    32 => {
    result = 0;
    __pc = 31;
    }
    _ => { break; }
    }
    }
    return 0;
}
