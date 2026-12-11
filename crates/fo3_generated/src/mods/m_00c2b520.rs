pub fn g00c2b520_m_PSysFactoryObjectB52_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(42, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00c2b520_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(64);
    g00c2b520_m_PSysFactoryObjectB52_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
