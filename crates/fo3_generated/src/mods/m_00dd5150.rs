pub fn g00dd5150_m_FUN_00dd5150_0(env: &mut Env, this_: u32, aiUnused: i32) -> u32 {
    let mut __pc: u32 = 7;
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
    let __t1 = env.g::<f32>(21);
    env.set_fix::<f32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 1.0f32;
    env.set_fix::<f32>(this_ + 16, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 1.0f32;
    env.set_fix::<f32>(this_ + 12, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 1.0f32;
    env.set_fix::<f32>(this_ + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 1.0f32;
    env.set_fix::<f32>(this_ + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 1.0f32;
    env.set_fix::<f32>(this_ + 0, __t6);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
