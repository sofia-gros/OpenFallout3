pub fn g00a359d0_m_Controller_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 64, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 60, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u16);
    env.set_fix::<u16>(this_ + 56, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 52, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.obj_base(57, 0);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00a359d0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(68);
    g00a359d0_m_Controller_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
