pub fn g005094c0_m_FUN_005094c0_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = env.g::<i32>(50);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.g::<i32>(51);
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = env.g::<i32>(52);
    result = __t3;
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((env.fix::<i32>(this_ + 64) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 3 } else { 1 };
    }
    9 => {
    result = 0;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}
