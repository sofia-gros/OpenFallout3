pub fn g006c7eb0_m_Singleton391_1(env: &mut Env, this_: u32) -> () {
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
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g006c7eb0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.gptr(5) as u32);
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(24);
    g006c7eb0_m_Singleton391_1(env, __t1);
    let __t2 = (__t1 as u32);
    env.set_gptr(5, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.gptr(5) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
