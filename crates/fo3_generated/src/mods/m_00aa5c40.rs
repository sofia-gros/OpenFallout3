pub fn g00aa5c40_m_FUN_0086c3e0_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(301, 1) as u32);
    env.set_fix::<u32>((this_ as u32), __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00aa5c40_m_FUN_00aa5c40_0(env: &mut Env, this_: u32, param_2: u8) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((this_ as u32) as u32);
    env.set_gptr(99, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (15243568 as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = param_2;
    env.set_fix::<u8>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
