pub fn g005a2790_fn_1(env: &mut Env, group: u32, value: u32) -> i8 {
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
    return (((value as u32) - (46 as u32)) as i8);
    __pc = 1;
    }
    3 => {
    return (((value as u32) - (25 as u32)) as i8);
    __pc = 2;
    }
    4 => {
    return (value as i8);
    __pc = 3;
    }
    5 => {
    return (((value as u32) - (32 as u32)) as i8);
    __pc = 4;
    }
    6 => {
    return (((value as u32) - (12 as u32)) as i8);
    __pc = 5;
    }
    7 => {
    return (((value as u32) - (5 as u32)) as i8);
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((group as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((1 as i64) as i64) { 6 } else if __sw == ((2 as i64) as i64) { 5 } else if __sw == ((3 as i64) as i64) { 4 } else if __sw == ((4 as i64) as i64) { 3 } else if __sw == ((5 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005a2790_fn_0(env: &mut Env, value: u32) -> i32 {
    let mut group: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((group as u32) + (10 as u32)) as u32) * (100 as u32)) as u32) + (g005a2790_fn_1(env, group, value) as u32)) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    group = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (1 as u32);
    group = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = (2 as u32);
    group = __t3;
    __pc = 1;
    }
    5 => {
    let __t4 = ((if ((value as u32) > (4 as u32)) { 5 } else { 3 }) as u32);
    group = __t4;
    __pc = 1;
    }
    6 => {
    __pc = if ((((value as u32) - (32 as u32)) as u32) <= (13 as u32)) { 4 } else { 5 };
    }
    7 => {
    __pc = if ((((value as u32) - (12 as u32)) as u32) <= (19 as u32)) { 3 } else { 6 };
    }
    8 => {
    __pc = if ((((value as u32) - (5 as u32)) as u32) <= (6 as u32)) { 2 } else { 7 };
    }
    9 => {
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}
