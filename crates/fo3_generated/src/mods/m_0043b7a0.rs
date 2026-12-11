pub fn g0043b7a0_m_RendererSettingCollection_1(env: &mut Env, this_: u32) -> () {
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

pub fn g0043b7a0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.gptr(24) as u32);
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(276);
    g0043b7a0_m_RendererSettingCollection_1(env, __t1);
    let __t2 = (__t1 as u32);
    env.set_gptr(24, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.gptr(24) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
