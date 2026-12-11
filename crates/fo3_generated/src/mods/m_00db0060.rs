pub fn g00db0060_m_FUN_00db0060_0(env: &mut Env, this_: u32, aiValues: u32, param_3: i32) -> () {
    let mut value: i32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i64) + (1 as i64)) as i32);
    env.set_fix::<i32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(aiValues + ((6 as u32) * 4));
    value = __t2;
    __pc = 1;
    }
    3 => {
    let __t3 = (((((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i64) + (1 as i64)) as i32);
    env.set_fix::<i32>(this_ + 20, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(aiValues + ((5 as u32) * 4));
    value = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = (((((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i64) + (1 as i64)) as i32);
    env.set_fix::<i32>(this_ + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>(aiValues + ((4 as u32) * 4));
    value = __t6;
    __pc = 5;
    }
    7 => {
    let __t7 = param_3;
    env.set_fix::<i32>(this_ + 12, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i32);
    env.set_fix::<i32>(this_ + 8, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<i32>(aiValues + ((2 as u32) * 4));
    value = __t9;
    __pc = 8;
    }
    10 => {
    let __t10 = (((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i32);
    env.set_fix::<i32>(this_ + 4, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<i32>(aiValues + ((1 as u32) * 4));
    value = __t11;
    __pc = 10;
    }
    12 => {
    let __t12 = (((((((((value as i32) >> ((31) as u32)) as i64) | (2147483649 as i64)) as i64) ^ (value as i64)) as i64) >> ((1) as u32)) as i32);
    env.set_fix::<i32>(this_ + 0, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<i32>(aiValues + ((0 as u32) * 4));
    value = __t13;
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
