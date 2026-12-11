pub fn g005a2490_fn_0(env: &mut Env, type_: i32, value: i32) -> i8 {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return (((value as i32) - (46 as i32)) as i8);
    __pc = 1;
    }
    3 => {
    return (((value as i32) - (25 as i32)) as i8);
    __pc = 2;
    }
    4 => {
    return (value as i8);
    __pc = 3;
    }
    5 => {
    return (((value as i32) - (32 as i32)) as i8);
    __pc = 4;
    }
    6 => {
    return (((value as i32) - (12 as i32)) as i8);
    __pc = 5;
    }
    7 => {
    return (((value as i32) - (5 as i32)) as i8);
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((1 as i64) as i64) { 6 } else if __sw == ((2 as i64) as i64) { 5 } else if __sw == ((3 as i64) as i64) { 4 } else if __sw == ((4 as i64) as i64) { 3 } else if __sw == ((5 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
