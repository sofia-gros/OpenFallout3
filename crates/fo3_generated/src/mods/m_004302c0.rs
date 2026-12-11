pub fn g004302c0_m_Singleton430_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 272, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 268, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u8);
    env.set_fix::<u8>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 264, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g004302c0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.gptr(60) as u32);
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(276);
    g004302c0_m_Singleton430_1(env, __t1);
    let __t2 = (__t1 as u32);
    env.set_gptr(60, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.gptr(60) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
