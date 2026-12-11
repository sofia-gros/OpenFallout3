pub fn g00a6a700_m_FUN_00a6a700_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 2.0f32;
    env.set_fix::<f32>(this_ + 16, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 20, __t2);
    __pc = 0;
    }
    2 => {
    let __t3 = 1.5f32;
    env.set_fix::<f32>(this_ + 12, __t3);
    __pc = 1;
    }
    3 => {
    let __t4 = 5.0f32;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 2;
    }
    4 => {
    let __t5 = 3.0f32;
    env.set_fix::<f32>(this_ + 4, __t5);
    __pc = 3;
    }
    5 => {
    let __t6 = 24;
    env.set_fix::<i32>(this_ + 24, __t6);
    __pc = 4;
    }
    6 => {
    let __t7 = 0.5f32;
    env.set_fix::<f32>(this_ + 8, __t7);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
