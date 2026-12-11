pub fn g00ce8ad0_fn_1(env: &mut Env, index: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 15;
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
    let __t1 = env.g::<u32>(629);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = (env.g::<i32>(628) as u32);
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = (env.g::<i32>(627) as u32);
    result = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = (env.g::<i32>(626) as u32);
    result = __t4;
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    let __t5 = (env.g::<i32>(625) as u32);
    result = __t5;
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    let __t6 = (env.obj_base(624, 60) as u32);
    result = __t6;
    __pc = 12;
    }
    14 => {
    let __sw: i64 = ((index as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 13 } else if __sw == ((1 as i64) as i64) { 11 } else if __sw == ((2 as i64) as i64) { 9 } else if __sw == ((3 as i64) as i64) { 7 } else if __sw == ((4 as i64) as i64) { 5 } else if __sw == ((5 as i64) as i64) { 3 } else { 1 };
    }
    15 => {
    result = (0 as u32);
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00ce8ad0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 101;
    env.set_g::<i32>(70, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (g00ce8ad0_fn_1(env, (4 as u32)) as i32);
    env.set_g::<i32>(69, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (g00ce8ad0_fn_1(env, (3 as u32)) as i32);
    env.set_g::<i32>(68, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (g00ce8ad0_fn_1(env, (2 as u32)) as i32);
    env.set_g::<i32>(67, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (g00ce8ad0_fn_1(env, (1 as u32)) as i32);
    env.set_g::<i32>(66, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (g00ce8ad0_fn_1(env, (0 as u32)) as i32);
    env.set_g::<i32>(65, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
