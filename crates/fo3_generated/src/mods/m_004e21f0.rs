pub fn g004e21f0_m_NodeE21_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i32>(this_ + 8, 0);
    env.set_fix::<i32>(this_ + 12, 0);
    env.set_fix::<bool>(this_ + 16, true);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g004e21f0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(20);
    g004e21f0_m_NodeE21_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
