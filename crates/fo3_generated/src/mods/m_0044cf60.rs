pub fn g0044cf60_fn_0(env: &mut Env, p: u32) -> i32 {
    let mut r: i32 = 0;
    let mut __pc: u32 = 14;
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
    __pc = 1;
    }
    3 => {
    let __t1 = env.fix::<i32>(p + 144);
    r = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.fix::<i32>(p + 160);
    r = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = env.fix::<i32>(p + 336);
    r = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = env.fix::<i32>(p + 344);
    r = __t4;
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    let __t5 = env.fix::<i32>(p + 200);
    r = __t5;
    __pc = 10;
    }
    12 => {
    let __sw: i64 = ((env.fix::<u8>(p + 4) as i64) as i64);
    __pc = if __sw == ((40 as i64) as i64) { 11 } else if __sw == ((24 as i64) as i64) { 9 } else if __sw == ((26 as i64) as i64) { 7 } else if __sw == ((2 as i64) as i64) { 5 } else if __sw == ((29 as i64) as i64) { 3 } else { 1 };
    }
    13 => {
    __pc = if (p != 0) { 12 } else { 1 };
    }
    14 => {
    r = (-1);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}
