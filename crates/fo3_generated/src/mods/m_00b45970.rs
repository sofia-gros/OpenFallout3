pub fn g00b45970_m_FUN_00b45970__0(env: &mut Env, this_: u32, v: u32) -> () {
    let mut t: u32 = 0;
    let mut f: u32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(f) as u32) & ((!4096) as u32));
    env.set_fix::<u32>(f, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(t + 56, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u32>(f) as u32) & (4096 as u32)) != 0) { 2 } else { 1 };
    }
    4 => {
    f = (t + 36);
    __pc = 3;
    }
    5 => {
    t = env.fix::<u32>(this_ + 8);
    __pc = 4;
    }
    6 => {
    let __t3 = ((env.fix::<u32>(f) as u32) & ((!2048) as u32));
    env.set_fix::<u32>(f, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = 0;
    env.set_fix::<i32>(t + 56, __t4);
    __pc = 6;
    }
    8 => {
    __pc = if (((env.fix::<u32>(f) as u32) & (2048 as u32)) != 0) { 7 } else { 6 };
    }
    9 => {
    f = (t + 36);
    __pc = 8;
    }
    10 => {
    t = env.fix::<u32>(this_ + 8);
    __pc = 9;
    }
    11 => {
    let __t5 = ((env.fix::<u32>(f) as u32) & ((!1024) as u32));
    env.set_fix::<u32>(f, __t5);
    __pc = 10;
    }
    12 => {
    let __t6 = 0;
    env.set_fix::<i32>(t + 56, __t6);
    __pc = 11;
    }
    13 => {
    __pc = if (((env.fix::<u32>(f) as u32) & (1024 as u32)) != 0) { 12 } else { 11 };
    }
    14 => {
    f = (t + 36);
    __pc = 13;
    }
    15 => {
    t = env.fix::<u32>(this_ + 8);
    __pc = 14;
    }
    16 => {
    let __t7 = env.fix::<i32>(v + 8);
    env.set_fix::<i32>(this_ + 32, __t7);
    __pc = 15;
    }
    17 => {
    let __t8 = env.fix::<i32>(v + 4);
    env.set_fix::<i32>(this_ + 28, __t8);
    __pc = 16;
    }
    18 => {
    let __t9 = env.fix::<i32>(v + 0);
    env.set_fix::<i32>(this_ + 24, __t9);
    __pc = 17;
    }
    19 => {
    __pc = if (v != 0) { 18 } else { 15 };
    }
    _ => { break; }
    }
    }
}
