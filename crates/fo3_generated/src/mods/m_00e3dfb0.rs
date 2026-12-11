pub fn g00e3dfb0_m_FUN_00e3dfb0_0(env: &mut Env, this_: u32, apRecord: u32) -> i32 {
    let mut field: i32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i32>(apRecord + 0) as i32) + (field as i32));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = env.fix::<i32>(this_ + 8);
    field = __t1;
    __pc = 3;
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t2 = env.fix::<i32>(this_ + 20);
    field = __t2;
    __pc = 5;
    }
    7 => {
    __pc = 1;
    }
    8 => {
    let __t3 = env.fix::<i32>(this_ + 32);
    field = __t3;
    __pc = 7;
    }
    9 => {
    __pc = 1;
    }
    10 => {
    let __t4 = env.fix::<i32>(this_ + 44);
    field = __t4;
    __pc = 9;
    }
    11 => {
    __pc = 1;
    }
    12 => {
    let __t5 = env.fix::<i32>(this_ + 56);
    field = __t5;
    __pc = 11;
    }
    13 => {
    let __sw: i64 = ((env.fix::<u16>(apRecord + 4) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 12 } else if __sw == ((2 as i64) as i64) { 10 } else if __sw == ((3 as i64) as i64) { 8 } else if __sw == ((4 as i64) as i64) { 6 } else if __sw == ((5 as i64) as i64) { 6 } else if __sw == ((6 as i64) as i64) { 4 } else if __sw == ((7 as i64) as i64) { 4 } else { 2 };
    }
    14 => {
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}
