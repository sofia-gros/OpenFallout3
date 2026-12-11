pub fn g0086ef20_fn_0(env: &mut Env, v: i32) -> i32 {
    let mut __pc: u32 = 20;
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
    return 16;
    __pc = 1;
    }
    3 => {
    return 15;
    __pc = 2;
    }
    4 => {
    return 14;
    __pc = 3;
    }
    5 => {
    return 13;
    __pc = 4;
    }
    6 => {
    return 12;
    __pc = 5;
    }
    7 => {
    return 11;
    __pc = 6;
    }
    8 => {
    return 10;
    __pc = 7;
    }
    9 => {
    return 9;
    __pc = 8;
    }
    10 => {
    return 8;
    __pc = 9;
    }
    11 => {
    return 7;
    __pc = 10;
    }
    12 => {
    return 6;
    __pc = 11;
    }
    13 => {
    return 5;
    __pc = 12;
    }
    14 => {
    return 4;
    __pc = 13;
    }
    15 => {
    return 3;
    __pc = 14;
    }
    16 => {
    return 2;
    __pc = 15;
    }
    17 => {
    return 0;
    __pc = 16;
    }
    18 => {
    let __sw: i64 = ((v as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 17 } else if __sw == ((1 as i64) as i64) { 17 } else if __sw == ((2 as i64) as i64) { 16 } else if __sw == ((3 as i64) as i64) { 15 } else if __sw == ((4 as i64) as i64) { 14 } else if __sw == ((5 as i64) as i64) { 13 } else if __sw == ((6 as i64) as i64) { 12 } else if __sw == ((7 as i64) as i64) { 11 } else if __sw == ((8 as i64) as i64) { 10 } else if __sw == ((9 as i64) as i64) { 9 } else if __sw == ((10 as i64) as i64) { 8 } else if __sw == ((11 as i64) as i64) { 7 } else if __sw == ((12 as i64) as i64) { 6 } else if __sw == ((13 as i64) as i64) { 5 } else if __sw == ((14 as i64) as i64) { 4 } else if __sw == ((15 as i64) as i64) { 3 } else if __sw == ((16 as i64) as i64) { 2 } else { 1 };
    }
    19 => {
    return 1;
    __pc = 18;
    }
    20 => {
    __pc = if (((v as i64) & (2147483648 as i64)) != 0) { 19 } else { 18 };
    }
    _ => { break; }
    }
    }
    return 0;
}
