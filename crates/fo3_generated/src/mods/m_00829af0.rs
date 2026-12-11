pub fn g00829af0_m_D00829af0_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (8 as u16);
    env.set_fix::<u16>(this_ + 24, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00829af0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(28);
    g00829af0_m_D00829af0_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
