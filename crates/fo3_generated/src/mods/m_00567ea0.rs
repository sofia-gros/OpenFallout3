pub fn g00567ea0_m_Base_00567ea0_1(env: &mut Env, this_: u32, a1: i32, a2: i32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = a2;
    env.set_fix::<i32>(this_ + 20, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a1;
    env.set_fix::<i32>(this_ + 24, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00567ea0_m_Vec4_00567ea0_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00567ea0_m_FUN_00567ea0_0(env: &mut Env, this_: u32, a1: i32, a2: i32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    g00567ea0_m_Base_00567ea0_1(env, this_, a1, a2);
    g00567ea0_m_Vec4_00567ea0_2(env, (this_ + 32));
    g00567ea0_m_Vec4_00567ea0_2(env, (this_ + 48));
    env.set_fix::<i32>(this_ + 64, 32);
    break;
    }
    _ => { break; }
    }
    }
}
