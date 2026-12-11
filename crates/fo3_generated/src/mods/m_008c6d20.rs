pub fn g008c6d20_m_X4c_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(this_ + 8) as i32) & ((!64) as i32)) as u16);
    env.set_fix::<u16>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 52, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 56, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.obj_base(2, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g008c6d20_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(60);
    g008c6d20_m_X4c_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
