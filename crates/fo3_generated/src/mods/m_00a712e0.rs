pub fn g00a712e0_m_setZero4_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 8, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 4, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a712e0_m_VftInit_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(48, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a712e0_m_FUN_00a712e0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1.0f32;
    env.set_fix::<f32>(this_ + 116, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 112, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    g00a712e0_m_VftInit_2(env, this_);
    env.set_fix::<u16>(this_ + 16, (3 as u16));
    env.set_fix::<u16>(this_ + 64, (20 as u16));
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
