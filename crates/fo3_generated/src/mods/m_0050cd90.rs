pub fn g0050cd90_m_CStr_1(env: &mut Env, this_: u32) -> u32 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(this_ + 0);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.obj_base(12, 0);
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0050cd90_m_FUN_0050cd90_0(env: &mut Env, this_: u32, which: i32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 18;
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
    let __t1 = (0 as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((result != PTR_NULL) && (!(env.fix::<i8>(result) != 0))) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 3;
    }
    6 => {
    let __t2 = g0050cd90_m_CStr_1(env, (this_ + 36));
    result = __t2;
    __pc = 5;
    }
    7 => {
    __pc = 3;
    }
    8 => {
    let __t3 = g0050cd90_m_CStr_1(env, (this_ + 72));
    result = __t3;
    __pc = 7;
    }
    9 => {
    __pc = 3;
    }
    10 => {
    let __t4 = g0050cd90_m_CStr_1(env, (this_ + 60));
    result = __t4;
    __pc = 9;
    }
    11 => {
    __pc = 3;
    }
    12 => {
    let __t5 = g0050cd90_m_CStr_1(env, (this_ + 48));
    result = __t5;
    __pc = 11;
    }
    13 => {
    __pc = 3;
    }
    14 => {
    let __t6 = g0050cd90_m_CStr_1(env, (this_ + 24));
    result = __t6;
    __pc = 13;
    }
    15 => {
    __pc = 3;
    }
    16 => {
    let __t7 = g0050cd90_m_CStr_1(env, (this_ + 12));
    result = __t7;
    __pc = 15;
    }
    17 => {
    let __sw: i64 = ((which as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 16 } else if __sw == ((1 as i64) as i64) { 14 } else if __sw == ((2 as i64) as i64) { 12 } else if __sw == ((3 as i64) as i64) { 10 } else if __sw == ((4 as i64) as i64) { 8 } else if __sw == ((5 as i64) as i64) { 6 } else { 4 };
    }
    18 => {
    result = (0 as u32);
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
