pub fn g004ca620_m_Node_004ca620_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 16, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 20, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0;
    env.set_fix::<i32>(this_ + 0, __t8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g004ca620_fn_0(env: &mut Env, a: i32, b: i32, c: i32, d: i32, e: i32) -> u32 {
    let mut n: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return n;
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(n + 16, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = d;
    env.set_fix::<i32>(n + 20, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = c;
    env.set_fix::<i32>(n + 12, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = b;
    env.set_fix::<i32>(n + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = a;
    env.set_fix::<i32>(n + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = e;
    env.set_fix::<i32>(n + 0, __t6);
    __pc = 6;
    }
    8 => {
    return (0 as u32);
    __pc = 7;
    }
    9 => {
    __pc = if (!(n != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    let __t7: u32 = env.alloc(32);
    g004ca620_m_Node_004ca620_1(env, __t7);
    n = __t7;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
