pub fn g008d1f60_m_D_008d1f60_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g008d1f60_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(20);
    g008d1f60_m_D_008d1f60_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
