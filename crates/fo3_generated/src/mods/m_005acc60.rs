pub fn g005acc60_m_FUN_005acc60_0(env: &mut Env, this_: u32, src: u32) -> u32 {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.fix::<i32>(src + 4);
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = env.fix::<i32>(src + 4);
    env.set_fix::<i32>(this_ + 8, __t3);
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 4, __t4);
    __pc = 8;
    }
    10 => {
    let __t5 = env.fix::<i32>(src + 4);
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 9;
    }
    11 => {
    let __sw: i64 = ((env.fix::<i8>(this_ + 0) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 10 } else if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((5 as i64) as i64) { 7 } else if __sw == ((4 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((3 as i64) as i64) { 3 } else { 1 };
    }
    12 => {
    let __t6 = env.fix::<i32>(src + 8);
    env.set_fix::<i32>(this_ + 4, __t6);
    __pc = 11;
    }
    13 => {
    let __t7 = env.fix::<i8>(src + 0);
    env.set_fix::<i8>(this_ + 0, __t7);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
