pub fn g0094ee20_m_FunObj_b9645_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0094ee20_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(16);
    g0094ee20_m_FunObj_b9645_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
