pub fn g0090f0a0_m_Product_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 36, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 32, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 24, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 20, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as i16);
    env.set_fix::<i16>(this_ + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 8, __t7);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g0090f0a0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(48);
    g0090f0a0_m_Product_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
