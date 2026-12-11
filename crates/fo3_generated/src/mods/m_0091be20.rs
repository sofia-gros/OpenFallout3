pub fn g0091be20_m_Object_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(117, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g0091be20_m_FUN_0091be20_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (32 as u32);
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(212);
    g0091be20_m_Object_1(env, __t1);
    let __t2 = __t1;
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.fix::<u32>(this_ + 4) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
