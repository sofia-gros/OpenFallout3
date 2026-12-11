pub fn g006a38a0_m_Range_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i32>(this_ + 0, 0);
    env.set_fix::<u16>(this_ + 4, (0 as u16));
    env.set_fix::<u16>(this_ + 6, (32768 as u16));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g006a38a0_m_FUN_006a38a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 204);
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(16);
    g006a38a0_m_Range_1(env, __t1);
    g006a38a0_m_Range_1(env, (__t1 + 8));
    let __t2 = __t1;
    env.set_fix::<u32>(this_ + 204, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.fix::<u32>(this_ + 204) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
