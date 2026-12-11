pub fn g0063f720_fn_1(env: &mut Env, n: u8) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((n as i32) + (55 as i32));
    __pc = 0;
    }
    2 => {
    return ((n as i32) + (48 as i32));
    __pc = 1;
    }
    3 => {
    __pc = if ((n as i32) < (10 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0063f720_fn_0(env: &mut Env, value: u16, out: u32) -> i32 {
    let mut wide: i32 = 0;
    let mut digit: u8 = 0;
    let mut last: i32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return last;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>((out + ((6 as u32) * 1)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (last as i8);
    env.set_fix::<i8>((out + ((2 as u32) * 1)), __t2);
    __pc = 2;
    }
    4 => {
    last = g0063f720_fn_1(env, digit);
    __pc = 3;
    }
    5 => {
    let __t3 = (((((wide as i32) >> ((12) as u32)) as i32) & (15 as i32)) as u8);
    digit = __t3;
    __pc = 4;
    }
    6 => {
    let __t4 = (g0063f720_fn_1(env, digit) as i8);
    env.set_fix::<i8>((out + ((3 as u32) * 1)), __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (((((wide as i32) >> ((8) as u32)) as i32) & (15 as i32)) as u8);
    digit = __t5;
    __pc = 6;
    }
    8 => {
    let __t6 = (g0063f720_fn_1(env, digit) as i8);
    env.set_fix::<i8>((out + ((4 as u32) * 1)), __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (((((wide as i32) >> ((4) as u32)) as i32) & (15 as i32)) as u8);
    digit = __t7;
    __pc = 8;
    }
    10 => {
    let __t8 = (g0063f720_fn_1(env, digit) as i8);
    env.set_fix::<i8>((out + ((5 as u32) * 1)), __t8);
    __pc = 9;
    }
    11 => {
    digit = (((wide as i32) & (15 as i32)) as u8);
    __pc = 10;
    }
    12 => {
    wide = (value as i32);
    __pc = 11;
    }
    13 => {
    let __t9 = env.g::<u16>(109);
    env.set_fix::<u16>((out as u32), __t9);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0;
}
