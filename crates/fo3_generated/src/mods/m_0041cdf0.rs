pub fn g0041cdf0_fn_0(env: &mut Env, index: u32) -> u32 {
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
    let __t1 = env.g::<u32>(100);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = (env.g::<i32>(99) as u32);
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = (env.g::<i32>(98) as u32);
    result = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = (env.g::<i32>(97) as u32);
    result = __t4;
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    let __t5 = (env.g::<i32>(96) as u32);
    result = __t5;
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    let __t6 = (env.obj_base(95, 60) as u32);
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
