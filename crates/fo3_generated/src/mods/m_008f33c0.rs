pub fn g008f33c0_m_bhkBlendCollisionObject_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(this_ + 20, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 10;
    env.set_fix::<i32>(this_ + 32, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 1.0f32;
    env.set_fix::<f32>(this_ + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<i16>(this_ + 12) as i32) & ((!256) as i32)) as i16);
    env.set_fix::<i16>(this_ + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0.0f32;
    env.set_fix::<f32>(this_ + 24, __t7);
    __pc = 6;
    }
    8 => {
    env.set_g::<i32>(21, ((env.g::<i32>(21)) + 1));
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g008f33c0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(44);
    g008f33c0_m_bhkBlendCollisionObject_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
